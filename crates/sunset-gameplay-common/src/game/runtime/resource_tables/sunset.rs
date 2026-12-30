//! Sunset's part of resource_tables.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl Resources {
    /// Whether the world's resources (items, mobs...) have loaded: menus show before they do.
    pub fn rest_ready(&self) -> bool {
        self.rest.get().is_some()
    }
}
