# sunset-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/sunset-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  sunset-engine,
  version,
  polyformShield,
}:
rustPlatform.buildRustPackage {
  pname = "sunset-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=sunset-server"
    "--bin=sunset-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe sunset-engine} $out/bin/sunset-engine
  '';

  passthru.engine = sunset-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with Sunset, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with sunset-prepare (docs/hosting.md).
    '';
    homepage = "https://sunset.nureinfach.net";
    license = polyformShield; # flake.nix
    mainProgram = "sunset-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
