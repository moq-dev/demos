{ pkgs, rustToolchain }:
let
  inherit (pkgs) lib;
  root = ../..;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };
  members = (lib.importTOML ../../Cargo.toml).workspace.members;
  rattleCrates = [
    "boy_core"
    "demos_follower"
    "demos_lease"
  ];
  excludedRattle = lib.filter (
    m: lib.hasPrefix "rattle/" m && !lib.elem (lib.removePrefix "rattle/" m) rattleCrates
  ) members;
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
        ../../shared/gpu-bridge/Cargo.toml
      ]
      ++ lib.concatMap (crate: [
        (lib.fileset.fileFilter (file: file.hasExt "rs") (root + "/rattle/${crate}/src"))
        (lib.fileset.fileFilter (file: file.hasExt "rs") (root + "/rattle/${crate}/generated"))
      ]) rattleCrates
      ++ map (member: root + "/${member}/Cargo.toml") members
    );
  };
  # Excluded manifests that rely on Cargo's implicit library path.
  postPatch = ''
    for dir in ${lib.escapeShellArgs ([ "shared/gpu-bridge" ] ++ excludedRattle)}; do
      mkdir -p "$dir/src"
      touch "$dir/src/lib.rs"
    done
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
