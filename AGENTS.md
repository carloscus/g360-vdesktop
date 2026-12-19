# AGENTS.md - g360-vdesktop

## Verificacion

Un solo comando deja el repo listo y verifica que todo este en verde:

`.\scripts\verify.ps1`

- Stack: rust (cargo)
- Tests: 66 tests (17 unitarios y 49 de integracion), en x64 e i686
- Build: cargo build --release
- R1.11: en local se valida automaticamente con `vdesktop.exe --selftest`
  (arranque, registro de hotkeys y creacion del icono de bandeja). En CI se
  ejecuta `verify.ps1 -SkipSmoke` porque el runner no tiene sesion interactiva:
  alli solo se validan compilacion y arranque.

## Estructura

- `src/ffi/` - declaraciones FFI de Win32 (la capa principal de `unsafe`)
- `src/windows.rs` - contenedor de ventanas
- `src/desktops.rs` - logica de escritorios sobre el trait `Os`
- `src/hotkeys.rs`, `src/actions.rs` - atajos y tabla de acciones
- `src/config.rs` - parseo del INI de configuracion
- `src/tray.rs` - icono de bandeja y menu
- `src/app.rs` - ciclo de vida y message loop
- `tests/` - suites A a E (integracion) y unitarios en el modulo

## Convenciones

- Cero dependencias externas: las APIs de Win32 se declaran a mano en `src/ffi/`.
- Tests con `cargo test`; el harness corre en los dos targets (x64 e i686).
- Comentarios que expliquen el POR QUE, no el QUE.
- `src/ffi/` es la capa principal de `unsafe`. Fuera de ese modulo el `unsafe` es
  puntual y acotado: el WndProc de `src/app.rs` (un callback de Win32 no puede
  ser seguro), un par de `zeroed()` en `src/tray.rs` y `src/app.rs`, y la llamada
  a `enum_windows` en `src/desktops.rs` (que delega en el contrato documentado
  en `src/ffi/safe.rs`). Cada uno lleva comentario del por que.
- `src/virgo.c` es el baseline de upstream: NO se modifica. Es la referencia del port.

## Variables de entorno

- Ninguna. La configuracion vive en `%APPDATA%\g360-vdesktop\config.ini`.

## Reglas de este repo

- Autosuficiente: `git clone` + `.\scripts\verify.ps1` deja los tests en verde, sin red.
- Tests honestos: nada de `#[ignore]`, nada de asserts triviales.
- Sin paths de tu maquina, sin secretos.
- Evidencia: al entregar, reportar el comando exacto y su salida.
