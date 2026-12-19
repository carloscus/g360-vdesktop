//! Punto de entrada del binario `virgo` (app GUI).
//! Es un envoltorio delgado: resuelve la configuracion, construye el `Os` real,
//! crea la ventana de mensajes y ejecuta `app::run`.
//! baseline src/virgo.c:300-323 (fix B-07: entry point estandar, sin asm de GCC).

#![windows_subsystem = "windows"]

use g360_vdesktop::app::{create_message_window, App, RunResult};
use g360_vdesktop::desktops::RealOs;
use g360_vdesktop::ffi::safe::{
    get_module_handle, message_box, register_hotkey, unregister_hotkey,
};
use g360_vdesktop::ffi::structs::HINSTANCE;
use g360_vdesktop::instance;
use g360_vdesktop::tray::Tray;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--selftest") {
        selftest();
        return;
    }

    let _instance = match instance::try_acquire() {
        Ok(instance::Lock::AlreadyRunning) => std::process::exit(0),
        Ok(instance::Lock::Acquired(g)) => g,
        Err(_) => instance::InstanceGuard::new(0),
    };

    let h_instance = get_module_handle();
    match run_app(h_instance) {
        RunResult::Ok => {}
        RunResult::Quit(code) => {
            // Salida normal del message loop.
            std::process::exit(code as i32);
        }
    }
}

/// Ejecuta la app en modo normal (message loop hasta WM_QUIT o accion Quit).
fn run_app(h_instance: HINSTANCE) -> RunResult {
    let h_wnd = match create_message_window(h_instance) {
        Ok(w) => w,
        Err(error) => {
            show_startup_error(&error);
            return RunResult::Quit(1);
        }
    };
    let os = RealOs::new();
    let mut app = match App::new(os, h_wnd) {
        Ok(a) => a,
        Err(error) => {
            show_startup_error(&error);
            return RunResult::Quit(1);
        }
    };
    let result = app.run();
    app.deinit();
    result
}

fn show_startup_error(error: &impl std::fmt::Display) {
    let text = g360_vdesktop::ffi::to_wide(&format!("Vdesktop no pudo iniciar: {error}"));
    let caption = g360_vdesktop::ffi::to_wide("Vdesktop");
    let _ = message_box(
        &text,
        &caption,
        g360_vdesktop::ffi::MB_OK | g360_vdesktop::ffi::MB_ICONEXCLAMATION,
    );
}

/// Ejecuta el mismo camino de init que la app normal (registra hotkeys + crea
/// el icono de bandeja) y luego sale. Linea machine-readable:
/// `SELFTEST ok hotkeys=<n> tray=<ok|fail>`.
/// Exit code 0 si registro al menos un hotkey y la bandeja se creo; 1 si fallo.
/// (E-12: requisito R1.11).
fn selftest() {
    let h_instance = get_module_handle();
    let h_wnd = match create_message_window(h_instance) {
        Ok(w) => w,
        Err(_) => {
            println!("SELFTEST ok hotkeys=0 tray=fail");
            std::process::exit(1);
        }
    };
    let mut registered = 0usize;
    let table = g360_vdesktop::actions::default_table();
    // Registramos los hotkeys del modo normal para contar cuantos se logran.
    for spec in table.iter() {
        if let Some(hk) = spec.hotkey {
            if register_hotkey(spec.id as i32, hk.mods.0 | 0x4000, hk.vk) {
                registered += 1;
            }
        }
    }
    // Limpiamos los hotkeys registrados (no dejamos basura tras el selftest).
    for spec in table.iter() {
        let _ = unregister_hotkey(spec.id as i32);
    }

    let tray_ok = Tray::new(h_wnd)
        .map(|mut t| {
            let ok = t.is_created();
            t.deinit();
            ok
        })
        .unwrap_or(false);

    if registered > 0 && tray_ok {
        println!("SELFTEST ok hotkeys={} tray=ok", registered);
        std::process::exit(0);
    } else {
        println!(
            "SELFTEST ok hotkeys={} tray={}",
            registered,
            if tray_ok { "ok" } else { "fail" }
        );
        std::process::exit(1);
    }
}
