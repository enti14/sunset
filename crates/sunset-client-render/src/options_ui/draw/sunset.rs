//! Sunset's part of draw.rs, out of Sunset's file (tools/sunset/move_out.py): what Sunset
//! adds there lives here, so a sync with Sunset meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl OptionsUi {
    /// Sunset Settings at Sunset's Display page (`graphics_ui::Page::Display`), whose margins
    /// the world behind it previews.
    #[cfg(target_os = "android")]
    pub fn display_open(&self) -> bool {
        self.page() == Page::Sunset
            && self.sunset.selected_page()
                == Some(crate::sunset_ui::Tab::Graphics(
                    crate::graphics_ui::Page::Display,
                ))
    }

    #[cfg(target_os = "android")]
    pub fn safe_zone_preview(
        &mut self,
        s: &Settings,
        size: (f32, f32),
        cursor: (f32, f32),
    ) -> Option<crate::android_display::SafeZone> {
        if self.page() != Page::Sunset {
            return None;
        }
        match self.sunset.preview_row(s, size, cursor)? {
            crate::sunset_ui::SunsetRow::Graphics(crate::graphics_ui::Item::Display(option)) => {
                option.margin_preview()
            }
            _ => None,
        }
    }
}
