//! Sunset's part of capture.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl Renderer {
    /// Sunset: whether the device times frames (`GpuTimer`), for the log that says whether
    /// it ever timed one.
    pub fn gpu_timer_on(&self) -> bool {
        self.gpu_timer.is_some()
    }
}
