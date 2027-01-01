extends Node3D
## All reachable solids and their physics come from the same layout. Batch the visuals
## independently of the physics bodies, including trim that fits inside each solid.
const Paint = preload("res://paint.gd")
const STEEL := Color("#35465b")
const WHITE := Color("#edf3ef")
const YELLOW := Color("#ffb620")
const ORANGE := Color("#fb581d")
const TEAL := Color("#099b9a")
const SHIPPING := [TEAL, Color("#d84f30"), Color("#385799"), Color("#e99a25")]

var batches := {}
var cube := BoxMesh.new()
var sign_face := QuadMesh.new()
var post := CylinderMesh.new()
var trim := Paint.solid(Color.WHITE, 0.2)
var paint := Paint.solid(Color.WHITE, 0.0, 0.78)
var lamps := Paint.glow(Color("#ffeda6"))
var wood := Paint.surface("wood", Color("#e2a363"))
var ribs := Paint.surface("metal", Color.WHITE, Vector2(3, 1))

func _part(size: Vector3, at: Vector3, color: Color, material := trim, yaw := 0.0, mesh: PrimitiveMesh = cube) -> void:
    if not batches.has(material):
        batches[material] = {}
    if not batches[material].has(mesh):
        batches[material][mesh] = []
    var basis := Basis(Vector3.UP, yaw) * Basis.from_scale(size)
    batches[material][mesh].append([Transform3D(basis, at), color])

func finish() -> void:
    for material in batches:
        material.vertex_color_use_as_albedo = true
        material.vertex_color_is_srgb = true
        for mesh in batches[material]:
            var parts: Array = batches[material][mesh]
            var batch := MultiMesh.new()
            batch.transform_format = MultiMesh.TRANSFORM_3D
            batch.use_colors = true
            batch.mesh = mesh
            batch.instance_count = parts.size()
            for i in parts.size():
                batch.set_instance_transform(i, parts[i][0])
                batch.set_instance_color(i, parts[i][1])
            var node := MultiMeshInstance3D.new()
            node.multimesh = batch
            node.material_override = material
            if material == paint or material == lamps:
                node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
            add_child(node)
    batches.clear()

func _solid(kind: String, at: Vector3, shape: Shape3D) -> void:
    var body := StaticBody3D.new()
    body.name = kind + " collision"
    var collision := CollisionShape3D.new()
    collision.shape = shape
    body.position = at
    body.add_child(collision)
    add_child(body)

func _box_shape(size: Vector3) -> BoxShape3D:
    var shape := BoxShape3D.new()
    shape.size = size
    return shape

func _vector(values: Array) -> Vector3:
    return Vector3(values[0], values[1], values[2])

func build(layout: Dictionary) -> void:
    name = "UrbanWarehouseYard"
    cube.size = Vector3.ONE
    post.height = 1
    post.radial_segments = 10
    var b: Dictionary = layout.bounds
    var width: float = b.maxX - b.minX
    var depth: float = b.maxZ - b.minZ
    var center := Vector3(b.minX + width / 2, b.floor, b.minZ + depth / 2)
    _part(Vector3(width, 0.22, depth), center - Vector3.UP * 0.11, Color.WHITE,
        Paint.surface("asphalt", Color("#495469"), Vector2(width, depth) / 5))
    var apron := _vector(layout.apron.size)
    _part(apron, _vector(layout.apron.center), Color.WHITE,
        Paint.surface("concrete", Color("#acb6bb"), Vector2(apron.x, apron.z) / 3.5))
    _perimeter(layout, center, width, depth)
    var siding := Paint.surface("metal", Color("#a9bdc9"), Vector2(12, 1))
    var shutter := Paint.surface("metal", Color("#6d8197"), Vector2(2, 1))
    for group in layout.boxes:
        var size := _vector(group.size)
        for i in group.centers.size():
            var at := _vector(group.centers[i])
            _solid(group.kind, at, _box_shape(size))
            match group.kind:
                "warehouse": _part(size, at, Color.WHITE, siding)
                "roof": _canopy(at, size)
                "door": _bay(at, size, i + 1, shutter)
                "bumper": _part(size, at, YELLOW)
                "dock":
                    _part(size, at, Color("#81929e"))
                    _part(Vector3(size.x, 0.04, 0.28), at + Vector3(0, size.y / 2, size.z / 2 - 0.14), YELLOW)
                "container": _container(at, size, SHIPPING[i % SHIPPING.size()])
                "pallet":
                    for x in [-0.42, 0, 0.42]:
                        _part(Vector3(0.18, size.y, size.z), at + Vector3.RIGHT * x, WHITE, wood)
                    for z in 6:
                        _part(Vector3(size.x, 0.055, 0.15), at + Vector3(0, 0.052, (z - 2.5) * 0.185), WHITE, wood)
                "crate":
                    _part(size, at, WHITE, wood)
                    for x in [-0.34, 0.34]:
                        _part(Vector3(0.05, size.y + 0.008, size.z + 0.008), at + Vector3.RIGHT * x, STEEL)
    for group in layout.posts:
        for x in group.xs:
            _fixture(group, x)
    _road_paint(layout)

func _fixture(group: Dictionary, x: float) -> void:
    var h: float = group.height
    var d: float = group.radius * 2
    var at := Vector3(x, h / 2, group.z)
    var shape := CylinderShape3D.new()
    shape.height = h
    shape.radius = group.radius
    _solid(group.kind, at, shape)
    if group.kind == "bollard":
        _part(Vector3(d, h, d), at, YELLOW, trim, 0, post)
        for y in [0.24, 0.47]:
            _part(Vector3(d + 0.005, 0.12, d + 0.005), at + Vector3.UP * y, STEEL, trim, 0, post)
        return
    _part(Vector3(1.55, 0.012, 1.55), Vector3(x, 0.013, group.z), STEEL, paint, 0, post)
    _part(Vector3(d, h, d), at, STEEL, trim, 0, post)
    _part(Vector3(d + 0.01, 0.48, d + 0.01), at + Vector3.UP * (h / 2 - 0.32), Color.WHITE, lamps, 0, post)
    var lamp := OmniLight3D.new()
    lamp.position = Vector3(x, h - 0.3, group.z)
    lamp.light_color = Color("#ffd18c")
    lamp.light_energy = 2.0
    lamp.omni_range = 15.0
    lamp.shadow_enabled = false
    add_child(lamp)

func _container(at: Vector3, size: Vector3, color: Color) -> void:
    _part(size, at, color, ribs)
    for side in [-1, 1]:
        _part(Vector3(size.x + 0.01, 0.1, size.z + 0.01), at + Vector3.UP * side * (size.y / 2 - 0.05), color.darkened(0.3))
        for z in [-0.82, -0.24, 0.24, 0.82]:
            _part(Vector3(0.04, size.y - 0.3, 0.055), at + Vector3(side * size.x / 2, 0, z), WHITE)
        _part(Vector3(0.86, 0.32, 0.018), at + Vector3(1.86, 0.74, side * size.z / 2), WHITE)
        for x in [-0.24, 0.06, 0.24]:
            _part(Vector3(0.08, 0.25, 0.022), at + Vector3(1.86 + x, 0.74, side * size.z / 2), STEEL)

func _canopy(at: Vector3, size: Vector3) -> void:
    # Flush fan grilles keep the flight surface within 3 cm of the roof collider.
    var bottom := at - Vector3.UP * size.y / 2
    var deck := size.y - 0.03
    _part(Vector3(size.x, deck, size.z), bottom + Vector3.UP * deck / 2, Color("#72899b"), ribs)
    for side in [-1, 1]:
        var edge: Vector3 = at + Vector3.BACK * side * (size.z / 2 - 0.08)
        _part(Vector3(size.x, size.y, 0.16), edge, STEEL)
        _part(Vector3(size.x, 0.14, 0.17), edge + Vector3.UP * 0.08, YELLOW)
    for x in [-10, -6, 6, 10]:
        var unit := bottom + Vector3(x, deck + 0.008, -2)
        _part(Vector3(3, 0.016, 2), unit, WHITE)
        for offset in [-0.72, 0.72]:
            _part(Vector3(1.12, 0.014, 1.12), unit + Vector3(offset, 0.015, 0), STEEL, trim, 0, post)

func _bay(at: Vector3, size: Vector3, number: int, shutter: Material) -> void:
    _part(size, at, Color.WHITE, shutter)
    var front := at + Vector3.BACK * size.z / 2
    for y in range(-6, 7):
        _part(Vector3(size.x, 0.025, 0.01), front + Vector3.UP * y * 0.3, STEEL)
    for x in [-1.25, 0, 1.25]:
        _part(Vector3(1.03, 0.45, 0.02), front + Vector3(x, 0.32, 0), Color("#142635"))
    for side in [-1, 1]:
        _part(Vector3(0.17, size.y, 0.03), front + Vector3.RIGHT * side * (size.x / 2 - 0.09), YELLOW)
    _part(Vector3(3.7, 1.28, 0.04), front + Vector3(0, 1.37, 0.025), Color.WHITE, Paint.placard("BAY %d" % number, YELLOW), 0, sign_face)
    _part(Vector3(3.8, 0.09, 0.04), front + Vector3.UP * 2.04, Color.WHITE, lamps)
    for side in [-1, 1]:
        _line(Vector3(at.x + side * 2.48, 0.05, at.z + 5.6), 0.14, 5.0, YELLOW)

func _perimeter(layout: Dictionary, center: Vector3, width: float, depth: float) -> void:
    var t: float = layout.wall.thickness
    var h: float = layout.wall.height
    _part(Vector3(380, 0.2, 380), center - Vector3.UP * 0.16, Color("#707e74"), paint)
    var rng := RandomNumberGenerator.new()
    rng.seed = 1971
    var crown := SphereMesh.new()
    crown.radial_segments = 7
    crown.rings = 3
    crown.height = 1
    var cone := CylinderMesh.new()
    cone.height = 1
    cone.top_radius = 0.08
    cone.radial_segments = 8
    for i in 4:
        var yaw := i * PI / 2
        var outward := Vector3.BACK.rotated(Vector3.UP, yaw)
        var along := Vector3.RIGHT.rotated(Vector3.UP, yaw)
        var length := width if i%2 == 0 else depth
        var edge: Vector3 = center + outward * ((depth if i%2 == 0 else width) + t) / 2
        var wall := Vector3(length, 2 * layout.bounds.ceiling, t) if i%2 == 0 else Vector3(t, 2 * layout.bounds.ceiling, length)
        _solid("perimeter", edge + Vector3.UP * h / 2, _box_shape(wall))
        _part(Vector3(length, 0.45, t), edge + Vector3.UP * 0.225, Color("#97a2a8"), trim, yaw)
        for y in [0.55, 1.74, h - 0.08]:
            _part(Vector3(length, 0.08, 0.08), edge + Vector3.UP * y, STEEL, trim, yaw)
        for j in int(length):
            _part(Vector3(0.12 if j%3 == 0 else 0.045, h, 0.09), edge + along * (j - length / 2) + Vector3.UP * h / 2, STEEL, trim, yaw)
        # Decorative scenery beyond the airspace fence cannot intersect a route or boom.
        for j in 22:
            var tree := edge + along * rng.randf_range(-length * 0.6, length * 0.6) + outward * rng.randf_range(6, 18)
            var scale := rng.randf_range(2, 5.8)
            _part(Vector3(0.4, scale, 0.4), tree + Vector3.UP * scale / 2, Color("#564534"), paint)
            _part(Vector3(scale, scale * 1.4, scale), tree + Vector3.UP * scale, Color("#184d40").lerp(Color("#a1a435"), rng.randf() * 0.8), paint, j, crown)
            _part(Vector3(3, 2, 3), tree + Vector3.UP - outward * 4, Color("#425d34"), paint, j, crown)
        for j in 14:
            var site := edge + along * (j - 6.5) * 12 + outward * rng.randf_range(26, 57)
            var height := rng.randf_range(5, 13)
            _part(Vector3(14, height, 16), site + Vector3.UP * height / 2, Color("#647788").lightened(rng.randf() * 0.2), paint, yaw)
            _part(Vector3(11, 0.9, 16.2), site + Vector3.UP * (height - 2), STEEL, paint, yaw)
            _part(Vector3(14.2, 0.4, 16.2), site + Vector3.UP * height, STEEL, paint, yaw)
            for row in range(2, int(height - 2), 3):
                _part(Vector3(12, 1.2, 16.2), site + Vector3.UP * row, Color("#324663"), paint, yaw)
            if j%3 == 0:
                _part(Vector3(1.8, 23, 1.8), site + Vector3.UP * 11.5, Color("#8a7062"), paint, 0, post)
                _part(Vector3(1.85, 2, 1.85), site + Vector3.UP * 21, WHITE, paint, 0, post)
        for side in [-1, 1]:
            var rack: Vector3 = edge + along * side * length * 0.22 + outward * 2
            for x in [-3, 0, 3]:
                _part(Vector3(0.17, 5, 1.5), rack + along * x + Vector3.UP * 2.5, STEEL, trim, yaw)
            for y in [0.2, 1.85, 3.5]:
                _part(Vector3(6, 0.18, 1.6), rack + Vector3.UP * y, ORANGE, trim, yaw)
                for x in [-1.5, 1.5]:
                    _part(Vector3(2.5, 1.28, 1.28), rack + along * x + Vector3.UP * (y + 0.73), WHITE, wood, yaw)
            for j in 5:
                var base: Vector3 = edge + along * side * (j * 2 + 1) + outward * 0.65
                _part(Vector3(0.62, 0.08, 0.62), base, STEEL)
                _part(Vector3(0.5, 0.96, 0.5), base + Vector3.UP * 0.48, ORANGE, trim, 0, cone)
                _part(Vector3(0.3, 0.14, 0.3), base + Vector3.UP * 0.51, WHITE, trim, 0, post)

func _line(at: Vector3, width: float, length: float, color: Color, yaw := 0.0) -> void:
    _part(Vector3(width, 0.006, length), at, color, paint, yaw)

const CROSSINGS := [-6, 5]

func _road_paint(layout: Dictionary) -> void:
    var road: Array = layout.lanes.outer.rect
    var inner: Array = layout.lanes.inner.rect
    for end in [1, 3]:
        var z: float = (road[end] + inner[end]) / 2
        for x in CROSSINGS:
            for j in 12:
                _line(Vector3(x, 0.011, z + (j - 5.5) * 0.72), 2.6, 0.34, WHITE)
        var start := -25.5
        for stop in CROSSINGS + [27]:
            for offset in [-0.1, 0.1]:
                _line(Vector3((start + stop - 1.5) / 2, 0.009, z + offset), stop - 1.5 - start, 0.08, YELLOW)
            start = stop + 1.5
    for x in [-20, 0, 20]:
        for j in range(-4, 5):
            _line(Vector3(x + j * 0.88, 0.011, 2), 0.18, 4.7, YELLOW, PI / 4)
        for side in [-1, 1]:
            _line(Vector3(x, 0.011, 2 + side * 1.7), 10.5, 0.12, YELLOW)
    var apron := _vector(layout.apron.center)
    _line(apron + Vector3(0, 0.03, layout.apron.size[2] / 2 - 0.15), layout.apron.size[0], 0.18, WHITE)

func mark_lane(path: Curve3D, car: bool) -> void:
    var spacing := 6 if car else 4
    for offset in range(0, int(path.get_baked_length()) - 2, spacing):
        var start := path.sample_baked(offset)
        var end := path.sample_baked(offset + spacing * 0.45)
        var center := (start + end) / 2
        center.y = 0.014 if car or center.z > 0 else 0.05
        var yaw := atan2(end.x - start.x, end.z - start.z)
        if car and CROSSINGS.any(func(x): return absf(x - center.x) < 2.7):
            continue
        _line(center, 0.15, start.distance_to(end), WHITE if car else YELLOW, yaw)
        if car and offset % 18 == 0:
            for side in [-1, 1]:
                var tip := center + Vector3(side * 0.25, 0, 0.99).rotated(Vector3.UP, yaw)
                _line(tip, 0.18, 0.92, WHITE, yaw - side * 0.61)
