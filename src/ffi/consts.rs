//! Constantes numericas de Win32 (MOD_*, VK_*, WS_*, SW_*, NIM_*, NIF_*, WM_*).
//! Valores tomados de los headers del Windows SDK (winuser.h, winnt.h, shellapi.h).
//! Se centralizan aqui para no repetir numeros magicos por el codigo.

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_APP: u32 = 0x8000;
pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;

pub const SW_HIDE: u32 = 0;
pub const SW_SHOW: u32 = 5;

pub const WS_VISIBLE: u32 = 0x1000_0000; // baseline src/virgo.c:173 (regla de validez E-09)
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;

pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;
pub const NIF_INFO: u32 = 0x0000_0010;
pub const NIF_STATE: u32 = 0x0000_0008;
pub const NIF_SHOWTIP: u32 = 0x0000_8000;

pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_SEPARATOR: u32 = 0x0000_0800;

pub const TPM_RETURNCMD: u32 = 0x0000_0100;
pub const TPM_LEFTALIGN: u32 = 0x0000_0000;
pub const TPM_TOPALIGN: u32 = 0x0000_0000;

pub const MB_ICONEXCLAMATION: u32 = 0x0000_0030;
pub const MB_OK: u32 = 0x0000_0000;
pub const IDOK: i32 = 1;

pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const LOGPIXELSY: i32 = 90;
pub const BLACKNESS: u32 = 0x0000_0042;

// Virtual keys (winuser.h).
pub const VK_0: u32 = 0x30;
pub const VK_1: u32 = 0x31;
pub const VK_2: u32 = 0x32;
pub const VK_3: u32 = 0x33;
pub const VK_4: u32 = 0x34;
pub const VK_5: u32 = 0x35;
pub const VK_6: u32 = 0x36;
pub const VK_7: u32 = 0x37;
pub const VK_8: u32 = 0x38;
pub const VK_9: u32 = 0x39;
pub const VK_Q: u32 = 0x51;
pub const VK_S: u32 = 0x53;
pub const VK_P: u32 = 0x50;
pub const VK_LEFT: u32 = 0x25;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_NUMPAD0: u32 = 0x60;
pub const VK_NUMPAD1: u32 = 0x61;
pub const VK_NUMPAD2: u32 = 0x62;
pub const VK_NUMPAD3: u32 = 0x63;
pub const VK_NUMPAD4: u32 = 0x64;

// baseline src/virgo.c:236-256 - hotkeys del teclado numerico (0x60..0x69)
// son DISTINTOS de la fila superior (0x30..0x39): son acciones separadas.

pub const VK_ESCAPE: u32 = 0x1b;
pub const VK_SPACE: u32 = 0x20;

pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const GWL_USERDATA: i32 = -21;

pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;

pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;

pub const CW_USEDEFAULT: i32 = i32::MIN;

pub const HWND_BROADCAST: isize = 0xffff;
pub const HWND_TOPMOST: isize = -1;
pub const HWND_NOTOPMOST: isize = -2;
pub const HWND_TOP: isize = 0;
pub const HWND_BOTTOM: isize = 1;

pub const IDI_APPLICATION: isize = 32512;
pub const IDC_ARROW: isize = 32512;

pub const COLOR_WINDOW: u32 = 5;

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;

pub const WS_POPUP: u32 = 0x8000_0000;

pub const SW_SHOWNA: u32 = 8;
pub const SW_SHOWNOACTIVATE: u32 = 4;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const ERROR_ACCESS_DENIED: u32 = 5;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_UNCHECKED: u32 = 0x0000;
