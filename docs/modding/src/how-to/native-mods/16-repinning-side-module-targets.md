# Repinning native targets for gameplay crates

Gameplay code lives in three crates so each side's private state stays behind Rust's crate boundary: `sunset_gameplay_common` (shared gameplay), `sunset_gameplay` (server gameplay), and `sunset_client_gameplay` (client gameplay). Manifest target strings and SDK catalogs resolve against the declaring crate, module, and `impl` receiver type, and require the canonical path. For a full step-by-step migration walkthrough with before/after rewrites, target-map lookups, and removed slots, see [Moving a native mod to the gameplay crates](17-moving-to-the-gameplay-crates.md).

## Canonical paths

Each gameplay crate mounts its modules from `src/lib.rs` through `pub mod game;`:

- **Shared gameplay (`crates/sunset-gameplay-common/src/game/`):** `sunset_gameplay_common::game::<module>::…`, with game type `CommonGame<'_>` and shared extension traits bounded by `SideGame<'_>`.
- **Server gameplay (`crates/sunset-gameplay/src/game/`):** `sunset_gameplay::game::server_side::<module>::…` (and `sunset_gameplay::game::native_hooks::…` for server hook adapters), with game type `ServerGame<'_>` (`{ common, server }`) and state module `sunset_gameplay::game::server_side` (`crates/sunset-gameplay/src/game/server_side.rs`, `ServerState`).
- **Client gameplay (`crates/sunset-client-gameplay/src/game/`):** `sunset_client_gameplay::game::client_side::<module>::…` (and `sunset_client_gameplay::game::native_hooks::…` for client hook adapters), with game type `ClientGame<'_>` (`{ common, client }`) and state module `sunset_client_gameplay::game::client_side` (`crates/sunset-client-gameplay/src/game/client_side.rs`, `ClientState`).
- **Split files:** modules that hold code for more than one crate split by file stem (`<stem>_common.rs`, `<stem>_server.rs`, `<stem>_client.rs`, or `mod_{common,server,client}.rs`). Follow the `mod` and `#[path]` declarations in that crate's `src/game.rs`, `server_side.rs`, or `client_side.rs` (a `pub use` re-export does not change the declaring module path).
- **Inherent and trait receivers:** inherent methods use the exact receiver type spelled on the `impl` block (for example `ServerGame<'_>`, `crate::game::ServerGame<'_>`, `ClientGame<'_>`, or `CommonGame<'_>`). Trait implementations use `<Type as Trait>::method`.

## Declarations to update in `sunset-mod.toml`

- **[Mixins (`[[native.mixin]]`)](../../concepts/native-route/2-mixins.md#naming-the-target):** update `target` to the declaring crate, module, and receiver spelling in the target build's `functions.json` (`.sunset/cache/<build>/build-data/functions.json`). Update helper parameter types and `bindings` `ty` strings to match the method's receiver (`&mut crate::game::ServerGame<'_>`, `&mut ServerGame<'_>`, `&mut ClientGame<'_>`, or `&mut CommonGame<'_>`), and read side state through `game.server` or `game.client` (and shared state through `game.common` or `Deref`).
- **[Bridges (`[[native.bridge]]`)](../../concepts/native-route/4-bridges.md):** update `target` to the declaring crate and module for field bridges (`sunset_gameplay::game::server_side::ServerState`, `sunset_client_gameplay::game::client_side::ClientState`, `sunset_gameplay_common::game::CommonGame`, `sunset_gameplay::game::ServerGame`, `sunset_client_gameplay::game::ClientGame`, or a struct in a side module) and `INVOKE` bridges.
- **[Support modules (`[[native.module]]`)](../../concepts/native-route/5-support-modules.md):** set `file` to the source file in its owning crate (`crates/sunset-gameplay-common/src/…`, `crates/sunset-gameplay/src/…`, or `crates/sunset-client-gameplay/src/…`).
- **Explicit `[[internals]]` entries:** update canonical paths to the declaring crate and module. Confirm each key against the pinned build's `internals.json` (`.sunset/cache/<build>/build-data/internals.json`), since an item's path follows the crate and module holding its declaration or `impl`.

## Steps to repin a native mod

1. **Pin the target build:** run `cargo sunset-mod pin <build>`. `pin` updates `[native] sunset` and refreshes hashes for declarations that resolve on the target build, reporting unresolvable paths as `missing` with their old hashes untouched.
2. **Locate moved targets and update declarations:** look up each unresolvable target in the pinned build's `functions.json` and `internals.json` under `.sunset/cache/<build>/build-data/`, matching the crate (`sunset_gameplay_common`, `sunset_gameplay`, or `sunset_client_gameplay`), declaring module, and `impl` receiver type. Update affected `[[native.mixin]]`, `[[native.bridge]]`, `[[native.module]]`, and explicit `[[internals]]` entries in `sunset-mod.toml`, along with any helper signatures and `game.common` / `game.server` / `game.client` field accesses under `src/`.
3. **Regenerate internal hashes:**
   - If your mod uses discovered internals, run `cargo sunset-mod internals sync` to replace `internals` with compiler-discovered paths, kinds, and hashes for the pinned build.
   - If your mod declares explicit hashed `[[internals]]` entries without `internals sync`, refresh every rewritten entry's hash with `cargo sunset-mod internals add <new-path>…` (pass `--kind <kind>` if a path is ambiguous), or re-run `cargo sunset-mod pin <build>` after updating the paths (when the mod has no `[[native.module]]` rows).
4. **Verify and rebuild:** run `cargo sunset-mod check` to validate declarations and refreshed internal hashes, then run `cargo sunset-mod build` to compile the package and regenerate `uses.json` with the target build's `made_for` id, internal hashes, and split function digests (see [Fitting another build](../../reference/sdk/04-fit.md); mods with `[[native.module]]` or `[[native.bridge]]` target one build only and pack no `uses.json`). Follow [`E_FINGERPRINT`](../../concepts/native-route/2-mixins.md#fields) for any fingerprinted mixin whose digest differs on the target build.

## Crate boundaries and side separation

`sunset-gameplay` (server) and `sunset-client-gameplay` (client) both depend on `sunset-gameplay-common`, and neither side crate depends on the other. The entry crate `sunset-client` wires them together (with `sunset-client-gameplay` optional so dedicated server builds omit client code completely).

- Because each gameplay crate compiles its own mirror when building function-replacement patches, a `[[native.module]]` or `[[native.bridge]]` belongs to the gameplay crate whose file or type it targets, and helpers see items in that crate (plus `sunset_gameplay_common` from a server or client crate).
- A client-only target in `sunset_client_gameplay` exists only in desktop builds, not in dedicated server builds (`--no-default-features`).
