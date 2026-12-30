# sunset-prepare: builds the game files Sunset reads from the player's own Minecraft 26.3 and the
# server jar they downloaded themselves. Nothing of Mojang's is fetched or packaged here.
#
# It works in a "root": research-lock.json (the pinned jars' hashes), the exporters' Java sources it
# compiles against those jars, and a writable .local/ for its scratch files. The store is read-only, so
# the package keeps that root in share/sunset/prepare and bin/sunset-prepare (sunset-prepare.sh)
# copies it somewhere writable unless --root is given. The exporters need a JDK of the pinned Java
# version (25): the default JAVA_HOME.
{
  lib,
  stdenv,
  rustPlatform,
  callPackage,
  coreutils,
  jdk25_headless,
  version,
  polyformShield,
}:
rustPlatform.buildRustPackage {
  pname = "sunset-prepare";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=sunset-prepare"
    "--bin=sunset-prepare"
  ];

  doCheck = false;

  postInstall = ''
    root=$out/share/sunset/prepare
    install -Dm444 research-lock.json -t $root
    install -Dm444 crates/sunset-prepare/src/exporters.rs -t $root/crates/sunset-prepare/src
    mkdir -p $root/mods/sunset/src/test
    cp -r mods/sunset/src/test/java $root/mods/sunset/src/test/

    mkdir -p $out/libexec
    mv $out/bin/sunset-prepare $out/libexec/sunset-prepare
    substitute ${./sunset-prepare.sh} $out/bin/sunset-prepare \
      --subst-var out \
      --subst-var-by shell ${stdenv.shell} \
      --subst-var-by coreutils ${coreutils} \
      --subst-var-by java ${jdk25_headless}
    chmod +x $out/bin/sunset-prepare
  '';

  passthru.java = jdk25_headless;

  meta = {
    description = "Prepare Sunset's game files from your own copy of Minecraft: Java Edition 26.3";
    homepage = "https://sunset.nureinfach.net";
    license = polyformShield; # flake.nix
    mainProgram = "sunset-prepare";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
