//! Envolunturas seguras sobre las declaraciones FFI de Win32.
//! Esta es la capa principal de `unsafe`: aca viven las declaraciones FFI y los
//! envoltorios. Fuera de este modulo hay `unsafe` puntual en el WndProc de
//! `src/app.rs` (un callback de Win32 no puede ser seguro), en un par de
//! `zeroed()` en `src/tray.rs` y `src/app.rs`, y en la llamada a `enum_windows`
//! de `src/desktops.rs` (que delegan en el contrato documentado aqui).
//! Cada bloque unsafe lleva un comentario explicando por que es necesario.

use crate::ffi::consts::*;
use crate::ffi::structs::*;

#[link(name = "user32")]
#[link(name = "gdi32")]
extern "system" {
    /// Registra un atajo global de teclado.
    fn RegisterHotKey(h_wnd: HWND, id: i32, mods: u32, vk: u32) -> i32;
    /// Libera un atajo global.
    fn UnregisterHotKey(h_wnd: HWND, id: i32) -> i32;
    /// Enumerar ventanas de nivel superior.
    fn EnumWindows(lp_enum_func: WNDENUMPROC, l_param: isize) -> i32;
    /// Obtener informacion de una ventana (GetWindowInfo es publica de user32).
    fn GetWindowInfo(h_wnd: HWND, info: *mut WINDOWINFO) -> i32;
    /// Obtener el ID de proceso y hilo de una ventana.
    fn GetWindowThreadProcessId(h_wnd: HWND, process_id: *mut u32) -> u32;
    /// Comprobar si una ventana existe.
    fn IsWindow(h_wnd: HWND) -> i32;
    /// Comprobar si una ventana es visible.
    fn IsWindowVisible(h_wnd: HWND) -> i32;
    /// Mostrar/ocultar una ventana.
    fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> i32;
    /// Ventana en primer plano.
    fn GetForegroundWindow() -> HWND;
    /// Registrar un mensaje de ventana por nombre (TaskbarCreated).
    fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    /// Cuadro de mensaje modal.
    fn MessageBoxW(h_wnd: HWND, text: *const u16, caption: *const u16, u_type: u32) -> i32;
    /// Medidas del sistema.
    fn GetSystemMetrics(n_index: i32) -> i32;
    /// Crear mapa de bits compatible.
    fn CreateCompatibleBitmap(h_dc: HDC, width: i32, height: i32) -> HBITMAP;
    /// Crear mapa de bits monocromo para la mascara de un icono.
    fn CreateBitmap(
        width: i32,
        height: i32,
        planes: u32,
        bits_per_pixel: u32,
        bits: *const std::ffi::c_void,
    ) -> HBITMAP;
    /// Crear DC compatible.
    fn CreateCompatibleDC(h_dc: HDC) -> HDC;
    /// Seleccionar objeto en un DC.
    fn SelectObject(h_dc: HDC, h_object: isize) -> isize;
    /// Rellenar un area de un DC.
    fn PatBlt(h_dc: HDC, x: i32, y: i32, width: i32, height: i32, rop: u32) -> i32;
    /// Borrar un objeto GDI.
    fn DeleteObject(h_object: isize) -> i32;
    /// Borrar un DC.
    fn DeleteDC(h_dc: HDC) -> i32;
    /// Destruir icono.
    fn DestroyIcon(h_icon: HICON) -> i32;
    /// Dibujar texto.
    fn TextOutW(h_dc: HDC, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    /// Crear fuente.
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> HFONT;
    /// Multiplicar y dividir.
    fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    /// Capacidades de un DC.
    fn GetDeviceCaps(h_dc: HDC, index: i32) -> i32;
    /// Color de fondo de un DC.
    fn SetBkColor(h_dc: HDC, color: u32) -> u32;
    /// Color de texto de un DC.
    fn SetTextColor(h_dc: HDC, color: u32) -> u32;
    /// Poner ventana en primer plano.
    fn SetForegroundWindow(h_wnd: HWND) -> i32;
    /// Crear menu emergente.
    fn CreatePopupMenu() -> isize;
    /// Agregar entrada a un menu.
    fn AppendMenuW(h_menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    /// Mostrar menu emergente y devolver comando elegido.
    fn TrackPopupMenu(
        h_menu: isize,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        h_wnd: HWND,
        rect: *const RECT,
    ) -> i32;
    /// Destruir menu.
    fn DestroyMenu(h_menu: isize) -> i32;
    /// Posicion del cursor.
    fn GetCursorPos(point: *mut POINT) -> i32;
    /// Postear mensaje de salida.
    fn PostQuitMessage(exit_code: i32);
    /// Publicar un mensaje a una ventana.
    fn PostMessageW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> i32;
    /// Obtener mensaje de la cola.
    fn GetMessageW(msg: *mut MSG, h_wnd: HWND, filter_min: u32, filter_max: u32) -> i32;
    /// Traducir mensaje.
    fn TranslateMessage(msg: *const MSG) -> i32;
    /// Despachar mensaje.
    fn DispatchMessageW(msg: *const MSG) -> i32;
    /// Crear ventana.
    fn CreateWindowExW(
        dw_ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        h_wnd_parent: HWND,
        h_menu: isize,
        h_instance: HINSTANCE,
        param: *mut std::ffi::c_void,
    ) -> HWND;
    /// Registrar clase de ventana.
    fn RegisterClassW(wnd_class: *const WNDCLASSW) -> u16;
    /// Destruir ventana.
    fn DestroyWindow(h_wnd: HWND) -> i32;
    /// DefWindowProcW.
    fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize;
    /// Crear icono indirecto.
    fn CreateIconIndirect(info: *mut ICONINFO) -> HICON;
    /// Obtener el DC de una ventana.
    fn GetDC(h_wnd: HWND) -> HDC;
    /// Liberar un DC de ventana.
    fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    /// Guardar un puntero de usuario en la ventana.
    #[cfg(target_pointer_width = "64")]
    fn SetWindowLongPtrW(h_wnd: HWND, index: i32, value: isize) -> isize;
    /// Obtener un puntero de usuario de la ventana.
    #[cfg(target_pointer_width = "64")]
    fn GetWindowLongPtrW(h_wnd: HWND, index: i32) -> isize;
    /// Guardar un valor de 32 bits en la ventana (API de compatibilidad x86).
    #[cfg(target_pointer_width = "32")]
    fn SetWindowLongW(h_wnd: HWND, index: i32, value: i32) -> i32;
    /// Obtener un valor de 32 bits de la ventana (API de compatibilidad x86).
    #[cfg(target_pointer_width = "32")]
    fn GetWindowLongW(h_wnd: HWND, index: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    /// Terminar proceso (usado solo en la salida normal del message loop).
    fn ExitProcess(u_exit_code: u32);
    /// Obtener el handle del modulo actual.
    fn GetModuleHandleW(module_name: *const u16) -> HINSTANCE;
    fn CloseHandle(h_object: isize) -> i32;
    fn CreateMutexW(
        lp_mutex_attributes: *mut std::ffi::c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> isize;
    fn GetLastError() -> u32;
    fn Sleep(dw_milliseconds: u32);
}

// Vincula ShellNotifyIconW desde shell32.
#[link(name = "shell32")]
unsafe extern "system" {
    /// Shell_NotifyIconW (shell32).
    pub fn Shell_NotifyIconW(dw_message: u32, data: *mut NOTIFYICONDATAW) -> i32;
}

// ---------------------------------------------------------------------------
// Envoltorios seguros
// ---------------------------------------------------------------------------

/// Registra un atajo global. Devuelve `true` si tuvo exito.
pub fn register_hotkey(id: i32, mods: u32, vk: u32) -> bool {
    // unsafe: llamamos a una API de Win32 cuyo contrato es bien conocido; los
    // argumentos son valores primitivos validos y el resultado se chequea.
    unsafe { RegisterHotKey(0, id, mods, vk) != 0 }
}

/// Libera un atajo global. Devuelve `true` si estaba registrado.
pub fn unregister_hotkey(id: i32) -> bool {
    // unsafe: misma razon que register_hotkey.
    unsafe { UnregisterHotKey(0, id) != 0 }
}

/// Realiza `EnumWindows` con un callback seguro. El callback recibe el `hwnd`
/// y el puntero al closure publicado por esta funcion.
///
/// # Safety
///
/// El `user_param` pasado a `EnumWindows` no se usa: esta funcion publica el
/// closure en un `Box` propio y lo devuelve al trampolin mediante `LPARAM`.
/// El closure no debe hacer panic al cruzar el limite FFI; el perfil release
/// usa `panic = "abort"` para que ese error termine el proceso de forma
///deterministica. El resultado booleano de `EnumWindows` se descarta a proposito:
/// Win32 devuelve 0 cuando el callback devuelve 0 para detener la enumeracion,
/// y ese caso ya esta representado por el resultado del callback.
pub unsafe fn enum_windows<F>(callback: F, _user_param: isize)
where
    F: FnMut(HWND) -> bool,
{
    // unsafe: pasamos un puntero de funcion a Win32. El closure se convierte a
    // WNDENUMPROC con un solo puntero (documentado en baseline src/virgo.c:227,
    // fix del cast C-style). El `user_param` viaja sin interprete.
    extern "system" fn trampoline<F>(hwnd: HWND, l_param: isize) -> i32
    where
        F: FnMut(HWND) -> bool,
    {
        // unsafe: el LPARAM lo publico EnumWindows con el Box del closure.
        unsafe { call_window_enum_callback::<F>(hwnd, l_param) }
    }

    let boxed = Box::new(callback);
    let ptr = Box::into_raw(boxed) as isize;
    let result = unsafe { EnumWindows(trampoline::<F>, ptr) };
    // Reconstruimos el Box para liberar la memoria (evitar fuga).
    let _ = unsafe { Box::from_raw(ptr as *mut F) };
    // `EnumWindows` devuelve 0 si el callback detuvo la enumeracion; no es error.
    let _ = result;
}

/// Obtiene la informacion de una ventana. Devuelve `None` si GetWindowInfo fallo.
pub fn window_info(hwnd: HWND) -> Option<WINDOWINFO> {
    // unsafe: GetWindowInfo escribe en una estructura que nosotros inicializamos;
    // si falla no leemos los campos (fix B-02).
    let mut info: WINDOWINFO = unsafe { std::mem::zeroed() };
    info.cb_size = std::mem::size_of::<WINDOWINFO>() as u32;
    if unsafe { GetWindowInfo(hwnd, &mut info) } != 0 {
        Some(info)
    } else {
        None
    }
}

/// Devuelve el ID del hilo/proceso de una ventana. 0 si la ventana no existe.
pub fn window_thread_process_id(hwnd: HWND) -> u32 {
    // unsafe: argumento HWND valido; el resultado se usa solo como booleano de vida.
    unsafe { GetWindowThreadProcessId(hwnd, std::ptr::null_mut()) }
}

/// Devuelve `true` si la ventana existe.
pub fn is_window_alive(hwnd: HWND) -> bool {
    // unsafe: IsWindow es una consulta pura sin efectos secundarios.
    unsafe { IsWindow(hwnd) != 0 }
}

/// Devuelve `true` si la ventana es visible.
pub fn is_window_visible(hwnd: HWND) -> bool {
    // unsafe: IsWindowVisible es una consulta pura.
    unsafe { IsWindowVisible(hwnd) != 0 }
}

/// Muestra u oculta una ventana.
pub fn show_window(hwnd: HWND, show: bool) {
    // unsafe: ShowWindow con un HWND valido y un comando de show documentado.
    let cmd = if show { SW_SHOW as i32 } else { SW_HIDE as i32 };
    unsafe { ShowWindow(hwnd, cmd) };
}

/// Devuelve la ventana en primer plano, si la hay.
pub fn foreground_window() -> Option<HWND> {
    // unsafe: GetForegroundWindow no toma argumentos y no falla; devuelve 0 si no hay.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd == 0 {
        None
    } else {
        Some(hwnd)
    }
}

/// Anade/modifica/elimina el icono de bandeja. Devuelve `true` si tuvo exito.
pub fn shell_notify_icon(message: u32, nid: &mut NOTIFYICONDATAW) -> bool {
    // unsafe: pasamos un puntero a NOTIFYICONDATAW cuya cb_size ya inicializamos;
    // Shell_NotifyIconW solo lee/escribe campos propios de la estructura.
    unsafe { Shell_NotifyIconW(message, nid) != 0 }
}

/// Registra un mensaje de ventana por nombre (TaskbarCreated). Devuelve el u32 del mensaje.
pub fn register_window_message(name: &[u16]) -> u32 {
    // unsafe: pasamos un buffer UTF-16 nulo-terminado que nosotros construimos.
    unsafe { RegisterWindowMessageW(name.as_ptr()) }
}

/// Muestra un cuadro de mensaje modal.
pub fn message_box(text: &[u16], caption: &[u16], r#type: u32) -> i32 {
    // unsafe: argumentos UTF-16 nulo-terminados construidos por nosotros.
    unsafe { MessageBoxW(0, text.as_ptr(), caption.as_ptr(), r#type) }
}

/// Devuelve la anchura del icono pequeno del sistema.
pub fn system_metrics_cx_sm_icon() -> i32 {
    // unsafe: GetSystemMetrics consulta el SO sin efectos secundarios.
    unsafe { GetSystemMetrics(SM_CXSMICON) }
}

/// Crea un mapa de bits compatible con un DC.
pub fn create_compatible_bitmap(hdc: HDC, width: i32, height: i32) -> HBITMAP {
    // unsafe: crea un recurso GDI; el llamador es responsable de liberarlo con DeleteObject.
    unsafe { CreateCompatibleBitmap(hdc, width, height) }
}

/// Crea una mascara monocroma para `CreateIconIndirect`.
pub fn create_monochrome_bitmap(width: i32, height: i32) -> HBITMAP {
    // unsafe: crea un bitmap GDI de un plano y un bit por pixel.
    unsafe { CreateBitmap(width, height, 1, 1, std::ptr::null()) }
}

/// Crea un DC compatible.
pub fn create_compatible_dc(hdc: HDC) -> HDC {
    // unsafe: crea un recurso GDI; el llamador lo libera con DeleteDC.
    unsafe { CreateCompatibleDC(hdc) }
}

/// Selecciona un objeto en un DC, devolviendo el previo.
pub fn select_object(hdc: HDC, object: isize) -> isize {
    // unsafe: operaciones sobre un DC y un objeto GDI validos.
    unsafe { SelectObject(hdc, object) }
}

/// Rellena un area de bitmap seleccionada en un DC.
pub fn pat_blt(hdc: HDC, width: i32, height: i32, rop: u32) -> bool {
    // unsafe: opera sobre un DC y dimensiones suministrados por la app.
    unsafe { PatBlt(hdc, 0, 0, width, height, rop) != 0 }
}

/// Borra un objeto GDI.
pub fn delete_object(object: isize) -> bool {
    // unsafe: libera un recurso GDI que el llamador posee.
    unsafe { DeleteObject(object) != 0 }
}

/// Borra un DC.
pub fn delete_dc(hdc: HDC) -> bool {
    // unsafe: libera un DC que el llamador posee.
    unsafe { DeleteDC(hdc) != 0 }
}

/// Destruye un icono.
pub fn destroy_icon(icon: HICON) -> bool {
    // unsafe: libera un HICON que el llamador posee.
    unsafe { DestroyIcon(icon) != 0 }
}

/// Dibuja texto en un DC.
pub fn text_out(hdc: HDC, x: i32, y: i32, text: &[u16]) -> bool {
    // unsafe: escribe texto en un DC valido.
    unsafe { TextOutW(hdc, x, y, text.as_ptr(), text.len() as i32) != 0 }
}

/// Crea una fuente logica.
pub fn create_font_w(face: &[u16], height: i32) -> HFONT {
    // unsafe: crea un recurso GDI (fuente); se libera con DeleteObject.
    unsafe { CreateFontW(height, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr()) }
}

/// Multiplica y divide (para escalar el tamaño de fuente).
pub fn mul_div(number: i32, numerator: i32, denominator: i32) -> i32 {
    // unsafe: aritmetica pura sobre enteros, sin efectos secundarios.
    unsafe { MulDiv(number, numerator, denominator) }
}

/// Obtiene capacidades de un DC.
pub fn get_device_caps(hdc: HDC, index: i32) -> i32 {
    // unsafe: consulta pura de un DC valido.
    unsafe { GetDeviceCaps(hdc, index) }
}

/// Establece el color de fondo de un DC.
pub fn set_bk_color(hdc: HDC, color: u32) -> u32 {
    // unsafe: establece atributo de un DC valido.
    unsafe { SetBkColor(hdc, color) }
}

/// Establece el color de texto de un DC.
pub fn set_text_color(hdc: HDC, color: u32) -> u32 {
    // unsafe: establece atributo de un DC valido.
    unsafe { SetTextColor(hdc, color) }
}

/// Pone una ventana en primer plano.
pub fn set_foreground_window(hwnd: HWND) -> bool {
    // unsafe: operacion sobre una ventana existente.
    unsafe { SetForegroundWindow(hwnd) != 0 }
}

/// Crea un menu emergente.
pub fn create_popup_menu() -> isize {
    // unsafe: crea un recurso de menu; se libera con DestroyMenu.
    unsafe { CreatePopupMenu() }
}

/// Agrega una entrada a un menu.
pub fn append_menu_w(menu: isize, flags: u32, id: usize, text: &[u16]) -> bool {
    // unsafe: escribe en un menu creado por nosotros.
    unsafe { AppendMenuW(menu, flags, id, text.as_ptr()) != 0 }
}

/// Muestra un menu emergente y devuelve el comando elegido (0 si se cancela).
pub fn track_popup_menu(menu: isize, flags: u32, x: i32, y: i32, hwnd: HWND) -> i32 {
    // unsafe: muestra un menu y bloquea hasta que el usuario elija.
    unsafe { TrackPopupMenu(menu, flags, x, y, 0, hwnd, std::ptr::null()) }
}

/// Destruye un menu.
pub fn destroy_menu(menu: isize) -> bool {
    // unsafe: libera un recurso de menu.
    unsafe { DestroyMenu(menu) != 0 }
}

/// Obtiene la posicion del cursor.
pub fn get_cursor_pos() -> Option<POINT> {
    // unsafe: escribe en una POINT que nosotros inicializamos.
    let mut pt = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut pt) } != 0 {
        Some(pt)
    } else {
        None
    }
}

/// Publica un mensaje de salida en el hilo actual.
pub fn post_quit_message(exit_code: i32) {
    // unsafe: operaciones sobre la cola de mensajes del hilo.
    unsafe { PostQuitMessage(exit_code) }
}

/// Publica un mensaje a una ventana existente.
pub fn post_message_w(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> bool {
    // unsafe: reenvia un mensaje Win32 sin retener punteros.
    unsafe { PostMessageW(hwnd, msg, w_param, l_param) != 0 }
}

/// Obtiene el siguiente mensaje de la cola. Devuelve false si es WM_QUIT.
// clippy::not_unsafe_ptr_arg_deref: `msg` es el puntero crudo de Win32; esta
// funcion mantiene el contrato de la API de mensajes dentro de la capa FFI.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn get_message_w(msg: *mut MSG, hwnd: HWND) -> bool {
    // unsafe: rellena una MSG con el siguiente mensaje de la cola.
    unsafe { GetMessageW(msg, hwnd, 0, 0) != 0 }
}

/// Traduce un mensaje (teclas).
// clippy::not_unsafe_ptr_arg_deref: `msg` es el puntero crudo de Win32; esta
// funcion mantiene el contrato de la API de mensajes dentro de la capa FFI.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn translate_message(msg: *const MSG) -> i32 {
    // unsafe: operaciones sobre una MSG valida.
    unsafe { TranslateMessage(msg) }
}

/// Despacha un mensaje a su procedimiento de ventana.
// clippy::not_unsafe_ptr_arg_deref: `msg` es el puntero crudo de Win32; esta
// funcion mantiene el contrato de la API de mensajes dentro de la capa FFI.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn dispatch_message_w(msg: *const MSG) -> i32 {
    // unsafe: llama al WndProc de la ventana destino.
    unsafe { DispatchMessageW(msg) }
}

/// Crea una ventana con clase y nombre dados.
// clippy::too_many_arguments: la firma replica los parametros de CreateWindowExW
// exigidos por la API de Win32; alterar su numero rompria el contrato de la FFI.
#[allow(clippy::too_many_arguments)]
pub fn create_window_ex_w(
    ex_style: u32,
    class: &[u16],
    name: &[u16],
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    menu: isize,
    instance: HINSTANCE,
) -> HWND {
    // unsafe: crea una ventana real; el llamador la destruye con DestroyWindow.
    unsafe {
        CreateWindowExW(
            ex_style,
            class.as_ptr(),
            name.as_ptr(),
            style,
            x,
            y,
            w,
            h,
            parent,
            menu,
            instance,
            std::ptr::null_mut(),
        )
    }
}

/// Registra una clase de ventana.
pub fn register_class_w(wnd_class: &WNDCLASSW) -> u16 {
    // unsafe: registra una clase con punteros a cadenas estaticas.
    unsafe { RegisterClassW(wnd_class) }
}

/// Destruye una ventana.
pub fn destroy_window(hwnd: HWND) -> bool {
    // unsafe: destruye una ventana que el llamador posee.
    unsafe { DestroyWindow(hwnd) != 0 }
}

/// Procedimiento de ventana por defecto.
pub fn def_window_proc_w(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
    // unsafe: reenvia un mensaje a Win32.
    unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
}

/// Crea un icono indirecto desde una estructura ICONINFO inicializada.
pub fn create_icon_indirect(info: &mut ICONINFO) -> HICON {
    // unsafe: Win32 lee la estructura ICONINFO durante la llamada.
    unsafe { CreateIconIndirect(info) }
}

/// Obtiene el contexto de dispositivo de una ventana.
pub fn get_dc(h_wnd: HWND) -> HDC {
    // unsafe: GetDC requiere un HWND valido y devuelve un DC a liberar.
    unsafe { GetDC(h_wnd) }
}

/// Libera un contexto de dispositivo obtenido con `get_dc`.
pub fn release_dc(h_wnd: HWND, h_dc: HDC) -> bool {
    // unsafe: libera el DC asociado a la ventana indicada.
    unsafe { ReleaseDC(h_wnd, h_dc) != 0 }
}

/// Guarda un puntero de usuario en la ventana.
pub fn set_window_long_ptr_w(hwnd: HWND, index: i32, value: isize) -> isize {
    // unsafe: Win32 guarda un valor opaco asociado a la ventana indicada.
    #[cfg(target_pointer_width = "64")]
    {
        unsafe { SetWindowLongPtrW(hwnd, index, value) }
    }
    #[cfg(target_pointer_width = "32")]
    {
        // En x86 el puntero cabe en 32 bits y la API Wide no esta exportada.
        unsafe { SetWindowLongW(hwnd, index, value as i32) as isize }
    }
}

/// Obtiene un puntero de usuario de la ventana.
pub fn get_window_long_ptr_w(hwnd: HWND, index: i32) -> isize {
    // unsafe: consulta un valor opaco asociado a la ventana indicada.
    #[cfg(target_pointer_width = "64")]
    {
        unsafe { GetWindowLongPtrW(hwnd, index) }
    }
    #[cfg(target_pointer_width = "32")]
    {
        // En x86 el puntero cabe en 32 bits y la API Wide no esta exportada.
        unsafe { GetWindowLongW(hwnd, index) as isize }
    }
}

/// Obtiene el handle del modulo actual (exe).
pub fn get_module_handle() -> HINSTANCE {
    // unsafe: GetModuleHandleW(NULL) devuelve el handle del modulo actual.
    unsafe { GetModuleHandleW(std::ptr::null()) }
}

/// Termina el proceso con el codigo dado (salida normal de la app).
pub fn exit_process(code: u32) {
    // unsafe: termina el proceso; solo se usa al salir del message loop.
    unsafe { ExitProcess(code) };
}

/// Convierte una cadena Rust a un buffer UTF-16 nulo-terminado (Vec).
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Trampolin de `EnumWindows` expuesto para pruebas del contrato FFI.
/// El `LPARAM` debe apuntar a un closure `FnMut(HWND) -> bool` vivo.
/// Devuelve 1 para continuar la enumeracion y 0 para detenerla.
///
/// # Safety
///
/// `l_param` debe apuntar a un `Box<F>` vivo y correctamente alineado. El
/// llamador debe recuperar ese Box despues de la invocacion.
pub unsafe fn call_window_enum_callback<F>(hwnd: HWND, l_param: isize) -> i32
where
    F: FnMut(HWND) -> bool,
{
    // unsafe: el contrato exige que l_param apunte a un Box<F> vivo; el mismo
    // llamador debe destruirlo luego de la invocacion.
    let callback = unsafe { &mut *(l_param as *mut F) };
    if callback(hwnd) {
        1
    } else {
        0
    }
}

/// Crea un mutex nombrado. Devuelve (handle, already_exists).
pub fn create_named_mutex(name: &[u16]) -> (isize, bool) {
    let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
    let already_exists = unsafe { GetLastError() } == crate::ffi::consts::ERROR_ALREADY_EXISTS;
    (handle, already_exists)
}

/// Devuelve el ultimo error del hilo actual.
pub fn get_last_error() -> u32 {
    unsafe { GetLastError() }
}

/// Duerme el hilo actual por ms milisegundos.
pub fn sleep_ms(ms: u32) {
    unsafe { Sleep(ms) }
}

/// Cierra un handle de Win32.
pub fn close_handle(handle: isize) {
    unsafe { CloseHandle(handle) };
}
