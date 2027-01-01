# Fleet visual review

From the repository root, enter `nix develop .#fleet` on a Linux Vulkan host with a
Wayland display. Put `cwebp` (libwebp) on PATH for the offline image export. On AMD
the shell provides the packaged drivers used below. If there is no desktop session, start
`__EGL_VENDOR_LIBRARY_FILENAMES="$FLEET_EGL" weston --backend=headless --renderer=gl --width=1600 --height=900 --idle-time=0`
in the same shell environment and point `WAYLAND_DISPLAY` at its socket. Godot's
own `--headless` driver has no render target.

```sh
export VK_DRIVER_FILES="$FLEET_RADV"  # AMD only
scene=$(nix build --no-link --print-out-paths .#fleet-sim)
"$GODOT_BIN" --display-driver wayland --rendering-method forward_plus \
  --rendering-driver vulkan --audio-driver Dummy --disable-vsync --path "$scene" -- \
  --capture-dir "$PWD/.tmp/fleet-captures"
```

This offline pass needs no running worker, bridge socket or encoder sessions. It renders the
chase transforms, the inspection angle and the overview at 1280×720 (`.png`) and 426×240
(`_sd.png`). The SVGs below contain JPEG previews of the larger frames.
On headless Weston I also saw intermittent stalls in Godot's Wayland shutdown after
all files were written. Use a fresh output directory and verify a clean exit when
refreshing these files.

## Inspection on the RX 9070

Compared with main at 3a8f1a7 using Godot 4.7.2 Forward+ and Mesa 26.3.2 at both resolutions.

- [Truck](visual-review/car_pov.svg) — the roof and rear IDs remain readable at SD.
  The edge stripe separates asphalt from the apron, even where sunlight washes out concrete.
- [Robot](visual-review/robot_pov.svg) — yellow dock edges and numbered shutters distinguish
  the bays in shade. The nearest sign extends past the left of the frame.
- [Drone](visual-review/drone_pov.svg) — the yellow hull and navigation lights stand out over
  the road. At SD the tiny roof number is harder to read than the hull color.
- [Robot inspection](visual-review/robot_side.svg) — the camera follows the local X axis,
  showing both wheel stations and clearance under the chassis.
- [Overview](visual-review/yard_overview.svg) — trees and industrial buildings replace the
  empty perimeter. Their silhouettes are intentionally simple and repeat in the distance.
- [Aerial](visual-review/yard_aerial.svg) — lane arrows, containers and the canopy line up
  with the layout. Only static objects cast shadows. The roof occludes the loading bays.

## Minimap registration

Copy the generated [WebP](yard_aerial.webp) and [bounds](yard_aerial.json) here together after
changing the yard. The orthographic frame is 1008×720, 12 pixels per metre. The JSON gives
the **outer edges** in metres. X increases rightward and Z downward. In a display area of
width W and height H, use `u = W * (x - minX) / (maxX - minX)` and
`v = H * (z - minZ) / (maxZ - minZ)`. Preserve the 7:5 aspect ratio. Neither the
lossless review PNG nor the WebP contains agents, beacons or their contact patches.

The headless test projects the four corners and checks every agent mesh after enabling
pilot beacons. The offline contract test compares the WebP dimensions and JSON with
[the layout](yard_layout.json). These tests cannot detect stale artwork inside the bounds.
