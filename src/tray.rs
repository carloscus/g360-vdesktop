//! Icono de bandeja, menu contextual y recuperacion tras TaskbarCreated.
//! Reemplaza `trayicon_init` / `trayicon_set` / `trayicon_deinit` de baseline
//! src/virgo.c:84-127 (fix B-08: recupera el icono si Explorer se reinicia).

use crate::actions::ActionId;
use crate::ffi::consts::*;
use crate::ffi::safe::*;
use crate::ffi::structs::*;

/// Mensaje de la bandeja (WM_APP + 1).
pub const WM_TRAYICON: u32 = WM_APP + 1;
/// Nombre del mensaje que Explorer emite al crearse la barra de tareas.
pub const TASKBAR_CREATED_MSG: &str = "TaskbarCreated";

/// El icono de bandeja muestra un digito 1..9 (numero de escritorio actual).
/// La ventana de la app (`nid.h_wnd`) NO es de este struct: el tray solo la
/// usa como destino de los mensajes de la bandeja.
struct TrayIcon {
    nid: NOTIFYICONDATAW,
    h_bitmap: HBITMAP,
    h_mask: HBITMAP,
    h_font: HFONT,
    h_mem_dc: HDC,
    current_icon: HICON,
}

impl TrayIcon {
    /// Crea recursos GDI y anade el icono a la bandeja usando la ventana de la
    /// app. La ventana de la app tiene el WndProc real que atiende WM_TRAYICON.
    /// baseline src/virgo.c:84-104 (trayicon_init).
    fn new(h_wnd: HWND) -> Result<Self, TrayError> {
        if h_wnd == 0 {
            return Err(TrayError::CreateWindow);
        }

        let cx = system_metrics_cx_sm_icon();
        let mut nid = tray_notify_data(h_wnd);

        let h_dc = get_dc(h_wnd);
        if h_dc == 0 {
            return Err(TrayError::GetDeviceContext);
        }
        let h_bitmap = create_compatible_bitmap(h_dc, cx, cx);
        let h_mem_dc = create_compatible_dc(h_dc);
        release_dc(h_wnd, h_dc);

        if h_bitmap == 0 {
            if h_mem_dc != 0 {
                delete_dc(h_mem_dc);
            }
            return Err(TrayError::CreateColorBitmap);
        }
        if h_mem_dc == 0 {
            delete_object(h_bitmap);
            return Err(TrayError::CreateMemoryDc);
        }
        let h_mask = create_monochrome_bitmap(cx, cx);
        if h_mask == 0 {
            delete_object(h_bitmap);
            delete_dc(h_mem_dc);
            return Err(TrayError::CreateMaskBitmap);
        }

        let face = to_wide("Arial");
        let height = -mul_div(11, get_device_caps(h_mem_dc, LOGPIXELSY), 72);
        let h_font = create_font_w(&face, height);
        if h_font == 0 {
            delete_object(h_bitmap);
            delete_object(h_mask);
            delete_dc(h_mem_dc);
            return Err(TrayError::CreateFont);
        }

        let current_icon = draw_icon(h_mem_dc, h_bitmap, h_mask, h_font, cx, &[b'1' as u16]);
        if current_icon == 0 {
            delete_object(h_bitmap);
            delete_object(h_mask);
            delete_object(h_font);
            delete_dc(h_mem_dc);
            return Err(TrayError::CreateIcon);
        }
        nid.h_icon = current_icon;

        if !shell_notify_icon(NIM_ADD, &mut nid) {
            destroy_icon(current_icon);
            delete_object(h_bitmap);
            delete_object(h_mask);
            delete_object(h_font);
            delete_dc(h_mem_dc);
            return Err(TrayError::AddIcon);
        }

        Ok(TrayIcon {
            nid,
            h_bitmap,
            h_mask,
            h_font,
            h_mem_dc,
            current_icon,
        })
    }

    /// Modifica el icono (NIM_MODIFY).
    fn modify(&mut self) -> bool {
        shell_notify_icon(NIM_MODIFY, &mut self.nid)
    }

    /// Elimina el icono de la bandeja (NIM_DELETE).
    fn remove(&mut self) -> bool {
        shell_notify_icon(NIM_DELETE, &mut self.nid)
    }

    /// Intenta re-anadir el icono; si ya estaba, primero lo elimina.
    /// Llamado desde el handler de TaskbarCreated (fix B-08).
    fn recover(&mut self) -> bool {
        let _ = self.remove();
        self.add()
    }

    /// Anade (o re-anade) el icono a la bandeja.
    fn add(&mut self) -> bool {
        shell_notify_icon(NIM_ADD, &mut self.nid)
    }

    /// Cambia el digito mostrado (1..9).
    fn set_number(&mut self, number: u32) {
        if number > 9 {
            return;
        }
        let digit = [(number as u8 + b'0') as u16];
        let new_icon = draw_icon(
            self.h_mem_dc,
            self.h_bitmap,
            self.h_mask,
            self.h_font,
            system_metrics_cx_sm_icon(),
            &digit,
        );
        if new_icon == 0 {
            return;
        }
        destroy_icon(self.current_icon);
        self.current_icon = new_icon;
        self.nid.h_icon = self.current_icon;
        let _ = self.modify();
    }

    /// Libera los recursos GDI y quita el icono de la bandeja.
    /// NO destruye `h_wnd`: la ventana es de la app, no del tray.
    fn deinit(&mut self) {
        let _ = self.remove();
        destroy_icon(self.current_icon);
        delete_object(self.h_bitmap);
        delete_object(self.h_mask);
        delete_object(self.h_font);
        delete_dc(self.h_mem_dc);
    }
}

fn draw_icon(
    h_dc: HDC,
    h_bitmap: HBITMAP,
    h_mask: HBITMAP,
    h_font: HFONT,
    size: i32,
    text: &[u16],
) -> HICON {
    let old_bitmap = select_object(h_dc, h_bitmap);
    let old_font = select_object(h_dc, h_font);
    let _ = pat_blt(h_dc, size, size, BLACKNESS);
    set_bk_color(h_dc, 0x000000);
    set_text_color(h_dc, 0x00FF_FFFF);
    text_out(h_dc, 2, 0, text);

    let _ = select_object(h_dc, h_mask);
    // Keep the mask opaque so GDI bitmaps without alpha still show the digit.
    let _ = pat_blt(h_dc, size, size, BLACKNESS);

    let _ = select_object(h_dc, old_bitmap);
    let _ = select_object(h_dc, old_font);

    // unsafe: Win32 exige una struct C totalmente inicializada; zeroed es
    // seguro para ICONINFO porque no contiene punteros ni campos no triviales.
    let mut icon_info: ICONINFO = unsafe { std::mem::zeroed() };
    icon_info.f_icon = 1;
    icon_info.x_hotspot = 0;
    icon_info.y_hotspot = 0;
    icon_info.hbm_mask = h_mask;
    icon_info.hbm_color = h_bitmap;

    // Crear icono indirecto via CreateIconIndirect (user32).
    create_icon_indirect(&mut icon_info)
}

/// Tamanio que la app escribe en `NOTIFYICONDATAW.cb_size` para el target actual.
pub fn notify_icon_data_size() -> u32 {
    std::mem::size_of::<NOTIFYICONDATAW>() as u32
}

/// Construye el `NOTIFYICONDATAW` inicializado exactamente como lo usa la app.
/// Permite verificar en tests el `cb_size`, los flags y el mensaje de callback.
pub fn tray_notify_data(h_wnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    // unsafe: Win32 exige una estructura C totalmente inicializada; zeroed es
    // seguro para NOTIFYICONDATAW porque no contiene punteros ni campos no triviales.
    nid.cb_size = notify_icon_data_size();
    nid.h_wnd = h_wnd;
    nid.u_id = 100;
    nid.u_flags = NIF_ICON | NIF_MESSAGE;
    nid.u_callback_message = WM_TRAYICON;
    nid
}

/// Errores del icono de bandeja.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayError {
    CreateWindow,
    GetDeviceContext,
    CreateColorBitmap,
    CreateMemoryDc,
    CreateMaskBitmap,
    CreateFont,
    CreateIcon,
    AddIcon,
}

impl std::fmt::Display for TrayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrayError::CreateWindow => {
                write!(f, "no se pudo crear la ventana de soporte del icono")
            }
            TrayError::GetDeviceContext => write!(f, "GetDC no obtuvo el contexto de dispositivo"),
            TrayError::CreateColorBitmap => write!(f, "CreateCompatibleBitmap fallo"),
            TrayError::CreateMemoryDc => write!(f, "CreateCompatibleDC fallo"),
            TrayError::CreateMaskBitmap => write!(f, "CreateBitmap fallo al crear la mascara"),
            TrayError::CreateFont => write!(f, "CreateFontW fallo al crear la fuente"),
            TrayError::CreateIcon => write!(f, "CreateIconIndirect rechazo los bitmaps"),
            TrayError::AddIcon => write!(f, "no se pudo anadir el icono a la bandeja"),
        }
    }
}

impl std::error::Error for TrayError {}

/// Estado que el menu necesita para etiquetar correctamente las acciones (E-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuState {
    pub current_desk: usize,
    pub active_pinned: bool,
    pub hotkeys_enabled: bool,
    pub autostart_enabled: bool,
}

/// El icono de bandeja de la app: crea el icono, gestiona el menu y se recupera.
pub struct Tray {
    icon: Option<TrayIcon>,
}

impl Tray {
    /// Tray sin icono: placeholder para publicar el estado antes de crearlo.
    pub fn empty() -> Self {
        Tray { icon: None }
    }

    /// Crea los recursos y anade el icono a la bandeja.
    /// `h_wnd` debe ser la ventana de la app: es la que recibe WM_TRAYICON.
    pub fn new(h_wnd: HWND) -> Result<Self, TrayError> {
        TrayIcon::new(h_wnd).map(|icon| Tray { icon: Some(icon) })
    }

    /// Devuelve `true` si el icono esta creado.
    pub fn is_created(&self) -> bool {
        self.icon.is_some()
    }

    /// Devuelve el `cb_size` escrito al crear el icono, o 0 si no fue creado.
    pub fn cb_size_written(&self) -> u32 {
        self.icon.as_ref().map(|icon| icon.nid.cb_size).unwrap_or(0)
    }

    /// Cambia el digito mostrado en el icono.
    pub fn set_number(&mut self, number: u32) {
        if let Some(ref mut icon) = self.icon {
            icon.set_number(number);
        }
    }

    /// Recupera el icono tras TaskbarCreated (fix B-08).
    pub fn recover(&mut self) -> bool {
        if let Some(ref mut icon) = self.icon {
            icon.recover()
        } else {
            false
        }
    }

    /// Muestra el menu contextual y devuelve la accion elegida, o None si se cancelo.
    /// Construido sobre la tabla de acciones (sobrevive a un toggle de pausa).
    /// Todos los `idCommand` salen de la TABLA: si el esquema de ids cambia,
    /// el menu sigue siendo coherente con la tabla.
    pub fn show_menu(
        &mut self,
        _hwnd: HWND,
        table: &[crate::actions::ActionSpec],
        state: &MenuState,
    ) -> Option<ActionId> {
        let menu = create_popup_menu();
        if menu == 0 {
            return None;
        }

        let mut id_counter: usize = 1000;
        let mut items: Vec<(usize, ActionId)> = Vec::new();

        for d in 0..4 {
            let Some(action_id) = action_id_for(table, crate::actions::Action::SwitchTo(d)) else {
                // Sin entrada en la tabla: se omite el item en vez de inventar
                // un id, para que el menu sea consistente con la tabla.
                continue;
            };
            let label = format!("Escritorio {}", d + 1);
            let flags = MF_STRING
                | if d == state.current_desk {
                    MF_CHECKED
                } else {
                    0
                };
            append_menu_w(menu, flags, id_counter, &to_wide(&label));
            items.push((id_counter, action_id));
            id_counter += 1;
        }

        append_menu_w(menu, MF_SEPARATOR, id_counter, &to_wide(""));
        id_counter += 1;

        let pin_flags = MF_STRING | if state.active_pinned { MF_CHECKED } else { 0 };
        if let Some(action_id) = action_id_for(table, crate::actions::Action::Pin) {
            append_menu_w(
                menu,
                pin_flags,
                id_counter,
                &to_wide("Mantener esta ventana en todos los escritorios"),
            );
            items.push((id_counter, action_id));
            id_counter += 1;
        }

        let pause_label = if state.hotkeys_enabled {
            "Pausar atajos"
        } else {
            "Activar atajos"
        };
        if let Some(action_id) = action_id_for(table, crate::actions::Action::Toggle) {
            append_menu_w(menu, MF_STRING, id_counter, &to_wide(pause_label));
            items.push((id_counter, action_id));
            id_counter += 1;
        }

        append_menu_w(menu, MF_SEPARATOR, id_counter, &to_wide(""));
        id_counter += 1;

        if let Some(action_id) = action_id_for(table, crate::actions::Action::ConfigureHotkeys) {
            append_menu_w(
                menu,
                MF_STRING,
                id_counter,
                &to_wide("Configurar atajos..."),
            );
            items.push((id_counter, action_id));
            id_counter += 1;
        }

        let autostart_flags = MF_STRING
            | if state.autostart_enabled {
                MF_CHECKED
            } else {
                0
            };
        if let Some(action_id) = action_id_for(table, crate::actions::Action::ToggleAutostart) {
            append_menu_w(
                menu,
                autostart_flags,
                id_counter,
                &to_wide("Iniciar con Windows"),
            );
            items.push((id_counter, action_id));
            id_counter += 1;
        }

        append_menu_w(menu, MF_SEPARATOR, id_counter, &to_wide(""));
        id_counter += 1;

        if let Some(action_id) = action_id_for(table, crate::actions::Action::Quit) {
            append_menu_w(menu, MF_STRING, id_counter, &to_wide("Salir"));
            items.push((id_counter, action_id));
        }

        let (x, y) = get_cursor_pos().map(|p| (p.x, p.y)).unwrap_or((0, 0));
        let _ = set_foreground_window(_hwnd);
        let chosen = track_popup_menu(
            menu,
            TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
            x,
            y,
            _hwnd,
        );
        let _ = post_message_w(_hwnd, WM_NULL, 0, 0);

        destroy_menu(menu);

        items
            .iter()
            .find(|(cid, _)| *cid == chosen as usize)
            .map(|(_, aid)| *aid)
    }

    /// Libera el icono y sus recursos.
    pub fn deinit(&mut self) {
        if let Some(ref mut icon) = self.icon {
            icon.deinit();
        }
        self.icon = None;
    }
}

/// Busca en la tabla el `ActionId` de una accion concreta.
/// Devuelve None si la tabla no tiene esa accion: el menu omite el item en
/// vez de inventar un id.
pub fn action_id_for(
    table: &[crate::actions::ActionSpec],
    action: crate::actions::Action,
) -> Option<ActionId> {
    table
        .iter()
        .find(|spec| spec.action == action)
        .map(|spec| spec.id)
}
