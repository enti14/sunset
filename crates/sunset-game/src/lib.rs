//! The game as the platform runs it, for an executable to start (docs/layers.md, "How a Sunset
//! crate plugs in"). The official executable (`sunset-official`, Sunset layer) registers its
//! hooks (`sunset_platform::hooks`) and then calls [`main`]; it never names an engine crate.
//!
//! An executable built on it:
//!
//! ```ignore
//! static GAME_IDENTITY: [u8; sunset_game::GAME_IDENTITY.len()] = sunset_game::GAME_IDENTITY;
//!
//! fn main() {
//!     std::hint::black_box(&GAME_IDENTITY);
//!     my_crate::register();
//!     sunset_game::main();
//! }
//! ```
//!
//! The platform's own parts register here, in [`main`], as they leave the engine (layer plan M6).
#![forbid(unsafe_code)]

pub use sunset_mod_host::BuiltInMod;

/// Identifies an executable as the game for launcher imports, without an API version or build id.
pub const GAME_IDENTITY: [u8; sunset_mod_package::game_identity::MARK.len()] =
    sunset_mod_package::game_identity::MARK;

/// Runs the game with the hooks registered so far, and returns when it ends. Register hooks
/// (`sunset_platform::hooks::register`) before calling it.
pub fn main() {
    main_with(&[]);
}

/// Runs the game with the hooks registered so far and statically linked built-in mods.
pub fn main_with(builtins: &[BuiltInMod]) {
    let startup = sunset_client::entry::prepare();
    std::hint::black_box(&sunset_mod_package::holder::CAPABILITY);
    sunset_mod_host::main_with(Vec::new(), &[], builtins, startup);
}
