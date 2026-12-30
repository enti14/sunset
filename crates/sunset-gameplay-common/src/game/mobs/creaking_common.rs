use sunset_core::position::BlockPos;
use sunset_level::containers::BlockEntity;

/// Comparator input of a heart (`getAnalogOutputSignal`).
pub(in crate::game) fn heart_signal(
    world: &sunset_level::world::World,
    pos: BlockPos,
) -> Option<i32> {
    match world.block_entities.get(&(pos.x, pos.y, pos.z))? {
        BlockEntity::CreakingHeart(h) => Some(h.output_signal),
        _ => None,
    }
}
