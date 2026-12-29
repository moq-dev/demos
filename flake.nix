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
    quest.url = "github:kixel-ai/quest";
  };

  outputs =
    {
      self,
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
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers.override {
            withFirefox = false;
            withWebkit = false;
            withChromiumHeadlessShell = false;
          }}";
        in
        {
          # Deploy with the locked CLI without installing it in every worktree.
          packages.wrangler = pkgs.wrangler;
          shell = {
            inherit PLAYWRIGHT_BROWSERS_PATH;
            packages = with pkgs; [
              nodejs_24
              pkg-config
              cmake
              clang
            ];
          };
          devShells.smoke = pkgs.mkShell {
            inherit PLAYWRIGHT_BROWSERS_PATH;
            nativeBuildInputs = with pkgs; [
              bun
              just
            ];
          };
        };
    };
}
