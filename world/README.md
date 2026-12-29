# World model demo

Steer an interactive world model from a browser over [Media over QUIC](https://moq.dev). One producer renders
a shared world and publishes it to a relay. Viewers watch it through the relay,
and any of them can move the camera by publishing a **control** track back.

```text
world model ──world.hang──▶ relay ──world.hang──▶ viewers
            ◀──viewer/world/{viewerId}── relay ◀── the viewers that steer
```

```text
├── rs/    # Rust: moq-world CPU reference producer
└── web/   # Web: <moq-world> element (@moq/demo-world)
```

The reference producer, [`rs/`](rs/) (`moq-world`), raycasts a small scene on
the CPU. Any other world model works the same way by publishing the
[tracks below](#tracks), with no plugin or side channel; see
[Bring your own model](#bring-your-own-model).

## Running locally

With a MoQ relay listening on `http://localhost:4443`:

```bash
just install
just world-producer                             # reference world against http://localhost:4443
just world-web                                  # web player against http://localhost:4443
just world-producer https://cdn.kixel.ai/demo    # producer against another relay
just world-web https://cdn.kixel.ai/demo         # player against another relay
```

Click the picture, then move with WASD and look with the arrow keys or by
dragging. The panel beneath splits the time from your input to the canvas.

The standalone dev page takes settings from the URL, and the `<moq-world>`
element (`@moq/demo-world/element`) from attributes (beside `compact` and
`paused` from [`../shared/ui/EMBED.md`](../shared/ui/EMBED.md)):

| Query | Attribute | Default | |
| --- | --- | --- | --- |
| `url` | `url` | `http://localhost:4443` (page only) | relay to connect to |
| `broadcast` | `broadcast` | `world.hang` | path of the world |
| `viewerPrefix` | `viewer-prefix` | `viewer/world` | prefix to publish controls beneath |
| `singleViewer` | `single-viewer` | off | trust the [marker in the picture](#marker-in-the-picture) |
| `compact` | `compact` | off | fill a 16:9 stage |

To host several worlds on one relay, give each producer and its players their
own pair, such as `world/gpu1.hang` with `viewer/world/gpu1`.

## Tracks

```text
world.hang                   <- the world, shared by every viewer
  catalog, video                hang catalog and H.264
  frame-timing                  JSON Snapshot, optional

viewer/world/{viewerId}      <- one per viewer that steers
  control                       JSON Snapshot
```

Both JSON tracks are `moq-json` snapshots without deltas, timestamped in
microseconds.

### Video

A `hang` catalog with one video rendition, played at `delay: "instant"`. Stop
rendering while the track has no subscribers, and start a new group with a
keyframe on resume.

### `control` (viewer to world model)

```json
{ "sequence": 42, "keys": ["KeyW", "ArrowLeft"], "pointer": [120, -35] }
```

| Field | |
| --- | --- |
| `sequence` | counts this viewer's snapshots, in 32 bits |
| `keys` | the `KeyboardEvent.code` of each key held: `KeyW`, `KeyA`, `KeyS`, `KeyD`, or an arrow; ignore any other |
| `pointer` | total drag in pixels, right and down, since this broadcast began |

- `pointer` accumulates, so skipping a snapshot loses no movement. Take the
  first snapshot you receive as the baseline and apply only later differences.
  The player starts every broadcast at `[0, 0]` and sends that before any drag.
- A player publishes once its viewer focuses the picture. It stops after 60
  seconds without input or a held key, and picks a new id next time. Passive
  viewers publish nothing.
- Release a viewer's keys when its broadcast goes away.
- Only a direct child of the prefix is a viewer. `viewer/world/gpu1/abc`
  belongs to the world at `viewer/world/gpu1`, not the one at `viewer/world`.

Viewers are untrusted. The reference producer reads at most 16 at once, with
the rest waiting for a slot, and ignores ids over 64 bytes and snapshots over
1024 bytes.

### `frame-timing` (world model to viewers)

```json
{ "frames": [{ "viewer": "k3x9qa", "sequence": 42, "timestampUs": 8120000,
    "waitMs": 11.2, "sceneMs": 4.1, "encodeMs": 1.3, "producerRttMs": 8.0 }],
  "video": { "width": 320, "height": 180, "targetFps": 25, "generatedFps": 25.0 } }
```

Each entry says that the frame at `timestampUs` applied one viewer's input.
`viewer` is the path segment beneath the prefix exactly as announced, and
`sequence` is copied from its `control`. Every viewer counts for itself, so
two may send the same number: a player reads only the entries naming it.

| Field | |
| --- | --- |
| `waitMs` | from receiving the input to starting the frame |
| `sceneMs` | generating the picture |
| `encodeMs` | encoding and publishing it |
| `producerRttMs` | round trip between the producer and its relay, if known |
| `generatedFps` | measured frame rate, or `null` until known |

Repeat an entry in the next few snapshots, since a player may skip one, and
report an input on several frames, since a player may skip the first. The
reference producer uses eight of each.

The track is optional. Without it, the player still shows the video, its own
decode and render times, and its relay round trip.

### Marker in the picture

A producer without `frame-timing` can draw the last applied `sequence` into the
top left 102×12 pixels: 34 cells of 6×6 in two rows of 17. The first is white,
the second black, and the other 32 hold the bits, lowest first, white for one.

The marker cannot say whose sequence it is, so it only works with one viewer.
A player ignores it unless you set `single-viewer` and the world has no
`frame-timing`. The reference producer draws it only while one viewer steers.

## Bring your own model

Any producer that speaks the [tracks above](#tracks) works with `<moq-world>`.
In Python, [`moq-rs`](https://pypi.org/project/moq-rs/) (see
[`world_model.py`](https://github.com/moq-dev/moq/blob/main/py/moq-rs/examples/world_model.py)
in `moq-dev/moq`) connects a model directly to a relay and encodes on the GPU
where available. Run a relay and `just world-web` beside your producer to steer it.
