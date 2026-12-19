//! Parseo de atajos de teclado y representacion de modificadores.
//! Logica pura sobre texto: no toca el filesystem ni llama al SO.
//! baseline src/virgo.c:17-19 (MOD_*), :236-256 (hotkeys del numerico).

use crate::ffi::consts::*;

/// Modificadores de teclado. Los valores coinciden con los de Win32.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods(pub u32);

impl std::ops::BitOr for Mods {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Mods {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl Mods {
    pub const ALT: Mods = Mods(MOD_ALT);
    pub const CONTROL: Mods = Mods(MOD_CONTROL);
    pub const SHIFT: Mods = Mods(MOD_SHIFT);
    pub const WIN: Mods = Mods(MOD_WIN);
    pub const NOREPEAT: Mods = Mods(MOD_NOREPEAT);

    /// `true` si contiene el modificador dado.
    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 != 0
    }
}

/// Tecla virtual (VK). El teclado numerico NO es alias de la fila superior:
/// VK_NUMPAD1..4 (0x61..0x64) son distintos de VK_1..4 (0x31..0x34).
pub type Vk = u32;

/// Error al parsear una especificación de atajo. Nunca hace panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotkeyParseError {
    pub spec: String,
    pub reason: String,
}

impl std::fmt::Display for HotkeyParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "atajo invalido {:?}: {}", self.spec, self.reason)
    }
}

impl std::error::Error for HotkeyParseError {}

/// Un atajo: modificadores + tecla virtual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: Mods,
    pub vk: Vk,
}

/// Parsea "mod+mod+vk" (ej. "alt+ctrl+numpad2", "win+left").
/// Los nombres de modificador: alt, control, shift, win, norepeat.
/// Los nombres de tecla: digitos 0-9, numpad0-9, letras a-z, left, right,
/// f1..f12, q, s, p, escape, space.
/// Fallo controlado: devuelve `Err` (nunca panic).
pub fn parse_hotkey(spec: &str) -> Result<Hotkey, HotkeyParseError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(HotkeyParseError {
            spec: spec.to_string(),
            reason: "cadena vacia".to_string(),
        });
    }

    let parts: Vec<&str> = trimmed.split('+').collect();
    if parts.is_empty() || parts.iter().any(|p| p.trim().is_empty()) {
        return Err(HotkeyParseError {
            spec: spec.to_string(),
            reason: "separador '+' vacio o segmento vacio".to_string(),
        });
    }

    let mut mods = Mods::default();
    let mut vk: Option<Vk> = None;

    for part in parts {
        let name = part.trim().to_lowercase();
        if let Some(m) = mod_from_name(&name) {
            if mods.contains(m) {
                return Err(HotkeyParseError {
                    spec: spec.to_string(),
                    reason: format!("modificador duplicado: {}", name),
                });
            }
            mods.0 |= m.0;
        } else if let Some(k) = vk_from_name(&name) {
            if vk.is_some() {
                return Err(HotkeyParseError {
                    spec: spec.to_string(),
                    reason: "mas de una tecla en el atajo".to_string(),
                });
            }
            vk = Some(k);
        } else {
            return Err(HotkeyParseError {
                spec: spec.to_string(),
                reason: format!("token desconocido: {}", name),
            });
        }
    }

    let vk = vk.ok_or_else(|| HotkeyParseError {
        spec: spec.to_string(),
        reason: "falta la tecla".to_string(),
    })?;

    Ok(Hotkey { mods, vk })
}

/// Convierte un nombre de modificador a su valor de Win32, o None.
fn mod_from_name(name: &str) -> Option<Mods> {
    match name {
        "alt" => Some(Mods::ALT),
        "control" | "ctrl" => Some(Mods::CONTROL),
        "shift" => Some(Mods::SHIFT),
        "win" => Some(Mods::WIN),
        "norepeat" => Some(Mods::NOREPEAT),
        _ => None,
    }
}

/// Convierte un nombre de tecla a su VK de Win32, o None.
pub fn vk_from_name(name: &str) -> Option<Vk> {
    // digitos de la fila superior (0x30..0x39)
    if name.len() == 1 {
        let c = name.chars().next()?;
        if c.is_ascii_digit() {
            return Some((c as u32) - b'0' as u32 + VK_0);
        }
        if c.is_ascii_alphabetic() {
            return Some(c.to_ascii_uppercase() as u32);
        }
    }
    match name {
        "left" => Some(VK_LEFT),
        "right" => Some(VK_RIGHT),
        "escape" => Some(VK_ESCAPE),
        "space" => Some(VK_SPACE),
        "numpad0" => Some(VK_NUMPAD0),
        "numpad1" => Some(VK_NUMPAD1),
        "numpad2" => Some(VK_NUMPAD2),
        "numpad3" => Some(VK_NUMPAD3),
        "numpad4" => Some(VK_NUMPAD4),
        "numpad5" => Some(0x65),
        "numpad6" => Some(0x66),
        "numpad7" => Some(0x67),
        "numpad8" => Some(0x68),
        "numpad9" => Some(0x69),
        "f1" => Some(0x70),
        "f2" => Some(0x71),
        "f3" => Some(0x72),
        "f4" => Some(0x73),
        "f5" => Some(0x74),
        "f6" => Some(0x75),
        "f7" => Some(0x76),
        "f8" => Some(0x77),
        "f9" => Some(0x78),
        "f10" => Some(0x79),
        "f11" => Some(0x7A),
        "f12" => Some(0x7B),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_mods() {
        let hk = parse_hotkey("alt+1").unwrap();
        assert_eq!(hk.mods, Mods::ALT);
        assert_eq!(hk.vk, VK_1);
    }

    #[test]
    fn parse_numpad_distinct_from_top_row() {
        let top = parse_hotkey("alt+2").unwrap();
        let num = parse_hotkey("alt+numpad2").unwrap();
        assert_ne!(top.vk, num.vk);
        assert_eq!(top.vk, VK_2);
        assert_eq!(num.vk, VK_NUMPAD2);
    }

    #[test]
    fn parse_three_mods() {
        let hk = parse_hotkey("alt+ctrl+shift+q").unwrap();
        assert!(hk.mods.contains(Mods::ALT));
        assert!(hk.mods.contains(Mods::CONTROL));
        assert!(hk.mods.contains(Mods::SHIFT));
        assert_eq!(hk.vk, VK_Q);
    }

    #[test]
    fn parse_invalid_never_panics() {
        for bad in ["foo+1", "+", "", "alt+banana", "alt++1", "alt+alt+1"] {
            assert!(parse_hotkey(bad).is_err(), "{:?} deberia fallar", bad);
        }
    }
}
