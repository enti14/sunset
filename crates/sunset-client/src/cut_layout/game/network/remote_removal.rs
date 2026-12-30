#![cfg(test)]
#[cfg(test)]
mod tests {
    fn vehicle_wire(
        game: &sunset_client_gameplay::game::ClientGame<'_>,
        rider: i32,
    ) -> Option<i32> {
        let vehicle = game
            .client
            .replica_store
            .view()
            .riding()
            .vehicle_of(sunset_sim::store::occupant::ClientOccupant(
                game.client.replicas.key_by_wire_i32(rider)?,
            ))?
            .key();
        Some(game.client.replicas.wire_of_key(vehicle)?.wire())
    }

    fn wire_ids<T>(
        game: &sunset_client_gameplay::game::ClientGame<'_>,
        column: impl Iterator<Item = (sunset_sim::store::key::EntityKey, T)>,
    ) -> Vec<u32> {
        column
            .filter_map(|(key, _)| game.client.replicas.wire_of_key(key))
            .map(|wire| wire.get())
            .collect()
    }

    #[test]
    #[ignore = "daily"]
    fn remove_entities_detaches_only_removed_vehicles() {
        use sunset_protocol::packets::play::{self, Clientbound as C};
        use {
            crate::game::load_resources, crate::settings::Settings,
            sunset_client_lib::audio::Audio, sunset_gameplay_common::game::Options,
            sunset_gameplay_common::game::Progress,
            sunset_gameplay_common::game::execution_role::ExecutionRole,
        };
        let root = std::path::PathBuf::from(std::env::var_os("SUNSET_TEST_RESOURCES").unwrap());
        let settings = Settings::default();
        let loaded = load_resources(
            sunset_assets::resource_source::ResourceRoot::directory(root.clone()),
            Vec::new(),
            None,
            &root,
            &settings,
            std::time::Instant::now(),
            false,
            sunset_gameplay_common::game::execution_role::ExecutionRole::Client,
            &Progress::new(),
            &mut |_, _| unreachable!(),
        )
        .unwrap();
        let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
        options.resources = root.clone();
        options.execution_role = ExecutionRole::Client;
        let mut game = sunset_client_gameplay::game::ClientGame::new(
            &loaded.resources,
            loaded.client_res.unwrap(),
            loaded.pack,
            loaded.client_pack.unwrap(),
            loaded.gui.unwrap(),
            options,
            settings,
            Audio::silent(&sunset_assets::resource_source::ResourceSource::directory(
                root.clone(),
            )),
            None,
            sunset_gameplay::game::server_side::integrated::serve,
            sunset_gameplay::game::server_side::integrated::run_component_harness_on_server,
            crate::game::session_verifier(),
            crate::game::profile_resolver,
        )
        .unwrap();
        let (client, _server) = sunset_protocol::connection::Pipe::pair();
        game.with_here(|game, lp| {
            game.connect_local(lp, client, "PassengerRemovalTest")
                .unwrap();
            for (id, name) in [
                (40, "minecart"),
                (41, "minecart"),
                (42, "armor_stand"),
                (43, "zombie"),
                (44, "falling_block"),
                (45, "falling_block"),
                (46, "falling_block"),
            ] {
                let kind = game
                    .client
                    .remote
                    .as_ref()
                    .unwrap()
                    .builtin
                    .get("minecraft:entity_type")
                    .unwrap()
                    .id(&format!("minecraft:{name}"))
                    .unwrap();
                game.handle_packet(
                    lp,
                    C::AddEntity(play::AddEntity {
                        id,
                        uuid: id as u128,
                        kind,
                        position: [0.0, 64.0, 0.0],
                        velocity: [0.0; 3],
                        pitch: 0,
                        yaw: 0,
                        head_yaw: 0,
                        data: 0,
                    }),
                )
                .unwrap();
            }
            game.remote_set_passengers(lp, 40, vec![42]);
            game.remote_set_passengers(lp, 41, vec![43]);
            assert_eq!(vehicle_wire(game, 42), Some(40));
            assert_eq!(vehicle_wire(game, 43), Some(41));
            game.handle_packet(
                lp,
                C::RemoveEntities(play::RemoveEntities {
                    ids: vec![44, 40, 46],
                }),
            )
            .unwrap();
            assert_eq!(vehicle_wire(game, 42), None);
            assert_eq!(vehicle_wire(game, 43), Some(41));
            assert!(vehicle_wire(game, 43).is_some());
            assert_eq!(wire_ids(game, lp.common.lv.bodies.falling.iter()), [45]);
        });
    }

    #[test]
    #[ignore = "daily"]
    fn add_entity_replaces_falling_block_without_removing_other_ids() {
        use sunset_protocol::packets::play::{self, Clientbound as C};
        use {
            crate::game::load_resources, crate::settings::Settings,
            sunset_client_lib::audio::Audio, sunset_gameplay_common::game::Options,
            sunset_gameplay_common::game::Progress,
            sunset_gameplay_common::game::execution_role::ExecutionRole,
        };

        let root = std::path::PathBuf::from(std::env::var_os("SUNSET_TEST_RESOURCES").unwrap());
        let settings = Settings::default();
        let loaded = load_resources(
            sunset_assets::resource_source::ResourceRoot::directory(root.clone()),
            Vec::new(),
            None,
            &root,
            &settings,
            std::time::Instant::now(),
            false,
            ExecutionRole::Client,
            &Progress::new(),
            &mut |_, _| unreachable!(),
        )
        .unwrap();
        let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
        options.resources = root.clone();
        options.execution_role = ExecutionRole::Client;
        let mut game = sunset_client_gameplay::game::ClientGame::new(
            &loaded.resources,
            loaded.client_res.unwrap(),
            loaded.pack,
            loaded.client_pack.unwrap(),
            loaded.gui.unwrap(),
            options,
            settings,
            Audio::silent(&sunset_assets::resource_source::ResourceSource::directory(
                root.clone(),
            )),
            None,
            sunset_gameplay::game::server_side::integrated::serve,
            sunset_gameplay::game::server_side::integrated::run_component_harness_on_server,
            crate::game::session_verifier(),
            crate::game::profile_resolver,
        )
        .unwrap();
        let (client, _server) = sunset_protocol::connection::Pipe::pair();
        game.with_here(|game, lp| {
            game.connect_local(lp, client, "SpawnTest").unwrap();
            let kind = game
                .client
                .remote
                .as_ref()
                .unwrap()
                .builtin
                .get("minecraft:entity_type")
                .unwrap()
                .id("minecraft:falling_block")
                .unwrap();
            for (id, position) in [
                (40, [1.0, 64.0, 2.0]),
                (41, [3.0, 65.0, 4.0]),
                (40, [5.0, 66.0, 6.0]),
                (42, [7.0, 67.0, 8.0]),
            ] {
                game.handle_packet(
                    lp,
                    C::AddEntity(play::AddEntity {
                        id,
                        uuid: id as u128,
                        kind,
                        position,
                        velocity: [0.0, -0.1, 0.0],
                        pitch: 0,
                        yaw: 0,
                        head_yaw: 0,
                        data: 0,
                    }),
                )
                .unwrap();
                assert_eq!(
                    wire_ids(game, lp.common.lv.bodies.falling.iter())
                        .iter()
                        .filter(|&&wire| wire == id as u32)
                        .count(),
                    1
                );
                let key = game.client.replicas.key_by_wire_i32(id).unwrap();
                assert!(lp.common.lv.bodies.falling.contains(key));
                let view = game.client.replica_store.view();
                let base = view.base(key).unwrap();
                assert_eq!(
                    [base.position().x, base.position().y, base.position().z],
                    position
                );
                assert_eq!(base.velocity.y, -0.1);
            }
            let view = game.client.replica_store.view();
            let blocks: Vec<_> = lp
                .common
                .lv
                .bodies
                .falling
                .iter()
                .map(|(key, _)| {
                    let base = view.base(key).unwrap();
                    (
                        base.id.get(),
                        [base.position().x, base.position().y, base.position().z],
                    )
                })
                .collect();
            assert_eq!(
                blocks,
                [
                    (41, [3.0, 65.0, 4.0]),
                    (40, [5.0, 66.0, 6.0]),
                    (42, [7.0, 67.0, 8.0]),
                ]
            );
        });
    }

    #[test]
    #[ignore = "daily"]
    fn remove_entities_filters_mixed_entity_lists() {
        use sunset_protocol::packets::play::{self, Clientbound as C};
        use {
            crate::game::load_resources, crate::settings::Settings,
            sunset_client_lib::audio::Audio, sunset_gameplay_common::game::Options,
            sunset_gameplay_common::game::Progress,
            sunset_gameplay_common::game::execution_role::ExecutionRole,
        };

        let root = std::path::PathBuf::from(std::env::var_os("SUNSET_TEST_RESOURCES").unwrap());
        let settings = Settings::default();
        let loaded = load_resources(
            sunset_assets::resource_source::ResourceRoot::directory(root.clone()),
            Vec::new(),
            None,
            &root,
            &settings,
            std::time::Instant::now(),
            false,
            sunset_gameplay_common::game::execution_role::ExecutionRole::Client,
            &Progress::new(),
            &mut |_, _| unreachable!(),
        )
        .unwrap();
        let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
        options.resources = root.clone();
        options.execution_role = ExecutionRole::Client;
        let mut game = sunset_client_gameplay::game::ClientGame::new(
            &loaded.resources,
            loaded.client_res.unwrap(),
            loaded.pack,
            loaded.client_pack.unwrap(),
            loaded.gui.unwrap(),
            options,
            settings,
            Audio::silent(&sunset_assets::resource_source::ResourceSource::directory(
                root.clone(),
            )),
            None,
            sunset_gameplay::game::server_side::integrated::serve,
            sunset_gameplay::game::server_side::integrated::run_component_harness_on_server,
            crate::game::session_verifier(),
            crate::game::profile_resolver,
        )
        .unwrap();
        let (client, _server) = sunset_protocol::connection::Pipe::pair();
        game.with_here(|game, lp| {
            game.connect_local(lp, client, "RemovalTest").unwrap();
            for (id, kind) in [
                (40, "minecraft:falling_block"),
                (41, "minecraft:falling_block"),
                (42, "minecraft:falling_block"),
                (43, "minecraft:tnt"),
                (44, "minecraft:tnt"),
                (45, "minecraft:experience_orb"),
                (46, "minecraft:experience_orb"),
                (47, "minecraft:zombie"),
                (48, "minecraft:zombie"),
            ] {
                if matches!(kind, "minecraft:falling_block" | "minecraft:tnt") {
                    assert!(game.spawn_remote_projectile(
                        lp,
                        kind,
                        &sunset_protocol::packets::play::AddEntity {
                            id,
                            uuid: id as u128,
                            kind: 0,
                            position: [0.0, 64.0, 0.0],
                            velocity: [0.0; 3],
                            pitch: 0,
                            yaw: 0,
                            head_yaw: 0,
                            data: 0,
                        },
                        (0.0, 0.0),
                    ));
                } else {
                    game.spawn_entity(lp, id, kind, [0.0, 64.0, 0.0], [0.0; 3]);
                }
            }
            for id in [49, 50] {
                let at = sunset_core::geometry::Vec3::new(0.0, 64.0, 0.0);
                let item = sunset_sim::entities::ItemEntity::new(
                    sunset_items::items::ItemStack::new("minecraft:sand", 1),
                    at,
                    0.0,
                );
                let bounds = item.bounds_at(at);
                let key = game.admit_object_replica(
                    lp,
                    id,
                    mod_api::__private::entity_types::ITEM,
                    at,
                    [0.0, 0.0],
                    bounds,
                );
                lp.common.lv.bodies.items.insert(key, item);
                game.client
                    .replicas
                    .finish_placement(
                        key,
                        sunset_client_gameplay::game::client_side::replicas::ReplicaColumn::Body(
                            sunset_sim::store::family::Family::Item,
                        ),
                    )
                    .unwrap();
            }
            game.handle_packet(
                lp,
                C::RemoveEntities(play::RemoveEntities {
                    ids: vec![40, 42, 43, 45, 47, 49],
                }),
            )
            .unwrap();
            assert_eq!(wire_ids(game, lp.common.lv.bodies.falling.iter()), [41]);
            assert_eq!(wire_ids(game, lp.common.lv.bodies.tnts.iter()), [44]);
            assert_eq!(wire_ids(game, lp.common.lv.bodies.orbs.iter()), [46]);
            assert_eq!(wire_ids(game, lp.common.lv.bodies.mobs.iter()), [48]);
            assert_eq!(wire_ids(game, lp.common.lv.bodies.items.iter()), [50]);
        });
    }
}
