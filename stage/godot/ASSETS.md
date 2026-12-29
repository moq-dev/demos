# Stage Godot assets

The Godot stage uses procedural `BoxMesh` actors and Godot's built-in `GLTFDocument` exporter.
There are no third-party binary assets. Generated `.glb` buffers are created in memory, hashed, and
registered with `moq-stage-godot` before pose streaming begins.
