//! Sunset's text in this crate's tests. The game's entry installs every crate's lang files
//! (`sunset_hooks::lang`, crates/sunset-client/src/entry.rs) before a language loads, Sunset's
//! (crates/sunset-app-platform) among them; a test that reads Sunset's screens with Sunset's rows
//! on them installs Sunset's files the same way first.
use std::sync::OnceLock;

/// Sunset's lang files, installed as the game installs them. Only the first install counts, so
/// every test of the process reads the same tables.
pub(crate) fn install() {
    static FILES: OnceLock<[&'static [(&'static str, &'static str)]; 1]> = OnceLock::new();
    crate::lang::install_crate_files(FILES.get_or_init(|| [sunset_app_platform::LANG]));
}
