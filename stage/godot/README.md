# Stock Godot Stage producer

This producer proves that Stage v1 can be authored by an unmodified Godot 4 headless process.
`project/stage.gd` creates a procedural warehouse yard, exports robot subtrees with Godot's
`GLTFDocument`, and sends assets, a manifest, and 30 Hz world-space poses to the Rust publisher.

Start a local relay and run the smoke recipe from the repository root.

```sh
just stage-godot
```

The publisher accepts a newline-delimited JSON engine protocol on `127.0.0.1:4777`. A message is
bounded to 32 MiB plus 4 KiB of JSON framing, asset bytes are base64 and limited to 4 MiB coarse or
24 MiB fine, and non-asset messages are limited to 4 MiB. A typical engine sends these messages in
order.

```json
{"type":"registerAsset","assetId":"rover","kind":"glb","lod":"fine","bytes":"...base64..."}
{"type":"setManifest","manifest":{"version":1,"revision":1,"bounds":{"min":[-1,0,-1],"max":[1,1,1]},"targetHz":30,"cameraPolicy":{"defaultCamera":"director","allowFreeCam":true},"assets":{},"environment":{},"entities":[],"cameras":[{"id":"director","label":"Director","fovDeg":60,"near":0.1,"far":10}],"videoTextures":[]}}
{"type":"poseFrame","timestampUs":1250000,"keyframe":true,"entities":[],"cameras":[]}
{"type":"telemetry","tickHz":30,"equivalentVideoKbps":0}
```

`registerAsset` and `setManifest` are the startup messages. The publisher does not acknowledge
individual registrations. Every pose frame contains monotonic microsecond timestamps, all dynamic
entity poses, and all camera poses. Telemetry is flat and reports the observed tick rate and the
equivalent 1080p30 video estimate. The publisher sends `{"type":"Demand","active":bool}` when
`state` or `status` gains or loses its last viewer, and sends sanitized
`{"type":"teleopCommand","agentId":"rover","kind":"drive|estop|reset_estop|respawn","values":{...}}`
messages after validating an exclusive lease for `viewer/stage/{stage}/{agent}/{pilot}`. It sends
`{"type":"release","agentId":"rover"}` when that lease expires or its publication closes.
Godot parks its simulation when demand is false. The optional `--environment-spz=<path>` registers
an SPZ backdrop and `--video-broadcast=<path>` binds a live video texture entry in the manifest.

Godot is only required by `just stage-godot`. Rust unit tests and `just ci` do not need a Godot
binary or a GPU.
