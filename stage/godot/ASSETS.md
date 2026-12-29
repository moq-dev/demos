# Stage Godot assets

The Godot stage uses procedural `BoxMesh` actors and Godot's built-in `GLTFDocument` exporter.
There are no third-party binary assets. Generated `.glb` buffers are created in memory, hashed, and
registered with `moq-stage-godot` before pose streaming begins.

## License

The MoQ demos contributors wrote the [scene script](project/stage.gd) that generates every mesh and
material. It and the generated art are covered by this repository's [MIT](../../LICENSE-MIT) or
[Apache-2.0](../../LICENSE-APACHE) license, at your option. The demo runs an unmodified
[Godot Engine](https://godotengine.org/license/) (MIT), which it does not bundle. The operator
selects any `--environment-spz` backdrop or live video, and is responsible for its license.
