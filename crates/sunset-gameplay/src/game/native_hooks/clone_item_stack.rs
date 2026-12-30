use mod_api::{LevelDimension, PlayerRef};
use sunset_core::position::BlockPos;
use sunset_items::items::ItemStack;
use sunset_world::registry::BlockStateId;

/// The hook points. Each does nothing in Sunset.
impl crate::game::ServerGame<'_> {
    /// The block's clone answer for the requesting player, before block-entity data
    /// is copied onto the chosen stack (`handlePickItemFromBlock`).
    #[inline(always)]
    pub(in crate::game) fn native_clone_item_stack(
        &self,
        lp: &crate::game::server_side::ServerTurn,
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockStateId,
        include_data: bool,
        player: PlayerRef,
        stack: &mut Option<ItemStack>,
    ) {
        let block = &self.common.res.facts().get(state).name;
        self.fire_clone_item_stack(
            lp,
            dimension,
            pos,
            block,
            state,
            include_data,
            player,
            stack,
        );
    }
}
