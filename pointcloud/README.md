# Point cloud demo

A live 3D scene streamed over MoQ as points rather than video. The producer publishes a grid of
spatial tiles, each at two levels of detail on tracks of its own. A viewer renders them on its own
GPU and subscribes only to the tiles its camera can see.

```text
producer ──pointcloud/warehouse──▶ relay ──the tiles in view──▶ viewers
```

The reference producer, [`rs/`](rs/), samples a warehouse beside a road: racks, carts, a forklift,
drones, and traffic, with two spinning LiDARs casting rays against all of it. A real sensor works
the same way by publishing the [tracks below](#tracks).

## Running locally

With a relay listening on `http://localhost:4443`:

```bash
just install
just pointcloud-producer                                  # against the local relay
just pointcloud-web                                       # in another terminal
just pointcloud-producer https://relay.example.com/demo   # against another
```

| Flag | Default | |
| --- | --- | --- |
| `--broadcast` | `pointcloud/warehouse` | path of the broadcast |
| `--hz` | `10` | frames per second of each watched track |
| `--coarse-points` | `768` | points in each frame of a coarse tile |
| `--fine-points` | `4096` | points in each frame of a fine tile |

A watched track costs `points × 80 × hz` bits per second. By default that is 0.6 Mbps for a coarse
tile, 3.3 Mbps for a fine one, and 9.9 Mbps for the whole scene in coarse, which is what a zoomed-out
viewer pulls. On a fast network, try more:

```bash
just pointcloud-producer http://localhost:4443 --hz 20 --coarse-points 2048 --fine-points 16384
```

`just pointcloud-smoke` runs the producer, a private relay and the viewer in headless Chromium.

Nothing is computed for a tile nobody watches, and the producer sleeps while nobody watches any.

## Viewer

Drag to orbit, Shift-drag or use two fingers to pan, and scroll or pinch to zoom. With the canvas
focused, use the arrow keys to orbit, WASD to move, +/− to zoom and Home to reset. The camera
orbits until you take control, unless your system requests reduced motion. Use the orbit button
to restart it. Click RGB to cycle through depth and LiDAR intensity.

The map shows the camera direction and subscribed tiles from above. Cyan tiles are fine, amber
ones are coarse, and dark ones cost no bandwidth. The HUD measures live points and tile payload
bits per second. Savings are an estimate comparing the selected tracks' maximum frame sizes with
all tiles at fine detail at the same tick rate. They exclude transport overhead.

Coarse tracks have higher priority to keep the scene visible on slower links. If a nearby tile
delivers fewer than half its target frames over a second (at least three ticks), the viewer switches
it to coarse for at least eight seconds, then retries fine detail one tile at a time. If even coarse tiles
exceed the available bandwidth, lower the producer's point budget or tick rate.

### Embed

With Vite, import the browser element and give it a WebGL2-capable stage:

```html
<script type="module">
    import "@moq/demo-pointcloud/element";
</script>
<moq-pointcloud compact url="https://relay.example.com/demo" broadcast="pointcloud/warehouse"></moq-pointcloud>
```

The default broadcast is `pointcloud/warehouse`. Omit `url` and set `element.connection` before
mounting to share an existing connection. See the [embed contract](../shared/ui/EMBED.md) for
pause, visibility, and theme behavior. For local testing the standalone page also accepts
`?url=…&broadcast=…&compact&paused`.

### Custom controls

The headless controller borrows a `Moq.Connection`. Drive it with monotonic milliseconds and the
viewport aspect ratio. Use the optional renderer with a dedicated WebGL2 context:

```ts
import { PointCloud, Renderer } from "@moq/demo-pointcloud/embed";

const cloud = new PointCloud(connection);
const renderer = new Renderer(gl);
function draw(now: number) {
    cloud.update(gl.drawingBufferWidth / gl.drawingBufferHeight, now);
    renderer.draw(cloud.scene, "RGB");
}
```

Call `draw` on each animation frame. Once the manifest arrives, `cloud.scene.camera` exposes
`orbit`, `pan`, `move`, `zoom`, `reset`, and `auto`. Read `cloud.scene.tiles.active` and
`cloud.scene.tiles.stats` for your own HUD, and `cloud.message` while waiting. Stop the loop and
call `cloud.close()` and `renderer.close()` when done. The connection stays open.

## Tracks

```text
pointcloud/warehouse
  manifest                      JSON Snapshot
  tile/{x}/{y}/coarse           binary, one per tile
  tile/{x}/{y}/fine             binary, one per tile
```

Positions are in metres, with Y up. Every track is timed in microseconds.

### `manifest`

A `moq-json` snapshot without deltas, published once at startup:

```json
{
  "version": 1,
  "bounds": { "min": [-24, 0, -24], "max": [24, 12, 24] },
  "targetHz": 10,
  "tiles": [
    {
      "id": "0:0",
      "min": [-24, 0, -24],
      "max": [-12, 12, -12],
      "lods": {
        "coarse": { "track": "tile/0/0/coarse", "maxPoints": 768 },
        "fine": { "track": "tile/0/0/fine", "maxPoints": 4096 }
      }
    }
  ]
}
```

| Field | |
| --- | --- |
| `version` | `1`, the version of this contract |
| `bounds` | the box around the whole scene |
| `targetHz` | how often each watched track gets a frame |
| `tiles[].min`, `tiles[].max` | the tile's box, which its points are quantized over |
| `tiles[].lods.*.track` | the track to subscribe to; treat it as opaque |
| `tiles[].lods.*.maxPoints` | the most points one of its frames holds |

The reference producer divides the scene into 4×4 tiles of full height. The first number of an `id`
counts along X and the second along Z.

### Tiles

Each frame is a whole picture of its tile, alone in a group, so a viewer that falls behind skips to
the newest without waiting for anything older. All integers are little-endian.

| Offset | Type | |
| --- | --- | --- |
| 0 | `u8` | version, `1` |
| 1 | `u8` | flags, `0` for raw records |
| 2 | `u16` | reserved, `0` |
| 4 | `u32` | point count `N` |
| 8 | `u64` | timestamp in microseconds, the same as the MoQ frame's |
| 16 | `N` × 10 bytes | points |

| Offset | Type | |
| --- | --- | --- |
| 0 | `u16` × 3 | X, Y, and Z, where `0..=65535` spans the tile's `min..max` |
| 6 | `u8` × 3 | red, green, and blue |
| 9 | `u8` | intensity, for shading and highlights |

[`fixtures/tiles.json`](fixtures/tiles.json) holds frames the producer must encode exactly and a
viewer must decode, and malformed ones a viewer must drop.

- Points come in no useful order, and one has no identity from frame to frame.
- The reference producer timestamps frames with Unix time, and frames from one tick share a
  timestamp across tiles.
- The first frame a new subscriber gets may be the tile's last from before it went to sleep, however
  long ago, and every tile may have slept at once. Treat a tile as live once its timestamp advances.
- A superseded frame stays deliverable for one second. A subscriber skips it by default, so on a link
  slower than its tiles, frames can be cut off before they finish. This viewer joins at the live
  edge and allows up to that second for in-flight frames to absorb short delays. A newer complete
  frame immediately replaces an older one. Sustained congestion calls for fewer or smaller tiles.
