#[cfg(feature = "client")]
pub use sunset_client_gameplay::game::{
    BlockEntityDraw, MobRender, PlayerRender, native_block_entity_draw, native_client_services,
};
pub use sunset_gameplay::game::HotPathsMods;
pub use sunset_gameplay::game::hot_paths_next_block_entity;
pub use sunset_gameplay::game::note_hot_paths_listener_call;
pub use sunset_gameplay::game::server_side::dedicated;
pub use sunset_gameplay_common::game::*;
// Sunset: the native mod builds' start and refusals (sunset-android, entry.rs).
#[cfg(target_os = "android")]
pub use sunset_client_gameplay::game::client_side::{
    native_libs_at_start, native_libs_refused, native_libs_set_aside, native_mods_failing,
    turn_off_native_mods,
};
