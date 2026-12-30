use super::{
    Dim, GuestUse, Hit, InteractTarget, Mining, lan::LanHost, lan_crafting::MenuRemoval,
    respawn_anchor::RespawnConfig,
};
use mod_api::{ActionRefused, GameMode, SoundSource};
use sunset_core::{
    geometry::{Aabb, Vec3},
    random::RandomSource,
};
use sunset_gameplay_common::game::lan_actions::GuestCommand;
use sunset_gameplay_common::game::lan_actions::MenuOpen;
use sunset_gameplay_common::game::lan_actions::RECIPE_CHECK_LIMIT;
use sunset_gameplay_common::game::lan_actions::TurnRefused;
use sunset_gameplay_common::game::lan_actions::bundle_inventory_slot;
use sunset_gameplay_common::game::lan_actions::eye_columns;
use sunset_gameplay_common::game::lan_actions::first_spin_target;
use sunset_gameplay_common::game::lan_actions::guest_within_entity_range;
use sunset_gameplay_common::game::lan_actions::reset_use_attack_strength;
use sunset_gameplay_common::game::lan_actions::swing_packet;
use sunset_gameplay_common::game::lan_actions::touching_unloaded_chunk;
use sunset_gameplay_common::game::lan_actions::visible_aim_point;
use sunset_gameplay_common::game::level_sounds_common::LevelSound;
use sunset_protocol::{
    packets::play::{self, Clientbound as C, Serverbound as S},
    text::literal,
};
use sunset_world::entity_move::EntityMoveWorld;
use {
    sunset_items::items::ItemStack, sunset_level::containers::BlockEntity,
    sunset_sim::first_person_sim::Hand, sunset_sim::first_person_sim::SwingAnimation,
    sunset_sim::lan::guest::SPECTATOR, sunset_sim::lan::hub::TickCtx,
    sunset_sim::lan::menu::Rules, sunset_sim::lan::menu::Slots, sunset_sim::motion::MotionEvent,
    sunset_sim::motion::MotionWorld, sunset_sim::motion::PlayerMotion,
    sunset_sim::pose::Dimensions,
};

#[path = "attack_checks_server.rs"]
pub(in crate::game) mod attack_checks;

#[path = "commands_server.rs"]
pub(in crate::game) mod commands;

#[path = "death_state_server.rs"]
pub(in crate::game) mod death_state;

#[path = "effects_server.rs"]
pub(in crate::game) mod effects;

#[path = "guest_body_server.rs"]
pub(in crate::game) mod guest_body;

#[path = "hub_click_server.rs"]
pub(in crate::game) mod hub_click;

#[path = "interaction_server.rs"]
pub(in crate::game) mod interaction;

#[path = "menus_server.rs"]
pub(in crate::game) mod menus;
#[path = "menus.rs"]
pub(in crate::game) mod menus_host;

#[path = "mining_server.rs"]
pub(in crate::game) mod mining;
#[path = "mining.rs"]
pub(in crate::game) mod mining_host;

#[path = "movement_server.rs"]
pub(in crate::game) mod movement;

#[path = "packets_server.rs"]
pub(in crate::game) mod packets;

#[path = "pickups_server.rs"]
pub(in crate::game) mod pickups;

#[path = "respawn_server.rs"]
pub(in crate::game) mod respawn;
#[path = "respawn.rs"]
pub(in crate::game) mod respawn_host;

#[path = "sleep_server.rs"]
pub(in crate::game) mod sleep;

#[path = "tick_server.rs"]
pub mod tick;

#[path = "combat_view.rs"]
pub(in crate::game) mod combat_view;

#[path = "ender_open.rs"]
pub(in crate::game) mod ender_open;

#[path = "turns.rs"]
pub mod turn_state;
#[path = "turns_server.rs"]
pub(in crate::game) mod turns;
pub(in crate::game) use interaction::Struck;
pub(in crate::game) use turn_state::CombatPlayer;

include!("shared_server.rs");
