#![cfg(test)]
#[cfg(feature = "client")]
#[cfg(test)]
pub(crate) mod tests {
    use sunset_items::items::ItemStack;
    use sunset_sim::first_person_sim::Hand;
    use {
        crate::game::load_resources, crate::settings::Settings, sunset_client_lib::audio::Audio,
        sunset_gameplay_common::game::Hit, sunset_gameplay_common::game::Options,
        sunset_gameplay_common::game::Progress,
        sunset_gameplay_common::game::execution_role::ExecutionRole,
    };

    #[test]
    #[ignore = "daily"]
    fn remote_item_use_tnt_predicts_success_without_consumption_or_sound() {
        let root = std::env::var_os("SUNSET_TEST_RESOURCES")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                let candidate = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.local/sunset-client")
                    .join(sunset_core::VANILLA_VERSION);
                if candidate.exists() {
                    Some(candidate)
                } else {
                    let main_candidate = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../../sunset/.local/sunset-client")
                        .join(sunset_core::VANILLA_VERSION);
                    main_candidate.exists().then_some(main_candidate)
                }
            })
            .expect("needs prepared resources in SUNSET_TEST_RESOURCES");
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
            game.connect_local(lp, client, "RemoteItemUseTest").unwrap();
            let tnt_state = game
                .pack
                .assets
                .registry
                .default_state("minecraft:tnt")
                .unwrap();
            let pos = [0, 64, 0];
            let mut chunk = sunset_level::chunk::Chunk::empty(0, 0);
            chunk.set(0, 64, 0, tnt_state.0);
            lp.common
                .lv
                .world
                .chunks
                .insert((0, 0), std::sync::Arc::new(chunk));
            lp.common.pl.creative = false;

            let hit = Hit {
                pos,
                face: [0, 1, 0],
                point: [0.5, 65.0, 0.5],
                inside: false,
            };

            // Fire charge on TNT: returns true, leaves consumption and sound to server.
            let fire_charge = ItemStack::new("minecraft:fire_charge", 1);
            lp.common.pl.inventory[0] = Some(fire_charge.clone());
            lp.common.pl.selected = 0;
            game.client.audio.0.heard.clear();
            assert!(game.predict_fire_starter(lp, &fire_charge, &hit, Hand::Main, 1));
            assert_eq!(
                lp.common.pl.inventory[0].as_ref().map(|s| s.count),
                Some(1),
                "survival fire charge must not be consumed on client for TNT"
            );
            assert!(
                game.client.audio.0.heard.is_empty(),
                "TNT ignition sound must not play on client"
            );

            // Flint and steel on TNT: returns true without playing sound.
            let flint_steel = ItemStack::new("minecraft:flint_and_steel", 1);
            lp.common.pl.inventory[0] = Some(flint_steel.clone());
            game.client.audio.0.heard.clear();
            assert!(game.predict_fire_starter(lp, &flint_steel, &hit, Hand::Main, 2));
            assert_eq!(
                lp.common.pl.inventory[0].as_ref().map(|s| s.count),
                Some(1),
                "flint and steel must remain in inventory"
            );
            assert!(
                game.client.audio.0.heard.is_empty(),
                "TNT ignition sound must not play on client"
            );
        });
    }
}
