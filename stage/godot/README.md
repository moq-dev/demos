# Stock Godot Stage producer

This producer proves that Stage v1 can be authored by an unmodified Godot 4 headless process.
`project/stage.gd` creates a procedural warehouse yard, exports robot subtrees with Godot's
`GLTFDocument`, and sends assets, a manifest, and 30 Hz world-space poses to the Rust publisher.

Start a local relay and run the smoke recipe from the repository root.

```sh
just stage-godot
```

The publisher accepts a newline-delimited JSON engine protocol on `127.0.0.1:4777`. Messages are
bounded to 33 MiB, asset bytes are base64 and limited to 4 MiB coarse or 24 MiB fine, and state
frames are limited to 4 MiB. A typical engine sends these messages in order.

```json
{"type":"registerAsset","assetId":"rover","kind":"glb","lod":"fine","bytes":"...base64..."}
{"type":"setManifest","manifest":{"version":1,"revision":1,"bounds":{},"targetHz":30,"cameraPolicy":{},"assets":{},"environment":{},"entities":[],"cameras":[],"videoTextures":[]}}
{"type":"poseFrame","timestampUs":1250000,"keyframe":true,"entities":[],"cameras":[]}
{"type":"telemetry","tickHz":30,"equivalentVideoKbps":0,"agents":{}}
```

The publisher replies with `AssetRegistered`, forwards accepted `teleopCommand` messages from
`viewer/stage/{stage}/{agent}/{pilot}` after lease and value validation, and sends
`{"type":"Demand","active":true}` whenever `state` or `status` gains a viewer. Godot parks its
simulation when demand is false. The optional `--environment-spz=<path>` registers an SPZ
backdrop and `--video-broadcast=<path>` binds a live video texture entry in the manifest.

Godot is only required by `just stage-godot`. Rust unit tests and `just ci` do not need a Godot
binary or a GPU.
