use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let src_dir = Path::new("src");
    let out_dir = std::path::PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR no definido"));

    let rc_exe = "C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\rc.exe";
    if !Path::new(rc_exe).exists() {
        panic!("rc.exe no encontrado en {}", rc_exe);
    }

    // El test/debug no debe activar el elevador UAC. El manifiesto
    // requireAdministrator se conserva solo en builds release.
    let virgo_res = out_dir.join("vdesktop.res");
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    let rc_source = if profile == "release" {
        PathBuf::from("vdesktop.rc")
    } else {
        let debug_rc = out_dir.join("vdesktop-debug.rc");
        fs::write(&debug_rc, "1 ICON \"vdesktop.ico\"\n")
            .expect("no se pudo crear vdesktop-debug.rc");
        debug_rc
    };
    let status = Command::new(rc_exe)
        .current_dir(src_dir)
        .arg("/nologo")
        .arg("/r")
        .arg("/fo")
        .arg(&virgo_res)
        .arg(&rc_source)
        .status()
        .expect("no se pudo ejecutar rc.exe");
    if !status.success() {
        panic!("rc.exe fallo compilando vdesktop.rc");
    }
    println!("cargo:rustc-link-arg-bin=vdesktop={}", virgo_res.display());
    println!("cargo:rerun-if-changed=src/vdesktop.rc");
    println!("cargo:rerun-if-changed=src/vdesktop.ico");
    println!("cargo:rerun-if-changed=src/vdesktop.manifest");
}
