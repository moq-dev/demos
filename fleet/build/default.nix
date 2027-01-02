# The patched Godot engine, the simulator's models and the relay worker, each pinned by
# hash so a fresh checkout needs nothing from the host but a kernel GPU driver.
{
  pkgs,
  rustToolchain,
  moqTools,
}:
let
  inherit (pkgs) lib;
  root = ../..;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };
  # The features of the shared bridge that link into Godot, without the CARLA cdylib's tests.
  bridge = rustPlatform.buildRustPackage {
    pname = "gpu-bridge";
    version = "0.1.0";
    src = lib.fileset.toSource {
      root = root + "/shared/gpu-bridge";
      fileset = lib.fileset.unions [
        (root + "/shared/gpu-bridge/Cargo.toml")
        (root + "/shared/gpu-bridge/Cargo.lock")
        (root + "/shared/gpu-bridge/src")
        (root + "/shared/gpu-bridge/include")
      ];
    };
    cargoLock.lockFile = root + "/shared/gpu-bridge/Cargo.lock";
    cargoBuildFlags = [ "--lib" ];
    # `just fleet-bridge-gpu` runs the tests, on a GPU.
    doCheck = false;
  };
  mesa = {
    radv = "${pkgs.mesa}/share/vulkan/icd.d/radeon_icd.${pkgs.stdenv.hostPlatform.uname.processor}.json";
    egl = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
  };
  # Panic messages name the standard library's sources, which would ship the whole toolchain.
  forgetRust = "remove-references-to -t ${rustToolchain}";
  libraries = [
    pkgs.vulkan-loader
    pkgs.wayland
    pkgs.libxkbcommon
    pkgs.libdecor
  ];

  fleet-godot = pkgs.llvmPackages.stdenv.mkDerivation {
    pname = "fleet-godot";
    version = "4.7.2";
    src = pkgs.fetchurl {
      url = "https://github.com/godotengine/godot/releases/download/4.7.2-stable/godot-4.7.2-stable.tar.xz";
      sha256 = "a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481";
    };
    patches = [ ./patches/godot-4.7.2-vulkan-bridge.patch ];
    postPatch = ''
      cp -r ${./module} modules/fleet_bridge
      chmod -R u+w modules/fleet_bridge
      mkdir modules/fleet_bridge/{include,lib}
      cp ${bridge.src}/include/gpu_bridge.h modules/fleet_bridge/include/
      ln -s ${bridge}/lib/libgpu_bridge.a modules/fleet_bridge/lib/
      patchShebangs platform/linuxbsd
    '';
    nativeBuildInputs = [
      pkgs.scons
      pkgs.pkg-config
      pkgs.lld
      pkgs.wayland-scanner
      pkgs.autoPatchelfHook
      pkgs.removeReferencesTo
    ];
    buildInputs = libraries;
    # Godot opens these at runtime rather than linking them.
    runtimeDependencies = libraries;
    enableParallelBuilding = true;
    dontUseSconsInstall = true;
    sconsFlags = [
      "platform=linuxbsd"
      "target=template_release"
      "optimize=speed"
      "use_llvm=yes"
      "linker=lld"
      "lto=none"
      "debug_symbols=no"
      "import_env_vars=PATH,PKG_CONFIG_PATH,NIX_CC,NIX_CFLAGS_COMPILE,NIX_LDFLAGS,NIX_BINTOOLS"
      "modules_enabled_by_default=no"
      "module_fleet_bridge_enabled=yes"
      "module_gdscript_enabled=yes"
      "module_glslang_enabled=yes"
      "module_gltf_enabled=yes"
      "module_text_server_fb_enabled=yes"
      "module_jpg_enabled=yes"
      "module_godot_physics_3d_enabled=yes"
      "x11=no"
      "wayland=yes"
      "opengl3=no"
      "vulkan=yes"
      "disable_path_overrides=no"
      "accesskit=no"
      "dbus=no"
      "fontconfig=no"
      "alsa=no"
      "pulseaudio=no"
      "speechd=no"
      "udev=no"
      "sdl=no"
    ];
    installPhase = ''
      runHook preInstall
      install -D bin/godot.linuxbsd.template_release.*.llvm $out/bin/godot
      ${forgetRust} $out/bin/godot
      runHook postInstall
    '';
    disallowedReferences = [ rustToolchain ];
    meta.mainProgram = "godot";
  };

  # Checks the scene, its autonomy and its worker socket in the engine built above.
  sanity = pkgs.writeShellApplication {
    name = "fleet-sanity";
    runtimeInputs = [ pkgs.coreutils ];
    text = ''
      HOME=$(mktemp -d)
      export FLEET_IPC_FIXTURE=${../fixtures/ipc.json}
      export HOME FLEET_SIM_SOCKET="$HOME/fleet/sim.sock"
      exec timeout 120 ${lib.getExe fleet-godot} --headless --fixed-fps 30 --path ${fleet-sim} --script tests/sanity.gd
    '';
  };

  # Runs it inside the build sandbox: no GPU, display, network or host packages.
  fleet-headless = pkgs.runCommand "fleet-headless" { } ''
    ${lib.getExe sanity} 2>&1 | tee $out
    grep -q 'Fleet headless sanity passed' $out
  '';

  # The appliance as a container, with nothing in it but its closure.
  fleet-image = pkgs.dockerTools.streamLayeredImage {
    name = "moq-fleet";
    tag = "latest";
    contents = [
      fleet
      sanity
      pkgs.dockerTools.caCertificates
    ];
    extraCommands = "mkdir -m 1777 tmp";
    config.Entrypoint = [ "fleet" ];
  };

  # The Godot project with its models in place.
  fleet-sim = pkgs.runCommand "fleet-sim" { } ''
    cp -r ${
      lib.fileset.toSource {
        root = ../sim;
        fileset = lib.fileset.unions [
          ../sim/fleet_simulator.gd
          ../sim/lidar.gd
          ../sim/yard_layout.json
          ../sim/patrol.gd
          ../sim/yard.gd
          ../sim/paint.gd
          ../sim/main.tscn
          ../sim/project.godot
          ../sim/tests/sanity.gd
        ];
      }
    } $out
    chmod -R u+w $out
    ln -s ${fleet-assets} $out/assets
    # Only the editor writes this, and the engine warns without it.
    mkdir $out/.godot
    echo 'list=[]' >$out/.godot/global_script_class_cache.cfg
  '';

  # The relay worker, and the probe `just fleet-acceptance` measures it with.
  fleet-worker =
    let
      members = (lib.importTOML (root + "/Cargo.toml")).workspace.members;
      rattleCrates = [
        "demos_follower"
        "demos_lease"
      ];
      excludedRattle = lib.filter (
        m: lib.hasPrefix "rattle/" m && !lib.elem (lib.removePrefix "rattle/" m) rattleCrates
      ) members;
    in
    rustPlatform.buildRustPackage {
      pname = "moq-fleet-worker";
      version = "0.1.0";
      # Cargo resolves the whole workspace, but only compiles Fleet and its path dependencies.
      src = lib.fileset.toSource {
        inherit root;
        fileset = lib.fileset.unions (
          [
            (root + "/Cargo.toml")
            (root + "/Cargo.lock")
            ../fixtures
            ../worker
            (root + "/shared/rs/src")
            (root + "/shared/gpu-bridge/Cargo.toml")
            (root + "/shared/gpu-bridge/src")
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
        for dir in ${lib.escapeShellArgs excludedRattle}; do
          mkdir -p "$dir/src"
          touch "$dir/src/lib.rs"
        done
      '';
      cargoLock.lockFile = root + "/Cargo.lock";
      cargoBuildFlags = [
        "--package=moq-fleet-worker"
        "--bin=moq-fleet-worker"
        "--example=fleet_probe"
      ];
      nativeBuildInputs = [
        pkgs.cmake
        pkgs.pkg-config
        pkgs.removeReferencesTo
      ];
      postInstall = ''
        install -D "$(find target -path '*release/examples/fleet_probe' | head -n1)" $out/bin/fleet_probe
      '';
      # The Vulkan encoder opens the loader at runtime.
      postFixup = ''
        patchelf --add-rpath ${lib.makeLibraryPath [ pkgs.vulkan-loader ]} $out/bin/moq-fleet-worker
        ${forgetRust} $out/bin/*
      '';
      disallowedReferences = [ rustToolchain ];
      doCheck = false;
      meta.mainProgram = "moq-fleet-worker";
    };

  # The whole appliance: a compositor, the simulator and the worker under one supervisor.
  fleet = pkgs.writeShellApplication {
    name = "fleet";
    runtimeInputs = moqTools ++ [
      pkgs.bash
      pkgs.python3
      pkgs.vulkan-tools
      pkgs.weston
    ];
    text = ''
      export FLEET_GODOT=${lib.getExe fleet-godot}
      export FLEET_SIM=${fleet-sim}
      export FLEET_WORKER=${lib.getExe fleet-worker}
      export FLEET_PROBE=${fleet-worker}/bin/fleet_probe
      export FLEET_RADV=${mesa.radv} FLEET_EGL=${mesa.egl}
      export GPU_BRIDGE_REQUIRED=1 GPU_BRIDGE_LOADER=${pkgs.vulkan-loader}/lib
      exec bash ${../../shared/gpu-bridge/gpu.sh} python3 ${../run}/"''${FLEET_SCRIPT:-serve}.py" "$@"
    '';
  };

  # Every model `fleet/sim/ASSETS.md` licenses, and nothing else.
  fleet-assets = pkgs.linkFarm "fleet-assets" (
    lib.mapAttrs (name: { url, sha256 }: pkgs.fetchurl { inherit name url sha256; }) (
      lib.importJSON ../sim/assets.json
    )
  );
in
{
  inherit
    fleet
    fleet-assets
    fleet-godot
    fleet-headless
    fleet-image
    fleet-sim
    fleet-worker
    ;
}
