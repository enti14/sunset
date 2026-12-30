# Build a local mod SDK

Use a local SDK to build a native mod for a Sunset commit that has no published SDK. The mod tool
reads a signed `sdk-<commit>` folder on your machine instead of looking for a release.

## Build the SDK from your checkout

Commit the game changes you want the mod to use. Every SDK input comes from a temporary checkout
of `HEAD`, so local edits and untracked files are left out. Use the Rust version
in `tools/ci/rust-version`. For this Linux example you also need Bash,
Python 3.11 or later, OpenSSL with Ed25519 support, and the ALSA and udev development headers
(`libasound2-dev` and `libudev-dev` on Debian and Ubuntu). No Minecraft files are needed to build the SDK.

From the root of the Sunset checkout, pick a new output folder:

```sh
commit=$(git rev-parse HEAD)
sdk_base="$PWD/target/developer-sdk-$commit"
tools/developer_sdk.sh "$sdk_base"
```

This builds the client libraries for your machine and assembles the compiled SDK, API source and
hook catalog into `sdk-<commit>/`. It signs the SDK with a throwaway key and saves the **public** key
as `developer-key.pub`. The base also contains a `nightly/sdk.json` pointer so commands that default
to Nightly find your local build.

## Use the SDK from a mod

Build the mod tool in **debug** mode. Only a debug build accepts `SUNSET_SDK_TRUSTED_KEY`; a release
build trusts only Sunset's release keys. The debug tool still checks the signature and the assets'
checksums. Trust only a key from an SDK you built or otherwise trust.

```sh
cargo build --locked -p cargo-sunset-mod
export PATH="$PWD/target/debug:$PATH"
export SUNSET_SDK_BASE="$sdk_base"
SUNSET_SDK_TRUSTED_KEY=$(cat "$sdk_base/developer-key.pub")
export SUNSET_SDK_TRUSTED_KEY
```

If you build Cargo output elsewhere, use its `debug/` folder on `PATH` instead. `SUNSET_SDK_BASE`
points to the **parent** of `sdk-<commit>/`, not the release folder itself. Keep these settings in the
shell you use for the mod. In a folder outside the Sunset checkout:

```sh
cargo sunset-mod new greeter --template native --sunset "$commit"
cd greeter
cargo sunset-mod check
cargo sunset-mod hooks player_logged_in
cargo sunset-mod build
cargo sunset-mod check --build "$commit"
cargo sunset-mod pin "$commit"
cargo sunset-mod check
cargo check
```

`new` pins the mod to the commit and unpacks the SDK's API source into `.sunset/sdk/api`. The
generated `Cargo.toml` points there, so plain `cargo check` and your editor can use it without linking
the game. In a fresh clone or after `pin`, run `cargo sunset-mod check` to fetch the pinned source
again. `build` links against the compiled SDK and writes the `.smod` under `target/sunset-mod/`.

Here `check --build` and `pin` name the same build the mod already pins. To compare two builds, their SDKs must be
available from the same `SUNSET_SDK_BASE`. Each invocation uses one base and trusts at most one
extra key. This recipe makes a separate base and key for each local SDK, so it cannot compare two
independently built local SDKs as they are.

To start the game with the mod, see [Run it](../../start/first-mod.md#6-run-it); that step needs
resources prepared from your own copy of Minecraft.
