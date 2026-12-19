//! Logica de escritorios virtuales sobre un trait `Os` inyectable.
//! La app usa `RealOs` (capa FFI); los tests usan un fake.
//! Reemplaza `virgo_update`, `virgo_move_to_desk`, `virgo_go_to_desk` y
//! `virgo_toggle_hotkeys` de baseline src/virgo.c:206-298.

use std::collections::HashSet;

use crate::actions::{Action, ActionId, ActionSpec};
use crate::ffi::consts::{MB_ICONEXCLAMATION, MB_OK};
use crate::ffi::{
    enum_windows, foreground_window, is_window_alive, is_window_visible, message_box,
    register_hotkey as ffi_register_hotkey, show_window, to_wide,
    unregister_hotkey as ffi_unregister_hotkey, window_info,
};
use crate::windows::{NativeWindow, WindowList};

/// Implementacion real de `Os` sobre las API de Win32 (capa FFI).
/// Es la unica implementacion que usa unsafe fuera de ffi/safe (a traves de ffi::safe).
pub struct RealOs;

impl RealOs {
    pub fn new() -> Self {
        Self
    }
}

impl Default for RealOs {
    fn default() -> Self {
        Self::new()
    }
}

impl Os for RealOs {
    fn enum_top_level_windows(&self, out: &mut Vec<NativeWindow>) {
        // unsafe: pasamos un closure a EnumWindows (documentado en ffi::safe::enum_windows).
        unsafe {
            enum_windows(
                |hwnd| {
                    out.push(hwnd);
                    true
                },
                0,
            );
        }
    }

    fn window_info(&self, hwnd: NativeWindow) -> Option<WindowInfo> {
        window_info(hwnd).map(|wi| WindowInfo {
            style: wi.dw_style,
            ex_style: wi.dw_ex_style,
            visible: (wi.dw_style & crate::ffi::consts::WS_VISIBLE) != 0,
        })
    }

    fn is_window_alive(&self, hwnd: NativeWindow) -> bool {
        is_window_alive(hwnd)
    }

    fn is_window_visible(&self, hwnd: NativeWindow) -> bool {
        is_window_visible(hwnd)
    }

    fn foreground_window(&self) -> Option<NativeWindow> {
        foreground_window()
    }

    fn show_window(&mut self, hwnd: NativeWindow, show: bool) {
        show_window(hwnd, show);
    }

    fn set_tray_number(&mut self, _number: u32) {
        // En la implementacion real el icono lo aplica `App` sobre `Tray`.
        // Este metodo queda para que el fake de test observe la transicion.
    }

    fn notify(&mut self, title: &str, body: &str) {
        let _ = message_box(&to_wide(title), &to_wide(body), MB_ICONEXCLAMATION | MB_OK);
    }

    fn register_hotkey(&mut self, id: u32, mods: u32, vk: u32) -> bool {
        ffi_register_hotkey(id as i32, mods, vk)
    }

    fn unregister_hotkey(&mut self, id: u32) -> bool {
        ffi_unregister_hotkey(id as i32)
    }
}

pub const NUM_DESKTOPS: usize = crate::NUM_DESKTOPS;

/// Frontera con el SO: operaciones primitivas observables. Toda la decision
/// (que es una ventana valida, si esta fijada, que escritorio aplicar) vive
/// en `Desktops`, no aqui.
pub trait Os {
    /// Enumera ventanas de nivel superior (todas las candidatas).
    fn enum_top_level_windows(&self, out: &mut Vec<NativeWindow>);
    /// Informacion de una ventana; None si GetWindowInfo fallo (fix B-02).
    fn window_info(&self, hwnd: NativeWindow) -> Option<WindowInfo>;
    /// `true` si la ventana existe (GetWindowThreadProcessId != 0).
    fn is_window_alive(&self, hwnd: NativeWindow) -> bool;
    /// `true` si la ventana es visible.
    fn is_window_visible(&self, hwnd: NativeWindow) -> bool;
    /// Ventana en primer plano.
    fn foreground_window(&self) -> Option<NativeWindow>;
    /// Muestra u oculta una ventana.
    fn show_window(&mut self, hwnd: NativeWindow, show: bool);
    /// Actualiza el numero mostrado en el icono de bandeja.
    fn set_tray_number(&mut self, number: u32);
    /// Notifica al usuario (tooltip / mensaje). Observable en tests.
    fn notify(&mut self, title: &str, body: &str);
    /// Registra un atajo global. `false` si estaba ocupado (fix B-05: nunca mata el proceso).
    fn register_hotkey(&mut self, id: u32, mods: u32, vk: u32) -> bool;
    /// Libera un atajo global.
    fn unregister_hotkey(&mut self, id: u32) -> bool;
}

#[derive(Debug, Clone, Copy)]
pub struct WindowInfo {
    pub style: u32,
    pub ex_style: u32,
    pub visible: bool,
}

/// Estado de escritorios. Generico sobre `O: Os` para poder testear con un fake.
pub struct Desktops<O: Os> {
    os: O,
    pub current: usize,
    pub paused: bool,
    pinned: HashSet<NativeWindow>,
    desks: [WindowList; NUM_DESKTOPS],
    table: Vec<ActionSpec>,
}

impl<O: Os> Desktops<O> {
    pub fn new(os: O) -> Self {
        Self {
            os,
            current: 0,
            paused: false,
            pinned: HashSet::new(),
            desks: std::array::from_fn(|_| WindowList::new()),
            table: Vec::new(),
        }
    }

    /// Define la tabla de acciones como unica fuente de verdad de los atajos.
    pub fn set_table(&mut self, table: Vec<ActionSpec>) {
        self.table = table;
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Conmuta la pausa. Cuando se pausa se desregistran los atajos de escritorio;
    /// cuando se reanuda se registran de nuevo y se reportan fallos.
    /// (E-02: API explicita de pausa, coordenada con register_all / unregister_all).
    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        if self.paused {
            crate::actions::unregister_desktop_hotkeys(&mut self.os, &self.table);
        } else {
            let failed = crate::actions::register_desktop_hotkeys(&mut self.os, &self.table);
            if !failed.is_empty() {
                let ids: Vec<String> = failed.iter().map(|i| i.to_string()).collect();
                self.os.notify(
                    "Vdesktop",
                    &format!("Hotkeys sin registrar: {}", ids.join(", ")),
                );
            }
        }
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        if paused != self.paused {
            self.paused = paused;
            if paused {
                crate::actions::unregister_desktop_hotkeys(&mut self.os, &self.table);
            } else {
                let failed = crate::actions::register_desktop_hotkeys(&mut self.os, &self.table);
                if !failed.is_empty() {
                    let ids: Vec<String> = failed.iter().map(|i| i.as_u32().to_string()).collect();
                    self.os.notify(
                        "Vdesktop",
                        &format!("Hotkeys sin registrar: {}", ids.join(", ")),
                    );
                }
            }
        }
    }

    /// Refresca: elimina muertas de todos los escritorios, no-visibles del actual,
    /// y agrega solo las ventanas nuevas (no en ningun escritorio ni en pinned).
    /// (E-10: alcance de refresh).
    pub fn refresh(&mut self) {
        // 1. Eliminar muertas de todos los escritorios y de las fijadas.
        for desk in self.desks.iter_mut() {
            desk.remove_dead(|hwnd| !self.os.is_window_alive(hwnd));
        }
        self.pinned.retain(|hwnd| self.os.is_window_alive(*hwnd));

        // 2. Solo en el escritorio actual: eliminar ventanas no visibles.
        let current = self.current;
        self.desks[current].remove_dead(|hwnd| !self.os.is_window_visible(hwnd));

        // 3. Enumerar y agregar solo las nuevas (no en ningun escritorio ni pinned).
        let mut en_escritorios: HashSet<NativeWindow> = HashSet::new();
        for desk in self.desks.iter() {
            for &hwnd in desk.as_slice() {
                en_escritorios.insert(hwnd);
            }
        }
        for &hwnd in self.pinned.iter() {
            en_escritorios.insert(hwnd);
        }

        let mut candidatas = Vec::new();
        self.os.enum_top_level_windows(&mut candidatas);
        for hwnd in candidatas {
            // Una ventana muerta no se agrega: evita reintroducirla en el mismo refresh
            // que la acaba de eliminar (baseline src/virgo.c:202).
            if !self.os.is_window_alive(hwnd) {
                continue;
            }
            if !self.is_valid_window(hwnd) {
                continue;
            }
            if en_escritorios.contains(&hwnd) {
                continue;
            }
            // baseline src/virgo.c:202: se agrega al escritorio actual.
            self.desks[current].add(hwnd);
        }
    }

    /// `true` si la ventana es valida para ser gestionada (regla E-09 exacta).
    fn is_valid_window(&self, hwnd: NativeWindow) -> bool {
        // baseline src/virgo.c:173: valida = visible && no toolwindow.
        let Some(info) = self.os.window_info(hwnd) else {
            return false;
        };
        (info.style & crate::ffi::consts::WS_VISIBLE) != 0
            && (info.ex_style & crate::ffi::consts::WS_EX_TOOLWINDOW) == 0
    }

    /// Mueve la ventana activa al escritorio destino (ocultandola).
    /// Reemplaza `virgo_move_to_desk` de baseline src/virgo.c:272-286.
    pub fn move_active_to(&mut self, desk: usize) {
        if desk >= NUM_DESKTOPS {
            return; // fuera de rango: se ignora sin efecto (D5/D6)
        }
        if self.current == desk {
            return;
        }
        self.refresh();
        let Some(hwnd) = self.os.foreground_window() else {
            return;
        };
        if !self.is_valid_window(hwnd) {
            return; // ventana no valida: no se mueve ni oculta (D6)
        }
        self.desks[self.current].remove(hwnd);
        self.desks[desk].add(hwnd);
        self.os.show_window(hwnd, false);
    }

    /// Cambia al escritorio destino. `go_to(current)` es no-op (D5).
    /// Reemplaza `virgo_go_to_desk` de baseline src/virgo.c:288-298.
    pub fn go_to(&mut self, desk: usize) {
        if desk >= NUM_DESKTOPS {
            return; // fuera de rango: se ignora (D5)
        }
        if self.current == desk {
            return; // no-op: cero llamadas a show_window, cero side effects (D5, E-10)
        }
        self.refresh();
        // Ocultar todas las ventanas del escritorio anterior y mostrar las del nuevo.
        // Copiamos los HWND (son Copy) para no mantener un borrow de `self` mientras
        // llamamos a `show_window` (que necesita `&mut self`).
        let anterior: Vec<NativeWindow> = self.desks[self.current].as_slice().to_vec();
        let nuevo: Vec<NativeWindow> = self.desks[desk].as_slice().to_vec();
        for hwnd in anterior {
            self.os.show_window(hwnd, false);
        }
        for hwnd in &nuevo {
            self.os.show_window(*hwnd, true);
        }
        // Las ventanas fijadas nunca se ocultan (E-03).
        self.current = desk;
        self.os.set_tray_number((desk + 1) as u32);
    }

    /// Escritorio anterior (con wrap). Respeta la pausa (D7).
    pub fn go_prev(&mut self) {
        if self.paused {
            return;
        }
        let next = if self.current == 0 {
            NUM_DESKTOPS - 1
        } else {
            self.current - 1
        };
        self.go_to(next);
    }

    /// Escritorio siguiente (con wrap). Respeta la pausa (D7).
    pub fn go_next(&mut self) {
        if self.paused {
            return;
        }
        let next = (self.current + 1) % NUM_DESKTOPS;
        self.go_to(next);
    }

    /// Fija/desfija la ventana activa. Una ventana fijada vive solo en `pinned`,
    /// no en ningun WindowList de escritorio, y se muestra en todos (E-03).
    pub fn toggle_pin_active(&mut self) {
        self.refresh();
        let Some(hwnd) = self.os.foreground_window() else {
            return;
        };
        self.toggle_pin_window_after_refresh(hwnd);
    }

    /// Fija/desfija una ventana concreta, incluso si el foco cambio al abrir un menu.
    pub fn toggle_pin_window(&mut self, hwnd: NativeWindow) {
        self.refresh();
        self.toggle_pin_window_after_refresh(hwnd);
    }

    fn toggle_pin_window_after_refresh(&mut self, hwnd: NativeWindow) {
        if !self.is_valid_window(hwnd) {
            return;
        }
        if self.pinned.contains(&hwnd) {
            self.pinned.remove(&hwnd);
            // Al desfijar vuelve al escritorio actual: el usuario espera verla
            // nuevamente en el escritorio donde esta trabajando.
            self.desks[self.current].add(hwnd);
        } else {
            // quitarla de cualquier escritorio y ponerla en pinned
            for desk in self.desks.iter_mut() {
                desk.remove(hwnd);
            }
            self.pinned.insert(hwnd);
        }
    }

    /// `true` si la ventana esta fijada (E-11).
    pub fn is_pinned(&self, hwnd: NativeWindow) -> bool {
        self.pinned.contains(&hwnd)
    }

    /// Ventanas fijadas (E-11).
    pub fn pinned_windows(&self) -> impl Iterator<Item = NativeWindow> + '_ {
        self.pinned.iter().copied()
    }

    /// Ventanas de un escritorio (sin las fijadas).
    pub fn windows_of(&self, desk: usize) -> &[NativeWindow] {
        if desk < NUM_DESKTOPS {
            self.desks[desk].as_slice()
        } else {
            &[]
        }
    }

    /// Acceso al `Os` subyacente (necesario para registrar hotkeys desde app.rs).
    pub fn os_mut(&mut self) -> &mut O {
        &mut self.os
    }

    /// Ventanas visibles en un escritorio: union de `desks[desk]` y `pinned`,
    /// escritorio primero, fijadas al final, sin duplicados (E-03).
    pub fn visible_on(&self, desk: usize) -> impl Iterator<Item = NativeWindow> + '_ {
        let desk_windows: Vec<NativeWindow> = if desk < NUM_DESKTOPS {
            self.desks[desk].as_slice().to_vec()
        } else {
            Vec::new()
        };
        let pinned: Vec<NativeWindow> = self.pinned.iter().copied().collect();
        let mut seen: HashSet<NativeWindow> = HashSet::new();
        desk_windows
            .into_iter()
            .chain(pinned)
            .filter(move |hwnd| seen.insert(*hwnd))
    }

    // --- registro de hotkeys de escritorio (E-01) ---

    /// Registra los atajos declarados por la tabla y devuelve los ids que no se
    /// pudieron registrar. Nunca termina el proceso ante un fallo de registro.
    pub fn register_desktop_hotkeys(&mut self) -> Vec<ActionId> {
        crate::actions::register_desktop_hotkeys(&mut self.os, &self.table)
    }
}

/// Accion de escritorio (resultado de ejecutar una accion de la tabla).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeskAction {
    SwitchTo(usize),
    MoveActiveTo(usize),
    Prev,
    Next,
    Pin,
    Toggle,
    Quit,
    ToggleAutostart,
    ConfigureHotkeys,
}

impl From<crate::actions::Action> for DeskAction {
    fn from(a: crate::actions::Action) -> Self {
        match a {
            crate::actions::Action::SwitchTo(d) => DeskAction::SwitchTo(d),
            crate::actions::Action::MoveActiveTo(d) => DeskAction::MoveActiveTo(d),
            crate::actions::Action::Prev => DeskAction::Prev,
            crate::actions::Action::Next => DeskAction::Next,
            crate::actions::Action::Pin => DeskAction::Pin,
            crate::actions::Action::Toggle => DeskAction::Toggle,
            crate::actions::Action::Quit => DeskAction::Quit,
            crate::actions::Action::ToggleAutostart => DeskAction::ToggleAutostart,
            crate::actions::Action::ConfigureHotkeys => DeskAction::ConfigureHotkeys,
        }
    }
}

/// Resultado de ejecutar una accion sobre el estado de escritorios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeskResult {
    /// Se ejecuto la accion normalmente.
    Ok,
    /// La app debe salir (accion Quit).
    Quit,
}

/// Ejecuta una accion de escritorio sobre `Desktops`. Devuelve si la app debe salir.
pub fn execute_action<O: Os>(desktops: &mut Desktops<O>, action: Action) -> DeskResult {
    match action {
        Action::SwitchTo(d) => {
            if d < NUM_DESKTOPS {
                desktops.go_to(d);
            }
            DeskResult::Ok
        }
        Action::MoveActiveTo(d) => {
            if d < NUM_DESKTOPS {
                desktops.move_active_to(d);
            }
            DeskResult::Ok
        }
        Action::Prev => {
            desktops.go_prev();
            DeskResult::Ok
        }
        Action::Next => {
            desktops.go_next();
            DeskResult::Ok
        }
        Action::Pin => {
            desktops.toggle_pin_active();
            DeskResult::Ok
        }
        Action::Toggle => {
            desktops.toggle_pause();
            DeskResult::Ok
        }
        Action::Quit => DeskResult::Quit,
        Action::ToggleAutostart => DeskResult::Ok,
        Action::ConfigureHotkeys => DeskResult::Ok,
    }
}

/// Fake de [`Os`] para tests. No se usa en produccion.
pub mod fake {
    use super::{Os, WindowInfo};
    use crate::windows::NativeWindow;

    /// Implementacion de [`Os`] en memoria, para tests.
    #[derive(Debug, Default)]
    pub struct FakeOs {
        /// Ventanas que devuelve `enum_top_level_windows`.
        pub windows: Vec<NativeWindow>,
        /// Ventanas que `is_window_alive` reporta como muertas.
        pub dead: Vec<NativeWindow>,
        /// Ventanas para las que `window_info` falla (GetWindowInfo invalido).
        pub invalid: Vec<NativeWindow>,
        /// Ventanas visibles (por defecto, todas las de `windows`).
        pub visible: Vec<NativeWindow>,
        /// Ventana en primer plano.
        pub foreground: Option<NativeWindow>,
        /// Ids de hotkey que `register_hotkey` debe rechazar.
        pub failing_hotkeys: Vec<u32>,
        /// Ids de hotkey registrados con exito.
        pub registered: Vec<u32>,
        /// Llamadas a `show_window` registradas como (hwnd, show).
        pub shown: Vec<(NativeWindow, bool)>,
        /// Ultimo numero de bandeja.
        pub tray_number: u32,
        /// Notificaciones emitidas.
        pub notifications: Vec<(String, String)>,
    }

    impl FakeOs {
        /// Crea un fake sin ventanas.
        pub fn new() -> Self {
            Self::default()
        }
    }

    impl Os for FakeOs {
        fn enum_top_level_windows(&self, out: &mut Vec<NativeWindow>) {
            out.extend_from_slice(&self.windows);
        }

        fn window_info(&self, hwnd: NativeWindow) -> Option<WindowInfo> {
            if self.invalid.contains(&hwnd) {
                return None; // GetWindowInfo fallo: la ventana no es valida (fix B-02)
            }
            // El bit WS_VISIBLE debe ser coherente con is_window_visible: en Win32 real
            // GetWindowInfo().dwStyle e IsWindowVisible() coinciden para ventanas top-level.
            let visible = self.visible.contains(&hwnd);
            let style = if visible {
                crate::ffi::consts::WS_VISIBLE
            } else {
                0
            };
            Some(WindowInfo {
                style,
                ex_style: 0,
                visible,
            })
        }

        fn is_window_alive(&self, hwnd: NativeWindow) -> bool {
            !self.dead.contains(&hwnd)
        }

        fn is_window_visible(&self, hwnd: NativeWindow) -> bool {
            self.visible.contains(&hwnd)
        }

        fn foreground_window(&self) -> Option<NativeWindow> {
            self.foreground
        }

        fn show_window(&mut self, hwnd: NativeWindow, show: bool) {
            self.shown.push((hwnd, show));
        }

        fn set_tray_number(&mut self, number: u32) {
            self.tray_number = number;
        }

        fn notify(&mut self, title: &str, body: &str) {
            self.notifications
                .push((title.to_string(), body.to_string()));
        }

        fn register_hotkey(&mut self, id: u32, _mods: u32, _vk: u32) -> bool {
            if self.failing_hotkeys.contains(&id) {
                return false;
            }
            self.registered.push(id);
            true
        }

        fn unregister_hotkey(&mut self, id: u32) -> bool {
            self.registered.retain(|&x| x != id);
            true
        }
    }
}
