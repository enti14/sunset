//! Sunset's part of server_packs.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl ServerPackState {
    /// Sunset: the prompt shows: it takes the back key and the touch controls' screen state.
    pub(in crate::game) fn prompting(&self) -> bool {
        self.prompt.is_some()
    }
}
