//! Inicio automatico con Windows mediante Tarea Programada (schtasks.exe).

use std::os::windows::process::CommandExt;
use std::process::Command;

pub const TASK_NAME: &str = "g360-vdesktop-autostart";
/// Tarea legada (version anterior) a limpiar al habilitar la nueva.
pub const LEGACY_TASK_NAME: &str = "g360-virgo-autostart";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn is_enabled() -> bool {
    Command::new("schtasks")
        .creation_flags(CREATE_NO_WINDOW)
        .arg("/query")
        .arg("/tn")
        .arg(TASK_NAME)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn enable(exe_path: &str) -> bool {
    Command::new("schtasks")
        .creation_flags(CREATE_NO_WINDOW)
        .arg("/create")
        .arg("/tn")
        .arg(TASK_NAME)
        .arg("/tr")
        .arg(format!("\"{}\"", exe_path))
        .arg("/sc")
        .arg("onlogon")
        .arg("/rl")
        .arg("highest")
        .arg("/f")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    // Limpieza best-effort de la tarea legada.
    let _ = Command::new("schtasks")
        .creation_flags(CREATE_NO_WINDOW)
        .arg("/delete")
        .arg("/tn")
        .arg(LEGACY_TASK_NAME)
        .arg("/f")
        .status();
    true
}

pub fn disable() -> bool {
    Command::new("schtasks")
        .creation_flags(CREATE_NO_WINDOW)
        .arg("/delete")
        .arg("/tn")
        .arg(TASK_NAME)
        .arg("/f")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
