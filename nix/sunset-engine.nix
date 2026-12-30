# The server build of the game (`sunset-client --no-default-features`): the game without sound,
# controllers or Sunset's online extras, so it links neither ALSA nor udev. sunset-server runs it
# headless as `sunset-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
  polyformShield,
}:
rustPlatform.buildRustPackage {
  pname = "sunset-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=sunset-client"
    "--bin=sunset-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/sunset-client $out/bin/sunset-engine
  '';

  meta = {
    description = "Sunset's headless game engine, run by sunset-server";
    homepage = "https://sunset.nureinfach.net";
    license = polyformShield; # flake.nix
    mainProgram = "sunset-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
