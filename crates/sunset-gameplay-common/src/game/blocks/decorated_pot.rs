//! Decorated pots, which Sunset keeps as loaded (the chunk's saved block
//! entities): their saved data and `DecoratedPotBlock.useItemOn` / `useWithoutItem`.
use crate::game::spill_common::saved_entity;
use sunset_core::nbt::Tag;

pub(in crate::game) const DECORATED_POT: &str = "minecraft:decorated_pot";

/// `DecoratedPotBlockEntity.WobbleStyle` ordinals.
pub const WOBBLE_POSITIVE: i32 = 0;
pub const WOBBLE_NEGATIVE: i32 = 1;

/// [`Game::pot_data`] over the world and the block facts.
pub(in crate::game) fn pot_data_in(
    world: &sunset_level::world::World,
    facts: &sunset_items::blocks::BlockFacts,
    pos: [i32; 3],
) -> Option<Tag> {
    let state = world.block(pos[0], pos[1], pos[2]);
    if &*facts.get(state).name != "minecraft:decorated_pot" {
        return None;
    }
    let mut tag = saved_entity(world, pos).unwrap_or_else(|| {
        Tag::compound([
            ("id", Tag::String("minecraft:decorated_pot".into())),
            ("x", Tag::Int(pos[0])),
            ("y", Tag::Int(pos[1])),
            ("z", Tag::Int(pos[2])),
        ])
    });
    tag = sunset_game_data::block_entity_nbt::canonical(&tag)?;
    if let Tag::Compound(map) = &mut tag {
        map.remove(&"keepPacked".into());
    }
    Some(tag)
}

impl crate::game::CommonGame<'_> {
    /// `DecoratedPotBlockEntity.saveAdditional` for commands: a pure view of
    /// the existing saved state. Unlike pot_tag, this never unpacks loot.
    pub fn pot_data(&self, lp: &crate::game::CommonTurn, pos: [i32; 3]) -> Option<Tag> {
        pot_data_in(&lp.lv.world, self.res.facts(), pos)
    }
}
