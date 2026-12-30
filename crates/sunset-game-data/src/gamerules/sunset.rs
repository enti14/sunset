//! Sunset's part of gamerules.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl GameRules {
    /// Sunset: whether a boolean rule is on, as Sunset's `GameRules::bool` answered and native
    /// mods made for it ask (`game.ui.rules.bool("block_drops")`).
    pub fn bool(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Value::Bool(true)))
    }
}
