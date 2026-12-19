// Declaraciones FFI de Win32 a mano (cero crates externos).
// Esta es la capa principal de `unsafe` de la app: aca viven las declaraciones
// FFI y los envoltorios. Fuera de este modulo hay `unsafe` puntual en el WndProc
// de `src/app.rs` (un callback de Win32 no puede ser seguro), en un par de
// `zeroed()` en `src/tray.rs` y `src/app.rs`, y en la llamada a `enum_windows`
// de `src/desktops.rs` (que delegan en el contrato documentado en ffi/safe.rs).
// Las firmas se deducen de los headers del Windows SDK (carpetas `um/` y
// `shared/`): esos headers definen el layout de estas structs. Las medidas
// de referencia por target estan fijadas en el grupo E de tests.

use crate::ffi::structs::*;

pub mod consts;
pub mod safe;
pub mod structs;

pub use consts::*;
pub use safe::*;
pub use structs::*;
