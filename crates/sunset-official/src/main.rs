//! The official game executable (docs/layers.md, "How a Sunset crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; sunset_game::GAME_IDENTITY.len()] = sunset_game::GAME_IDENTITY;

fn main() {
    std::hint::black_box(&GAME_IDENTITY);
    sunset_official::register();
    sunset_game::main_with(sunset_official::BUILTINS);
}
