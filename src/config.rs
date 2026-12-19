//! Parseo puro del archivo INI de configuracion (sin tocar el filesystem).
//! Recibe `&str`, devuelve `Config`. La lectura desde disco queda en
//! `load_or_defaults`, que mapea cualquier error a los defaults completos.
//! baseline src/virgo.c: no tiene config; es la feature F4.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

/// Directorio relativo bajo %APPDATA%.
pub const CONFIG_RELATIVE_DIR: &str = "g360-vdesktop";
/// Directorio legado (version anterior) para migrar la configuracion.
pub const LEGACY_CONFIG_RELATIVE_DIR: &str = "g360-virgo";
/// Nombre del archivo de configuracion.
pub const CONFIG_FILE_NAME: &str = "config.ini";

/// Configuracion resuelta: solo las claves de atajos (el resto son defaults de codigo).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    pub hotkeys: BTreeMap<String, String>,
}

/// Parsea el texto del INI de forma pura. Lineas sin '=', secciones desconocidas,
/// claves vacias, valores invalidos y basura se ignoran. Nunca hace panic.
pub fn parse_ini(text: &str) -> Config {
    let mut hotkeys = BTreeMap::new();
    let mut in_hotkeys = false;

    for raw_line in text.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}').trim();

        // Ignorar vacias y comentarios (; y #).
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }

        // Cabecera de seccion [seccion].
        if line.starts_with('[') && line.ends_with(']') {
            let section = &line[1..line.len() - 1].trim().to_lowercase();
            in_hotkeys = section == "hotkeys";
            continue;
        }

        // Solo procesamos claves dentro de [hotkeys].
        if !in_hotkeys {
            continue;
        }

        // Debe contener '='.
        let Some(pos) = line.find('=') else { continue };
        let key = line[..pos].trim().to_lowercase();
        let value = line[pos + 1..].trim();

        if key.is_empty() {
            continue;
        }

        hotkeys.insert(key, value.to_string());
    }

    Config { hotkeys }
}

/// Defaults completos de la app (coinciden con `default_table()` en acciones).
pub fn defaults() -> Config {
    let mut hotkeys = BTreeMap::new();
    for spec in crate::actions::default_table() {
        if let Some(hk) = spec.hotkey {
            hotkeys.insert(spec.key.to_string(), format_hotkey(hk));
        }
    }
    Config { hotkeys }
}

/// Representa un atajo como texto canonico `mod+mod+vk`.
fn format_hotkey(hk: crate::hotkeys::Hotkey) -> String {
    let mut parts: Vec<String> = Vec::new();
    if hk.mods.contains(crate::hotkeys::Mods::CONTROL) {
        parts.push("ctrl".to_string());
    }
    if hk.mods.contains(crate::hotkeys::Mods::ALT) {
        parts.push("alt".to_string());
    }
    if hk.mods.contains(crate::hotkeys::Mods::SHIFT) {
        parts.push("shift".to_string());
    }
    if hk.mods.contains(crate::hotkeys::Mods::WIN) {
        parts.push("win".to_string());
    }
    parts.push(vk_name(hk.vk));
    parts.join("+")
}

/// Nombre canonico de una tecla virtual para los atajos por defecto.
fn vk_name(vk: u32) -> String {
    match vk {
        crate::ffi::VK_LEFT => "left".to_string(),
        crate::ffi::VK_RIGHT => "right".to_string(),
        crate::ffi::VK_P => "p".to_string(),
        crate::ffi::VK_Q => "q".to_string(),
        crate::ffi::VK_S => "s".to_string(),
        0x30..=0x39 => ((vk - 0x30 + b'0' as u32) as u8 as char).to_string(),
        0x60..=0x69 => format!("numpad{}", vk - 0x60),
        0x41..=0x5A => ((vk - 0x41 + b'a' as u32) as u8 as char).to_string(),
        _ => format!("vk{vk}"),
    }
}

/// Resuelve el texto del INI sobre los defaults: clave parseable se usa,
/// valor invalido cae al default, clave desconocida se ignora.
/// `resolve("") == defaults()` y `resolve("basura") == defaults()`.
pub fn resolve(text: &str) -> Config {
    let parsed = parse_ini(text);
    let mut hotkeys = defaults().hotkeys;
    for (key, value) in parsed.hotkeys {
        // Solo se aceptan claves de acciones conocidas y atajos parseables.
        if is_known_hotkey_key(&key) && crate::hotkeys::parse_hotkey(&value).is_ok() {
            hotkeys.insert(key, value);
        }
    }
    Config { hotkeys }
}

/// Atajo por defecto de una clave canonica, o None si la clave no existe.
pub fn default_hotkey(key: &str) -> Option<String> {
    defaults().hotkeys.get(key).cloned()
}

fn is_known_hotkey_key(key: &str) -> bool {
    crate::actions::default_table()
        .iter()
        .any(|spec| spec.key == key && spec.hotkey.is_some())
}

/// Ruta efectiva del archivo de configuracion: %APPDATA%\g360-vdesktop\config.ini.
/// Devuelve None si no hay %APPDATA%.
pub fn config_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let mut path = PathBuf::from(appdata);
    path.push(CONFIG_RELATIVE_DIR);
    path.push(CONFIG_FILE_NAME);
    Some(path)
}

/// Carga desde disco o devuelve defaults si falta, esta corrupto o hay error de lectura.
pub fn load_or_defaults() -> Config {
    let path = match config_path() {
        Some(p) => p,
        None => return defaults(),
    };
    if let Ok(text) = std::fs::read_to_string(&path) {
        return resolve(&text);
    }
    // Migracion desde el directorio legado (g360-virgo).
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let mut legacy = std::path::PathBuf::from(appdata);
        legacy.push(LEGACY_CONFIG_RELATIVE_DIR);
        legacy.push(CONFIG_FILE_NAME);
        if let Ok(text) = std::fs::read_to_string(&legacy) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&path, &text);
            return resolve(&text);
        }
    }
    defaults()
}

/// Abre el archivo de atajos en el Bloc de notas, creandolo con los defaults si falta.
pub fn open_hotkey_config() -> io::Result<()> {
    let path = config_path().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "no se encontro la carpeta APPDATA")
    })?;
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "ruta de configuracion invalida",
        )
    })?;
    std::fs::create_dir_all(parent)?;

    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => file.write_all(default_ini().as_bytes())?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }

    Command::new("notepad.exe").arg(path).spawn().map(|_| ())
}

fn default_ini() -> String {
    let mut text = String::from("[hotkeys]\r\n");
    for (key, value) in defaults().hotkeys {
        text.push_str(&key);
        text.push_str(" = ");
        text.push_str(&value);
        text.push_str("\r\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_equals_defaults() {
        assert_eq!(resolve(""), defaults());
    }

    #[test]
    fn generated_ini_contains_all_default_hotkeys() {
        assert_eq!(resolve(&default_ini()), defaults());
    }

    #[test]
    fn garbage_equals_defaults() {
        assert_eq!(resolve("basura total sin sentido"), defaults());
    }

    #[test]
    fn invalid_lines_ignored() {
        let text = "linea sin igual\n[otra_seccion]\nfoo=bar\nswitch_1 =\nswitch_2=invalido\n";
        let cfg = resolve(text);
        assert_eq!(cfg, defaults());
    }

    #[test]
    fn invented_key_ignored_at_resolve() {
        let text = "foo=bar\n";
        let cfg = resolve(text);
        assert_eq!(cfg, defaults());
    }

    #[test]
    fn crlf_and_bom_and_comments() {
        let text = "\u{FEFF}[hotkeys]\r\n; comentario\n# otro comentario\nswitch_2 = alt+2  \r\n";
        let cfg = resolve(text);
        assert_eq!(cfg.hotkeys.get("switch_2"), Some(&"alt+2".to_string()));
    }
}
