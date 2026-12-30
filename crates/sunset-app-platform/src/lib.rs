//! Sunset's parts above Sunset's engine. Each is registered through one of Sunset's platform
//! registries (`sunset_platform`, docs/layers.md "Platform registries"), as sunset-official
//! registers Sunset's own parts, so that no engine file carries them and a sync with Sunset
//! meets none of them. Sunset's Android entry (crates/sunset-client/src/android_lib.rs
//! `register_parts`) calls [`register`] before the game starts.
//!
//! For now this is Sunset's text: the keys of Sunset's screens and options, and Sunset's
//! translations of them, in `assets/lang/<code>.json`. Sunset's own lang files stay as Sunset
//! has them. A key Sunset's files have as well would lose to the engine's text (and the lang
//! tests refuse it), so every key here is Sunset's alone.
use sunset_platform::lang;

/// Sunset's lang files, one per language, `en_us` the reference.
pub static LANG: &lang::Files = include!(concat!(env!("OUT_DIR"), "/locales.rs"));

/// Registers Sunset's parts with the game. Before the game starts: a later call is refused.
pub fn register() -> [Result<(), sunset_platform::hooks::TooLate>; 1] {
    [lang::register(LANG)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_registered_and_english_is_the_reference() {
        assert!(LANG.len() > 50, "only {} lang files", LANG.len());
        let english = LANG
            .iter()
            .find(|(code, _)| *code == "en_us")
            .expect("en_us.json");
        assert!(english.1.contains("\"sunset.credits.sunset\""));
        for (code, json) in LANG {
            assert!(
                json.trim_start().starts_with('{'),
                "{code}.json is no JSON object"
            );
        }
    }
}
