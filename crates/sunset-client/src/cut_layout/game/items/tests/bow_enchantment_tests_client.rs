use {
    crate::game::load_resources, crate::settings::Settings, sunset_gameplay_common::game::Options,
    sunset_gameplay_common::game::Progress,
};

/// A game on the prepared resources with a creative player (as `crossbow.rs`).
pub(crate) fn game_with_player<'a>(
    resources: &'a mut Option<std::sync::Arc<sunset_gameplay_common::game::Resources>>,
    root: &std::path::Path,
) -> sunset_gameplay::game::ServerGame<'a> {
    let settings = Settings::default();
    let loaded = load_resources(
        sunset_assets::resource_source::ResourceRoot::directory(root.to_path_buf()),
        Vec::new(),
        None,
        root,
        &settings,
        std::time::Instant::now(),
        false,
        sunset_gameplay_common::game::execution_role::ExecutionRole::IntegratedServer,
        &Progress::new(),
        &mut |_, _| unreachable!(),
    )
    .unwrap();
    let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
    options.resources = root.to_path_buf();
    options.execution_role =
        sunset_gameplay_common::game::execution_role::ExecutionRole::IntegratedServer;
    let res = &*resources.insert(loaded.resources);
    let mut game = sunset_gameplay::game::ServerGame::new(
        res,
        loaded.pack,
        options,
        settings.sim_settings(),
        None,
        crate::game::profile_resolver,
    )
    .unwrap();
    game.with_turn(|game, lp| {
        lp.common.pl.creative = true;
        lp.common
            .pl
            .player
            .set_live(sunset_sim::motion::PlayerMotion::new(
                game.motion,
                sunset_core::geometry::Vec3::new(10.5, 64.0, -3.25),
            ));
        // A still player: `known_player_movement` is the last tick's step.
        game.previous_position = lp.common.pl.player.as_ref().expect("a player").position;
        game.start_audio_capture();
    });
    game
}
