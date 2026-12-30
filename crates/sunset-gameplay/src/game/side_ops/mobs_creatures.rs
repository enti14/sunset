#[allow(unused_variables)]
impl SideOps for crate::game::server_side::ServerState {
    type Game<'g> = crate::game::ServerGame<'g>;

    fn side_handle_mob_events_reusable(
        lp: &mut crate::game::server_side::ServerTurn,
        game: &mut Self::Game<'_>,
        events: &mut Vec<MobEvent>,
    ) -> Result<()> {
        game.server_handle_mob_events_reusable(lp, events)
    }
}
use sunset_gameplay_common::game::Result;
use sunset_gameplay_common::game::side_ops::mobs_creatures::SideOps;
use sunset_sim::mobs::MobEvent;
