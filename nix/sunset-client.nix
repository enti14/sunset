# The game (sunset-client, with sound, controllers and Sunset's extras) and sunset-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `sunset-client --resources DIR`, DIR being
# what sunset-prepare wrote.
{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  callPackage,
  alsa-lib,
  udev,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  version,
  polyformShield,
}:
let
  # wgpu and winit open these with dlopen, so the linker never records them.
  dlopened = [
    vulkan-loader
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];
in
rustPlatform.buildRustPackage {
  pname = "sunset-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=sunset-client"
    "--bin=sunset-client"
    "--package=sunset-client-lib"
    "--bin=sunset-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/sunset-client
  '';

  meta = {
    description = "Sunset, Minecraft: Java Edition 26.3 rewritten in Rust, and sunset-ctl";
    homepage = "https://sunset.nureinfach.net";
    license = polyformShield; # flake.nix
    mainProgram = "sunset-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
