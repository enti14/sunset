//! Sunset's part of draw.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl Title {
    /// `draw_with_items` without the render phases' callback, as the mods made for Sunset's API call it
    /// (Sunset).
    pub fn draw_with_items_old(
        &self,
        atlas: &HudAtlas,
        items: Option<&crate::item_render::ItemRenderer>,
        batch: &mut HudBatch,
        cursor: (f32, f32),
        hide_splash: bool,
        hide_server_address: bool,
    ) {
        self.draw_with_items(
            atlas,
            items,
            batch,
            cursor,
            hide_splash,
            hide_server_address,
            TooltipFocus::default(),
            &mut |_, _| {},
        );
    }
}
