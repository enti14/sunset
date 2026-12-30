//! Embeds Sunset's Windows and macOS resources in the `sunset-client` executable.
#[path = "../../packaging/macos/exe.rs"]
mod macos_exe;
#[path = "../../packaging/windows/exe.rs"]
mod windows_exe;

fn main() {
    windows_exe::resources("sunset-client");
    macos_exe::resources("sunset-client");
}
