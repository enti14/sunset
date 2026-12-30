//! `SUNSET_TOOL_CHANNEL` names the release a build is published to; only the rolling `mod-tool`
//! release sets it, and `self-update` follows only that release. The commit a build is made from
//! is `sunset_native_build::contract::TOOL_COMMIT`.
fn main() {
    println!("cargo:rerun-if-env-changed=SUNSET_TOOL_CHANNEL");
    let channel = std::env::var("SUNSET_TOOL_CHANNEL").unwrap_or_default();
    println!("cargo:rustc-env=SUNSET_TOOL_CHANNEL={channel}");
}
