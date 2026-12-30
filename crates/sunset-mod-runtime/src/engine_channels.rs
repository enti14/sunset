//! Authoritative list of engine-owned `sunset:` custom-payload channels.
//!
//! Shared between mod payload registration (`sunset-mod-api`) and generic transport access
//! (`sunset-protocol`) so every engine service channel — whether or not it overrides the
//! discard payload size limit with a dedicated codec — is reserved consistently.

/// Engine-owned `sunset:` custom-payload channels (transport control and engine services),
/// sorted for binary search.
pub const RESERVED_ENGINE_CHANNELS: &[&str] = &[
    "sunset:anvil_cost",
    "sunset:attachment_sync",
    "sunset:block_registry",
    "sunset:carry_age",
    "sunset:collider_sync",
    "sunset:custom_registries",
    "sunset:data_map_known",
    "sunset:data_map_known_reply",
    "sunset:data_map_sync",
    "sunset:datapack_offer",
    "sunset:datapack_registries",
    "sunset:general_entity",
    "sunset:levels",
    "sunset:lod",
    "sunset:menu_data",
    "sunset:menu_extra",
    "sunset:mod_list",
    "sunset:passage_cross",
    "sunset:passage_sync",
    "sunset:payloads",
    "sunset:perf",
    "sunset:quiet_commands",
    "sunset:recipe_book_settings",
    "sunset:recipe_check",
    "sunset:recipe_content",
    "sunset:recipe_transfer",
    "sunset:selector_tokens",
];

/// Whether `channel` is an engine-owned `sunset:` custom-payload channel.
pub fn is_reserved_engine_channel(channel: &str) -> bool {
    RESERVED_ENGINE_CHANNELS.binary_search(&channel).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_engine_channels_are_sorted_and_unique() {
        assert!(
            RESERVED_ENGINE_CHANNELS
                .windows(2)
                .all(|pair| pair[0] < pair[1])
        );
        for channel in RESERVED_ENGINE_CHANNELS {
            assert!(is_reserved_engine_channel(channel), "{channel}");
        }
        assert!(!is_reserved_engine_channel("sunset:unused_mod_channel"));
    }
}
