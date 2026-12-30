//! Portable simulation engines built on `sunset-level`.
//! Zero desktop, GPU, window, audio, gamepad, clipboard or HTTP dependencies.
#![forbid(unsafe_code)]

#[cfg(all(test, not(feature = "tracker-send-bench")))]
#[global_allocator]
static TEST_ALLOCATOR: sunset_threads::allocation_probe::Allocator =
    sunset_threads::allocation_probe::Allocator;

#[cfg(test)]
mod rule_replacements;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod test_fixtures;
#[cfg(test)]
mod test_game_dir;
#[cfg(test)]
mod test_log;
#[cfg(test)]
mod worldgen_fluid_tag_tests;

pub use sunset_assets::resource_source;
pub use sunset_assets::zip;
pub use sunset_command as command;
pub use sunset_core::json_nbt;
pub use sunset_game_data::Result;
pub use sunset_game_data::block_entity_nbt;
pub use sunset_game_data::block_entity_types;
pub use sunset_game_data::bossbar;
pub use sunset_game_data::component;
pub use sunset_game_data::fastutil_order;
pub use sunset_game_data::gamerules;
pub use sunset_game_data::lang;
pub use sunset_game_data::nbt_path;
pub use sunset_game_data::scoreboard;
pub use sunset_game_data::snbt;
pub use sunset_game_data::text;
pub use sunset_game_data::top_k;
pub use sunset_items::blocks;
pub use sunset_items::bundle;
pub use sunset_items::cooldowns;
pub use sunset_items::enchant;
pub use sunset_items::flowers;
pub use sunset_items::item_data;
pub use sunset_items::items;
pub use sunset_items::random_sequences;
pub use sunset_server_files as server;
pub use sunset_world::json_folder;
pub use sunset_world::moving_colliders;

// --- lowered level re-exports ---
pub use sunset_level::api_context;
pub use sunset_level::assets;
pub use sunset_level::audio_capture;
pub use sunset_level::bidi;
pub use sunset_level::biome;
pub use sunset_level::block_edit;
pub use sunset_level::block_entities;
pub use sunset_level::block_entity_ticks;
pub use sunset_level::brewing;
pub use sunset_level::camera_math;
pub use sunset_level::carrier_fences;
pub use sunset_level::chunk;
pub use sunset_level::chunk_map;
pub use sunset_level::chunk_streamer;
pub use sunset_level::collisions;
pub use sunset_level::columns;
pub use sunset_level::command_block;
pub use sunset_level::containers;
pub use sunset_level::crash;
pub use sunset_level::datapack;
pub use sunset_level::dyes;
pub use sunset_level::effects;
pub use sunset_level::environment;
pub use sunset_level::fast_hash;
pub use sunset_level::jigsaw_block;
pub use sunset_level::level_loading;
pub use sunset_level::light;
pub use sunset_level::light_border;
pub use sunset_level::lod_data;
pub use sunset_level::logging;
pub use sunset_level::mod_chunk_tickets;
pub use sunset_level::pack_image;
pub use sunset_level::pack_meta;
pub use sunset_level::pack_tags;
pub use sunset_level::par;
pub use sunset_level::particle_options;
#[cfg(target_os = "linux")]
pub use sunset_level::perf_capture;
pub use sunset_level::poi_sections;
pub use sunset_level::potent_sulfur_level;
pub use sunset_level::profile_lookup;
pub use sunset_level::providers;
pub use sunset_level::random_source;
pub use sunset_level::sculk;
pub use sunset_level::section_mask;
pub use sunset_level::shulker_box;
pub use sunset_level::signs_data;
pub use sunset_level::sim_settings;
pub use sunset_level::sound_events;
pub use sunset_level::spans;
pub use sunset_level::structure_block;
pub use sunset_level::test_block;
pub use sunset_level::test_instance_block;
pub use sunset_level::testgen;
pub use sunset_level::tick_mode;
pub use sunset_level::vault;
pub use sunset_level::world;
pub use sunset_level::worldborder;
// --- end lowered level re-exports ---

// --- lowered modules ---
pub mod advancements;
pub mod api_text;
pub mod attack_strength;
pub mod attribute_updates;
pub mod auto_jump;
pub mod banner;
pub mod bed_geometry;
pub mod beehive;
pub mod benchmark;
pub mod block_contact;
pub mod block_entity_item;
pub mod block_pattern;
pub mod block_sounds;
pub mod block_transform;
pub mod breathing;
pub mod cauldron;
pub mod chunk_io;
pub mod clock;
pub mod colliders;
pub mod collision_parts;
pub mod command_storage;
pub mod content_identity;
pub mod control;
pub mod crafting;
pub mod cushion;
pub mod custom_registry_net;
pub mod data_cmd;
pub mod data_map_net;
pub mod datapack_net;
pub mod debugworld;
pub mod dialog;
pub mod enchantment_levels;
pub mod end_gateway;
pub mod entities;
pub mod entity_nbt;
pub mod entity_rules;
pub mod entity_solids;
pub mod falling_block;
pub mod first_person_sim;
pub mod flatgen;
#[cfg(test)]
pub(crate) mod fresh_process;
pub mod furnace;
pub mod gossip;
pub mod health;
pub mod hotbar;
pub mod hunger;
pub mod item_attributes;
pub mod item_damage;
pub mod item_models;
pub mod item_names;
pub mod item_sync;
pub mod lan;
pub mod landing;
pub mod lang_load;
pub mod living_attributes;
pub mod lod_net;
pub mod map_decoration_types;
pub mod menu;
pub mod menu_extra_net;
pub mod merchant;
pub mod mobs;
pub mod mod_content;
pub mod mod_packet_builders;
pub mod modgen;
pub mod motion;
pub mod move_gate;
pub mod native_client_hooks;
pub mod native_stack_hooks;
pub mod neoforge_mob_maps;
pub mod nether_portal;
pub mod offline_name;
pub mod old_world;
pub mod orb_limits;
pub mod parallel;
pub mod patrol;
pub mod perf_net;
pub mod perf_types;
pub mod pick_item;
pub mod portal_sections;
pub mod pose;
pub mod powder_snow;
pub mod pregen;
#[cfg(test)]
#[path = "../../sunset-core/src/prepared_test_root.rs"]
pub(crate) mod prepared_test_root;
pub mod projectiles;
#[cfg(any(test, feature = "test-support"))]
pub mod proof;
pub mod raid;
pub mod random_tick_sections;
pub mod raw_payloads;
pub mod recipe_book;
pub mod save;
pub mod scoreboard_cmd;
pub mod server_perf;
pub mod spear_sim;
pub mod sprint;
pub mod stand_up;
pub mod stations;
pub mod stopwatches;
pub mod store;
pub mod structure_blocks;
#[cfg(any(test, feature = "test-support"))]
pub mod test_resources;
pub mod text_grammar;
pub mod thrown_trident;
pub mod tick_chunk_membership;
pub mod tick_schedule;
pub mod ticket_levels;
pub mod travel_gate;
pub mod turn_changes;
pub mod vanillagen;
pub mod viewed_levels_net;
pub mod world_options;
pub mod world_spawn;
// --- end lowered modules ---
