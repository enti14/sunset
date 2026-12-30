//! The client's input layer, below gameplay and screens: key bindings and their
//! names, toggle keys, mouse settings, the clipboard and window options.
//! sunset-client re-exports each module under its old path (`sunset_client::keybinds`, ...).
#![forbid(unsafe_code)]
pub mod actions;
pub mod clipboard;
pub mod focus_nav;
// Sunset: controllers on Android (the touch layer's keypad, the launcher), which Sunset took out.
pub mod gamepad;
pub mod held;
pub mod input;
pub mod input_mode;
// Sunset: the controllers' radial menu and their feedback, with gamepad.
pub mod input_source;
pub mod interaction_input;
pub use sunset_game_data::key_names;
pub mod keybinds;
pub mod keymapping;
pub mod modifiers;
pub mod mouse;
pub mod radial;
pub mod window;
