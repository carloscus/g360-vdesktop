//! Structs de Win32 con layout identico al Windows SDK 10.0.26100.0.
//! Los tamanos y offsets son validados por tests de layout (grupo E, E-04).
//! Todo lo aqui declarado es `unsafe` porque son tipos de datos con representacion C:
//! el compilador no puede verificar que coincidan con el layout real de Win32.

/// Puntero opaco a una ventana de Windows.
pub type HWND = isize;
/// Handle de instancia de modulo.
pub type HINSTANCE = isize;
/// Handle de icono.
pub type HICON = isize;
/// Handle de cursor.
pub type HCURSOR = isize;
/// Handle de pincel.
pub type HBRUSH = isize;
/// Handle de dispositivo de contexto.
pub type HDC = isize;
/// Handle de mapa de bits.
pub type HBITMAP = isize;
/// Handle de fuente.
pub type HFONT = isize;

/// Callback de EnumWindows. Devuelve TRUE para seguir enumerando.
pub type WNDENUMPROC = unsafe extern "system" fn(HWND, isize) -> i32;
/// Callback de ventana. Recibe los parametros estandar de WndProc.
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WNDCLASSW {
    pub style: u32,
    pub lpfn_wnd_proc: Option<WNDPROC>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub w_param: usize,
    pub l_param: isize,
    pub time: u32,
    pub pt: POINT,
}

/// Union DUMMYUNIONNAME de NOTIFYICONDATAW (uTimeout / uVersion, 4 bytes).
/// Unions no implementan Debug/Clone/Copy automáticamente; se implementa Copy
/// manualmente porque solo contiene u32.
#[repr(C)]
pub union TimeoutOrVersion {
    pub u_timeout: u32,
    pub u_version: u32,
}

impl Copy for TimeoutOrVersion {}

impl Clone for TimeoutOrVersion {
    fn clone(&self) -> Self {
        // La union solo contiene u32, por lo que la copia de bits es valida.
        *self
    }
}

impl std::fmt::Debug for TimeoutOrVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Ambos campos Active se representan con el mismo u32 en este contrato.
        write!(f, "TimeoutOrVersion({})", unsafe { self.u_timeout })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cb_size: u32,
    pub h_wnd: HWND,
    pub u_id: u32,
    pub u_flags: u32,
    pub u_callback_message: u32,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: u32,
    pub dw_state_mask: u32,
    pub sz_info: [u16; 256],
    pub union: TimeoutOrVersion,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: u32,
    pub guid_item: [u8; 16],
    pub h_balloon_icon: HICON,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ICONINFO {
    pub f_icon: i32,
    pub x_hotspot: u32,
    pub y_hotspot: u32,
    pub hbm_mask: HBITMAP,
    pub hbm_color: HBITMAP,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct WINDOWINFO {
    pub cb_size: u32,
    pub rc_window: RECT,
    pub rc_client: RECT,
    pub dw_style: u32,
    pub dw_ex_style: u32,
    pub dw_window_status: u32,
    pub cx_window_borders: u32,
    pub cy_window_borders: u32,
    pub atom_window_type: u16,
    pub w_creator_version: u16,
}
