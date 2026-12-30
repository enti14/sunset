//! Startup shared by the gameplay library and its executable.
#[cfg(not(feature = "client"))]
#[path = "crash_retention.rs"]
mod crash_retention;
#[path = "entry/sunset.rs"]
mod sunset;
#[cfg(feature = "client")]
#[path = "sunset_look.rs"]
mod sunset_look;
#[allow(unused_imports)]
pub use self::sunset::*;
use crate::{crash, game, logging};
use mod_api::__private::game::TicketActivation;
use std::sync::OnceLock;
use sunset_level::runtime_env::runtime_environment;
use sunset_mod_package::selection::{Argument, LaunchArguments};

static TICKET_ACTIVATION: OnceLock<TicketActivation> = OnceLock::new();

pub(crate) fn ticket_activation() -> &'static TicketActivation {
    TICKET_ACTIVATION
        .get()
        .expect("startup prepared ticket activation")
}

/// Validated startup state. No native hooks or workers may run before prepare returns.
pub struct Startup {
    launch: LaunchArguments,
    options: game::Options,
    _capture: Option<sunset_mod_package::output::Capture>,
}

impl Startup {
    /// Validated launch context used by the platform's code loader.
    pub fn launch(&self) -> &LaunchArguments {
        &self.launch
    }
}

/// Holder mode runs first. The game's sole Options validation reads arguments/environment
/// and resource marker metadata only: no logging, account loading, mods or worker threads.
/// Account IO, cwd changes and command registration remain in Options::read, after leases.
pub fn prepare() -> Startup {
    // Sunset: the player's name is the signed-in account's (launch_options/sunset.rs).
    #[cfg(feature = "client")]
    sunset_gameplay_common::game::launch_options::set_account_name(crate::accounts::player_name);
    // Sunset: a panic is the game's, not the graphics driver's (crash/sunset.rs).
    #[cfg(feature = "client")]
    crash::after_panic(crate::graphics::forget_start_markers_after_panic);
    // The holder (mod lease process) is built for desktop only.
    #[cfg(not(target_os = "android"))]
    sunset_mod_package::holder::enter();
    let result: sunset_game_data::Result<_> = (|| {
        let mut command = std::process::Command::new(std::env::current_exe()?);
        #[cfg(not(target_os = "android"))]
        command.args(std::env::args_os().skip(1));
        // The process has no command line: `sunset-args.txt`'s, read by `android::main`.
        #[cfg(target_os = "android")]
        command.args(crate::android::args());
        let launch = LaunchArguments::for_command(&command)?;
        let options = game::Options::validate(launch.clone())?;
        Ok((launch, options))
    })();
    let (launch, options) = result.unwrap_or_else(|error| {
        eprintln!("Sunset: {error}");
        std::process::exit(game::exit_code::USAGE);
    });
    let Some(options) = options else {
        std::process::exit(0);
    };
    #[cfg(not(target_os = "android"))]
    let capture = sunset_mod_package::holder::acquire(&launch);
    #[cfg(target_os = "android")]
    let capture = None;
    // Native libraries (including their initializers and hook factories) have not run yet.
    TICKET_ACTIVATION.get_or_init(|| {
        TicketActivation::take_for_startup().unwrap_or_else(|| {
            eprintln!("Sunset: refusing startup because ticket activation is already owned");
            std::process::exit(game::exit_code::ERROR);
        })
    });
    Startup {
        launch,
        options,
        _capture: capture,
    }
}

/// Refuse startup if any merged copy could not be installed, before loading any mod.
/// Cells cannot roll back: each copy merges all requesting rows, so stopping the whole
/// start is how we ensure none of a refused mod's rows run.
pub fn installed(patched: &[(&str, &[&str], bool)]) {
    let refusals = installation_refusals(patched);
    for line in &refusals {
        eprintln!("{line}");
    }
    if !refusals.is_empty() {
        // Sunset: on Android the next start goes without the native mods and the Mods page says
        // why; this one ends without the exit handlers, where a thread-local's destructor aborted,
        // which the phone took for a crash at every start (2026-11-28).
        #[cfg(target_os = "android")]
        game::native_libs_refused(&refusals, game::exit_code::ERROR);
        #[cfg(not(target_os = "android"))]
        std::process::exit(game::exit_code::ERROR);
    }
}

fn installation_refusals(patched: &[(&str, &[&str], bool)]) -> Vec<String> {
    patched.iter().filter(|(_, _, installed)| !installed).map(|(target, mods, _)| {
        format!("Sunset: {}: {target}: a patched copy was already installed; the game was not started", mods.join(", "))
    }).collect()
}

/// Start the engine with dependency-ordered code supplied by the host.
pub fn start(
    native: sunset_mod_package::runtime::Runtime,
    load: impl FnOnce(&sunset_mod_package::runtime::Runtime, &LaunchArguments),
    startup: Startup,
) {
    let Startup {
        launch,
        options,
        _capture,
    } = startup;
    runtime_environment::capture(&launch);
    sunset_threads::configure_allocator();
    #[cfg(feature = "client")]
    sunset_look::give();
    // OptiFine's and Polytone's pack formats (platform, docs/layers.md), before any pack loads.
    #[cfg(feature = "client")]
    sunset_client::pack_formats::install();
    #[cfg(feature = "client")]
    sunset_client::telemetry::mark_start();
    // Opt-in telemetry keeps each crash report (docs/telemetry.md), whatever the mode.
    #[cfg(feature = "client")]
    crash::on_report(sunset_client::telemetry::keep_crash);
    #[cfg(not(feature = "client"))]
    crash::on_report(|home, report| {
        crash_retention::keep_crash(
            home,
            report,
            || {
                let cwd = std::env::current_dir().ok();
                sunset_telemetry::payload::System::detect_in(cwd.as_deref())
            },
            game::benchmark_retention::version,
        );
    });
    // Crates above the engine registered their hooks before this (sunset-official's `main`);
    // none registers after this point.
    sunset_hooks::engine::seal();
    // The text crates ship (`sunset_hooks::lang`), loaded with the game's own languages.
    sunset_game_data::lang::install_crate_files(sunset_hooks::lang::engine::all());
    sunset_level::spans::startup::init(std::time::Instant::now());
    logging::set_game_home(
        launch.context.home.clone(),
        launch.cache_home().to_path_buf(),
    );
    // The dedicated server logs in its own folder, as vanilla's does; the game in its home.
    let (home, side, thread) = if launch
        .rest
        .iter()
        .any(|arg| matches!(arg, Argument::Dedicated(_)))
    {
        (launch.context.game_dir.clone(), "server", "Server thread")
    } else {
        // A player's own log stays separate; crash reports follow the shared home.
        if let Some(dir) = launch.rest.iter().find_map(|arg| match arg {
            Argument::Value(name, value) if name == "--player-dir" => Some(value),
            _ => None,
        }) {
            logging::set_player_dir(std::path::absolute(dir).unwrap_or_else(|_| dir.into()));
        }
        (launch.context.home.clone(), "client", "Render thread")
    };
    logging::init(
        logging::player_dir_override().unwrap_or(home.as_path()),
        thread,
    );
    // The log's first line names the build, so a bug report that carries the log says which one it was.
    // Sunset: on a phone the APK's own version (`0.9.0-preview.<commit>`), which is what a report needs;
    // Sunset's crate version beside it.
    #[cfg(target_os = "android")]
    match crate::android::app_version() {
        Some((apk, _)) => log::info!("Sunset {apk} (Sunset {})", crash::version()),
        None => log::info!("Sunset {}", crash::version()),
    }
    #[cfg(not(target_os = "android"))]
    log::info!("Sunset {}", crash::version());
    // Mods' startup bars and lines (`RegistrationContext::progress`), before they register.
    game::startup_progress::install(side == "server");
    // Mod loading emits refusals; both client and dedicated logs must exist first.
    load(&native, &launch);
    let save_failure_diagnostics = options.save_failure_diagnostics.clone();
    let panic_diagnostics = save_failure_diagnostics.clone();
    crash::install(home.clone(), side, move || {
        panic_diagnostics.suppressed_summary()
    });
    if let Some(after_log) = AFTER_LOG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
    {
        after_log();
    }
    if sunset_world::native_load_hooks::install(
        sunset_world::native_load_hooks::NativeLoadHooks {
            item_ability_default: sunset_items::item_abilities::vanilla_can_perform,
            loot_ability:
                sunset_gameplay_common::game::api_values::loot_values::dispatch_loot_ability,
            loot_table_load: |context, id, table| {
                if !mod_api::__private::listened(mod_api::HookId::LootTableLoad) {
                    return;
                }
                let reader = sunset_level::api_context::LoadReader(context);
                let context = mod_api::OwningLoad::new(
                    sunset_level::api_context::load_origin(context.origin()),
                    &reader,
                );
                mod_api::dispatch_loot_table_load(&context, id, table);
            },
            modify_default_components: |context, item, components| {
                if !mod_api::__private::listened(mod_api::HookId::ModifyDefaultComponents) {
                    return;
                }
                let reader = sunset_level::api_context::LoadReader(context);
                let context = reader.context();
                mod_api::dispatch_modify_default_components(&context, item, components);
            },
            loot_registry: sunset_gameplay_common::game::loot_types::optional_registry,
        },
    )
    .is_err()
    {
        log::warn!("Native data-load hooks already installed; keeping the first callbacks");
    }
    if sunset_world::native_worldgen_hooks::install(
        sunset_world::native_worldgen_hooks::NativeWorldgenHooks {
            alter_ground: sunset_gameplay_common::game::native_ground::alter_ground,
            on_tree_grow: crate::game::native_tree_grow::on_tree_grow,
            mirror: sunset_gameplay_common::game::native_rotate::mirror,
            rotate: sunset_gameplay_common::game::native_rotate::rotate,
            feature: crate::game::native_worldgen_parts::feature,
        },
    )
    .is_err()
    {
        log::warn!("Native worldgen hooks already installed; keeping the first callbacks");
    }
    if sunset_world::native_survival_hooks::install(
        sunset_gameplay_common::game::native_worldgen_survive::HOOKS,
    )
    .is_err()
    {
        log::warn!("Native survival hooks already installed; keeping the first callbacks");
    }
    if sunset_items::native_enchantment_hooks::install(
        sunset_sim::enchantment_levels::get_enchantment_level,
    )
    .is_err()
    {
        log::warn!("The enchantment level hook is already installed; keeping the first");
    }
    install_client_hooks();
    raise_open_file_limit();
    // `Minecraft.run` catches the throwable and then calls `crash`: the panic hook only records,
    // and the report is built here, after the unwind has released the panicking code's locks.
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        game::run_with(options, native)
    }))
    .unwrap_or_else(|payload| {
        crash::report_main_panic(&*payload);
        logging::flush();
        std::process::exit(101)
    });
    if let Err(error) = outcome {
        // A bad command line is the caller's mistake, not a crash: no report.
        let missing_mods = game::dedicated::is_missing_mods_refusal(error.as_ref());
        let usage = error.is::<game::UsageError>() || missing_mods;
        #[cfg(target_os = "android")]
        if !usage {
            crate::diagnostics::fatal_error(&error.to_string());
        }
        if let Some(refusals) =
            error.downcast_ref::<sunset_gameplay_common::game::mods::DeclarationFailures>()
        {
            for line in refusals.lines() {
                log::error!("Sunset: {line}");
            }
        } else if !missing_mods {
            log::error!("Sunset: {error}");
        }
        logging::flush();
        // The report's path is the last line on stderr (crash::SAVED_LINE).
        if !usage {
            crash::report_error(&home, side, &*error, || {
                save_failure_diagnostics.suppressed_summary()
            });
        }
        // Started from Explorer, the console window closes with the game:
        // keep the message on screen until it is read.
        #[cfg(windows)]
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            eprintln!("Press Enter to close.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        // The activity ends first, and the process without the C library's exit handlers.
        #[cfg(target_os = "android")]
        crate::android::finish_and_exit();
        #[cfg(not(target_os = "android"))]
        std::process::exit(if usage {
            game::exit_code::USAGE
        } else {
            game::exit_code::ERROR
        });
    }
    sunset_hooks::engine::shutdown();
    logging::flush();
}

pub(crate) use sunset_gameplay_common::game::native_hooks::install_client_hooks;

/// The JVM raises its open-file limit to the hard limit as it starts
/// (`-XX:+MaxFDLimit`, on by default), so a vanilla server may hold as many
/// sockets and region files as the host allows, not the soft default (often
/// 1024 in a container). The same here; macOS caps it at `OPEN_MAX`, as the
/// JVM does there.
fn raise_open_file_limit() {
    #[cfg(unix)]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let limit = getrlimit(Resource::Nofile);
        let hard = if cfg!(target_os = "macos") {
            Some(limit.maximum.map_or(10_240, |h| h.min(10_240)))
        } else {
            limit.maximum
        };
        let raised = match (limit.current, hard) {
            (Some(soft), Some(hard)) => hard > soft,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if raised {
            let to = Rlimit {
                current: hard,
                maximum: limit.maximum,
            };
            match setrlimit(Resource::Nofile, to) {
                Ok(()) => log::info!(
                    "Open file limit raised from {:?} to {hard:?}",
                    limit.current
                ),
                Err(e) => log::warn!("Open file limit stays at {:?}: {e}", limit.current),
            }
        }
    }
}

#[cfg(all(test, feature = "client"))]
mod startup_role_tests;

#[cfg(test)]
mod installation_tests {
    #[test]
    fn refused_install_names_all_mods_and_only_failed_targets() {
        assert_eq!(
            super::installation_refusals(&[
                ("game::tick", &["first", "second"], false),
                ("game::other", &["third"], true)
            ]),
            vec![
                "Sunset: first, second: game::tick: a patched copy was already installed; the game was not started"
            ]
        );
        assert!(super::installation_refusals(&[]).is_empty());
    }
}

#[cfg(test)]
mod name_conversion_tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use sunset_game_data::text::Text;
    use sunset_world::native_load_context::{DataLoadOrigin, LoadContext, LoadInputs, LoopSide};

    // Engine -> API rejects unrepresentable opaque metadata (NestedNull);
    // API -> Engine rejects a component tree deeper than 512 nodes at the serialization boundary.
    fn unrepresentable_engine_text() -> Text {
        Text::empty().with_component(serde_json::json!({"text": "leaf", "test:meta": [null]}))
    }

    fn deep_api_text() -> mod_api::Text {
        let mut value = mod_api::Text::literal("leaf");
        for _ in 0..mod_api::text::MAX_TEXT_DEPTH {
            value = mod_api::Text::literal("parent").append(value);
        }
        value
    }

    struct InvalidNames(Arc<AtomicUsize>);
    #[mod_api::__subscriptions]
    impl mod_api::Hooks for InvalidNames {
        fn player_name_format(
            &self,
            _: &dyn mod_api::LoopContext,
            event: &mut mod_api::PlayerNameFormatEvent<'_>,
        ) {
            self.0.fetch_add(1, Ordering::Relaxed);
            *event.displayname = deep_api_text();
        }
        fn player_tab_list_name_format(
            &self,
            _: &dyn mod_api::LoopContext,
            event: &mut mod_api::PlayerTabListNameFormatEvent<'_>,
        ) {
            self.0.fetch_add(1, Ordering::Relaxed);
            *event.display_name = Some(deep_api_text());
        }
    }

    fn with_names(
        test: impl FnOnce(&sunset_world::native_load_context::LoopContext, &AtomicUsize),
    ) {
        let calls = Arc::new(AtomicUsize::new(0));
        let mods = vec![mod_api::ModEntry::new(
            "invalid-names",
            Box::new(InvalidNames(calls.clone())),
        )]
        .into();
        mod_platform::testing::with_mods(mods, || {
            super::install_client_hooks();
            let inputs = Arc::new(LoadInputs::new(Default::default(), Default::default()));
            let context = LoadContext::new(DataLoadOrigin::ServerDataLoad, inputs, [])
                .loop_context(LoopSide::Server, []);
            test(&context, &calls);
        });
    }

    #[test]
    fn player_name_conversion_failure_keeps_the_engine_name() {
        with_names(|context, calls| {
            let username = Text::literal("Steve");
            let original = Text::literal("Original");
            let unrepresentable = unrepresentable_engine_text();
            let mut display = original.clone();
            sunset_client_lib::lan::hub::native_player_name_format(
                context,
                &unrepresentable,
                &mut display,
            );
            assert_eq!(display.component(), original.component());
            assert_eq!(calls.load(Ordering::Relaxed), 0);

            display = unrepresentable.clone();
            sunset_client_lib::lan::hub::native_player_name_format(
                context,
                &username,
                &mut display,
            );
            assert_eq!(display.component_view(), unrepresentable.component_view());
            assert_eq!(calls.load(Ordering::Relaxed), 0);

            display = original.clone();
            sunset_client_lib::lan::hub::native_player_name_format(
                context,
                &username,
                &mut display,
            );
            assert_eq!(calls.load(Ordering::Relaxed), 1);
            assert_eq!(display.component(), original.component());
        });
    }

    #[test]
    fn tab_list_name_conversion_failure_keeps_the_engine_name() {
        with_names(|context, calls| {
            let unrepresentable = unrepresentable_engine_text();
            let mut display = Some(unrepresentable.clone());
            sunset_client_lib::lan::hub::native_player_tab_list_name_format(
                context,
                1,
                "Steve",
                &mut display,
            );
            assert_eq!(
                display.as_ref().unwrap().component_view(),
                unrepresentable.component_view()
            );
            assert_eq!(calls.load(Ordering::Relaxed), 0);

            for original in [None, Some(Text::literal("Original"))] {
                display = original.clone();
                sunset_client_lib::lan::hub::native_player_tab_list_name_format(
                    context,
                    1,
                    "Steve",
                    &mut display,
                );
                assert_eq!(
                    display.as_ref().map(Text::component),
                    original.as_ref().map(Text::component)
                );
            }
            assert_eq!(calls.load(Ordering::Relaxed), 2);
        });
    }
}
