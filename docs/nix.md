# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds Sunset from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `sunset-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `sunset-server` | `sunset-server`, with `sunset-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `sunset-engine` | The server build of the game alone | Linux, macOS |
| `sunset-prepare` | `sunset-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `sunset-client` | The game and `sunset-ctl` | Linux, macOS |

```sh
nix run github:sunrise-org/sunrise#sunrise-server -- --version
nix profile install github:sunrise-org/sunrise#sunrise-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

Sunset is under the PolyForm Shield licence ([LICENSING.md](../LICENSING.md)), which nixpkgs counts as unfree. The
flake's own packages, checks and module build as they are. With the overlay, your nixpkgs decides: allow these
packages, for example with `nixpkgs.config.allowUnfreePredicate = pkg: lib.hasPrefix "sunset-" (lib.getName pkg);`.

## Preparing the game files

`sunset-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$SUNSET_PREPARE_ROOT`, by default `~/.local/share/sunset-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
sunset-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/sunset/26.3
```

## A server on NixOS: `services.sunset-server`

```nix
{
  inputs.sunset.url = "github:sunrise-org/sunrise";

  outputs = { nixpkgs, sunset, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        sunset.nixosModules.sunset-server
        {
          services.sunset-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/sunset/26.3";  # the folder sunset-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/sunset-server` (`dataDir`), owned by the `sunset-server` user. The first
  start writes `server.toml` from `init`, as `sunset-server init` would. Every start then sets `port`,
  `resources` and `settings` with `sunset-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `sunset-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u sunset-server sunset-server --dir /var/lib/sunset-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`SUNSET_NO_UPDATE_CHECK=1`) and `sunset-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `sunset-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `sunset-server` user.

```nix
services.sunset-server.prepare = {
  enable = true;
  serverJar = "/srv/sunset/server.jar";
  minecraftDir = "/srv/sunset/minecraft";
};
```

It writes `/var/lib/sunset-server/game-files`, and runs again only when the `sunset-prepare` package or
those paths change. The `sunset-server-prepare` unit has no network at all: nothing is ever downloaded.
