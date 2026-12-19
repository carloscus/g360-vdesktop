//! Orquestador de la aplicacion: estado, init/deinit/run y el message loop.
//! Une `Desktops` (logica), `Tray` (bandeja), la tabla de acciones y los hotkeys.
//! baseline src/virgo.c:247-323 (virgo_init, virgo_deinit, message loop).

use crate::actions::{ActionId, ActionSpec};
use crate::config::load_or_defaults;
use crate::desktops::{execute_action, DeskResult, Desktops, Os, RealOs};
use crate::ffi::{
    create_window_ex_w, def_window_proc_w, dispatch_message_w, get_message_w,
    get_window_long_ptr_w, post_quit_message, register_class_w, register_window_message,
    set_window_long_ptr_w, to_wide, translate_message, HINSTANCE, HWND, MSG, WM_DESTROY, WM_HOTKEY,
};
use crate::tray::{MenuState, Tray, WM_TRAYICON};
use crate::windows::NativeWindow;

/// Resultado de `run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunResult {
    Ok,
    Quit(u32),
}

/// Estado compartido con el WndProc. `GWLP_USERDATA` evita `static mut`:
/// Win32 garantiza que los mensajes de una ventana se atienden en el hilo que
/// la creo, por lo que la app puede conservar la propiedad exclusiva del estado.
struct WndProcState {
    desktops: Desktops<RealOs>,
    tray: Tray,
    table: Vec<ActionSpec>,
    taskbar_created_msg: u32,
    hwnd: HWND,
    quit_requested: bool,
}

/// Hilo de ejecucion de la app sobre la implementacion real de Win32.
pub struct App {
    state: Box<WndProcState>,
}

impl App {
    /// Crea la app con el SO dado, cargando la configuracion y creando el icono de bandeja.
    pub fn new(os: RealOs, h_wnd: HWND) -> Result<Self, AppError> {
        let cfg = load_or_defaults();
        let table = default_table_with_ini(&cfg);

        let taskbar_created_msg =
            register_window_message(&to_wide(crate::tray::TASKBAR_CREATED_MSG));

        // Registro inicial de hotkeys (nunca mata el proceso: fix B-05).
        let mut desktops = Desktops::new(os);
        desktops.set_table(table.clone());
        let failed = crate::actions::register_all(desktops.os_mut(), &table);
        if !failed.is_empty() {
            let ids: Vec<String> = failed.iter().map(|i| i.to_string()).collect();
            desktops.os_mut().notify(
                "Vdesktop",
                &format!("Hotkeys sin registrar: {}", ids.join(", ")),
            );
        }

        let mut state = Box::new(WndProcState {
            desktops,
            tray: Tray::empty(),
            table,
            taskbar_created_msg,
            hwnd: h_wnd,
            quit_requested: false,
        });

        // El estado se publica ANTES de crear el icono: el WndProc puede
        // recibir WM_TRAYICON en cuanto el shell conoce el icono.
        publish_window_state(state.as_mut(), h_wnd);

        let tray = match Tray::new(h_wnd) {
            Ok(tray) => tray,
            Err(error) => {
                // Si el tray falla, el Box de estado se libera al retornar el
                // error: hay que limpiar GWLP_USERDATA para que ningun mensaje
                // posterior lea un puntero colgante.
                clear_window_state(h_wnd);
                return Err(AppError::from(error));
            }
        };
        state.tray = tray;

        Ok(Self { state })
    }

    /// Ejecuta el message loop.
    pub fn run(&mut self) -> RunResult {
        let hwnd = self.state.hwnd;
        let result = self.run_loop();
        clear_window_state(hwnd);
        result
    }

    /// Bucle principal de mensajes. Retorna cuando se recibe WM_QUIT o la accion Quit.
    fn run_loop(&mut self) -> RunResult {
        loop {
            // unsafe: MSG es una struct C de Win32 y GetMessage la llena
            // in-place; zeroed es seguro porque no tiene punteros ni campos
            // no triviales, y garantiza una inicializacion valida.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            if !get_message_w(&mut msg, 0) {
                break;
            }

            if msg.message == WM_HOTKEY {
                let id = msg.w_param as u32;
                if let Some(action_id) = find_action_id(&self.state.table, id) {
                    if self.execute_table_action(action_id) {
                        return RunResult::Quit(0);
                    }
                }
                continue;
            }

            translate_message(&msg);
            dispatch_message_w(&msg);
        }

        if self.state.quit_requested {
            RunResult::Quit(0)
        } else {
            RunResult::Ok
        }
    }

    /// Ejecuta una accion de la tabla y sincroniza el icono con el escritorio actual.
    fn execute_table_action(&mut self, action_id: ActionId) -> bool {
        let Some(spec) = self
            .state
            .table
            .iter()
            .find(|spec| spec.id == action_id)
            .map(|spec| spec.action)
        else {
            return false;
        };

        let result = execute_action(&mut self.state.desktops, spec);
        self.state
            .tray
            .set_number(tray_number_for(self.state.desktops.current()));
        matches!(result, DeskResult::Quit)
    }

    /// Desinicializa: muestra todas las ventanas, elimina el icono de bandeja
    /// y destruye la ventana de la app (que es de la app, no del tray).
    pub fn deinit(&mut self) {
        // Colectamos los HWND primero para no mantener un borrow inmutable de
        // `self.desktops` mientras llamamos a `os_mut()` (mutable).
        let mut hwnds: Vec<NativeWindow> = Vec::new();
        for d in 0..crate::NUM_DESKTOPS {
            hwnds.extend(self.state.desktops.windows_of(d).iter().copied());
        }
        for hwnd in hwnds {
            self.state.desktops.os_mut().show_window(hwnd, true);
        }
        self.state.tray.deinit();
        // La ventana de mensajes la creo la app: la destruye la app.
        let hwnd = self.state.hwnd;
        crate::ffi::safe::destroy_window(hwnd);
    }

    /// Acceso al estado de escritorios (para tests e integracion).
    pub fn desktops(&self) -> &Desktops<RealOs> {
        &self.state.desktops
    }

    /// Acceso mutable al estado de escritorios.
    pub fn desktops_mut(&mut self) -> &mut Desktops<RealOs> {
        &mut self.state.desktops
    }

    /// Acceso al icono de bandeja.
    pub fn tray(&self) -> &Tray {
        &self.state.tray
    }
}

/// Convierte el indice 0-based del escritorio al numero 1-based del icono.
pub fn tray_number_for(current_desk: usize) -> u32 {
    current_desk as u32 + 1
}

fn default_table_with_ini(cfg: &crate::config::Config) -> Vec<ActionSpec> {
    let mut table = crate::actions::default_table();
    crate::actions::merge_with_ini(&mut table, cfg);
    table
}

/// Crea una ventana top-level normal e invisible para recibir WM_HOTKEY y el
/// broadcast TaskbarCreated. No usa HWND_MESSAGE porque ese tipo de ventana
/// no recibe los broadcasts enviados por Explorer.
pub fn create_message_window(h_instance: HINSTANCE) -> Result<HWND, AppError> {
    let class_name = to_wide("VdesktopMsgWnd");
    let window_name = to_wide("Vdesktop");
    let class = crate::ffi::structs::WNDCLASSW {
        style: 0,
        lpfn_wnd_proc: Some(wnd_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance,
        h_icon: 0,
        h_cursor: 0,
        hbr_background: 0,
        lpsz_menu_name: std::ptr::null(),
        lpsz_class_name: class_name.as_ptr(),
    };
    if register_class_w(&class) == 0 {
        return Err(AppError::RegisterClass);
    }

    let h_wnd = create_window_ex_w(
        0,
        &class_name,
        &window_name,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        h_instance,
    );
    if h_wnd == 0 {
        return Err(AppError::CreateWindow);
    }

    Ok(h_wnd)
}

/// Procedimiento real de la ventana. Los mensajes enviados por Explorer llegan
/// directamente aqui, nunca pasan por la cola de `GetMessage`.
unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
    // unsafe: el puntero lo publico la misma app para esta ventana. Win32
    // atiende sus mensajes en el hilo que la creo y el estado no se mueve.
    let state_ptr = get_window_long_ptr_w(hwnd, crate::ffi::GWL_USERDATA);
    if state_ptr == 0 {
        return def_window_proc_w(hwnd, msg, w_param, l_param);
    }
    let state = unsafe { &mut *(state_ptr as *mut WndProcState) };

    if msg == state.taskbar_created_msg {
        // Solo se recupera el icono: RegisterHotKey es de ambito de hilo y no
        // se ve afectado por el reinicio del shell/Explorer, asi que los
        // hotkeys siguen vigentes y re-registrarlos fallaria.
        state.tray.recover();
        return 0;
    }

    if msg == WM_TRAYICON {
        if is_tray_menu_event(l_param as u32) {
            handle_tray_message(state);
        }
        return 0;
    }

    if msg == WM_DESTROY {
        post_quit_message(0);
        return 0;
    }

    def_window_proc_w(hwnd, msg, w_param, l_param)
}

fn is_tray_menu_event(event: u32) -> bool {
    matches!(
        event,
        crate::ffi::WM_LBUTTONUP | crate::ffi::WM_RBUTTONUP | crate::ffi::WM_CONTEXTMENU
    )
}

/// Abre el menu de bandeja y ejecuta la accion elegida desde la tabla.
fn handle_tray_message(state: &mut WndProcState) {
    let foreground = state.desktops.os_mut().foreground_window();
    let menu_state = MenuState {
        current_desk: state.desktops.current(),
        active_pinned: foreground
            .map(|hwnd| state.desktops.is_pinned(hwnd))
            .unwrap_or(false),
        hotkeys_enabled: !state.desktops.is_paused(),
        autostart_enabled: crate::autostart::is_enabled(),
    };

    let action_id = state.tray.show_menu(state.hwnd, &state.table, &menu_state);
    let Some(action_id) = action_id else {
        return;
    };
    let Some(action) = state
        .table
        .iter()
        .find(|spec| spec.id == action_id)
        .map(|spec| spec.action)
    else {
        return;
    };

    let result = if action == crate::actions::Action::ConfigureHotkeys {
        if let Err(error) = crate::config::open_hotkey_config() {
            state.desktops.os_mut().notify(
                "Vdesktop",
                &format!("No se pudo abrir la configuracion: {error}"),
            );
        }
        DeskResult::Ok
    } else if action == crate::actions::Action::Pin {
        if let Some(hwnd) = foreground {
            state.desktops.toggle_pin_window(hwnd);
        }
        DeskResult::Ok
    } else if action == crate::actions::Action::ToggleAutostart {
        let desired = !crate::autostart::is_enabled();
        let ok = if desired {
            std::env::current_exe()
                .ok()
                .and_then(|path| path.to_str().map(crate::autostart::enable))
                .unwrap_or(false)
        } else {
            crate::autostart::disable()
        };
        if !ok {
            state.desktops.os_mut().notify(
                "Vdesktop",
                "No se pudo cambiar el inicio automatico con Windows",
            );
        }
        DeskResult::Ok
    } else {
        execute_action(&mut state.desktops, action)
    };
    state
        .tray
        .set_number(tray_number_for(state.desktops.current()));
    if matches!(result, DeskResult::Quit) {
        state.quit_requested = true;
        post_quit_message(0);
    }
}

/// Publica el estado de la ventana para el WndProc.
fn publish_window_state(state: &mut WndProcState, hwnd: HWND) {
    let ptr = state as *mut WndProcState as isize;
    set_window_long_ptr_w(hwnd, crate::ffi::GWL_USERDATA, ptr);
}

/// Limpia el puntero publicado antes de destruir el estado.
fn clear_window_state(hwnd: HWND) {
    set_window_long_ptr_w(hwnd, crate::ffi::GWL_USERDATA, 0);
}

/// Busca el ActionId asociado a un id WM_HOTKEY (despacho por tabla, fix B-09/B-10).
fn find_action_id(table: &[ActionSpec], id: u32) -> Option<ActionId> {
    table.iter().find(|s| s.id as u32 == id).map(|s| s.id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    RegisterClass,
    CreateWindow,
    Tray(crate::tray::TrayError),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::RegisterClass => write!(f, "no se pudo registrar la clase de ventana"),
            AppError::CreateWindow => write!(f, "no se pudo crear la ventana de mensajes"),
            AppError::Tray(error) => write!(f, "fallo el inicio de bandeja: {error}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<crate::tray::TrayError> for AppError {
    fn from(error: crate::tray::TrayError) -> Self {
        AppError::Tray(error)
    }
}

/// Numero de escritorios (constante, no configurable).
pub const NUM_DESKTOPS: usize = crate::NUM_DESKTOPS;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_action_id_maps_table() {
        let table = crate::actions::default_table();
        assert_eq!(find_action_id(&table, 1), Some(ActionId::Switch1));
        assert_eq!(find_action_id(&table, 5), Some(ActionId::Switch2));
        assert_eq!(find_action_id(&table, 999), None);
    }

    #[test]
    fn tray_number_is_one_based() {
        assert_eq!(tray_number_for(0), 1);
        assert_eq!(tray_number_for(3), 4);
    }

    #[test]
    fn tray_menu_only_opens_for_click_or_context_events() {
        assert!(is_tray_menu_event(crate::ffi::WM_LBUTTONUP));
        assert!(is_tray_menu_event(crate::ffi::WM_RBUTTONUP));
        assert!(is_tray_menu_event(crate::ffi::WM_CONTEXTMENU));
        assert!(!is_tray_menu_event(0x0200)); // mouse move
    }
}
