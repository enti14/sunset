//! Sunset's part of runtime.rs: what Sunset adds there lives here, so a sync with Sunset meets
//! only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl Runtime {
    /// Sunset's Android start: the native libraries' packages beside `native` and the built-in
    /// mods' beside `builtin` (each path's `sunset-native-mods/<id>/`), as
    /// [`Runtime::load_with_builtins`] reads both beside one executable. A phone has no
    /// executable: the libraries Compile made and the built-ins the APK carries live in folders of
    /// their own.
    pub fn load_split(
        native: &Path,
        built: &[BuiltMod],
        builtin: &Path,
        builtins: &[BuiltMod],
    ) -> Result<Self, RuntimeError> {
        let mut runtime = Self::load_with_builtins(native, built, &[])?;
        if !builtins.is_empty() {
            let own = Self::load_with_builtins(builtin, &[], builtins)?;
            runtime.built.extend(own.built);
            runtime.packages.extend(own.packages);
        }
        Ok(runtime)
    }
}
