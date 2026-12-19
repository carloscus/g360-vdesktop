use g360_vdesktop::actions::{
    default_table, find_by_hotkey, find_by_id, merge_with_ini, register_all, ActionId,
};
use g360_vdesktop::config::Config;
use g360_vdesktop::desktops::{fake::FakeOs, Desktops, Os};
use g360_vdesktop::hotkeys::{parse_hotkey, Hotkey, Mods};

#[test]
fn c1_parse_hotkey_returns_exact_modifiers_and_virtual_key() {
    let alt_ctrl_shift_q = parse_hotkey("alt+ctrl+shift+q").expect("atajo valido");
    assert_eq!(
        alt_ctrl_shift_q.mods,
        Mods::ALT | Mods::CONTROL | Mods::SHIFT
    );
    assert_eq!(alt_ctrl_shift_q.vk, 0x51);

    let ctrl_alt_numpad2 = parse_hotkey("ctrl+alt+numpad2").expect("atajo valido");
    assert_eq!(ctrl_alt_numpad2.mods, Mods::CONTROL | Mods::ALT);
    assert_eq!(ctrl_alt_numpad2.vk, 0x62);

    let win_left = parse_hotkey("win+left").expect("atajo valido");
    assert_eq!(win_left.mods, Mods::WIN);
    assert_eq!(win_left.vk, 0x25);
}

#[test]
fn c2_invalid_hotkeys_return_errors() {
    for invalid in ["foo+1", "+", "", "alt+banana"] {
        assert!(
            parse_hotkey(invalid).is_err(),
            "el atajo invalido {invalid:?} deberia devolver Err"
        );
    }
}

#[test]
fn c3_default_table_has_unique_bounded_ids_and_distinct_numeric_actions() {
    let table = default_table();
    let mut ids: Vec<u32> = table.iter().map(|spec| spec.id.as_u32()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), table.len());
    assert!(table.iter().all(|spec| {
        let id = spec.id.as_u32();
        (1..=23).contains(&id)
    }));

    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 presente");
    let switch2_numpad =
        find_by_id(&table, ActionId::Switch2Numpad).expect("Switch2Numpad presente");
    assert_ne!(switch2.id, switch2_numpad.id);
    assert_eq!(switch2.hotkey.expect("atajo Switch2").vk, 0x32);
    assert_eq!(switch2_numpad.hotkey.expect("atajo Switch2Numpad").vk, 0x62);
}

#[test]
fn c4_failed_hotkey_registration_is_reported_without_stopping_the_app() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.failing_hotkeys = vec![ActionId::Switch2.as_u32()];
    let table = default_table();
    let mut desktops = Desktops::new(fake);
    desktops.set_table(table.clone());

    let failed = register_all(desktops.os_mut(), &table);

    assert_eq!(failed, vec![ActionId::Switch2]);
    assert!(!desktops
        .os_mut()
        .registered
        .contains(&ActionId::Switch2.as_u32()));
    // Switch2 falla; los otros 20 atajos de la tabla quedan registrados.
    assert_eq!(desktops.os_mut().registered.len(), 20);
    assert_eq!(desktops.current(), 0);

    desktops.go_next();
    assert_eq!(desktops.current(), 1);

    desktops.set_paused(true);
    desktops.set_paused(false);
    assert!(!desktops.os_mut().notifications.is_empty());
}

#[test]
fn c4_registration_uses_the_modified_table_after_pause() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    let mut table = default_table();
    let switch2 = table
        .iter_mut()
        .find(|spec| spec.id == ActionId::Switch2)
        .expect("Switch2 presente");
    switch2.hotkey = Some(parse_hotkey("alt+9").expect("atajo valido"));

    let mut desktops = Desktops::new(fake);
    desktops.set_table(table.clone());
    assert!(register_all(desktops.os_mut(), &table).is_empty());

    desktops.set_paused(true);
    // La pausa solo libera los atajos de escritorio: Toggle y Quit sobreviven
    // para poder reactivar la app o salir.
    let fake = desktops.os_mut();
    assert!(fake.registered.contains(&ActionId::Toggle.as_u32()));
    assert!(fake.registered.contains(&ActionId::Quit.as_u32()));
    assert!(!fake.registered.contains(&ActionId::Switch2.as_u32()));
    assert_eq!(fake.registered.len(), 2);

    desktops.set_paused(false);
    let fake = desktops.os_mut();
    assert!(fake.registered.contains(&ActionId::Switch2.as_u32()));
    assert!(fake.registered.contains(&ActionId::Toggle.as_u32()));
    assert!(fake.registered.contains(&ActionId::Quit.as_u32()));
    assert_eq!(fake.registered.len(), 21);
}

#[test]
fn c4_registration_uses_the_modified_hotkey_not_the_default() {
    use std::sync::atomic::{AtomicU32, Ordering};

    static LAST_VK: AtomicU32 = AtomicU32::new(0);

    struct RecordingOs {
        registered: Vec<u32>,
    }

    impl Os for RecordingOs {
        fn enum_top_level_windows(&self, _out: &mut Vec<g360_vdesktop::windows::NativeWindow>) {}
        fn window_info(
            &self,
            _hwnd: g360_vdesktop::windows::NativeWindow,
        ) -> Option<g360_vdesktop::desktops::WindowInfo> {
            None
        }
        fn is_window_alive(&self, _hwnd: g360_vdesktop::windows::NativeWindow) -> bool {
            true
        }
        fn is_window_visible(&self, _hwnd: g360_vdesktop::windows::NativeWindow) -> bool {
            true
        }
        fn foreground_window(&self) -> Option<g360_vdesktop::windows::NativeWindow> {
            None
        }
        fn show_window(&mut self, _hwnd: g360_vdesktop::windows::NativeWindow, _show: bool) {}
        fn set_tray_number(&mut self, _number: u32) {}
        fn notify(&mut self, _title: &str, _body: &str) {}
        fn register_hotkey(&mut self, id: u32, _mods: u32, vk: u32) -> bool {
            self.registered.push(id);
            if id == ActionId::Switch2.as_u32() {
                LAST_VK.store(vk, Ordering::SeqCst);
            }
            true
        }
        fn unregister_hotkey(&mut self, _id: u32) -> bool {
            true
        }
    }

    let mut table = default_table();
    let switch2 = table
        .iter_mut()
        .find(|spec| spec.id == ActionId::Switch2)
        .expect("Switch2 presente");
    switch2.hotkey = Some(parse_hotkey("alt+9").expect("atajo valido"));

    let mut os = RecordingOs {
        registered: Vec::new(),
    };
    assert!(register_all(&mut os, &table).is_empty());

    assert_eq!(os.registered.len(), 21);
    assert_eq!(LAST_VK.load(Ordering::SeqCst), 0x39);
    assert_ne!(LAST_VK.load(Ordering::SeqCst), 0x32);
}

#[test]
fn c4_pause_resume_re_registers_the_modified_desktop_hotkey() {
    use std::sync::atomic::{AtomicU32, Ordering};

    static LAST_VK: AtomicU32 = AtomicU32::new(0);

    struct RecordingOs {
        registered: Vec<u32>,
    }

    impl Os for RecordingOs {
        fn enum_top_level_windows(&self, _out: &mut Vec<g360_vdesktop::windows::NativeWindow>) {}
        fn window_info(
            &self,
            _hwnd: g360_vdesktop::windows::NativeWindow,
        ) -> Option<g360_vdesktop::desktops::WindowInfo> {
            None
        }
        fn is_window_alive(&self, _hwnd: g360_vdesktop::windows::NativeWindow) -> bool {
            true
        }
        fn is_window_visible(&self, _hwnd: g360_vdesktop::windows::NativeWindow) -> bool {
            true
        }
        fn foreground_window(&self) -> Option<g360_vdesktop::windows::NativeWindow> {
            None
        }
        fn show_window(&mut self, _hwnd: g360_vdesktop::windows::NativeWindow, _show: bool) {}
        fn set_tray_number(&mut self, _number: u32) {}
        fn notify(&mut self, _title: &str, _body: &str) {}
        fn register_hotkey(&mut self, id: u32, _mods: u32, vk: u32) -> bool {
            self.registered.push(id);
            if id == ActionId::Switch2.as_u32() {
                LAST_VK.store(vk, Ordering::SeqCst);
            }
            true
        }
        fn unregister_hotkey(&mut self, id: u32) -> bool {
            self.registered.retain(|&x| x != id);
            true
        }
    }

    let mut table = default_table();
    let switch2 = table
        .iter_mut()
        .find(|spec| spec.id == ActionId::Switch2)
        .expect("Switch2 presente");
    switch2.hotkey = Some(parse_hotkey("alt+9").expect("atajo valido"));

    let mut desktops = Desktops::new(RecordingOs {
        registered: Vec::new(),
    });
    desktops.set_table(table.clone());
    assert!(register_all(desktops.os_mut(), &table).is_empty());
    assert_eq!(LAST_VK.load(Ordering::SeqCst), 0x39);

    desktops.set_paused(true);
    // Se resetea el recorder: si la reanudacion no registrara nada, el valor
    // viejo 0x39 no puede hacer pasar el assert.
    LAST_VK.store(0, Ordering::SeqCst);
    // Al reanudar, el atajo de escritorio se registra con el valor del INI.
    desktops.set_paused(false);
    assert_eq!(LAST_VK.load(Ordering::SeqCst), 0x39);
    assert_ne!(LAST_VK.load(Ordering::SeqCst), 0x32);
}

#[test]
fn c4_unregister_all_removes_every_table_hotkey() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    let table = default_table();
    let mut desktops = Desktops::new(fake);
    desktops.set_table(table.clone());
    assert!(register_all(desktops.os_mut(), &table).is_empty());
    assert_eq!(desktops.os_mut().registered.len(), 21);

    g360_vdesktop::actions::unregister_all(desktops.os_mut(), &table);
    assert!(desktops.os_mut().registered.is_empty());
}

#[test]
fn c5_find_by_hotkey_maps_every_default_hotkey_to_its_id() {
    let table = default_table();

    for spec in &table {
        let Some(hotkey) = spec.hotkey else {
            continue;
        };
        assert_eq!(find_by_hotkey(&table, &hotkey), Some(spec.id));
    }

    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 presente");
    let switch2_numpad =
        find_by_id(&table, ActionId::Switch2Numpad).expect("Switch2Numpad presente");
    assert_ne!(switch2.hotkey, switch2_numpad.hotkey);
}

#[test]
fn c6_find_by_hotkey_returns_none_for_absent_hotkey() {
    let table = default_table();
    let absent = Hotkey {
        mods: Mods::WIN,
        vk: 0x41,
    };

    assert_eq!(find_by_hotkey(&table, &absent), None);
}

#[test]
fn c8_menu_ids_are_derived_from_the_table_not_from_a_formula() {
    use g360_vdesktop::actions::Action;
    use g360_vdesktop::tray::action_id_for;

    let table = default_table();

    // Los ids del menu salen de la tabla: para cada escritorio, la entrada
    // `SwitchTo(d)` aporta su propio id.
    for d in 0..4 {
        let from_table = action_id_for(&table, Action::SwitchTo(d)).expect("SwitchTo presente");
        let spec = find_by_id(&table, from_table).expect("el id existe en la tabla");
        assert_eq!(spec.action, Action::SwitchTo(d));
    }

    // Si la tabla cambia de esquema (se reordena o se renumera), el id del menu
    // sigue siendo el de la tabla.
    let mut reordered = default_table();
    reordered.reverse();
    for d in 0..4 {
        let from_table = action_id_for(&reordered, Action::SwitchTo(d)).expect("SwitchTo presente");
        let spec = find_by_id(&reordered, from_table).expect("el id existe en la tabla");
        assert_eq!(spec.action, Action::SwitchTo(d));
    }

    // Las acciones de control tambien salen de la tabla.
    assert_eq!(
        action_id_for(&table, Action::Toggle),
        Some(ActionId::Toggle)
    );
    assert_eq!(action_id_for(&table, Action::Quit), Some(ActionId::Quit));
    assert_eq!(action_id_for(&table, Action::Prev), Some(ActionId::Prev));
    assert_eq!(action_id_for(&table, Action::Next), Some(ActionId::Next));
    assert_eq!(action_id_for(&table, Action::Pin), Some(ActionId::Pin));

    // Una accion ausente de la tabla NO inventa un id: devuelve None para que
    // el menu omita ese item.
    let mut reduced = default_table();
    reduced.retain(|spec| spec.action != Action::SwitchTo(2));
    assert_eq!(action_id_for(&reduced, Action::SwitchTo(2)), None);
}

#[test]
fn c7_invalid_ini_hotkey_keeps_default_table_intact() {
    let mut table = default_table();
    let mut config = Config::default();
    config
        .hotkeys
        .insert("switch_2".to_string(), "alt+banana".to_string());

    merge_with_ini(&mut table, &config);

    assert_eq!(table.len(), 23);
    let switch2 = find_by_id(&table, ActionId::Switch2).expect("Switch2 sigue presente");
    assert_eq!(
        switch2.hotkey.expect("atajo por defecto conservado").vk,
        0x32
    );
    assert!(find_by_id(&table, ActionId::Quit).is_some());
}
