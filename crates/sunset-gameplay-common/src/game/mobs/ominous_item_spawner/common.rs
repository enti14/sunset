//! Common `OminousItemSpawner` body shared by client packets and server spawning.
use sunset_items::items::ItemStack;
use sunset_sim::store::key::EntityKey;

/// `OminousItemSpawnerRenderer`: grows over its first 50 ticks, turning 40
/// degrees a tick.
pub const TICKS_SCALING: f32 = 50.0;
pub const ROTATION_SPEED: f32 = 40.0;

pub struct OminousItemSpawner {
    /// Entity-owned registration metadata; content clones are detached.
    pub attachment_lifetime: sunset_mod_runtime::attachments::AttachmentLifetime,
    /// `DATA_ITEM`; `minecraft:air` stands for `ItemStack.EMPTY`.
    pub item: ItemStack,
    pub spawn_item_after: i64,
    pub tick_count: i64,
    /// Its UUID, and the compound it was loaded from (fields Sunset doesn't model survive a save).
    pub uuid: [i32; 4],
    pub raw: Option<Box<sunset_core::nbt::Tag>>,
}

sunset_mod_runtime::impl_attachment_lifetime!(OminousItemSpawner);

impl crate::game::CommonGame<'_> {
    /// `handleAddEntity` for a spawner a server sent: its item comes with the entity data (`ItemStack.EMPTY` until then, which draws nothing).
    pub fn add_remote_ominous_item_spawner(
        &mut self,
        lp: &mut crate::game::CommonTurn,
        key: EntityKey,
    ) {
        lp.lv.bodies.ominous_spawners.insert(
            key,
            OminousItemSpawner {
                attachment_lifetime: Default::default(),
                item: ItemStack::new("minecraft:air", 1),
                spawn_item_after: 0,
                tick_count: 0,
                uuid: [0; 4],
                raw: None,
            },
        );
    }
}
