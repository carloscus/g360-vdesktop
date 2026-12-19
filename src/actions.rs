//! Tabla de acciones con ids estables y correspondencia INI <-> accion.
//! Reemplaza el despacho por aritmetica sobre wParam de baseline
//! src/virgo.c:255, 306-320 (fix B-09, B-10).
//! baseline src/virgo.c:236-256 para los atajos por defecto.

use crate::config::Config;
use crate::ffi::{
    VK_1, VK_2, VK_3, VK_4, VK_LEFT, VK_NUMPAD1, VK_NUMPAD2, VK_NUMPAD3, VK_NUMPAD4, VK_P, VK_Q,
    VK_RIGHT, VK_S,
};
use crate::hotkeys::{Hotkey, Mods, Vk};

/// Registra todos los atajos de una tabla de acciones.
/// Devuelve los ids que no se pudieron registrar sin interrumpir la aplicacion.
pub fn register_all<O: crate::desktops::Os>(os: &mut O, table: &[ActionSpec]) -> Vec<ActionId> {
    let mut failed = Vec::new();
    for spec in table {
        if let Some(hk) = spec.hotkey {
            let mods = hk.mods.0 | crate::hotkeys::Mods::NOREPEAT.0;
            if !os.register_hotkey(spec.id.as_u32(), mods, hk.vk) {
                failed.push(spec.id);
            }
        }
    }
    failed
}

/// Libera todos los atajos declarados por una tabla de acciones.
pub fn unregister_all<O: crate::desktops::Os>(os: &mut O, table: &[ActionSpec]) {
    for spec in table {
        let _ = os.unregister_hotkey(spec.id.as_u32());
    }
}

/// `true` si la accion es de escritorio y por lo tanto se pausa con el resto.
pub fn is_desktop_action(action: Action) -> bool {
    matches!(
        action,
        Action::SwitchTo(_) | Action::MoveActiveTo(_) | Action::Prev | Action::Next | Action::Pin
    )
}

/// Registra solo los atajos de escritorio de la tabla.
/// Toggle y Quit quedan activos durante la pausa para poder recuperar la app.
pub fn register_desktop_hotkeys<O: crate::desktops::Os>(
    os: &mut O,
    table: &[ActionSpec],
) -> Vec<ActionId> {
    let mut failed = Vec::new();
    for spec in table {
        if !is_desktop_action(spec.action) {
            continue;
        }
        if let Some(hk) = spec.hotkey {
            let mods = hk.mods.0 | crate::hotkeys::Mods::NOREPEAT.0;
            if !os.register_hotkey(spec.id.as_u32(), mods, hk.vk) {
                failed.push(spec.id);
            }
        }
    }
    failed
}

/// Libera solo los atajos de escritorio de la tabla.
/// Toggle y Quit se conservan para poder reactivar atajos o salir de la app.
pub fn unregister_desktop_hotkeys<O: crate::desktops::Os>(os: &mut O, table: &[ActionSpec]) {
    for spec in table {
        if is_desktop_action(spec.action) {
            let _ = os.unregister_hotkey(spec.id.as_u32());
        }
    }
}

/// Id de notificacion estable: el valor que viaja en `wParam` de WM_HOTKEY y
/// en `idCommand` del menu de bandeja. 0 queda libre como "sin accion".
/// Los discriminantes son EXPLICITOS (E-08): no se usan `...` ni valores implicitos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ActionId {
    Switch1 = 1,
    Switch1Numpad = 2,
    Move1 = 3,
    Move1Numpad = 4,
    Switch2 = 5,
    Switch2Numpad = 6,
    Move2 = 7,
    Move2Numpad = 8,
    Switch3 = 9,
    Switch3Numpad = 10,
    Move3 = 11,
    Move3Numpad = 12,
    Switch4 = 13,
    Switch4Numpad = 14,
    Move4 = 15,
    Move4Numpad = 16,
    Prev = 17,
    Next = 18,
    Pin = 19,
    Toggle = 20,
    Quit = 21,
    ToggleAutostart = 22,
    ConfigureHotkeys = 23,
}

impl ActionId {
    /// Valor numerico estable (wParam / idCommand).
    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    /// Construye un `ActionId` a partir de su valor numerico.
    /// Devuelve `None` para ids desconocidos para evitar ejecutar una accion
    /// arbitraria por error.
    pub fn from_u32(v: u32) -> Option<Self> {
        match v {
            1 => Some(ActionId::Switch1),
            2 => Some(ActionId::Switch1Numpad),
            3 => Some(ActionId::Move1),
            4 => Some(ActionId::Move1Numpad),
            5 => Some(ActionId::Switch2),
            6 => Some(ActionId::Switch2Numpad),
            7 => Some(ActionId::Move2),
            8 => Some(ActionId::Move2Numpad),
            9 => Some(ActionId::Switch3),
            10 => Some(ActionId::Switch3Numpad),
            11 => Some(ActionId::Move3),
            12 => Some(ActionId::Move3Numpad),
            13 => Some(ActionId::Switch4),
            14 => Some(ActionId::Switch4Numpad),
            15 => Some(ActionId::Move4),
            16 => Some(ActionId::Move4Numpad),
            17 => Some(ActionId::Prev),
            18 => Some(ActionId::Next),
            19 => Some(ActionId::Pin),
            20 => Some(ActionId::Toggle),
            21 => Some(ActionId::Quit),
            22 => Some(ActionId::ToggleAutostart),
            23 => Some(ActionId::ConfigureHotkeys),
            _ => None,
        }
    }
}

impl std::fmt::Display for ActionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_u32())
    }
}

impl From<ActionId> for u32 {
    fn from(id: ActionId) -> u32 {
        id.as_u32()
    }
}

/// Accion ejecutable por la app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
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

/// Especificacion de una accion de la tabla: su clave INI, id, accion y atajo por defecto.
#[derive(Debug, Clone)]
pub struct ActionSpec {
    /// Clave canonica en el INI (minuscula, sin espacios). Identidad de la accion.
    pub key: &'static str,
    pub id: ActionId,
    pub action: Action,
    pub hotkey: Option<Hotkey>,
}

/// Tabla por defecto, coherente con baseline src/virgo.c:236-256.
/// switch_1..4 = alt+1..4 ; switch_N_numpad = alt+numpad1..4 ;
/// move_1..4 = ctrl+1..4 ; move_N_numpad = ctrl+numpad1..4 ;
/// prev = ctrl+alt+left ; next = ctrl+alt+right ;
/// pin = alt+p ; toggle = alt+ctrl+shift+s ; quit = alt+ctrl+shift+q.
pub fn default_table() -> Vec<ActionSpec> {
    let alt = Mods::ALT;
    let ctrl = Mods::CONTROL;
    let shift = Mods::SHIFT;

    fn hk(mods: Mods, vk: Vk) -> Option<Hotkey> {
        Some(Hotkey { mods, vk })
    }

    let mut table: Vec<ActionSpec> = Vec::with_capacity(23);

    macro_rules! desk {
        ($n:expr, $switch_id:expr, $switch_np:expr, $move_id:expr, $move_np:expr) => {
            table.push(ActionSpec {
                key: concat!("switch_", $n),
                id: $switch_id,
                action: Action::SwitchTo($n - 1),
                hotkey: hk(alt, concat_vk_top($n)),
            });
            table.push(ActionSpec {
                key: concat!("switch_", $n, "_numpad"),
                id: $switch_np,
                action: Action::SwitchTo($n - 1),
                hotkey: hk(alt, concat_vk_numpad($n)),
            });
            table.push(ActionSpec {
                key: concat!("move_", $n),
                id: $move_id,
                action: Action::MoveActiveTo($n - 1),
                hotkey: hk(ctrl, concat_vk_top($n)),
            });
            table.push(ActionSpec {
                key: concat!("move_", $n, "_numpad"),
                id: $move_np,
                action: Action::MoveActiveTo($n - 1),
                hotkey: hk(ctrl, concat_vk_numpad($n)),
            });
        };
    }

    desk!(
        1,
        ActionId::Switch1,
        ActionId::Switch1Numpad,
        ActionId::Move1,
        ActionId::Move1Numpad
    );
    desk!(
        2,
        ActionId::Switch2,
        ActionId::Switch2Numpad,
        ActionId::Move2,
        ActionId::Move2Numpad
    );
    desk!(
        3,
        ActionId::Switch3,
        ActionId::Switch3Numpad,
        ActionId::Move3,
        ActionId::Move3Numpad
    );
    desk!(
        4,
        ActionId::Switch4,
        ActionId::Switch4Numpad,
        ActionId::Move4,
        ActionId::Move4Numpad
    );

    table.push(ActionSpec {
        key: "prev",
        id: ActionId::Prev,
        action: Action::Prev,
        hotkey: hk(alt | ctrl, VK_LEFT),
    });
    table.push(ActionSpec {
        key: "next",
        id: ActionId::Next,
        action: Action::Next,
        hotkey: hk(alt | ctrl, VK_RIGHT),
    });
    table.push(ActionSpec {
        key: "pin",
        id: ActionId::Pin,
        action: Action::Pin,
        hotkey: hk(alt, VK_P),
    });
    table.push(ActionSpec {
        key: "toggle",
        id: ActionId::Toggle,
        action: Action::Toggle,
        hotkey: hk(alt | ctrl | shift, VK_S),
    });
    table.push(ActionSpec {
        key: "quit",
        id: ActionId::Quit,
        action: Action::Quit,
        hotkey: hk(alt | ctrl | shift, VK_Q),
    });
    table.push(ActionSpec {
        key: "toggle_autostart",
        id: ActionId::ToggleAutostart,
        action: Action::ToggleAutostart,
        hotkey: None,
    });
    table.push(ActionSpec {
        key: "configure_hotkeys",
        id: ActionId::ConfigureHotkeys,
        action: Action::ConfigureHotkeys,
        hotkey: None,
    });

    table
}

fn concat_vk_top(n: usize) -> Vk {
    match n {
        1 => VK_1,
        2 => VK_2,
        3 => VK_3,
        4 => VK_4,
        _ => 0,
    }
}

fn concat_vk_numpad(n: usize) -> Vk {
    match n {
        1 => VK_NUMPAD1,
        2 => VK_NUMPAD2,
        3 => VK_NUMPAD3,
        4 => VK_NUMPAD4,
        _ => 0,
    }
}

/// Busca una accion por su id estable.
pub fn find_by_id(table: &[ActionSpec], id: ActionId) -> Option<&ActionSpec> {
    table.iter().find(|s| s.id == id)
}

/// Busca el id de la accion asociada a un atajo (WM_HOTKEY despacho).
pub fn find_by_hotkey(table: &[ActionSpec], hk: &Hotkey) -> Option<ActionId> {
    table.iter().find(|s| s.hotkey == Some(*hk)).map(|s| s.id)
}

/// Merge de valores del INI sobre la tabla. Las claves desconocidas se ignoran;
/// un valor que no parsea deja el default intacto (sin romper la tabla).
pub fn merge_with_ini(table: &mut [ActionSpec], cfg: &Config) {
    for spec in table.iter_mut() {
        if spec.hotkey.is_none() {
            continue;
        }
        if let Some(texto) = cfg.hotkeys.get(spec.key) {
            if let Ok(hk) = crate::hotkeys::parse_hotkey(texto) {
                spec.hotkey = Some(hk);
            }
            // valor invalido: se deja el default (no se toca la tabla)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_table_has_unique_ids() {
        let table = default_table();
        let mut ids: Vec<u32> = table.iter().map(|s| s.id.as_u32()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), table.len());
        assert!(!ids.contains(&0));
    }

    #[test]
    fn switch2_and_switch2_numpad_are_distinct() {
        let table = default_table();
        let s2 = find_by_id(&table, ActionId::Switch2).unwrap();
        let s2n = find_by_id(&table, ActionId::Switch2Numpad).unwrap();
        assert_ne!(s2.id, s2n.id);
        assert_ne!(s2.hotkey.unwrap().vk, s2n.hotkey.unwrap().vk);
    }

    #[test]
    fn find_by_hotkey_maps_each() {
        let table = default_table();
        let hk = Hotkey {
            mods: Mods::ALT,
            vk: VK_2,
        };
        assert_eq!(find_by_hotkey(&table, &hk), Some(ActionId::Switch2));
        let hk2 = Hotkey {
            mods: Mods::ALT,
            vk: VK_NUMPAD2,
        };
        assert_eq!(find_by_hotkey(&table, &hk2), Some(ActionId::Switch2Numpad));
    }

    #[test]
    fn find_by_hotkey_unknown_is_none() {
        let table = default_table();
        let hk = Hotkey {
            mods: Mods::WIN,
            vk: 0x41,
        }; // 'A'
        assert_eq!(find_by_hotkey(&table, &hk), None);
    }

    #[test]
    fn action_id_from_u32_rejects_unknown_values() {
        assert_eq!(ActionId::from_u32(1), Some(ActionId::Switch1));
        assert_eq!(ActionId::from_u32(21), Some(ActionId::Quit));
        assert_eq!(ActionId::from_u32(0), None);
        assert_eq!(ActionId::from_u32(999), None);
    }

    #[test]
    fn merge_invalid_keeps_default() {
        let mut table = default_table();
        let mut cfg = Config::default();
        cfg.hotkeys
            .insert("switch_2".to_string(), "alt+banana".to_string());
        merge_with_ini(&mut table, &cfg);
        let s2 = find_by_id(&table, ActionId::Switch2).unwrap();
        assert_eq!(s2.hotkey.unwrap().vk, VK_2);
    }

    #[test]
    fn autostart_action_has_no_hotkey() {
        let table = default_table();
        let spec = find_by_id(&table, ActionId::ToggleAutostart).unwrap();
        assert_eq!(spec.action, Action::ToggleAutostart);
        assert_eq!(spec.hotkey, None);
    }

    #[test]
    fn menu_actions_cannot_be_enabled_as_hotkeys_in_ini() {
        let mut table = default_table();
        let mut cfg = Config::default();
        cfg.hotkeys
            .insert("configure_hotkeys".to_string(), "ctrl+f8".to_string());
        merge_with_ini(&mut table, &cfg);
        assert_eq!(
            find_by_id(&table, ActionId::ConfigureHotkeys)
                .unwrap()
                .hotkey,
            None
        );
    }

    #[test]
    fn desktop_hotkeys_match_the_keyboard_specification() {
        let table = default_table();
        let switch1 = find_by_id(&table, ActionId::Switch1).unwrap();
        let move1 = find_by_id(&table, ActionId::Move1).unwrap();
        assert_eq!(switch1.hotkey.unwrap().mods, Mods::ALT);
        assert_eq!(move1.hotkey.unwrap().mods, Mods::CONTROL);
    }
}
