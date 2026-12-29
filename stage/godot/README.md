# Stock Godot Stage producer

This producer proves that Stage v1 can be authored by an unmodified Godot 4 headless process.
`project/stage.gd` creates a procedural warehouse yard, exports robot subtrees with Godot's
`GLTFDocument`, and sends assets, a manifest, and 30 Hz world-space poses to the Rust publisher.

Start a local relay and run the smoke recipe from the repository root.

```sh
just stage-godot
```

The publisher accepts a newline-delimited JSON engine protocol on `127.0.0.1:4777`. The protocol
is intentionally small and bounded. Asset bytes are base64 in a `registerAsset` message, pose
frames are `poseFrame` messages, and the publisher sends `Demand` changes back to the engine.
Godot parks its simulation when no viewer watches `state` or `status`.

Godot is only required by `just stage-godot`. Rust unit tests and `just ci` do not need a Godot
binary or a GPU.
