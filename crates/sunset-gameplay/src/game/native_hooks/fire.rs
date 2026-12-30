use mod_api::game::{PhantomSpawnResult, SleepProblem};
use mod_api::{
    ActiveEffect, BlockEntityRef, BlockFace, ChunkRef, ClockAdjustment, EffectKey,
    EnchantmentEffects, EntityRef, ExperienceOrbRef, ExplosionStart, GameMode, GameTests,
    Identifier, ItemEntityRef, ItemFished, LevelRef, LifecycleContext, LivingRef, LootDrops,
    ModBlockEntity, PathComputationType, PermissionLevel, Placement, PlayerRef, ServerTickPhase,
    TriState,
};
use sunset_core::{
    dimension::Dimension as LevelDimension, geometry::Direction, nbt::Tag, position::BlockPos,
};
use sunset_game_data::{gamerules::Value as GameRuleValue, suggestion::Suggestion, text::Text};
use sunset_gameplay_common::game::item_snapshot::ItemSnapshotGameExt1 as _;
use sunset_items::items::ItemStack;
use sunset_level::{biome::SpawnEntry, particle_options::ParticleOptions};
use sunset_sim::{first_person_sim::Hand, health::HurtSource};
use sunset_world::registry::BlockStateId;

include!(concat!(env!("OUT_DIR"), "/mod_api_fire_generated.rs"));
