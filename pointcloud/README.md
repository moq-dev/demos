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
just pointcloud-producer                                  # against the local relay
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

Nothing is computed for a tile nobody watches, and the producer sleeps while nobody watches any.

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

- Points come in no useful order, and one has no identity from frame to frame.
- The reference producer timestamps frames with Unix time, and frames from one tick share a
  timestamp across tiles.
- The first frame a new subscriber gets may be the tile's last from before it went to sleep, however
  long ago, and every tile may have slept at once. Treat a tile as live once its timestamp advances.
- A superseded frame stays deliverable for one second. A subscriber skips it by default, so on a link
  slower than its tiles, frames can be cut off before they finish. Such a viewer should pull fewer
  tiles, or allow some delay in its subscription.
