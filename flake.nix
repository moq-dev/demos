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
          ...
        }:
        let
          moqPackages = moq.packages.${pkgs.stdenv.hostPlatform.system};
          moqTools = [
            moqPackages.moq-relay
            moqPackages.moq
          ];
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers.override {
            withFirefox = false;
            withWebkit = false;
            withChromiumHeadlessShell = false;
          }}";
        in
        {
          shell = {
            packages = moqTools ++ [
              pkgs.nodejs_24
              pkgs.pkg-config
              pkgs.cmake
              pkgs.clang
            ];
          };
          devShells.fleet = import ./fleet/build/shell.nix { inherit pkgs moqTools; };
          devShells.web = pkgs.mkShellNoCC {
            packages = with pkgs; [
              bun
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
