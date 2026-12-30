use super::piglins::piglin_key;
use sunset_gameplay::game::native_entity_refs::tests::with_game;
use sunset_items::items::ItemStack;
use sunset_sim::mobs::finalize::{OFFHAND, item_stack};
use sunset_world::loot::{bind::GenerationSources, kinds::RegistryKind};
use sunset_world::rows::{RegistryRows, RowRegistry};

/// Rows of the live catalog's own registries, for binding the tables the test loads.
struct CatalogSources {
    rows: [std::collections::HashMap<String, u32>; 4],
    block_tags: std::collections::HashSet<String>,
}

impl CatalogSources {
    fn of(items: &sunset_items::items::Items) -> Self {
        let ordered = |ids: Vec<&str>| {
            ids.into_iter()
                .enumerate()
                .map(|(row, id)| (id.to_owned(), row as u32))
                .collect::<std::collections::HashMap<_, _>>()
        };
        let mut blocks: Vec<&str> = items.block_items.keys().map(String::as_str).collect();
        blocks.sort_unstable();
        let mut damage: Vec<&str> = items
            .damage_type_tag_order
            .values()
            .flatten()
            .map(String::as_str)
            .collect();
        damage.sort_unstable();
        damage.dedup();
        let entities = items.entity_type_tags.registry_source();
        let rows = [
            ordered(
                entities
                    .ids
                    .iter()
                    .map(sunset_core::identifier::Identifier::as_str)
                    .collect(),
            ),
            ordered(damage),
            ordered(blocks),
            ordered(items.registry_order.iter().map(|id| &**id).collect()),
        ];
        Self {
            rows,
            block_tags: items.block_tags.keys().cloned().collect(),
        }
    }
}

impl RegistryRows for CatalogSources {
    fn row(&self, registry: RowRegistry, id: &sunset_core::identifier::Identifier) -> Option<u32> {
        self.rows
            .get(usize::from(registry.0))?
            .get(id.as_str())
            .copied()
    }

    fn has_tag(&self, _: RowRegistry, _: &sunset_core::identifier::Identifier, _: u32) -> bool {
        false
    }
}

impl GenerationSources for CatalogSources {
    fn rows(&self) -> &dyn RegistryRows {
        self
    }

    fn has_entry(&self, _: RegistryKind, _: &sunset_core::identifier::Identifier) -> bool {
        true
    }

    fn has_tag(&self, _: RegistryKind, _: &sunset_core::identifier::Identifier) -> bool {
        true
    }

    fn has_row_tag(
        &self,
        registry: RowRegistry,
        tag: &sunset_core::identifier::Identifier,
    ) -> bool {
        registry == RowRegistry::BLOCK && self.block_tags.contains(tag.as_str())
    }

    fn has_param_set(&self, _: &sunset_core::identifier::Identifier) -> bool {
        false
    }

    fn registered(&self) -> Option<&dyn sunset_world::loot::bind::LootRegistry> {
        None
    }
}

fn stack(sword: bool) -> ItemStack {
    sunset_items::item_data::parse_stack(if sword {
        r#"{id:"minecraft:golden_sword",count:1,components:{"minecraft:custom_name":"Blade","minecraft:enchantments":{"minecraft:sharpness":3}}}"#
    } else {
        r#"{id:"minecraft:gold_ingot",count:1,components:{"minecraft:custom_name":"Tribute"}}"#
    }).unwrap().unwrap()
}

#[test]
#[ignore = "daily"]
fn piglin_admire_preserves_components_on_death_and_finish() {
    mod_platform::testing::with_mods(Vec::new().into(), || {
        with_game(|g| {
            g.with_turn(|g, lp| {
                g.build_registries();
                let sources = CatalogSources::of(g.res.items());
                let loot = sunset_world::loot::LootData::load(
                    &g.options.resources,
                    &Default::default(),
                    g.res.item_defaults(),
                    |_| {},
                    &sources,
                )
                .unwrap();
                g.server.server_loot.0.set(Some(std::sync::Arc::new(loot)));
                g.set_allow_commands(true);
                lp.common.lv.world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(sunset_level::chunk::Chunk::empty(0, 0)),
                );
                for sword in [true, false] {
                    sunset_gameplay::game::server_side::creatures_server::projectile_targets_tests::clear_entities(g, lp);
                    assert!(g.run_command(
                        lp,
                        "summon minecraft:piglin 0 100 0 {IsImmuneToZombification:1b}"
                    ));
                    let key = piglin_key(lp).unwrap();
                    lp.common
                        .lv
                        .bodies
                        .mobs
                        .get_mut(key)
                        .unwrap()
                        .extra
                        .set_main_hand(None);
                    lp.common.lv.bodies.mobs.get_mut(key).unwrap().extra.age = 0;
                    let expected = stack(sword);
                    if sword {
                        lp.common.lv.bodies.mark_ticked(key, lp.lv.tick_pass);
                        g.spawn_item(lp, expected.clone(), [0.0, 100.0, 0.0], [0.0; 3], 0);
                        g.piglin_pickups(lp);
                    } else {
                        assert!(g.give_piglin(lp, key, &expected));
                    }
                    let held =
                        item_stack(lp.common.lv.bodies.mobs.get(key).unwrap(), OFFHAND).unwrap();
                    assert!(held.same_item_same_components(&expected));
                    assert_eq!(held.count, 1);
                    let corpse = lp.common.lv.bodies.mobs.get(key).unwrap().clone();
                    let corpse_base = *lp.common.lv.store.base(key).unwrap();
                    let corpse_synced = sunset_sim::mobs::MobSyncedWork::lend(
                        &corpse_base,
                        lp.common.lv.store.cold(key).unwrap(),
                        lp.common.lv.store.body(key).unwrap(),
                    )
                    .unwrap();
                    g.mob_die(lp, &corpse, &corpse_base, corpse_synced.read());
                    assert!(lp.common.lv.bodies.items.iter().any(|(_, d)| {
                        d.stack.count == 1 && d.stack.same_item_same_components(&expected)
                    }));
                    if sword {
                        let id = lp.common.lv.store.base(key).unwrap().id.get();
                        g.finish_admiring(lp, id);
                        let kept =
                            item_stack(lp.common.lv.bodies.mobs.get(key).unwrap(), 0).unwrap();
                        assert!(kept.same_item_same_components(&expected));
                        assert_eq!(kept.count, 1);
                    }
                }
            })
        })
    });
}

#[test]
#[ignore = "daily"]
fn piglin_admire_hit_keeps_baby_gold_and_cancels_adult_barter() {
    mod_platform::testing::with_mods(Vec::new().into(), || {
        with_game(|g| {
            g.with_turn(|g, lp| {
                g.build_registries();
                let sources = CatalogSources::of(g.res.items());
                let loot = sunset_world::loot::LootData::load(
                    &g.options.resources,
                    &Default::default(),
                    g.res.item_defaults(),
                    |_| {},
                    &sources,
                )
                .unwrap();
                g.server.server_loot.0.set(Some(std::sync::Arc::new(loot)));
                g.set_allow_commands(true);
                lp.common.lv.world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(sunset_level::chunk::Chunk::empty(0, 0)),
                );
                for baby in [true, false] {
                    sunset_gameplay::game::server_side::creatures_server::projectile_targets_tests::clear_entities(g, lp);
                    assert!(g.run_command(
                        lp,
                        "summon minecraft:piglin 0 100 0 {IsImmuneToZombification:1b}"
                    ));
                    let key = piglin_key(lp).unwrap();
                    lp.common.lv.bodies.mobs.get_mut(key).unwrap().extra.age =
                        if baby { -24000 } else { 0 };
                    lp.common
                        .lv
                        .bodies
                        .mobs
                        .get_mut(key)
                        .unwrap()
                        .extra
                        .set_main_hand(None);
                    lp.common.lv.bodies.mark_ticked(key, lp.lv.tick_pass);
                    g.spawn_item(
                        lp,
                        ItemStack::new("minecraft:gold_ingot", 1),
                        [0.0, 100.0, 0.0],
                        [0.0; 3],
                        0,
                    );
                    g.piglin_pickups(lp);
                    assert!(
                        item_stack(lp.common.lv.bodies.mobs.get(key).unwrap(), OFFHAND).is_some()
                    );
                    let mut base = *lp.common.lv.store.base(key).unwrap();
                    let damage_tags = sunset_entity_data::damage::test_generation(&[]);
                    let synced = sunset_sim::mobs::mob_synced_ref(&lp.common.lv.store, key).unwrap();
                    sunset_sim::mobs::ai::after_hurt(
                        lp.common.lv.bodies.mobs.get_mut(key).unwrap(),
                        &mut base,
                        synced,
                        &sunset_sim::mobs::EmptyRides,
                        &sunset_sim::mobs::Damage::player([1.0, 100.0, 0.0]),
                        &damage_tags,
                    );
                    let events =
                        std::mem::take(&mut lp.common.lv.bodies.mobs.get_mut(key).unwrap().outbox);
                    g.handle_mob_events(lp, events).unwrap();
                    assert!(
                        item_stack(lp.common.lv.bodies.mobs.get(key).unwrap(), OFFHAND).is_none()
                    );
                    assert_eq!(
                        lp.common
                            .lv
                            .bodies
                            .mobs
                            .get(key)
                            .unwrap()
                            .extra
                            .main_hand_id(),
                        baby.then_some("minecraft:gold_ingot")
                    );
                    assert!(lp.common.lv.bodies.items.iter().len() == 0);
                }
            })
        })
    });
}

use sunset_gameplay_common::game::chat_common::ChatCommonGameExt1 as _;

use sunset_gameplay_common::game::creatures::ModGameExt1 as _;
