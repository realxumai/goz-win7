//! What the user can do with results: open them, show them in Explorer, run
//! them as administrator, look at their properties; and the shell calls of
//! the Tools and Help menus.
//!
//! Opening goes through the shell, which can take seconds (a program that
//! starts slowly, a network path that does not answer, a UAC prompt), so it
//! runs on a thread of its own and the window never waits for it. So does
//! Properties, whose items are parsed from their paths on the disk.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_OK, SW_HIDE, SW_SHOWNORMAL, WM_APP,
};

use crate::store::location::dry_run_instead;
use crate::win;
use crate::win::com::Apartment;
use crate::win::shell::{DataObject, Execute, Pidl};

/// In a test's dry run (`GOZ_GUI_DRY_RUN`), notes the action in the data
/// folder's `dry-run.log` instead of running it, and returns true.
fn dry_run<'a>(verb: &str, items: impl IntoIterator<Item = &'a [u16]>) -> bool {
    if !crate::store::location::dry_run() {
        return false;
    }
    let items: Vec<String> = items.into_iter().map(String::from_utf16_lossy).collect();
    dry_run_instead(verb, &items)
}

/// Where goz's documentation starts, for Help > goz Help.
pub const HELP_URL: &str = "https://github.com/realxumai/goz-win7#quick-start";
pub const WEBSITE_URL: &str = "https://github.com/realxumai/goz-win7";

const BACKSLASH: u16 = b'\\' as u16;

/// The folder holding `path`, as a path that names it (`C:\` for a file at
/// the root of C:); `None` for a volume root, which no folder holds.
fn parent_folder(path: &[u16]) -> Option<&[u16]> {
    let i = path.iter().rposition(|&c| c == BACKSLASH)?;
    if i + 1 >= path.len() {
        return None;
    }
    // "C:" alone means C:'s current folder, not its root.
    let end = if i > 0 && path[i - 1] == u16::from(b':') {
        i + 1
    } else {
        i
    };
    Some(&path[..end])
}

/// A result to open: its path, and whether it is a folder.
pub struct Target {
    pub path: Vec<u16>,
    pub is_dir: bool,
}

/// Opens each of `targets` with its default verb, as a double-click in
/// Explorer would, off the UI thread. Files opened go into Windows' recent
/// items (Explorer's Recent, the program's jump list), as Explorer does for
/// the files it opens; Windows leaves them out when the user turned that off.
pub fn open(hwnd: HWND, targets: Vec<Target>) {
    if targets.is_empty() || dry_run("open", targets.iter().map(|t| &t.path[..])) {
        return;
    }
    let owner = hwnd as usize;
    in_background(move || {
        for target in targets {
            let dir = parent_folder(&target.path);
            let opened = execute(owner, None, &target.path, None, dir, SW_SHOWNORMAL, None);
            if opened && !target.is_dir {
                win::shell::add_to_recent_docs(&target.path);
            }
        }
    });
}

/// `paths` grouped by the folder holding them, in the order the folders
/// first come: each group opens as one Explorer window with all of its
/// items selected. A volume root is a group of its own, with no folder.
fn by_folder(paths: &[Vec<u16>]) -> Vec<(Option<&[u16]>, Vec<usize>)> {
    let mut groups: Vec<(Option<&[u16]>, Vec<usize>)> = Vec::new();
    let mut index: HashMap<&[u16], usize> = HashMap::new();
    for (i, path) in paths.iter().enumerate() {
        match parent_folder(path) {
            Some(folder) => {
                let at = *index.entry(folder).or_insert_with(|| {
                    groups.push((Some(folder), Vec::new()));
                    groups.len() - 1
                });
                groups[at].1.push(i);
            }
            None => groups.push((None, vec![i])),
        }
    }
    groups
}

/// How many Explorer windows `reveal` opens for `paths`.
pub fn reveal_windows(paths: &[Vec<u16>]) -> usize {
    by_folder(paths).len()
}

/// Opens the folders holding `paths` in Explorer with those items selected,
/// one window per folder, off the UI thread.
pub fn reveal(paths: Vec<Vec<u16>>) {
    if paths.is_empty() || dry_run("open-path", paths.iter().map(|p| &p[..])) {
        return;
    }
    in_background(move || {
        for (folder, members) in by_folder(&paths) {
            let items: Vec<&[u16]> = members.iter().map(|&i| &paths[i][..]).collect();
            reveal_in(folder, &items);
        }
    });
}

/// Opens `folder` with `items` (paths in it) selected; with no folder, or a
/// single item, each item's own folder.
fn reveal_in(folder: Option<&[u16]>, items: &[&[u16]]) {
    // Every PIDL made here is freed as it drops, after the last call that
    // reads it.
    let pidls: Vec<Pidl> = items.iter().filter_map(|p| Pidl::from_path(p)).collect();
    let parent = match folder {
        Some(folder) if pidls.len() > 1 => Pidl::from_path(folder),
        _ => None,
    };
    match parent {
        None => {
            for pidl in &pidls {
                win::shell::open_folder_and_select(pidl, &[]);
            }
        }
        Some(parent) => {
            let children: Vec<&Pidl> = pidls.iter().collect();
            win::shell::open_folder_and_select(&parent, &children);
        }
    }
}

/// The deepest folder holding every one of `pidls` (absolute, at least
/// one), as a new PIDL. It is never one of them: a folder selected with a
/// file inside it is held by the folder's parent.
fn common_folder(pidls: &[Pidl]) -> Option<Pidl> {
    // Removing IDs from the copy stops at the desktop's empty PIDL, the
    // parent of everything.
    let mut folder = pidls[0].try_clone()?;
    folder.remove_last_id();
    for pidl in &pidls[1..] {
        while (!folder.is_parent_of(pidl, false) || folder.is_equal(pidl))
            && folder.remove_last_id()
        {}
    }
    Some(folder)
}

/// Properties sheets waiting for the sheet thread, with their owners.
struct SheetQueue {
    jobs: Mutex<VecDeque<(usize, Vec<Vec<u16>>)>>,
    /// The sheet thread's id, for waking it.
    thread: u32,
}

/// The message that tells the sheet thread there is work.
const WAKE: u32 = WM_APP;

/// The sheet thread, made the first time Properties is asked for.
static SHEETS: OnceLock<Option<Arc<SheetQueue>>> = OnceLock::new();

/// Shows the shell's Properties for `paths`: one item's own sheet, or one
/// sheet for several (counts, "Multiple Types", "Various Folders", the
/// summed size), as Explorer shows for a selection. Returns at once.
///
/// The work runs on a thread of its own, not the window's: each path is
/// parsed into an item ID list, which reads the disk (thousands of selected
/// rows take seconds). The thread lives on and runs a message loop rather
/// than ending with the job, as the threads of `in_background` do: the
/// shell shows the sheet on yet another thread, which calls back into the
/// data object made here for as long as the sheet is open, and that object
/// belongs to this thread's COM apartment.
pub fn properties(hwnd: HWND, paths: Vec<Vec<u16>>) {
    if paths.is_empty() || dry_run("properties", paths.iter().map(|p| &p[..])) {
        return;
    }
    let Some(sheets) = SHEETS.get_or_init(spawn_sheet_thread) else {
        // Without a thread there is nothing to run it on; the sheet is
        // lost, as it would be had the shell failed.
        return;
    };
    sheets
        .jobs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back((hwnd as usize, paths));
    // If its queue does not exist yet, it looks at the jobs once it does
    // (see `sheet_thread`).
    win::queue::post_thread(sheets.thread, WAKE, 0, 0);
}

fn spawn_sheet_thread() -> Option<Arc<SheetQueue>> {
    let (tx, rx) = std::sync::mpsc::channel::<Arc<SheetQueue>>();
    let handle = std::thread::Builder::new()
        .name("goz-win7-properties".into())
        .spawn(move || {
            if let Ok(queue) = rx.recv() {
                sheet_thread(&queue);
            }
        })
        .ok()?;
    let thread = win::process::thread_id_of(&handle);
    let queue = Arc::new(SheetQueue {
        jobs: Mutex::new(VecDeque::new()),
        thread,
    });
    tx.send(Arc::clone(&queue)).ok()?;
    Some(queue)
}

fn sheet_thread(queue: &SheetQueue) {
    // COM for the shell calls, for the life of the thread; then a standard
    // message loop.
    if let Some(com) = Apartment::sta() {
        com.keep();
    }
    // Makes the thread's message queue, so that a wake posted from now on
    // waits in it; jobs pushed before it are found below anyway.
    win::queue::ensure();
    loop {
        // After every message, not only after a wake: a modal loop inside
        // a COM call may have taken the wake.
        loop {
            let job = queue
                .jobs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .pop_front();
            let Some((owner, paths)) = job else { break };
            properties_now(owner as HWND, &paths);
        }
        let win::queue::Got::Message(q) = win::queue::get(core::ptr::null_mut()) else {
            return;
        };
        let msg = q.msg();
        if msg.hwnd.is_null() && msg.message == WAKE {
            continue;
        }
        win::queue::translate(&q);
        win::queue::dispatch(q);
    }
}

/// Starts the Properties sheet for `paths`, on the sheet thread.
fn properties_now(hwnd: HWND, paths: &[Vec<u16>]) {
    match paths {
        [] => {}
        [one] => {
            win::shell::object_properties(hwnd, one);
        }
        many => {
            // SHCreateDataObject copies what it keeps, so every PIDL is
            // freed (as it drops) once the data object is made; the data
            // object is released once the sheet holds its own reference.
            let data = {
                let pidls: Vec<Pidl> = many.iter().filter_map(|p| Pidl::from_path(p)).collect();
                // The sheet wants the items as children of a folder: with
                // the desktop as their folder and the full PIDLs as children
                // it shows only "The properties for this item are not
                // available". Their common folder works, items in several
                // folders included ("Various Folders").
                let folder = if pidls.is_empty() {
                    None
                } else {
                    common_folder(&pidls)
                };
                folder.and_then(|folder| {
                    let children: Vec<&Pidl> = pidls.iter().collect();
                    DataObject::of_children(&folder, &children)
                })
            };
            if let Some(data) = data {
                data.show_properties();
            }
        }
    }
}

/// Runs `f` on a thread of its own with COM ready. Shell calls that show UI
/// (a UAC prompt) or start something slow (a program, a browser, Explorer)
/// go here, so the window never waits on them.
///
/// A thread per action rather than one long-lived shell thread: a launch
/// that hangs (an unreachable network path, a stuck handler, a UAC prompt
/// left open) then holds up only itself, never the opens after it; nothing
/// stays alive between actions, which keeps goz-gui's idle memory where it
/// is; and the thread's own STA ends with the action, so nothing in it
/// waits on a message loop no one runs. Calls that would finish their work
/// asynchronously on the thread are told not to (SEE_MASK_NOASYNC).
/// Properties cannot end with its call, so it has its own thread
/// ([`properties`]).
pub fn in_background(f: impl FnOnce() + Send + 'static) {
    RUNNING.fetch_add(1, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("goz-win7-shell".into())
        .spawn(move || {
            // COM for this thread, for the rest of its life.
            let _com = Apartment::sta();
            f();
            RUNNING.fetch_sub(1, Ordering::SeqCst);
        });
    // Without a thread there is nothing to run it on; the action is lost,
    // as it would be had the shell failed.
    if spawned.is_err() {
        RUNNING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The actions of [`in_background`] still running.
static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// Waits, up to `limit`, for the actions of [`in_background`] still
/// running: the process is ending (an open was just handed to the shell
/// when Options > Results' "Close window on execute" closed the window),
/// and ending would cut them off.
pub fn wait_for_launches(limit: Duration) {
    let end = Instant::now() + limit;
    while RUNNING.load(Ordering::SeqCst) > 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// One ShellExecuteEx. `verb` `None` is the default verb; `wait_ms` waits
/// that long for the program started to end. True once it started (and,
/// when waited for, ended within the time).
fn execute(
    owner: usize,
    verb: Option<&str>,
    file: &[u16],
    params: Option<&str>,
    dir: Option<&[u16]>,
    show: i32,
    wait_ms: Option<u32>,
) -> bool {
    // The thread may end right after: the shell finishes any asynchronous
    // part first (`shell_execute`'s SEE_MASK_NOASYNC).
    let ran = win::shell::execute(&Execute {
        owner: owner as HWND,
        verb,
        file,
        params,
        dir,
        show,
        process: wait_ms.is_some(),
    });
    match (ran, wait_ms) {
        (Err(_), _) => false,
        // The process handle is closed as it drops, once waited on.
        (Ok(Some(process)), Some(ms)) => process.wait(ms),
        (Ok(_), _) => true,
    }
}

/// Runs each of `paths` as administrator; Windows asks the user first.
pub fn run_as(hwnd: HWND, paths: Vec<Vec<u16>>) {
    if paths.is_empty() || dry_run("run-as", paths.iter().map(|p| &p[..])) {
        return;
    }
    let owner = hwnd as usize;
    in_background(move || {
        for path in paths {
            let dir = parent_folder(&path);
            execute(owner, Some("runas"), &path, None, dir, SW_SHOWNORMAL, None);
        }
    });
}

/// Opens a web page in the user's browser.
pub fn open_url(hwnd: HWND, url: &'static str) {
    let link: Vec<u16> = url.encode_utf16().collect();
    if dry_run("url", [&link[..]]) {
        return;
    }
    let owner = hwnd as usize;
    in_background(move || {
        let url: Vec<u16> = url.encode_utf16().collect();
        execute(owner, None, &url, None, None, SW_SHOWNORMAL, None);
    });
}

/// What Tools does to the goz service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Start,
    Stop,
    Restart,
    Install,
}

impl Service {
    fn verb(self) -> &'static str {
        match self {
            Service::Start => "service-start",
            Service::Stop => "service-stop",
            Service::Restart => "service-restart",
            Service::Install => "service-install",
        }
    }

    /// The program and arguments that do it, given the system folder. `net
    /// stop` waits for the service to stop, so the start that follows it
    /// finds it stopped; `/y` answers its question about dependent services
    /// should there ever be any, since nobody sees its window.
    fn command(self, system: &str) -> (String, String) {
        let name = goz_core::proto::SERVICE_NAME;
        match self {
            Service::Start => (format!(r"{system}\sc.exe"), format!("start {name}")),
            Service::Stop => (format!(r"{system}\sc.exe"), format!("stop {name}")),
            Service::Restart => (
                format!(r"{system}\cmd.exe"),
                format!(
                    r#"/d /s /c ""{system}\net.exe" stop {name} /y & "{system}\net.exe" start {name}""#
                ),
            ),
            Service::Install => unreachable!("install runs goz-win7d.exe, not sc.exe"),
        }
    }
}

/// goz-win7d.exe beside this GUI, else the first one on the PATH.
fn daemon_exe() -> Option<PathBuf> {
    let gui = std::env::current_exe().ok()?;
    beside(&gui).or_else(|| {
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path)
            .map(|dir| dir.join("goz-win7d.exe"))
            .find(|candidate| candidate.is_file())
    })
}

/// goz-win7d.exe in `gui`'s folder, if it is there.
fn beside(gui: &Path) -> Option<PathBuf> {
    let daemon = gui.parent()?.join("goz-win7d.exe");
    daemon.is_file().then_some(daemon)
}

/// The system folder, such as `C:\Windows\system32`.
fn system_dir() -> String {
    win::sys::system_dir().unwrap_or_else(|| r"C:\Windows\System32".into())
}

/// Starts, stops or restarts the goz service, or installs it from
/// goz-win7d.exe beside this GUI: elevated (Windows asks the user first),
/// off the UI thread. When it has finished, `hwnd` gets `msg`: wParam 1 for
/// a start/stop/restart that ran, 4 for an install that succeeded, 0 when
/// the user said no to the UAC prompt. Install failures carry a code in
/// the parcel (wParam 2: exit code, 5: the process did not start); wParam 3
/// means it did not finish in two minutes.
pub fn service(hwnd: HWND, what: Service, msg: u32) {
    if dry_run(what.verb(), []) {
        // Nothing ran, so there is nothing to search again for.
        // Posts to this thread's window.
        win::post_app(hwnd, msg, 0, 0);
        return;
    }
    if what == Service::Install {
        let Some(exe) = daemon_exe() else {
            crate::msgbox::show(
                hwnd,
                crate::text::tr(
                    "goz-win7d.exe was not found beside goz-win7-gui.exe or on the PATH.",
                ),
                "goz-win7",
                MB_OK | MB_ICONERROR,
            );
            return;
        };
        install(hwnd, exe, msg);
        return;
    }
    let owner = hwnd as usize;
    in_background(move || {
        let (exe, params) = what.command(&system_dir());
        let exe: Vec<u16> = exe.encode_utf16().collect();
        // Long enough for gozd to stop and start; a start that hangs past it
        // is left to the list's own retries.
        let ran = execute(
            owner,
            Some("runas"),
            &exe,
            Some(&params),
            None,
            SW_HIDE,
            Some(60_000),
        );
        // Posts to the window, which ignores it if it is gone.
        win::post_app(owner as HWND, msg, usize::from(ran), 0);
    });
}

/// Runs `goz-win7d.exe install` elevated, off the UI thread. The UAC prompt
/// is Windows'; if it is refused, nothing is reported (the user knows).
fn install(hwnd: HWND, exe: PathBuf, msg: u32) {
    enum Outcome {
        Done,
        Exit(u32),
        NotStarted(u32),
        Cancelled,
        TimedOut,
    }
    let owner = hwnd as usize;
    in_background(move || {
        let file: Vec<u16> = exe.to_string_lossy().encode_utf16().collect();
        let outcome = match win::shell::execute(&Execute {
            owner: owner as HWND,
            verb: Some("runas"),
            file: &file,
            params: Some("install"),
            dir: None,
            show: SW_HIDE,
            process: true,
        }) {
            Err(code) if code == ERROR_CANCELLED => Outcome::Cancelled,
            Err(code) => Outcome::NotStarted(code),
            Ok(None) => Outcome::Done,
            Ok(Some(process)) => {
                // Install registers and starts the service, which never takes
                // long; a start still pending after this is left to the
                // search's own reconnects.
                if process.wait(120_000) {
                    match process.exit_code() {
                        Some(0) | None => Outcome::Done,
                        Some(code) => Outcome::Exit(code),
                    }
                } else {
                    Outcome::TimedOut
                }
            }
        };
        // The window takes the code (for 2 and 5) from the parcel, and
        // ignores the message if it is gone.
        match outcome {
            Outcome::Done => {
                win::post_app(owner as HWND, msg, 4, 0);
            }
            Outcome::Exit(code) => {
                crate::win::parcel::post(owner as HWND, msg, 2, code);
            }
            Outcome::NotStarted(code) => {
                crate::win::parcel::post(owner as HWND, msg, 5, code);
            }
            Outcome::Cancelled => {
                win::post_app(owner as HWND, msg, 0, 0);
            }
            Outcome::TimedOut => {
                win::post_app(owner as HWND, msg, 3, 0);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn service_commands() {
        let sys = r"C:\Windows\system32";
        assert_eq!(
            Service::Start.command(sys),
            (
                r"C:\Windows\system32\sc.exe".into(),
                "start goz-win7".into()
            )
        );
        assert_eq!(
            Service::Stop.command(sys),
            (r"C:\Windows\system32\sc.exe".into(), "stop goz-win7".into())
        );
        assert_eq!(
            Service::Restart.command(sys),
            (
                r"C:\Windows\system32\cmd.exe".into(),
                r#"/d /s /c ""C:\Windows\system32\net.exe" stop goz-win7 /y & "C:\Windows\system32\net.exe" start goz-win7""#
                    .into()
            )
        );
        assert!(system_dir().to_ascii_lowercase().ends_with("system32"));
        assert_eq!(Service::Install.verb(), "service-install");
    }

    #[test]
    fn install_finds_the_daemon_beside_the_gui() {
        let dir = std::env::temp_dir().join(format!("goz-win7-install-{}", std::process::id()));
        let empty = dir.join("empty");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&empty).unwrap();
        let daemon = dir.join("goz-win7d.exe");
        std::fs::write(&daemon, b"stub").unwrap();
        assert_eq!(beside(&dir.join("goz-win7-gui.exe")), Some(daemon));
        assert_eq!(beside(&empty.join("goz-win7-gui.exe")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn programs_run_and_are_waited_for_off_the_calling_thread() {
        // The same path the Tools commands take, with a harmless program
        // and no elevation: a hidden cmd that ends at once.
        let (tx, rx) = std::sync::mpsc::channel();
        in_background(move || {
            let exe: Vec<u16> = format!(r"{}\cmd.exe", system_dir())
                .encode_utf16()
                .collect();
            let ran = execute(
                0,
                None,
                &exe,
                Some("/d /c exit 3"),
                None,
                SW_HIDE,
                Some(10_000),
            );
            tx.send(ran).expect("send");
        });
        assert_eq!(
            rx.recv_timeout(std::time::Duration::from_secs(15)),
            Ok(true)
        );
    }

    #[test]
    fn parent_folders() {
        let parent = |s: &str| parent_folder(&w(s)).map(String::from_utf16_lossy);
        assert_eq!(parent(r"C:\a\b.exe").as_deref(), Some(r"C:\a"));
        assert_eq!(parent(r"C:\b.exe").as_deref(), Some(r"C:\"));
        assert_eq!(
            parent(r"\\srv\share\f.txt").as_deref(),
            Some(r"\\srv\share")
        );
        assert_eq!(parent(r"C:\"), None, "a volume root");
        assert_eq!(parent("b.exe"), None);
    }

    #[test]
    fn open_path_opens_one_window_per_folder() {
        let paths: Vec<Vec<u16>> = [
            r"C:\a\1.txt",
            r"C:\b\2.txt",
            r"C:\a\3.txt",
            r"C:\",
            r"C:\a",
            r"C:\a\4.txt",
            r"D:\",
        ]
        .iter()
        .map(|s| w(s))
        .collect();
        let groups: Vec<(Option<String>, Vec<usize>)> = by_folder(&paths)
            .into_iter()
            .map(|(f, m)| (f.map(String::from_utf16_lossy), m))
            .collect();
        assert_eq!(
            groups,
            [
                (Some(r"C:\a".into()), vec![0, 2, 5]),
                (Some(r"C:\b".into()), vec![1]),
                (None, vec![3]),
                (Some(r"C:\".into()), vec![4]),
                (None, vec![6]),
            ]
        );
        assert_eq!(reveal_windows(&paths), 5);
        assert_eq!(reveal_windows(&[]), 0);
    }
}
