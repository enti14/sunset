//! Sunset's part of sound_engine.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl SoundEngine {
    /// Sunset: a fresh unseeded random (`RandomSource.create()`), as Sunset's
    /// `SoundEngine::unseeded` gave the native mods made for it.
    pub fn unseeded() -> LegacyRandom {
        LegacyRandom::new(crate::random_source::unique_seed())
    }
}
