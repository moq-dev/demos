{
  description = "Media over QUIC demos: CARLA teleop, MoQ Boy, MoQ World, hang.live, moq.pub, moq.watch, and Voice AI";

  nixConfig = {
    extra-substituters = [
      "https://nix.moq.dev"
      "https://nix.kixel.quest"
    ];
    extra-trusted-public-keys = [
      "nix.moq.dev-1:BZ0DtCypDFv1ESX3hxuB42yc0vitSA1YHojSmVwB5bk="
      "nix.kixel.quest-2:VxG5pPqlpBKsAoH+pudaBvTehL5DRBbkMtblKZnK8qY="
    ];
    fallback = true;
  };

  inputs = {
    # quest's nixpkgs, so every repository's dev shell gets the same C compiler and mbx
    # shares build scripts, proc-macros, and the crates built on them across repositories.
    nixpkgs.follows = "quest/nixpkgs";
    # Keep the upstream toolchain so both release binaries substitute from nix.moq.dev.
    moq.url = "github:moq-dev/moq";
    quest.url = "github:kixel-ai/quest";
  };

  outputs =
    {
      self,
      moq,
      nixpkgs,
      quest,
      ...
    }:
    quest.lib.mkFlake {
      inherit self nixpkgs;
      rust = {
        tools = true;
      };
      # Biome and TypeScript come from package.json so workspace tooling matches lockfile versions.
      ts = {
        tsc = false;
        biome = false;
        checkBunPin = false;
      };
      python = true;
      perSystem =
        {
          pkgs,
          rustToolchain,
          ...
        }:
        let
          moqPackages = moq.packages.${pkgs.stdenv.hostPlatform.system};
          moqTools = [
            moqPackages.moq-relay
            moqPackages.moq
          ];
          moq-boy = import ./boy/rs { inherit pkgs rustToolchain; };
          fleet = import ./fleet/build { inherit pkgs rustToolchain moqTools; };
          stage = import ./stage/build { inherit pkgs moqTools; };
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers.override {
            withFirefox = false;
            withWebkit = false;
            withChromiumHeadlessShell = false;
          }}";
        in
        {
          packages = pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (
            fleet // stage // { inherit moq-boy; }
          );
          shell = {
            packages = moqTools ++ [
              pkgs.nodejs_24
              pkgs.pkg-config
              pkgs.cmake
              pkgs.clang
              # Replaces the preset interpreter of the same name to add hypothesis.
              (pkgs.python3.withPackages (ps: [
                ps.hypothesis
                ps.pytest
                ps.pytest-asyncio
                ps.pytest-timeout
              ]))
            ];
          };
          # What `just fleet-bridge-gpu` needs, including the patched engine.
          devShells.fleet = pkgs.mkShell {
            packages =
              moqTools
              ++ (with pkgs; [
                weston
                ffmpeg
                just
                python3
                clang
                pkg-config
                cmake
              ])
              ++ [ rustToolchain ];
            VK_LAYER_PATH = "${pkgs.vulkan-validation-layers}/share/vulkan/explicit_layer.d";
            GODOT_BIN = pkgs.lib.getExe fleet.fleet-godot;
            FLEET_RADV = "${pkgs.mesa}/share/vulkan/icd.d/radeon_icd.${pkgs.stdenv.hostPlatform.uname.processor}.json";
            FLEET_EGL = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
              pkgs.vulkan-loader
              pkgs.wayland
              pkgs.libxkbcommon
              pkgs.libdecor
            ];
          };
          # Miri ships only with nightly. Keep it out of the default shell's pinned toolchain.
          devShells.miri = pkgs.mkShell {
            packages = [
              pkgs.just
              pkgs.cmake
              pkgs.clang
              (
                (quest.inputs.rust-overlay.lib.mkRustBin { } pkgs.buildPackages)
                .nightly."2026-12-01".minimal.override
                  {
                    extensions = [
                      "miri"
                      "rust-src"
                    ];
                  }
              )
            ];
          };
          devShells.web = pkgs.mkShellNoCC {
            packages = with pkgs; [
              bun
              jq
              just
              # Keep the wrangler.jsonc schema URLs in sync when this version changes.
              wrangler
            ];
          };
          devShells.smoke = pkgs.mkShell {
            inherit PLAYWRIGHT_BROWSERS_PATH;
            nativeBuildInputs = moqTools ++ [
              pkgs.bun
              pkgs.just
            ];
          };
        };
    };
}
