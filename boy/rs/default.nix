{ pkgs, rustToolchain }:
let
  inherit (pkgs) lib;
  root = ../..;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };
  members = (lib.importTOML ../../Cargo.toml).workspace.members;
in
rustPlatform.buildRustPackage {
  pname = "moq-boy";
  version = (lib.importTOML ./Cargo.toml).package.version;
  # List every input in the `boy` filter of .github/workflows/check.yml too, or its changes go unbuilt.
  src = lib.fileset.toSource {
    inherit root;
    # Cargo resolves the whole workspace, but only compiles Boy and its path dependencies.
    fileset = lib.fileset.unions (
      [
        ../../Cargo.toml
        ../../Cargo.lock
        ./src
        ./benches
        ../wire.json
        ../../shared/rs/src
        ../../rattle
        ../../shared/gpu-bridge/Cargo.toml
      ]
      ++ map (member: root + "/${member}/Cargo.toml") members
    );
  };
  # The bridge manifest relies on Cargo's implicit library path.
  postPatch = ''
    mkdir -p shared/gpu-bridge/src
    touch shared/gpu-bridge/src/lib.rs
  '';
  cargoLock.lockFile = ../../Cargo.lock;
  buildFeatures = [
    "openh264"
    "jemalloc"
  ];
  # Build the locked profiling allocator instead of using a system jemalloc.
  dontCargoUseSystemLibs = true;
  cargoBuildFlags = [ "--package=moq-boy" ];
  cargoTestFlags = [ "--package=moq-boy" ];
  nativeBuildInputs = [
    pkgs.cmake
    pkgs.pkg-config
    pkgs.removeReferencesTo
  ];
  # Drop references to Rust sources in panic messages from the runtime closure.
  postFixup = ''
    remove-references-to -t ${rustToolchain} $out/bin/moq-boy
  '';
  disallowedReferences = [ rustToolchain ];
  meta.mainProgram = "moq-boy";
}
