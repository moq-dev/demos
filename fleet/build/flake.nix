{
  description = "Pinned build shell for the Godot 4 Fleet Vulkan bridge";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
  outputs = { self, nixpkgs }:
    let systems = [ "x86_64-linux" "aarch64-linux" ];
    in builtins.listToAttrs (map (system: {
      name = system;
      value = let pkgs = import nixpkgs { inherit system; };
      in { devShells.default = pkgs.mkShell {
        packages = with pkgs; [
          clang lld git ninja pkg-config python3 scons just
          wayland wayland-protocols wayland-scanner libxkbcommon libdecor
          vulkan-headers vulkan-loader mesa weston ffmpeg
        ];
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.vulkan-loader pkgs.mesa pkgs.wayland pkgs.libxkbcommon pkgs.libdecor
        ];
        shellHook = ''
          export FLEET_GODOT_VERSION=4.7.2
          export FLEET_GODOT_SOURCE_COMMIT=ed1daf0bf001b61586d9930840f2f1394092c079
          export FLEET_GODOT_SOURCE_SHA256=a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481
          export FLEET_RADV=${pkgs.mesa}/share/vulkan/icd.d/radeon_icd.''${pkgs.stdenv.hostPlatform.uname.processor}.json
          export FLEET_EGL=${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json
        '';
      }; };
    }) systems);
}
