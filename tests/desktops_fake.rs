use g360_vdesktop::desktops::{fake::FakeOs, Desktops, Os, WindowInfo};

#[test]
fn d1_refresh_removes_dead_windows_without_skipping_live_ones() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20, 30];
    fake.dead = vec![20];
    fake.visible = vec![10, 20, 30];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();

    let windows = desktops.windows_of(0);
    assert!(!windows.contains(&20));
    assert!(windows.contains(&10));
    assert!(windows.contains(&30));
}

#[test]
fn d2_refresh_adds_only_new_windows_without_duplicates() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20];
    fake.visible = vec![10, 20];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();
    assert_eq!(desktops.windows_of(0).len(), 2);
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(0).contains(&20));

    desktops.refresh();
    assert_eq!(desktops.windows_of(0).len(), 2);
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(0).contains(&20));
}

#[test]
fn d3_pinned_window_is_visible_on_every_desktop_and_never_hidden() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.foreground = Some(10);

    let mut desktops = Desktops::new(fake);
    desktops.toggle_pin_active();
    assert!(desktops.is_pinned(10));

    desktops.go_to(2);
    assert!(desktops.visible_on(2).any(|hwnd| hwnd == 10));

    let fake = desktops.os_mut();
    assert!(!fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && !*show));
}

#[test]
fn pinning_uses_the_captured_window_even_after_foreground_changes() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20];
    fake.visible = vec![10, 20];
    fake.foreground = Some(20);

    let mut desktops = Desktops::new(fake);
    desktops.toggle_pin_window(10);

    assert!(desktops.is_pinned(10));
    assert!(!desktops.is_pinned(20));
}

#[test]
fn d4_switching_desktop_hides_old_shows_new_and_updates_state() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();
    desktops.go_to(1);

    assert_eq!(desktops.current(), 1);
    assert_eq!(desktops.os_mut().tray_number, 2);

    let fake = desktops.os_mut();
    assert!(fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && !*show));
    assert!(!fake.shown.iter().any(|(hwnd, show)| *hwnd == 10 && *show));
    assert!(desktops.windows_of(0).contains(&10));
}

#[test]
fn d5_current_or_out_of_range_desktop_is_observable_noop() {
    let fake = FakeOs::new();
    let mut desktops = Desktops::new(fake);

    desktops.go_to(0);
    assert!(desktops.os_mut().shown.is_empty());
    assert_eq!(desktops.os_mut().tray_number, 0);

    desktops.go_to(99);
    assert!(desktops.os_mut().shown.is_empty());
    assert_eq!(desktops.os_mut().tray_number, 0);
    assert_eq!(desktops.current(), 0);
}

#[test]
fn d6_move_active_to_does_nothing_for_invalid_foreground() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.invalid = vec![99];
    fake.foreground = Some(99);
    let mut desktops = Desktops::new(fake);

    desktops.move_active_to(2);
    assert_eq!(desktops.windows_of(0), &[10]);
    assert!(desktops.windows_of(2).is_empty());
    assert!(!desktops.os_mut().shown.iter().any(|(hwnd, _)| *hwnd == 99));

    desktops.os_mut().foreground = None;
    desktops.move_active_to(2);
    assert_eq!(desktops.windows_of(0), &[10]);
    assert!(desktops.windows_of(2).is_empty());
    assert!(!desktops.os_mut().shown.iter().any(|(hwnd, _)| *hwnd == 99));
}

#[test]
fn d7_previous_and_next_wrap_around_and_respect_pause() {
    let fake = FakeOs::new();
    let mut desktops = Desktops::new(fake);

    desktops.go_prev();
    assert_eq!(desktops.current(), 3);

    desktops.go_next();
    assert_eq!(desktops.current(), 0);
    assert_eq!(desktops.current(), 0);

    desktops.go_next();
    assert_eq!(desktops.current(), 1);

    desktops.set_paused(true);
    desktops.go_next();
    desktops.go_prev();
    assert_eq!(desktops.current(), 1);
}

#[test]
fn d8_toggle_pause_changes_state_and_notifies_on_resume_failure() {
    let mut fake = FakeOs::new();
    let mut table = g360_vdesktop::actions::default_table();
    let switch2 = table
        .iter_mut()
        .find(|spec| spec.id == g360_vdesktop::actions::ActionId::Switch2)
        .expect("Switch2 presente");
    switch2.hotkey = Some(g360_vdesktop::hotkeys::parse_hotkey("alt+9").expect("atajo valido"));
    fake.failing_hotkeys = vec![g360_vdesktop::actions::ActionId::Switch2.as_u32()];

    let mut desktops = Desktops::new(fake);
    desktops.set_table(table.clone());
    g360_vdesktop::actions::register_all(desktops.os_mut(), &table);

    assert!(desktops.toggle_pause());
    assert!(desktops.is_paused());
    assert!(desktops.os_mut().notifications.is_empty());

    // La pausa solo libera los atajos de escritorio: Toggle y Quit sobreviven
    // para poder reactivar la app o salir.
    let registered = &desktops.os_mut().registered;
    assert!(registered.contains(&g360_vdesktop::actions::ActionId::Toggle.as_u32()));
    assert!(registered.contains(&g360_vdesktop::actions::ActionId::Quit.as_u32()));
    assert!(!registered.contains(&g360_vdesktop::actions::ActionId::Switch2.as_u32()));
    assert_eq!(registered.len(), 2);

    assert!(!desktops.toggle_pause());
    assert!(!desktops.is_paused());
    assert!(!desktops.os_mut().notifications.is_empty());
}

#[test]
fn d12_refresh_prunes_dead_pinned_windows() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.foreground = Some(10);

    let mut desktops = Desktops::new(fake);
    desktops.toggle_pin_active();
    assert!(desktops.is_pinned(10));
    assert!(desktops.pinned_windows().any(|hwnd| hwnd == 10));
    assert!(desktops.visible_on(0).any(|hwnd| hwnd == 10));

    // La ventana fijada muere: refresh debe podarla de `pinned`.
    let fake = desktops.os_mut();
    fake.dead = vec![10];
    desktops.refresh();

    assert!(!desktops.is_pinned(10));
    assert!(!desktops.pinned_windows().any(|hwnd| hwnd == 10));
    for desk in 0..4 {
        assert!(!desktops.visible_on(desk).any(|hwnd| hwnd == 10));
    }
}

#[test]
fn d10_unpinning_restores_the_window_to_the_current_desktop() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];
    fake.foreground = Some(10);

    let mut desktops = Desktops::new(fake);
    desktops.toggle_pin_active();
    assert!(desktops.is_pinned(10));
    assert!(desktops.windows_of(0).is_empty());

    desktops.toggle_pin_active();
    assert!(!desktops.is_pinned(10));
    assert!(desktops.windows_of(0).contains(&10));
}

#[test]
fn d9_refresh_removes_hidden_only_from_the_current_desktop() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10, 20];
    fake.visible = vec![10, 20];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();

    // 10 y 20 comienzan en el escritorio actual (0).
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(0).contains(&20));

    // Movemos 20 al escritorio 1 mientras 10 se queda en 0.
    let fake = desktops.os_mut();
    fake.foreground = Some(20);
    desktops.move_active_to(1);
    assert!(desktops.windows_of(0).contains(&10));
    assert!(desktops.windows_of(1).contains(&20));

    // 20 sigue visible pero pertenece a otro escritorio: refresh no la quita.
    let fake = desktops.os_mut();
    fake.visible = vec![20];
    desktops.refresh();
    assert!(desktops.windows_of(1).contains(&20));

    // 10 es del escritorio actual (0) y no esta visible: refresh la quita.
    assert!(!desktops.windows_of(0).contains(&10));
}

#[test]
fn d11_refresh_removes_hidden_window_from_the_current_desktop() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];

    let mut desktops = Desktops::new(fake);
    desktops.refresh();
    assert!(desktops.windows_of(0).contains(&10));

    // 10 deja de estar visible: refresh la quita del escritorio actual y no
    // la re-agrega porque GetWindowInfo ya no informa WS_VISIBLE.
    let fake = desktops.os_mut();
    fake.visible.clear();
    desktops.refresh();

    assert!(!desktops.windows_of(0).contains(&10));
}

#[test]
fn fake_os_contract_supports_the_desktop_suite() {
    let mut fake = FakeOs::new();
    fake.windows = vec![10];
    fake.visible = vec![10];

    let info: WindowInfo = fake.window_info(10).expect("window info should exist");
    assert_eq!(info.style, 0x1000_0000);
    assert_eq!(info.ex_style, 0);
    assert!(info.visible);

    let mut windows = Vec::new();
    fake.enum_top_level_windows(&mut windows);
    assert_eq!(windows, vec![10]);

    assert!(fake.is_window_alive(10));
    assert!(fake.is_window_visible(10));
    assert_eq!(fake.foreground_window(), None);
}
