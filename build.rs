//! Menanamkan ikon aplikasi ke resource exe Windows lewat rc.exe (Windows Kits).
//! Tanpa crate tambahan; kalau rc.exe tidak ada, build tetap jalan tanpa ikon.

use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("RC") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut best: Option<PathBuf> = None;
    for e in std::fs::read_dir(kits).into_iter().flatten().flatten() {
        let p = e.path().join(r"x64\rc.exe");
        if p.is_file() {
            best = Some(best.map_or(p.clone(), |b| b.max(p)));
        }
    }
    best
}

fn main() {
    println!("cargo:rerun-if-changed=assets/logo/cctv-viewer.ico");
    println!("cargo:rerun-if-changed=assets/logo/icon.rc");
    println!("cargo:rerun-if-env-changed=RC");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe tidak ditemukan; ikon exe dilewati");
        return;
    };
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").join("logo");
    let res = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icon.res");
    let ok = Command::new(&rc)
        .current_dir(&dir)
        .args(["/nologo", "/fo"])
        .arg(&res)
        .arg("icon.rc")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        panic!("rc.exe gagal mengompilasi assets/logo/icon.rc");
    }
    println!("cargo:rustc-link-arg={}", res.display());
}
