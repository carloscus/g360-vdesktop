pub mod actions;
pub mod app;
pub mod autostart;
pub mod config;
pub mod desktops;
pub mod ffi;
pub mod hotkeys;
pub mod instance;
pub mod tray;
pub mod windows;

pub const NUM_DESKTOPS: usize = 4; // baseline src/virgo.c:21 - no configurable
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
