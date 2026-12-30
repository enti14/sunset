//! Sunset's part of options_file.rs: what Sunset adds there lives here, so a sync with Sunset
//! meets only the `mod` line.

/// Sunset's Android display options, each an int from 0: key and highest value, in the order of
/// sunset-client-render's `android_display::DisplayOption::ALL`, whose test keeps the two lists
/// alike. This crate cannot reach that enum.
pub const ANDROID_DISPLAY_OPTIONS: [(&str, i32); 10] = [
    ("sunsetDisplayCutout", 1),
    ("sunsetDisplayOrientation", 2),
    ("sunsetDisplayRotation", 3),
    ("sunsetDisplayAspect", 10),
    ("sunsetSafeHorizontal", 20),
    ("sunsetSafeVertical", 20),
    ("sunsetButtonsHorizontal", 20),
    ("sunsetButtonsVertical", 20),
    ("sunsetInterfaceHorizontal", 20),
    ("sunsetInterfaceVertical", 20),
];
