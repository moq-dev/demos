{
  description = "Media over QUIC demos: CARLA teleop, MoQ Boy, hang.live, moq.pub, moq.watch, and Voice AI";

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
          system = pkgs.stdenv.hostPlatform.system;
          moqPackages = moq.packages.${system};
          upstream = (pkgs.lib.importTOML ./snek.toml).upstream.snek;
          tags = builtins.attrNames upstream.pins;
          tag =
            assert builtins.length tags == 1;
            builtins.head tags;
          # SHA256SUMS from the pinned release, indexed by proving host.
          hashes = {
            aarch64-darwin = "0ceb1282523beeb8fb7bd65e7f1053184b9f3bf3b796692b4e65958567280a6b";
            aarch64-linux = "027546fdab338a213f7caad7d26491b9ac547e9fcb42a8c64d00f9b6cbf2afdc";
            x86_64-linux = "eccbce8b7040e0699750a79975c0df183d973e8201882f5bde508887f5c99d79";
          };
          archive = pkgs.fetchurl {
            url = "${upstream.url}/releases/download/${tag}/snek-${system}.tar.gz";
            name = "${tag}-${system}.tar.gz";
            sha256 = hashes.${system};
          };
          snek = pkgs.runCommand tag { } ''
            mkdir -p "$out/bin"
            tar -xzf ${archive} -C "$out/bin" snek
          '';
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
          packages = {
            stage-godot = pkgs.godot.out;
          }
          // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (fleet // stage // { inherit moq-boy; });
          shell = {
            DEMOS_DEV_SHELL = "1";
            packages =
              moqTools
              ++ pkgs.lib.optional (builtins.hasAttr system hashes) snek
              ++ [
                pkgs.curl
                pkgs.nodejs_24
                pkgs.pkg-config
                pkgs.cmake
                pkgs.clang
                # Exposed in the default shell so check-pack-consumer does not nest `nix develop .#web`.
                # Keep the wrangler.jsonc schema URLs in sync when this version changes.
                pkgs.wrangler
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
          # Single-shell deploy environment: builds, uploads, smokes preview URLs, and promotes with one Nix eval.
          devShells.deploy = pkgs.mkShellNoCC {
            inherit PLAYWRIGHT_BROWSERS_PATH;
            packages = with pkgs; [
              bun
              jq
              just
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
          # Single-shell CI smoke environment: builds moq-boy and runs Playwright smokes without nesting nix develop.
          devShells.smoke-ci = pkgs.mkShell {
            inherit PLAYWRIGHT_BROWSERS_PATH;
            packages = moqTools ++ [
              rustToolchain
              pkgs.bun
              pkgs.just
              pkgs.pkg-config
              pkgs.cmake
              pkgs.clang
            ];
          };
        };
    };
}
