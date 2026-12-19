use g360_vdesktop::ffi::structs::{
    TimeoutOrVersion, HICON, HWND, ICONINFO, MSG, NOTIFYICONDATAW, POINT, RECT, WINDOWINFO,
    WNDCLASSW,
};

#[test]
fn notifyicondataw_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 956);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, cb_size), 0);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_wnd), 4);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_id), 8);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_flags), 12);
        assert_eq!(
            std::mem::offset_of!(NOTIFYICONDATAW, u_callback_message),
            16
        );
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_icon), 20);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_tip), 24);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state), 280);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state_mask), 284);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info), 288);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, union), 800);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info_title), 804);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_info_flags), 932);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, guid_item), 936);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_balloon_icon), 952);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, cb_size), 0);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_wnd), 8);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_id), 16);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_flags), 20);
        assert_eq!(
            std::mem::offset_of!(NOTIFYICONDATAW, u_callback_message),
            24
        );
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_icon), 32);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_tip), 40);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state), 296);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state_mask), 300);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info), 304);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, union), 816);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info_title), 820);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_info_flags), 948);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, guid_item), 952);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_balloon_icon), 968);
    }
}

#[test]
fn iconinfo_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<ICONINFO>(), 20);
        assert_eq!(std::mem::offset_of!(ICONINFO, f_icon), 0);
        assert_eq!(std::mem::offset_of!(ICONINFO, x_hotspot), 4);
        assert_eq!(std::mem::offset_of!(ICONINFO, y_hotspot), 8);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_mask), 12);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_color), 16);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<ICONINFO>(), 32);
        assert_eq!(std::mem::offset_of!(ICONINFO, f_icon), 0);
        assert_eq!(std::mem::offset_of!(ICONINFO, x_hotspot), 4);
        assert_eq!(std::mem::offset_of!(ICONINFO, y_hotspot), 8);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_mask), 16);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_color), 24);
    }
}

#[test]
fn windowinfo_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<WINDOWINFO>(), 60);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cb_size), 0);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_window), 4);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_client), 20);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_style), 36);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_ex_style), 40);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_window_status), 44);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cx_window_borders), 48);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cy_window_borders), 52);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, atom_window_type), 56);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, w_creator_version), 58);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<WINDOWINFO>(), 60);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cb_size), 0);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_window), 4);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_client), 20);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_style), 36);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_ex_style), 40);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_window_status), 44);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cx_window_borders), 48);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cy_window_borders), 52);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, atom_window_type), 56);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, w_creator_version), 58);
    }
}

#[test]
fn msg_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<MSG>(), 28);
        assert_eq!(std::mem::offset_of!(MSG, hwnd), 0);
        assert_eq!(std::mem::offset_of!(MSG, message), 4);
        assert_eq!(std::mem::offset_of!(MSG, w_param), 8);
        assert_eq!(std::mem::offset_of!(MSG, l_param), 12);
        assert_eq!(std::mem::offset_of!(MSG, time), 16);
        assert_eq!(std::mem::offset_of!(MSG, pt), 20);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<MSG>(), 48);
        assert_eq!(std::mem::offset_of!(MSG, hwnd), 0);
        assert_eq!(std::mem::offset_of!(MSG, message), 8);
        assert_eq!(std::mem::offset_of!(MSG, w_param), 16);
        assert_eq!(std::mem::offset_of!(MSG, l_param), 24);
        assert_eq!(std::mem::offset_of!(MSG, time), 32);
        assert_eq!(std::mem::offset_of!(MSG, pt), 36);
    }
}

#[test]
fn rect_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<RECT>(), 16);
        assert_eq!(std::mem::offset_of!(RECT, left), 0);
        assert_eq!(std::mem::offset_of!(RECT, top), 4);
        assert_eq!(std::mem::offset_of!(RECT, right), 8);
        assert_eq!(std::mem::offset_of!(RECT, bottom), 12);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<RECT>(), 16);
        assert_eq!(std::mem::offset_of!(RECT, left), 0);
        assert_eq!(std::mem::offset_of!(RECT, top), 4);
        assert_eq!(std::mem::offset_of!(RECT, right), 8);
        assert_eq!(std::mem::offset_of!(RECT, bottom), 12);
    }
}

#[test]
fn point_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<POINT>(), 8);
        assert_eq!(std::mem::offset_of!(POINT, x), 0);
        assert_eq!(std::mem::offset_of!(POINT, y), 4);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<POINT>(), 8);
        assert_eq!(std::mem::offset_of!(POINT, x), 0);
        assert_eq!(std::mem::offset_of!(POINT, y), 4);
    }
}

#[test]
fn wndclassw_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<WNDCLASSW>(), 40);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, style), 0);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpfn_wnd_proc), 4);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_cls_extra), 8);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_wnd_extra), 12);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_instance), 16);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_icon), 20);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_cursor), 24);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, hbr_background), 28);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_menu_name), 32);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_class_name), 36);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<WNDCLASSW>(), 72);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, style), 0);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpfn_wnd_proc), 8);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_cls_extra), 16);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_wnd_extra), 20);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_instance), 24);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_icon), 32);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_cursor), 40);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, hbr_background), 48);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_menu_name), 56);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_class_name), 64);
    }
}

#[test]
fn notifyicondataw_size_matches_the_cb_size_written_by_the_app() {
    // Se afirma sobre la INSTANCIA REAL que inicializa la app, no sobre
    // `notify_icon_data_size()` (que derivaria del mismo `size_of` y seria
    // tautologico). Si alguien hardcodea 956 (x86), este assert falla en x64.
    let nid = g360_vdesktop::tray::tray_notify_data(0);

    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(nid.cb_size, std::mem::size_of::<NOTIFYICONDATAW>() as u32);
        assert_eq!(nid.cb_size, 956);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(nid.cb_size, std::mem::size_of::<NOTIFYICONDATAW>() as u32);
        assert_eq!(nid.cb_size, 976);
    }
}

#[test]
fn enum_windows_trampoline_preserves_lparam_and_respects_return_value() {
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};

    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static STOP: AtomicBool = AtomicBool::new(false);
    static RECEIVED: AtomicIsize = AtomicIsize::new(0);

    fn probe_callback(hwnd: HWND) -> bool {
        CALLS.fetch_add(1, Ordering::SeqCst);
        RECEIVED.store(hwnd, Ordering::SeqCst);
        !STOP.load(Ordering::SeqCst)
    }

    CALLS.store(0, Ordering::SeqCst);
    STOP.store(false, Ordering::SeqCst);
    RECEIVED.store(0, Ordering::SeqCst);
    let callback: fn(HWND) -> bool = probe_callback;
    let boxed = Box::new(callback);
    let ptr = Box::into_raw(boxed) as isize;
    // unsafe: el puntero apunta al Box vivo del callback durante la llamada.
    let result =
        unsafe { g360_vdesktop::ffi::call_window_enum_callback::<fn(HWND) -> bool>(42, ptr) };
    // unsafe: recuperamos el Box publicado para no filtrar memoria.
    drop(unsafe { Box::from_raw(ptr as *mut fn(HWND) -> bool) });

    assert_eq!(result, 1);
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(RECEIVED.load(Ordering::SeqCst), 42);

    CALLS.store(0, Ordering::SeqCst);
    STOP.store(true, Ordering::SeqCst);
    RECEIVED.store(0, Ordering::SeqCst);
    let callback: fn(HWND) -> bool = probe_callback;
    let boxed = Box::new(callback);
    let ptr = Box::into_raw(boxed) as isize;
    // unsafe: el puntero apunta al Box vivo del callback durante la llamada.
    let result =
        unsafe { g360_vdesktop::ffi::call_window_enum_callback::<fn(HWND) -> bool>(42, ptr) };
    // unsafe: recuperamos el Box publicado para no filtrar memoria.
    drop(unsafe { Box::from_raw(ptr as *mut fn(HWND) -> bool) });

    assert_eq!(result, 0);
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(RECEIVED.load(Ordering::SeqCst), 42);
}

#[test]
fn enum_windows_real_api_stops_on_false_and_enumerates_on_true() {
    let mut count = 0usize;
    // unsafe: el contrato documenta que el closure no debe hacer panic.
    unsafe {
        g360_vdesktop::ffi::enum_windows(
            |_| {
                count += 1;
                false
            },
            0,
        )
    };
    assert_eq!(count, 1);

    let mut total = 0usize;
    // unsafe: el contrato documenta que el closure no debe hacer panic.
    unsafe {
        g360_vdesktop::ffi::enum_windows(
            |_| {
                total += 1;
                true
            },
            0,
        )
    };
    assert!(
        total > 0,
        "la sesion de Windows deberia tener al menos una ventana top-level"
    );
}

#[test]
fn timeout_or_version_union_layout() {
    assert_eq!(std::mem::size_of::<TimeoutOrVersion>(), 4);
    assert_eq!(std::mem::align_of::<TimeoutOrVersion>(), 4);
    assert_eq!(std::mem::offset_of!(TimeoutOrVersion, u_timeout), 0);
    assert_eq!(std::mem::offset_of!(TimeoutOrVersion, u_version), 0);
}

#[test]
fn win32_handle_sizes_match_pointer_size() {
    assert_eq!(std::mem::size_of::<HWND>(), std::mem::size_of::<isize>());
    assert_eq!(std::mem::size_of::<HICON>(), std::mem::size_of::<isize>());
}
