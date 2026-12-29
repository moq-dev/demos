{
  description = "Pinned build shell for the Godot 4 Fleet Vulkan bridge";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
  outputs = { self, nixpkgs }:
    let systems = [ "x86_64-linux" "aarch64-linux" ];
    in builtins.listToAttrs (map (system: {
      name = system;
      value = let pkgs = import nixpkgs { inherit system; };
      in { devShells.default = pkgs.mkShell {
        packages = with pkgs; [ clang lld git ninja pkg-config python3 vulkan-headers ];
        shellHook = ''
          export FLEET_GODOT_VERSION=4.7.2
          export FLEET_GODOT_SOURCE_COMMIT=ed1daf0bf001b61586d9930840f2f1394092c079
          export FLEET_GODOT_SOURCE_SHA256=e954996374cbd1cb5d72e0e3781cc537408e6ce73b010b12c6c2f308a820690a
        '';
      }; };
    }) systems);
}
