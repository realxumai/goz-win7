//! Late-bound entry points: functions Windows 8/10 added, resolved at run
//! time so the import table stays clean for Windows 7. Every caller has a
//! fallback Windows 7 exports statically.

use windows_sys::Win32::Foundation::FARPROC;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

use super::wz;

/// The address of `name` in the already-loaded `module`, or `None`.
///
/// # Safety
/// `name` must be a NUL-terminated export name; the caller must cast the
/// address to the signature the export is documented with.
pub(crate) unsafe fn resolve(module: &str, name: &'static [u8]) -> FARPROC {
    let module = wz(module);
    // SAFETY: a NUL-terminated module name, read only during the call.
    let h = unsafe { GetModuleHandleW(module.as_ptr()) };
    if h.is_null() {
        return None;
    }
    // SAFETY: a NUL-terminated export name; `h` is a live module handle.
    unsafe { GetProcAddress(h, name.as_ptr()) }
}

/// [`resolve`] cast to the function type `T`; `None` when the module is not
/// loaded or does not export the name.
///
/// # Safety
/// The caller must name the type the export is documented with.
pub(crate) unsafe fn load<T: Copy>(module: &str, name: &'static [u8]) -> Option<T> {
    // SAFETY: this function's contract passes `name` on: a NUL-terminated
    // export name for `module`.
    let addr = unsafe { resolve(module, name) };
    // SAFETY: `T` is the export's documented signature (the caller's
    // contract) and is `Copy`, so reading the address as a `T` is valid.
    addr.map(|f| unsafe { core::mem::transmute_copy(&f) })
}
