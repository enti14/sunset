use {
    crate::game::load_resources, crate::settings::Settings, sunset_client_lib::audio::Audio,
    sunset_gameplay_common::game::Options, sunset_gameplay_common::game::Progress,
};

/// The one sound `event` played since the last call, with its volume.
pub(crate) fn sound(
    game: &mut sunset_client_gameplay::game::ClientGame<'_>,
    event: &str,
) -> (f32, f32) {
    let heard = game
        .client
        .audio
        .0
        .capture
        .replace(Vec::new())
        .unwrap_or_default();
    let sound = heard
        .iter()
        .find(|s| s.event == event)
        .unwrap_or_else(|| panic!("no {event} sound among {heard:?}"));
    (sound.volume, sound.pitch)
}

/// A window joined to a server through memory, with the sounds it plays
/// recorded: the client half of a pickup (`ClientPacketListener`).
pub(crate) fn with_remote_game<R>(
    f: impl FnOnce(&mut sunset_client_gameplay::game::ClientGame<'_>) -> R,
) -> R {
    let root = crate::prepared_test_root::prepared_root(&[
        sunset_core::prepared_test_support::SERVER_INPUTS,
    ]);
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
    let mut game = sunset_client_gameplay::game::ClientGame::new(
        &loaded.resources,
        loaded.client_res.unwrap(),
        loaded.pack,
        loaded.client_pack.unwrap(),
        loaded.gui.unwrap(),
        options,
        settings,
        Audio::silent(&sunset_assets::resource_source::ResourceSource::directory(
            root.to_path_buf(),
        )),
        None,
        sunset_gameplay::game::server_side::integrated::serve,
        sunset_gameplay::game::server_side::integrated::run_component_harness_on_server,
        crate::game::session_verifier(),
        crate::game::profile_resolver,
    )
    .unwrap();
    let (pipe, _server) = sunset_protocol::connection::Pipe::pair();
    game.with_here(|game, lp| {
        game.connect_local(lp, pipe, "Steve").unwrap();
        game.client.audio.0.capture = Some(Vec::new());
    });
    f(&mut game)
}
