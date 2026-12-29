{ pkgs, moqTools }:
pkgs.mkShell {
  packages = moqTools ++ (with pkgs; [
    scons
    wayland-scanner
    python3
    clang
    lld
    pkg-config
    weston
    vulkan-tools
    ffmpeg
    just
    rustc
    cargo
    cmake
    gnumake
    gnupatch
    xz
    shellcheck
  ]);
  # The official archive includes the exact commit in .git/HEAD.
  FLEET_GODOT_ARCHIVE = pkgs.fetchurl {
    url = "https://github.com/godotengine/godot/releases/download/4.7.2-stable/godot-4.7.2-stable.tar.xz";
    sha256 = "a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481";
  };
  FLEET_RADV = "${pkgs.mesa}/share/vulkan/icd.d/radeon_icd.${pkgs.stdenv.hostPlatform.uname.processor}.json";
  FLEET_EGL = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
    pkgs.vulkan-loader
    pkgs.wayland
    pkgs.libxkbcommon
    pkgs.libdecor
  ];
}
