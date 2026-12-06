//! `cargo xtask dist [OUT_DIR]` — packages the Win7 portable zip and its
//! SHA-256 sum (ADR-5: a portable zip plus `goz-win7d.exe install/uninstall`,
//! not an MSI). No external tools: the zip writer (stored entries), CRC-32
//! and SHA-256 are implemented here.
//!
//! The inputs default to this repository's Win7 build and the sibling
//! `goz` checkout (`../goz/...`), as laid out in the port workspace and in
//! CI; `WIN7_DIST_GUI`, `WIN7_DIST_GOZ` and `WIN7_DIST_GOZD` override them.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const TARGET: &str = "x86_64-win7-windows-msvc";

fn main() {
    let mut args = env::args().skip(1);
    let out = match args.next().as_deref() {
        Some("dist") => args
            .next()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("dist")),
        _ => {
            eprintln!("usage: cargo xtask dist [OUT_DIR]");
            std::process::exit(2);
        }
    };
    if let Err(e) = dist(&out) {
        eprintln!("xtask dist: {e}");
        std::process::exit(1);
    }
}

fn dist(out: &Path) -> Result<(), String> {
    let version = package_version(Path::new("Cargo.toml"))?;
    let gui_release = Path::new("target").join(TARGET).join("release");
    let goz_release = Path::new("..")
        .join("goz-win7")
        .join("target")
        .join(TARGET)
        .join("release");
    let gui = env_path("WIN7_DIST_GUI", gui_release.join("goz-win7-gui.exe"));
    let goz = env_path("WIN7_DIST_GOZ", goz_release.join("goz-win7.exe"));
    let gozd = env_path("WIN7_DIST_GOZD", goz_release.join("goz-win7d.exe"));

    let entries: [(&str, PathBuf); 8] = [
        ("goz-win7-gui.exe", gui),
        ("goz-win7.exe", goz),
        ("goz-win7d.exe", gozd),
        ("LICENSE", PathBuf::from("LICENSE")),
        ("NOTICE", PathBuf::from("NOTICE")),
        (
            "THIRD_PARTY_LICENSES.txt",
            PathBuf::from("THIRD_PARTY_LICENSES.txt"),
        ),
        ("README.md", PathBuf::from("README.md")),
        ("WIN7.md", PathBuf::from("docs").join("WIN7.md")),
    ];
    for (name, path) in &entries {
        if !path.is_file() {
            return Err(format!(
                "missing input {name} at {}; build it first:\n  \
                 cargo build --locked --release --target {TARGET} -Z build-std=std,panic_abort",
                path.display()
            ));
        }
    }

    fs::create_dir_all(out).map_err(|e| format!("creating {}: {e}", out.display()))?;
    let name = format!("goz-win7-v{version}-win7-x64.zip");
    let zip = out.join(&name);
    write_zip(&zip, &entries)?;
    let hash = sha256_file(&zip)?;
    let sums = format!("{hash}  {name}\n");
    fs::write(out.join("SHA256SUMS.txt"), sums)
        .map_err(|e| format!("writing SHA256SUMS.txt: {e}"))?;
    println!("wrote {} ({hash})", zip.display());
    Ok(())
}

fn env_path(var: &str, fallback: PathBuf) -> PathBuf {
    env::var_os(var).map(PathBuf::from).unwrap_or(fallback)
}

fn package_version(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    for line in text.lines() {
        let Some(rest) = line.trim_start().strip_prefix("version") else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let Some(rest) = rest.trim().strip_prefix('"') else {
            continue;
        };
        if let Some(end) = rest.find('"') {
            return Ok(rest[..end].to_owned());
        }
    }
    Err(format!("no package version in {}", path.display()))
}

/// 2026-12-06 00:00, fixed so the archive is reproducible byte for byte.
fn dos_datetime() -> (u16, u16) {
    (0, ((2026u16 - 1980) << 9) | (12 << 5) | 6)
}

fn write_zip(path: &Path, entries: &[(&str, PathBuf)]) -> Result<(), String> {
    let (time, date) = dos_datetime();
    let mut body = Vec::new();
    let mut central = Vec::new();
    for (name, src) in entries {
        let data = fs::read(src).map_err(|e| format!("reading {}: {e}", src.display()))?;
        let crc = crc32(&data);
        let offset = body.len() as u32;
        let name = name.as_bytes();
        let size = data.len() as u32;
        push_u32(&mut body, 0x0403_4b50);
        push_u16(&mut body, 20);
        push_u16(&mut body, 0x0800); // UTF-8 names
        push_u16(&mut body, 0); // stored
        push_u16(&mut body, time);
        push_u16(&mut body, date);
        push_u32(&mut body, crc);
        push_u32(&mut body, size);
        push_u32(&mut body, size);
        push_u16(&mut body, name.len() as u16);
        push_u16(&mut body, 0);
        body.extend_from_slice(name);
        body.extend_from_slice(&data);

        push_u32(&mut central, 0x0201_4b50);
        push_u16(&mut central, 20);
        push_u16(&mut central, 20);
        push_u16(&mut central, 0x0800);
        push_u16(&mut central, 0);
        push_u16(&mut central, time);
        push_u16(&mut central, date);
        push_u32(&mut central, crc);
        push_u32(&mut central, size);
        push_u32(&mut central, size);
        push_u16(&mut central, name.len() as u16);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, 0);
        push_u32(&mut central, offset);
        central.extend_from_slice(name);
    }
    let cd_offset = body.len() as u32;
    let cd_size = central.len() as u32;
    body.extend_from_slice(&central);
    push_u32(&mut body, 0x0605_4b50);
    push_u16(&mut body, 0);
    push_u16(&mut body, 0);
    push_u16(&mut body, entries.len() as u16);
    push_u16(&mut body, entries.len() as u16);
    push_u32(&mut body, cd_size);
    push_u32(&mut body, cd_offset);
    push_u16(&mut body, 0);
    fs::write(path, &body).map_err(|e| format!("writing {}: {e}", path.display()))
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let data = fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    Ok(sha256_hex(&data))
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(data: &[u8]) -> String {
    let digest = sha256(data);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v[7] = v[6];
            v[6] = v[5];
            v[5] = v[4];
            v[4] = v[3].wrapping_add(t1);
            v[3] = v[2];
            v[2] = v[1];
            v[1] = v[0];
            v[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut digest = [0u8; 32];
    for i in 0..8 {
        digest[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_answers() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn crc32_known_answer() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
