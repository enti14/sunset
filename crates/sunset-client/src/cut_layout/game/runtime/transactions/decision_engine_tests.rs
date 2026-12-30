//! Real menu storage and Game journal integration, before hook-route migration.
//! These exercise Menu::click, not the synthetic MenuState planner. They do not
//! assert public hook dispatch.
#[cfg(test)]
use sunset_gameplay_common::game::tables::WorldTablesExt as _;
use sunset_items::items::ItemStack;
use sunset_sim::menu::{Input, Kind, Menu as EngineMenu};
use {
    sunset_gameplay::game::native_entity_refs::tests::run_fresh_cases,
    sunset_gameplay::game::native_guest_turn_tests::with_guests,
    sunset_gameplay::game::server_side::decision_engine_server::EnginePlan,
    sunset_gameplay::game::server_side::decision_engine_server::ServerDecisionTarget as Target,
    sunset_gameplay_common::game::SideGame as _,
    sunset_gameplay_common::game::transactions::decision::Admission,
    sunset_gameplay_common::game::transactions::decision::GameHost,
    sunset_gameplay_common::game::transactions::decision::Identity,
    sunset_gameplay_common::game::transactions::decision::Outcome,
    sunset_gameplay_common::game::transactions::decision::Reply,
    sunset_gameplay_common::game::transactions::decision::Side,
    sunset_gameplay_common::game::transactions::decision::StaleReason,
    sunset_gameplay_common::game::transactions::decision::run,
};

fn fixture(
    game: &mut sunset_gameplay::game::ServerGame<'_>,
    lp: &mut sunset_gameplay::game::server_side::ServerTurn,
) -> (Target, Identity) {
    let mut menu = Box::new(EngineMenu::new(Kind::Inventory));
    menu.carried = Some(ItemStack::new("minecraft:stone", 3));
    *game.guest_menus_mut(lp, 12).unwrap().crafting.inventory = Some(menu);
    let player = game.player(lp, 12).unwrap();
    let actor = player.body(&game.at_ref(lp)).unwrap().entity();
    (
        Target::admit(game, lp, 12).unwrap(),
        Identity {
            side: Side::Server,
            world: player.epoch(),
            actor,
            target: actor,
        },
    )
}

fn placement<'g>(
    host: &GameHost<'_, 'g, sunset_gameplay::game::ServerGame<'g>>,
    menu: &EngineMenu,
    book: &sunset_sim::recipe_book::Settings,
) -> EnginePlan {
    use sunset_gameplay_common::game::tables::GameItems as _;
    let mut preview = menu.clone();
    let env = sunset_sim::menu::Env {
        crafting_remainder: None,
        player: None,
        player_entity_id: None,
        loop_context: &host.game.loop_context,
        items: host.game.res.items(),
        recipes: host.game.res.recipes(),
        brewing: &host.game.res.stations().brewing,
        banners: &host.game.res.stations().banners,
        station_recipes: host.game.station_recipes(),
        enchantments: host.game.item_enchantments(),
        names: &host.game.pack.names,
        trade: None,
        maps: None,
        limited_crafting: host.game.limited_crafting(),
        can_equip: None,
        known_recipes: Some(book),
        slot_rules: None,
        stacked: None,
    };
    preview.click(&env, 9, 0, Input::Pickup).unwrap();
    EnginePlan(Some(preview.snapshot()))
}

fn initial(
    target: Target,
    game: &sunset_gameplay::game::ServerGame<'_>,
    lp: &sunset_gameplay::game::server_side::ServerTurn,
) {
    let (_, menu) = target.read(game, lp).unwrap();
    assert_eq!(menu.carried, Some(ItemStack::new("minecraft:stone", 3)));
    assert_eq!(menu.slot(9), None);
}

#[test]
#[ignore = "daily"]
fn actual_menu_frozen_click_and_outer_abort_use_the_game_journal() {
    if run_fresh_cases(
        "cut_layout::game::transactions::decision::engine::tests::actual_menu_frozen_click_and_outer_abort_use_the_game_journal",
        "SUNSET_DFA_ENGINE_CHILD",
        &["run"],
    ) {
        return;
    }
    with_guests(|game| {
        game.with_turn(|game, lp| {
            let (target, identity) = fixture(game, lp);
            let book = lp.pl.data.recipe_book.clone();
            game.storage_scope(lp, |game, lp, _| {
                let mut host = GameHost::new(game, identity);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |_, _| Reply::Allow
                    ),
                    Ok(Outcome::Applied)
                );
                let (_, menu) = target.read(host.game, lp).unwrap();
                assert_eq!(menu.carried, None);
                assert_eq!(menu.slot(9), Some(&ItemStack::new("minecraft:stone", 3)));
                ((), false)
            });
            initial(target, game, lp);
            assert!(game.transactions.is_empty());
        });
    });
}

#[test]
#[ignore = "daily"]
fn actual_menu_cursor_aba_is_stale_and_undoes_a_nested_commit() {
    if run_fresh_cases(
        "cut_layout::game::transactions::decision::engine::tests::actual_menu_cursor_aba_is_stale_and_undoes_a_nested_commit",
        "SUNSET_DFA_ENGINE_CHILD",
        &["run"],
    ) {
        return;
    }
    with_guests(|game| {
        game.with_turn(|game, lp| {
            let (target, identity) = fixture(game, lp);
            let book = lp.pl.data.recipe_book.clone();
            game.storage_scope(lp, |game, lp, _| {
                let mut host = GameHost::new(game, identity);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |host, lp| {
                            host.game.storage_scope(lp, |game, lp, _| {
                                target
                                    .edit(game, lp, |menu| {
                                        menu.carried = Some(ItemStack::new("minecraft:dirt", 3));
                                        menu.carried = Some(ItemStack::new("minecraft:stone", 3));
                                    })
                                    .unwrap();
                                ((), true)
                            });
                            Reply::Allow
                        }
                    ),
                    Ok(Outcome::Stale(StaleReason::MenuInstance))
                );
                initial(target, host.game, lp);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |_, _| Reply::Allow
                    ),
                    Ok(Outcome::Applied)
                );
                ((), false)
            });
            initial(target, game, lp);
        });
    });
}

#[test]
#[ignore = "daily"]
fn actual_owner_replacement_is_stale_and_same_owner_reentry_is_busy() {
    if run_fresh_cases(
        "cut_layout::game::transactions::decision::engine::tests::actual_owner_replacement_is_stale_and_same_owner_reentry_is_busy",
        "SUNSET_DFA_ENGINE_CHILD",
        &["run"],
    ) {
        return;
    }
    with_guests(|game| {
        game.with_turn(|game, lp| {
            let (target, identity) = fixture(game, lp);
            let book = lp.pl.data.recipe_book.clone();
            game.storage_scope(lp, |game, lp, _| {
                let mut host = GameHost::new(game, identity);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |host, lp| {
                            assert_eq!(
                                run(
                                    lp,
                                    host,
                                    &target,
                                    |_, _| panic!("busy planner"),
                                    |_, _| panic!("busy dispatch")
                                ),
                                Err(Admission::Busy)
                            );
                            let same_menu = host
                                .game
                                .guest_menus_mut(lp, 12)
                                .unwrap()
                                .crafting
                                .inventory
                                .take();
                            assert!(matches!(
                                Target::admit(host.game, lp, 12),
                                Err(Admission::Busy)
                            ));
                            *host
                                .game
                                .guest_menus_mut(lp, 12)
                                .unwrap()
                                .crafting
                                .inventory = same_menu;
                            Reply::Allow
                        }
                    ),
                    Ok(Outcome::Stale(StaleReason::MenuInstance))
                );
                initial(target, host.game, lp);
                ((), true)
            });
            assert!(game.transactions.is_empty());
        });
    });
}

#[test]
#[ignore = "daily"]
fn actual_owner_nested_edit_and_panic_roll_back_before_the_next_click() {
    if run_fresh_cases(
        "cut_layout::game::transactions::decision::engine::tests::actual_owner_nested_edit_and_panic_roll_back_before_the_next_click",
        "SUNSET_DFA_ENGINE_CHILD",
        &["run"],
    ) {
        return;
    }
    with_guests(|game| {
        game.with_turn(|game, lp| {
            let (target, identity) = fixture(game, lp);
            let book = lp.pl.data.recipe_book.clone();
            game.storage_scope(lp, |game, lp, _| {
                let mut host = GameHost::new(game, identity);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |host, lp| {
                            host.game.storage_scope(lp, |game, lp, _| {
                                target
                                    .edit(game, lp, |menu| {
                                        menu.carried = Some(ItemStack::new("minecraft:dirt", 2))
                                    })
                                    .unwrap();
                                ((), true)
                            });
                            panic!("recoverable listener failure");
                        }
                    ),
                    Ok(Outcome::ListenerFailed)
                );
                initial(target, host.game, lp);
                assert_eq!(
                    run(
                        lp,
                        &mut host,
                        &target,
                        |host, menu| placement(host, menu, &book),
                        |_, _| Reply::Allow
                    ),
                    Ok(Outcome::Applied)
                );
                ((), false)
            });
            initial(target, game, lp);
        });
    });
}

use sunset_gameplay_common::game::transactions::TransactionsGameExt as _;

use sunset_gameplay_common::game::native_server::NativeServerGameExt1 as _;
