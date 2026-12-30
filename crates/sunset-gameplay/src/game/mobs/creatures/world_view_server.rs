use super::*;
use mod_api::{BlockEntityRef, Compound};
use sunset_gameplay_common::game::creatures::world_view::*;
use sunset_gameplay_common::game::side_ops::{
    modapi_modding::ModapiModdingSideGameExt as _, world::WorldSideGameExt as _,
};
use sunset_items::items::Items;
use sunset_level::world::World;
use sunset_sim::mobs::MobRides;
use sunset_sim::motion::SideLevel;
use sunset_world::registry::BlockRegistry;

/// The game's own side, for a tick that only reads it: each query builds the borrowed tables.
impl SideLevel for crate::game::server_side::ServerAtRef<'_, '_> {
    fn is_raining_at(&self, world: &World, pos: BlockPos) -> bool {
        sunset_gameplay_common::game_side!(self.lp; self.g, self.g.side_game_side_meta(&self.lp.common, &self.lp.pl))
            .is_raining_at(world, pos)
    }

    fn enabled_features(&self) -> &std::sync::Arc<[String]> {
        sunset_gameplay_common::game_side!(self.lp; self.g, self.g.side_game_side_meta(&self.lp.common, &self.lp.pl)).features
    }

    fn tag_items(&self) -> Option<&Items> {
        sunset_gameplay_common::game_side!(self.lp; self.g, self.g.side_game_side_meta(&self.lp.common, &self.lp.pl)).tag_items
    }

    fn player_equipment(&self) -> sunset_sim::health::PlayerEquipment<'_> {
        sunset_gameplay_common::acting_equipment!(self.lp.common.pl)
    }

    fn living_target_alive(&self, id: u32) -> bool {
        self.g.side_living_target_alive(self.lp, id)
    }

    fn hit_reads(&self) -> Option<sunset_sim::health::HitReads<'_>> {
        crate::game::entity_server::hit_reads_of!(self.lp; self.g)
    }

    fn damage_types(&self) -> &sunset_world::damage_source::Catalog {
        &self.g.common.health_resources.damage
    }

    fn block_entity(&self, world: &World, pos: BlockPos) -> Option<BlockEntityRef> {
        sunset_gameplay_common::game_side!(self.lp; self.g, self.g.side_game_side_meta(&self.lp.common, &self.lp.pl))
            .block_entity(world, pos)
    }

    fn block_entity_data(
        &self,
        world: &World,
        registry: &BlockRegistry,
        entity: BlockEntityRef,
    ) -> Option<Compound> {
        sunset_gameplay_common::game_side!(self.lp; self.g, self.g.side_game_side_meta(&self.lp.common, &self.lp.pl))
            .block_entity_data(world, registry, entity)
    }

    fn world_epoch(&self) -> Option<mod_api::WorldEpoch> {
        self.g.common.native_lifecycle.epoch()
    }

    fn block_states(&self) -> Option<mod_api::BlockStates<'_>> {
        Some(mod_api::BlockStates::of(self))
    }
}

impl sunset_sim::mobs::ArmorStandRows for crate::game::server_side::ServerAtRef<'_, '_> {
    fn armor_stand(
        &self,
        id: u32,
    ) -> Option<(
        &sunset_sim::entities::ArmorStand,
        &sunset_sim::store::base::EntityBase,
    )> {
        let lv = &self.lp.common.lv;
        let sunset_sim::store::occupant::ServerOccupant::Entity(key) =
            lv.store.by_id(mod_api::EntityId::new(id)?)?
        else {
            return None;
        };
        Some((lv.bodies.armor_stands.get(key)?, lv.store.base(key)?))
    }
}

/// The server owns entity UUIDs: a live entity's stored UUID, else one saved for its ID.
impl sunset_sim::mobs::WhoLookup for crate::game::server_side::ServerAtRef<'_, '_> {
    fn who_by_uuid(&self, uuid: [i32; 4]) -> Option<sunset_sim::mobs::Who> {
        self.g.resolve_who_by_uuid(self.lp, uuid)
    }

    fn mob_uuid(&self, id: u32) -> Option<[i32; 4]> {
        let lv = &self.lp.common.lv;
        mod_api::EntityId::new(id)
            .and_then(|eid| lv.store.by_id(eid))
            .and_then(|occupant| occupant.entity_key())
            .and_then(|key| lv.store.base(key))
            .map(|base| base.uuid)
    }
}

/// The level's riding graph for a mob world that outlives any one `ServerMobRides`.
impl MobRides for crate::game::server_side::ServerAtRef<'_, '_> {
    fn vehicle(&self, id: u32) -> Option<u32> {
        self.g.mob_rides(self.lp).vehicle(id)
    }

    fn first_passenger(&self, id: u32) -> Option<u32> {
        self.g.mob_rides(self.lp).first_passenger(id)
    }

    fn passenger_count(&self, id: u32) -> usize {
        self.g.mob_rides(self.lp).passenger_count(id)
    }
}

impl<'a, 'g> crate::game::server_side::ServerAtRef<'a, 'g> {
    pub fn mob_world_base<'s>(&'s self, others: &'s [Seen]) -> MobWorld<'s>
    where
        'a: 's,
    {
        let (g, lp) = (self.g, self.lp);
        lp.common.lv.world.enable_path_type_cache();
        let authoritative = g.native_authoritative();
        let hooks = g.common.creatures.mob_hook_mask();
        g.mob_world_base_with(
            lp,
            others,
            MobWorldSideParams {
                side: self,
                variant_tables: Some(g.world_variants()),
                trading_players: Some(self),
                player: g.player_view(lp),
                player_identity: g.player_identity(lp),
                leash_boats: &g.server.leash_boats,
                teams: self.teams_view(),
                armor_stands: Some(self),
                rides: self,
                lid_openers: &lp.lv.lid_openers,
                mod_effects: Some(self),
                mob_hooks: (authoritative && hooks.mob_hooks())
                    .then_some(self as &dyn sunset_sim::mobs::MobHooks),
                goal_host: (authoritative && hooks.goal_host())
                    .then_some(self as &dyn sunset_sim::mobs::part_goals::GoalHost),
                asks_animal_tame: hooks.animal_tame(),
                asks_living_destroy_block: hooks.living_destroy_block(),
                asks_baby_spawn: hooks.baby_spawn(),
                // Server owns entity UUIDs so warden away suspects resolve here.
                who_lookup: Some(self),
                // First player in the level: a server has no player of its own.
                difficulty: g.common.local_difficulty(
                    &lp.common,
                    g.level_players_iter(lp)
                        .next()
                        .map_or([0.0; 3], |p| [p.position.x, p.position.y, p.position.z]),
                ),
            },
        )
    }
}
