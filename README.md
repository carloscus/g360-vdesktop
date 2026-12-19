# g360-vdesktop

Gestor de escritorios virtuales para Windows. Es un port en Rust del upstream
[`henkman/virgo`](https://github.com/henkman/virgo) (antes `papplampe/virgo`),
distribuido bajo licencia MIT.

## Que es y como funciona

Un "escritorio virtual" es un conjunto de ventanas de primer nivel que se ocultan
con `ShowWindow(SW_HIDE)` y se muestran con `ShowWindow(SW_SHOW)`. La simulacion
es propia: **no** usa la API nativa de escritorios de Windows 11
(`IVirtualDesktopManager`), por lo que el comportamiento es el mismo en todas las
versiones de Windows soportadas y no depende de la API de Virtual Desktops.

La aplicacion corre en la bandeja del sistema, sin ventana visible y sin instalar
nada. Hay **4 escritorios por defecto** y el numero es una constante de
compilacion (`NUM_DESKTOPS` en `src/lib.rs`), no una opcion de configuracion.

El flujo de una accion es el siguiente:

```text
 usuario aprieta un atajo
        |
        v
 WndProc recibe WM_HOTKEY
        |
        v
 se busca la accion en la tabla de acciones (src/actions.rs)
        |
        v
 se ocultan las ventanas del escritorio anterior (ShowWindow SW_HIDE)
 se muestran las ventanas del escritorio nuevo   (ShowWindow SW_SHOW)
        |
        v
 se actualiza el numero dibujado en el icono de bandeja
```

El cambio de escritorio tambien refresca el inventario de ventanas: se descartan
las ventanas muertas, se descarta del escritorio actual toda ventana que ya no
sea visible y se incorporan al escritorio actual las ventanas de primer nivel
nuevas que sean visibles y no sean ventanas de herramienta (`WS_EX_TOOLWINDOW`).

## Caracteristicas

- 4 escritorios virtuales, con atajos para cambiar de escritorio y para mover la
  ventana activa a otro escritorio.
- Menu de bandeja con: escritorios 1 a 4, mantener la ventana activa visible
  en todos los escritorios, pausa de atajos, configuracion, inicio con Windows
  y salir.
- Ventanas fijadas ("pinned"): visibles en TODOS los escritorios mientras Virgo
  esta abierto; el estado no persiste al salir.
- Recovery del icono de bandeja si Explorer se reinicia (mensaje
  `TaskbarCreated`).
- Atajos del teclado numerico, ademas de los de la fila superior.
- Hotkeys configurables por archivo INI.
- Dos binarios (x86 y x64) en un solo repositorio.
- Cero dependencias externas: las APIs de Win32 estan declaradas a mano.
- El numero de escritorio se muestra dibujado en el icono de bandeja.

## Atajos

Los 21 atajos por defecto se leen de `default_table()` en `src/actions.rs`. Todos
son configurables por el archivo INI (vease [Configuracion](#configuracion)).

| Accion | Combinacion | Que hace |
|---|---|---|
| Cambiar al escritorio 1 | `ALT+1` | Muestra el escritorio 1 y oculta el actual |
| Cambiar al escritorio 1 (numerico) | `ALT+NUMPAD1` | Igual, desde el teclado numerico |
| Mover la ventana activa al escritorio 1 | `CTRL+1` | Mueve la ventana en primer plano al escritorio 1 y la oculta |
| Mover la ventana activa al escritorio 1 (numerico) | `CTRL+NUMPAD1` | Igual, desde el teclado numerico |
| Cambiar al escritorio 2 | `ALT+2` | Muestra el escritorio 2 y oculta el actual |
| Cambiar al escritorio 2 (numerico) | `ALT+NUMPAD2` | Igual, desde el teclado numerico |
| Mover la ventana activa al escritorio 2 | `CTRL+2` | Mueve la ventana en primer plano al escritorio 2 y la oculta |
| Mover la ventana activa al escritorio 2 (numerico) | `CTRL+NUMPAD2` | Igual, desde el teclado numerico |
| Cambiar al escritorio 3 | `ALT+3` | Muestra el escritorio 3 y oculta el actual |
| Cambiar al escritorio 3 (numerico) | `ALT+NUMPAD3` | Igual, desde el teclado numerico |
| Mover la ventana activa al escritorio 3 | `CTRL+3` | Mueve la ventana en primer plano al escritorio 3 y la oculta |
| Mover la ventana activa al escritorio 3 (numerico) | `CTRL+NUMPAD3` | Igual, desde el teclado numerico |
| Cambiar al escritorio 4 | `ALT+4` | Muestra el escritorio 4 y oculta el actual |
| Cambiar al escritorio 4 (numerico) | `ALT+NUMPAD4` | Igual, desde el teclado numerico |
| Mover la ventana activa al escritorio 4 | `CTRL+4` | Mueve la ventana en primer plano al escritorio 4 y la oculta |
| Mover la ventana activa al escritorio 4 (numerico) | `CTRL+NUMPAD4` | Igual, desde el teclado numerico |
| Escritorio anterior | `CTRL+ALT+LEFT` | Va al escritorio previo, con wrap |
| Escritorio siguiente | `CTRL+ALT+RIGHT` | Va al escritorio siguiente, con wrap |
| Fijar / desfijar la ventana activa | `ALT+P` | Mantiene la ventana en primer plano visible en todos los escritorios o la devuelve al actual |
| Activar / desactivar atajos | `ALT+CTRL+SHIFT+S` | Pausa o reanuda los atajos de escritorio; los de control siguen activos |
| Salir de la aplicacion | `ALT+CTRL+SHIFT+Q` | Cierra la app |

La fila superior y el teclado numerico son atajos **distintos**: `ALT+1` usa la
tecla `1` de la fila superior (`VK_1`) y `ALT+NUMPAD1` usa la tecla `1` del
teclado numerico (`VK_NUMPAD1`). Cada uno tiene su propia clave de configuracion.

## Instalacion y uso

**Requisitos**

- Windows x64 o x86.
- Rust 1.77+ solo si vas a compilar. Si usas el binario ya compilado, no hace
  falta Rust.

**Como usar el binario**

Copia `vdesktop.exe` donde quieras y ejecutalo. La app requiere elevacion
administrativa para gestionar las ventanas y solicitar permiso mediante UAC al
iniciar. La opcion del menu de bandeja **Iniciar con Windows** crea una tarea
programada que ejecuta el mismo ejecutable al iniciar sesion con privilegios
elevados. La app aparece en la bandeja con el numero del escritorio actual
dibujado en el icono.

**Como salir**

- `ALT+CTRL+SHIFT+Q`, o
- menu de bandeja -> Salir.

Al salir, la app vuelve a mostrar todas las ventanas que habia ocultado.

## Compilacion

Via el script de verificacion (recomendado):

```powershell
pwsh .\scripts\verify.ps1
```

El script compila x86 y x64, corre lint, corre los tests, valida los PE, corre
los 2 selftests y la auditoria del ecosistema.

Con cargo puro, los dos targets:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

La salida queda en `target\<target>\release\vdesktop.exe`.

Requisito del target de 32 bits:

```powershell
rustup target add i686-pc-windows-msvc
```

Idem para el de 64 bits, que ya viene con el toolchain por defecto.

No hace falta mingw, ni make, ni MSVC en el PATH: `rustc` localiza el build tools
de MSVC por su cuenta. Tampoco hace falta red, porque el proyecto tiene cero
dependencias externas y los comandos de verificacion corren con `--offline
--locked`.

## Verificacion (tests)

```powershell
cargo test
cargo test --target i686-pc-windows-msvc
```

Los tests de layout de 32 bits **solo** se ejecutan en el target i686: por eso
el comando de verificacion corre los dos targets.

Hay **66 tests**: 17 unitarios y 49 de integracion, en 5 suites:

| Suite | Archivo | Que cubre |
|---|---|---|
| A | `tests/windows_container.rs` | Contenedor de ventanas |
| B | `tests/config_ini.rs` | Configuracion INI |
| C | `tests/hotkeys_actions.rs` | Atajos y tabla de acciones |
| D | `tests/desktops_fake.rs` | Escritorios sobre el SO simulado |
| E | `tests/ffi_layout.rs` | Layout FFI, con offsets comparados contra el SDK de Windows |

La suite **no** usa ningun framework externo: es el harness estandar de
`cargo test` mas el modulo `fake` de `src/desktops.rs`.

### El flag `--selftest`

`vdesktop.exe --selftest` recorre el mismo camino de inicializacion que la app
normal y luego sale. Imprime una linea machine-readable:

```text
SELFTEST ok hotkeys=<n> tray=<ok|fail>
```

`<n>` es la cantidad de atajos que se pudieron registrar y `tray` indica si el
icono de bandeja se creo. Sirve para certificar que la app arranca, registra
los atajos y crea el icono.

## Configuracion

**Ubicacion**

```text
%APPDATA%\g360-vdesktop\config.ini
```

Si el archivo no existe, rigen los atajos por defecto. Usa **Configurar
atajos...** en el menu de bandeja para crear el archivo con esos defaults y
abrirlo en el Bloc de notas. La app lee los cambios al arrancar; reiniciala
despues de guardar para aplicarlos. Un archivo existente nunca se sobrescribe.

**Formato**

Una unica seccion `[hotkeys]`, una clave por linea, con el formato
`clave = mod+mod+tecla`. Las claves y los valores no distinguen mayusculas de
minusculas; los comentarios empiezan con `;` o `#`.

Las 21 claves canonicas y su atajo por defecto:

| Clave | Atajo por defecto | Accion |
|---|---|---|
| `switch_1` | `alt+1` | Cambiar al escritorio 1 |
| `switch_1_numpad` | `alt+numpad1` | Cambiar al escritorio 1 (numerico) |
| `move_1` | `ctrl+1` | Mover la ventana activa al escritorio 1 |
| `move_1_numpad` | `ctrl+numpad1` | Mover la ventana activa al escritorio 1 (numerico) |
| `switch_2` | `alt+2` | Cambiar al escritorio 2 |
| `switch_2_numpad` | `alt+numpad2` | Cambiar al escritorio 2 (numerico) |
| `move_2` | `ctrl+2` | Mover la ventana activa al escritorio 2 |
| `move_2_numpad` | `ctrl+numpad2` | Mover la ventana activa al escritorio 2 (numerico) |
| `switch_3` | `alt+3` | Cambiar al escritorio 3 |
| `switch_3_numpad` | `alt+numpad3` | Cambiar al escritorio 3 (numerico) |
| `move_3` | `ctrl+3` | Mover la ventana activa al escritorio 3 |
| `move_3_numpad` | `ctrl+numpad3` | Mover la ventana activa al escritorio 3 (numerico) |
| `switch_4` | `alt+4` | Cambiar al escritorio 4 |
| `switch_4_numpad` | `alt+numpad4` | Cambiar al escritorio 4 (numerico) |
| `move_4` | `ctrl+4` | Mover la ventana activa al escritorio 4 |
| `move_4_numpad` | `ctrl+numpad4` | Mover la ventana activa al escritorio 4 (numerico) |
| `prev` | `ctrl+alt+left` | Escritorio anterior |
| `next` | `ctrl+alt+right` | Escritorio siguiente |
| `pin` | `alt+p` | Fijar / desfijar la ventana activa |
| `toggle` | `alt+ctrl+shift+s` | Activar / desactivar atajos |
| `quit` | `alt+ctrl+shift+q` | Salir de la aplicacion |

**Modificadores y teclas admitidos**

Los modificadores (`mod_from_name` en `src/hotkeys.rs`) son:

| Nombre | Equivalente Win32 |
|---|---|
| `alt` | `MOD_ALT` |
| `ctrl` o `control` | `MOD_CONTROL` |
| `shift` | `MOD_SHIFT` |
| `win` | `MOD_WIN` |
| `norepeat` | `MOD_NOREPEAT` |

Los nombres de tecla (`vk_from_name` en `src/hotkeys.rs`) son:

- Digitos `0` a `9` (fila superior).
- `numpad0` a `numpad9` (teclado numerico).
- Letras `a` a `z`.
- `left`, `right`, `escape`, `space`.
- `f1` a `f12`.

**Valores invalidos**

Un valor invalido **no** rompe la app: cae al atajo por defecto de esa clave y
el resto de las claves sigue aplicandose. Una clave desconocida se ignora. Una
linea mal formada, una seccion desconocida o basura en el archivo se ignoran
sin efectos.

**Ejemplo completo**

```ini
[hotkeys]
; cambiar de escritorio
switch_1 = alt+1
switch_1_numpad = alt+numpad1
switch_2 = alt+2
switch_2_numpad = alt+numpad2
switch_3 = alt+3
switch_3_numpad = alt+numpad3
switch_4 = alt+4
switch_4_numpad = alt+numpad4

; mover la ventana activa
move_1 = ctrl+1
move_1_numpad = ctrl+numpad1
move_2 = ctrl+2
move_2_numpad = ctrl+numpad2
move_3 = ctrl+3
move_3_numpad = ctrl+numpad3
move_4 = ctrl+4
move_4_numpad = ctrl+numpad4

; navegacion y control
prev = ctrl+alt+left
next = ctrl+alt+right
pin = alt+p
toggle = alt+ctrl+shift+s
quit = alt+ctrl+shift+q
```

## Arquitectura del proyecto

| Modulo | Responsabilidad |
|---|---|
| `src/ffi/` | Declaraciones Win32 a mano: constantes, structs y wrappers (`safe.rs`) |
| `src/windows.rs` | Contenedor de ventanas (`WindowList`): lista ordenada, sin duplicados |
| `src/desktops.rs` | Logica de escritorios sobre el trait `Os`; incluye el `fake` para tests |
| `src/actions.rs` | Tabla de acciones, ids estables y correspondencia INI <-> accion |
| `src/hotkeys.rs` | Parseo de atajos: modificadores y nombres de tecla |
| `src/config.rs` | Lectura y parseo del INI de configuracion |
| `src/tray.rs` | Icono de bandeja, menu contextual y recovery tras `TaskbarCreated` |
| `src/app.rs` | Ciclo de vida, message loop y WndProc |
| `src/bin/vdesktop.rs` | El ejecutable delgado: punto de entrada y `--selftest` |

La logica de negocio **no** depende de Win32: se prueba con un SO simulado
implementando el trait `Os` (`FakeOs`, en `src/desktops.rs`), por eso los tests
no necesitan escritorio ni sesion interactiva.

La capa FFI concentra el `unsafe`: ahi se declaran las structs de Win32 y los
wrappers que las consumen. Fuera de `src/ffi/` el `unsafe` es puntual y acotado:
el WndProc de `src/app.rs` (un callback de Win32 no puede ser seguro), un par
de `zeroed()` en `src/tray.rs` y `src/app.rs`, y la llamada a `enum_windows` en
`src/desktops.rs`, que delega en el contrato documentado en `src/ffi/safe.rs`.
El layout de cada struct se valida con tests contra el SDK de Windows
(`tests/ffi_layout.rs`), que comparan tamaños y offsets para x64 e i686.

### Bugs del upstream corregidos por el port

`src/virgo.c` se conserva **sin modificar** como baseline del upstream. El port
corrige estos 10 defectos:

| Id | Ubicacion en el baseline | Que hace el fix |
|---|---|---|
| B-01 | `src/virgo.c:206-228` | El refresh borraba dentro del `for` y se saltaba elementos: ahora el recorrido es seguro y no pierde ventanas |
| B-02 | `src/virgo.c:168-174` | `GetWindowInfo` no se chequeaba y los estilos quedaban sin inicializar: ahora un fallo devuelve `None` y la ventana se descarta |
| B-03 | `src/virgo.c:141-166` | Dos contadores de longitud desincronizados: ahora `Vec` es la unica fuente de verdad |
| B-04 | `src/virgo.c:44-66` | Array dinamico fragil con `ExitProcess(1)` en fallo de OOM: ahora usa `Vec` y falla de forma controlada |
| B-05 | `src/virgo.c:176-183` | Un hotkey ocupado mataba toda la app: ahora se informa el id fallido y la app sigue viva |
| B-06 | `src/virgo.c:236-253` | No existian los atajos del teclado numerico: ahora estan los 8 atajos numericos de cambio y movimiento |
| B-07 | `src/virgo.c:300-301` | El entry point `__asm__` no compilaba fuera de GCC: ahora el entry point es el estandar de Rust |
| B-08 | `src/virgo.c:106-127` | El icono se perdia al reiniciar Explorer: ahora se recupera con `TaskbarCreated` |
| B-09 | `src/virgo.c:306-320` | El despacho usaba aritmetica sobre `wParam`: ahora se busca la accion por id en la tabla |
| B-10 | `src/virgo.c:255` | Los ids de atajos se derivaban del valor de `NUM_DESKTOPS`: ahora son ids estables y explicitos |

## CI

Hay un workflow en `.github/workflows/ci.yml` que corre el comando de
verificacion en `windows-latest`: instala el toolchain estable y los dos targets
(x64 e i686) y ejecuta `pwsh ./scripts/verify.ps1 -SkipSmoke`. Usa `-SkipSmoke`
porque el runner no tiene sesion interactiva, asi que el smoke de arranque queda
para el uso local. Los dos ejecutables se suben como artefactos
(`vdesktop-x64` y `vdesktop-x86`).

## Problemas frecuentes (troubleshooting)

**Los atajos no responden**

Lo mas probable es que otra aplicacion ya tenga ese atajo registrado. La app lo
detecta al arrancar, avisa con un mensaje (`Hotkeys sin registrar: <ids>`) y
sigue viva. Para evitar el conflicto, reconfigura el atajo en el archivo INI con
otra combinacion y reinicia la app.

**No me aparece el icono**

Si Explorer se reinicio, el icono se pierde porque el shell lo administra. La app
lo recupera sola al recibir el mensaje `TaskbarCreated`. Si aun asi no aparece,
reinicia la app.

**Quiero cambiar los atajos**

Edita `%APPDATA%\g360-vdesktop\config.ini`, seccion `[hotkeys]`. La configuracion se
lee solo al arrancar: no hay recarga en caliente, asi que hay que reiniciar la
app para que los cambios tomen efecto.

**El numero del icono no cambia**

El numero dibujado en el icono refleja el escritorio actual y solo se actualiza
al cambiar de escritorio. Si estas con los atajos pausados, no hay cambio de
escritorio y por eso el numero queda como estaba.

**El menu no aparece**

El menu de bandeja es un item estandar de Windows. En algunos setups con
monitores HiDPI puede quedar tapado o desplazado; proba con un solo monitor o
cambiando la resolucion.

**Como veo los logs**

La app no escribe logs a disco. El chequeo automatico disponible es
`vdesktop.exe --selftest`, que imprime `SELFTEST ok hotkeys=<n> tray=<ok|fail>` y
devuelve exit code 0 si registro al menos un atajo y creo el icono.

## Limitaciones

- Solo Windows.
- 4 escritorios, constante de compilacion: no es configurable.
- Los atajos son globales: pueden chocar con otras aplicaciones.
- No usa la API nativa de escritorios de Windows 11 (`IVirtualDesktopManager`).
- No hay instalador, servicio, registro ni auto-update.
- No hay GUI de preferencias: la configuracion es el INI.
- Las ventanas fijadas quedan visibles en todos los escritorios, pero siguen
  siendo una sola ventana: no se duplican.

## Creditos y licencia

- Upstream: [`henkman/virgo`](https://github.com/henkman/virgo) (antes
  `papplampe/virgo`), commit base `598cf8f`.
- MIT License, Copyright (c) 2013 Michael Henke (ver `LICENSE` y `NOTICE`).
- El codigo de `src/virgo.c` se conserva **sin modificar** como referencia del
  port.
- Este repo es un port en Rust: 0 dependencias externas.
