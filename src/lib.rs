#[cfg(not(windows))]
compile_error!("HushWatt only runs on Windows 11.");
/// Name of every system object: window class, mutex, folders, registry values. A test build
/// sets HUSHWATT_APP, so it never touches an installed copy.
pub const APP: &str = match option_env!("HUSHWATT_APP") {
    Some(name) => name,
    None => "HushWatt",
};

pub mod autostart;
pub mod canvas;
pub mod engine;
pub mod i18n;
pub mod settings;
pub mod status;
pub mod store;
pub mod view;
pub mod win;
