extends Node3D
class_name FleetSimulator
## Deterministic 30 Hz fleet world. The scene runs in stock Godot 4.6+ too, and registers its
## SubViewport targets with the FleetBridge engine module when the engine has one.

const SIM_HZ := 30
const STEP := 1.0 / SIM_HZ
const MAX_AGENTS := 24
const IPC_MAX_LINE := 256 * 1024
const DEFAULT_SOCKET := "fleet-sim/sim.sock"
const DEFAULT_BOUNDS := AABB(Vector3(-42.0, -0.2, -30.0), Vector3(84.0, 22.0, 60.0))
const CAR_SPEED := 6.0
const ROBOT_SPEED := 2.8
const DRONE_SPEED := 4.5

var socket_path := ""
var bridge_socket := ""
var bridge_backend := "vulkan"
var encoder_pairs := 0
var capture_dir := ""
var ipc_server: UDSServer
var ipc_peer: StreamPeerUDS
var ipc_buffer := PackedByteArray()
var ipc_outbox := PackedByteArray()
var parked := true
var bridge: Object
var agents: Array[Dictionary] = []
var overview_camera: Camera3D
var world_environment: WorldEnvironment
var simulation_seconds := 0.0
var simulation_us: int = 0
var sequence: int = 0
var telemetry_sequence: int = 0
var capture_done := false
var gpu_bridge_ready := false
var _materials: Dictionary = {}

func _ready() -> void:
    Engine.physics_ticks_per_second = SIM_HZ
    Engine.max_fps = SIM_HZ
    process_mode = Node.PROCESS_MODE_ALWAYS
    socket_path = _argument("--sim-socket", OS.get_environment("FLEET_SIM_SOCKET"))
    if socket_path.is_empty():
        socket_path = _default_socket_path()
    bridge_socket = _argument("--bridge-socket", OS.get_environment("FLEET_BRIDGE_SOCKET"))
    if bridge_socket.is_empty():
        bridge_socket = socket_path.get_base_dir().path_join("bridge.sock")
    bridge_backend = _argument("--bridge-backend", "vulkan")
    capture_dir = _argument("--capture-dir", "")
    # Nobody sees the window. Only captures render it.
    get_viewport().disable_3d = capture_dir.is_empty()
    _build_environment()
    _build_yard()
    _build_agents()
    # By default, enough to watch every camera at once.
    encoder_pairs = int(_argument("--encoder-pairs", str(agents.size())))
    _build_overview_camera()
    _sync_cameras()
    set_physics_process(false)
    call_deferred("_start")

func _start() -> void:
    # The directory is private to the user, so nobody else can reach the sockets in it.
    var directory := socket_path.get_base_dir()
    if not DirAccess.dir_exists_absolute(directory):
        DirAccess.make_dir_recursive_absolute(directory)
        FileAccess.set_unix_permissions(directory, 0x1C0) # 0700
    if not await _open_gpu_bridge():
        get_tree().quit(1)
        return
    # A worker probes the encoder too, which must not overlap the bridge measuring its budget.
    if not _listen():
        get_tree().quit(1)
        return
    print("Fleet scene ready agents=%d hz=%d socket=%s" % [agents.size(), SIM_HZ, socket_path])

func _argument(name: String, fallback: String) -> String:
    var args := OS.get_cmdline_user_args()
    for index in args.size():
        if args[index] == name and index + 1 < args.size():
            return args[index + 1]
        if args[index].begins_with(name + "="):
            return args[index].substr(name.length() + 1)
    return fallback

func _default_socket_path() -> String:
    var runtime := OS.get_environment("XDG_RUNTIME_DIR")
    if runtime.is_empty():
        runtime = "/tmp"
    return runtime.path_join(DEFAULT_SOCKET)

func _pbr(name: String, color: Color, metallic := 0.0, roughness := 0.5) -> StandardMaterial3D:
    if _materials.has(name):
        return _materials[name]
    var material := StandardMaterial3D.new()
    material.resource_name = name
    material.albedo_color = color
    material.metallic = metallic
    material.roughness = roughness
    material.cull_mode = BaseMaterial3D.CULL_BACK
    _materials[name] = material
    return material

func _build_environment() -> void:
    world_environment = WorldEnvironment.new()
    world_environment.name = "PBRWorldEnvironment"
    var environment := Environment.new()
    environment.background_mode = Environment.BG_SKY
    var sky := Sky.new()
    var sky_material := ProceduralSkyMaterial.new()
    sky_material.sky_top_color = Color("#132c4b")
    sky_material.sky_horizon_color = Color("#d6b48a")
    sky_material.ground_bottom_color = Color("#111820")
    sky_material.ground_horizon_color = Color("#77838b")
    sky_material.sun_angle_max = 12.0
    sky.sky_material = sky_material
    environment.sky = sky
    environment.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
    environment.ambient_light_energy = 0.72
    environment.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
    environment.tonemap_mode = Environment.TONE_MAPPER_FILMIC
    environment.tonemap_exposure = 1.15
    environment.volumetric_fog_enabled = true
    environment.volumetric_fog_density = 0.004
    environment.volumetric_fog_albedo = Color("#b7c6d3")
    world_environment.environment = environment
    add_child(world_environment)

    var sun := DirectionalLight3D.new()
    sun.name = "Warm afternoon sun"
    sun.rotation_degrees = Vector3(-47.0, -32.0, 0.0)
    sun.light_color = Color("#fff0d0")
    sun.light_energy = 2.6
    sun.shadow_enabled = true
    sun.directional_shadow_max_distance = 100.0
    sun.directional_shadow_split_1 = 0.12
    sun.directional_shadow_split_2 = 0.35
    sun.directional_shadow_split_3 = 0.72
    add_child(sun)

func _mesh_instance(parent: Node3D, mesh: Mesh, at: Vector3, material: Material, name := "mesh") -> MeshInstance3D:
    var instance := MeshInstance3D.new()
    instance.name = name
    instance.mesh = mesh
    if material:
        mesh.material = material
    instance.position = at
    parent.add_child(instance)
    return instance

func _box(parent: Node3D, size: Vector3, at: Vector3, material: Material, name := "structure") -> MeshInstance3D:
    var mesh := BoxMesh.new()
    mesh.size = size
    return _mesh_instance(parent, mesh, at, material, name)

func _cylinder(parent: Node3D, radius: float, height: float, at: Vector3, material: Material, name := "cylinder") -> MeshInstance3D:
    var mesh := CylinderMesh.new()
    mesh.top_radius = radius
    mesh.bottom_radius = radius
    mesh.height = height
    mesh.radial_segments = 16
    return _mesh_instance(parent, mesh, at, material, name)

func _build_yard() -> void:
    var yard := Node3D.new()
    yard.name = "UrbanWarehouseYard"
    add_child(yard)
    var asphalt := _pbr("asphalt", Color("#252c31"), 0.05, 0.88)
    var concrete := _pbr("concrete", Color("#7b8587"), 0.0, 0.74)
    var warehouse := _pbr("warehouse cladding", Color("#65727b"), 0.28, 0.42)
    var roof := _pbr("roof steel", Color("#30383e"), 0.72, 0.31)
    var yellow := _pbr("safety yellow", Color("#f3b523"), 0.1, 0.38)
    var white := _pbr("lane paint", Color("#e8e2cc"), 0.0, 0.36)
    var red := _pbr("warning red", Color("#c74231"), 0.18, 0.38)
    var wood := _pbr("pallet wood", Color("#9e7048"), 0.0, 0.65)
    var glass := _pbr("warehouse windows", Color("#226179"), 0.45, 0.18)

    _box(yard, Vector3(76, 0.22, 54), Vector3(0, -0.11, 0), asphalt, "asphalt yard")
    _box(yard, Vector3(76, 0.04, 10), Vector3(0, 0.015, -16), concrete, "loading apron")
    for x in range(-36, 37, 6):
        _box(yard, Vector3(2.8, 0.025, 0.16), Vector3(x, 0.13, -4.0), white, "road lane marking")
        _box(yard, Vector3(2.8, 0.025, 0.16), Vector3(x, 0.13, 4.0), white, "road lane marking")
    for z in range(-14, 15, 5):
        _box(yard, Vector3(0.15, 0.028, 2.2), Vector3(-12.0, 0.14, z), yellow, "robot lane marking")
        _box(yard, Vector3(0.15, 0.028, 2.2), Vector3(12.0, 0.14, z), yellow, "robot lane marking")

    # Warehouse shell, loading bays and translucent windows.
    _box(yard, Vector3(30, 8.5, 0.55), Vector3(22, 4.25, -25), warehouse, "warehouse facade")
    _box(yard, Vector3(30.5, 0.7, 14), Vector3(22, 8.85, -18), roof, "warehouse roof")
    _box(yard, Vector3(0.8, 2.5, 0.08), Vector3(10, 3.0, -24.68), glass, "warehouse window")
    _box(yard, Vector3(0.8, 2.5, 0.08), Vector3(15, 3.0, -24.68), glass, "warehouse window")
    _box(yard, Vector3(0.8, 2.5, 0.08), Vector3(20, 3.0, -24.68), glass, "warehouse window")
    for x in [11.0, 17.0, 23.0, 29.0]:
        _box(yard, Vector3(4.5, 4.2, 0.18), Vector3(x, 2.1, -24.64), roof, "loading bay door")
        _box(yard, Vector3(4.1, 0.14, 0.5), Vector3(x, 0.2, -23.9), yellow, "dock bumper")
        _box(yard, Vector3(4.8, 0.18, 3.2), Vector3(x, 0.12, -22.5), concrete, "dock platform")

    # Shipping containers, pallets, barriers and safety signs give the yard scale.
    for i in 6:
        var x := -32.0 + float(i % 3) * 6.0
        var z := -22.0 + float(i / 3) * 5.0
        _box(yard, Vector3(5.4, 2.45, 2.35), Vector3(x, 1.23, z), _pbr("container%d" % (i % 3), Color.from_hsv(0.52 + i * 0.035, 0.56, 0.5), 0.34, 0.47), "shipping container")
        for rib in range(-2, 3):
            _box(yard, Vector3(0.035, 2.15, 2.38), Vector3(x + rib * 1.0, 1.23, z - 1.2), roof, "container rib")
    for x in [-7.0, -2.5, 2.0, 6.5]:
        _box(yard, Vector3(1.2, 0.16, 1.1), Vector3(x, 0.25, 17.0), wood, "pallet")
        _box(yard, Vector3(1.05, 0.55, 0.95), Vector3(x, 0.6, 17.0), wood, "cargo crate")
    for x in range(-34, 35, 4):
        _cylinder(yard, 0.14, 1.1, Vector3(x, 0.55, 11.0), yellow, "bollard")
        _cylinder(yard, 0.18, 0.2, Vector3(x, 1.12, 11.0), red, "bollard cap")

    # Area lights produce readable PBR specular highlights at night and in captures.
    for x in [-28.0, -8.0, 12.0, 32.0]:
        var pole := _cylinder(yard, 0.12, 9.0, Vector3(x, 4.5, 8.0), roof, "yard light pole")
        var lamp := OmniLight3D.new()
        lamp.name = "yard sodium light"
        lamp.position = Vector3(x, 8.7, 8.0)
        lamp.light_color = Color("#ffd18c")
        lamp.light_energy = 5.0
        lamp.omni_range = 18.0
        lamp.shadow_enabled = true
        yard.add_child(lamp)

    # Static collision keeps autonomous vehicles from driving through the apron.
    var body := StaticBody3D.new()
    body.name = "warehouse collision"
    var shape := CollisionShape3D.new()
    var box_shape := BoxShape3D.new()
    box_shape.size = Vector3(30, 8.5, 0.55)
    shape.shape = box_shape
    shape.position = Vector3(22, 4.25, -25)
    body.add_child(shape)
    add_child(body)

func _load_visual(path: String, parent: Node3D, scale: float, yaw_correction := 0.0) -> Node3D:
    # GLTFDocument keeps headless/server builds independent of editor import caches.
    var document := GLTFDocument.new()
    var state := GLTFState.new()
    var error := document.append_from_file(path, state)
    if error != OK:
        push_error("Could not load PBR glTF %s: %s" % [path, error])
        return _fallback_visual(parent, path)
    var visual := document.generate_scene(state) as Node3D
    if visual == null:
        push_error("Could not instantiate PBR glTF %s" % path)
        return _fallback_visual(parent, path)
    visual.scale = Vector3.ONE * scale
    var grounded_offset := -0.44 if path.get_file().begins_with("robot_") else (-0.55 if path.get_file().begins_with("vehicle_") else 0.0)
    visual.position = Vector3(0, grounded_offset, 0)
    visual.rotation.y = yaw_correction
    if path.get_file().begins_with("robot_"):
        _decorate_robot_visual(visual)
    parent.add_child(visual)
    return visual

func _decorate_robot_visual(visual: Node3D) -> void:
    # The MIT AMR glTF supplies the chassis, deck, and payload. Its source model
    # intentionally omits the running gear, so add four PBR tire and hub meshes
    # at the wheel stations instead of presenting a floating box stand-in.
    var tire_material := _pbr("AMR tire rubber", Color("#171b1d"), 0.02, 0.82)
    var hub_material := _pbr("AMR wheel hubs", Color("#8d9aa0"), 0.78, 0.25)
    for side in [-1.0, 1.0]:
        for axle in [-1.0, 1.0]:
            var wheel_name := "wheel_%s_%s" % ["left" if side < 0.0 else "right", "front" if axle < 0.0 else "rear"]
            var tire := _cylinder(visual, 0.19, 0.14, Vector3(-0.5 * axle, 0.17, 0.6 * side), tire_material, wheel_name)
            tire.rotation_degrees = Vector3(90, 0, 0)
            _cylinder(tire, 0.095, 0.148, Vector3.ZERO, hub_material, "hub_%s_%s" % ["left" if side < 0.0 else "right", "front" if axle < 0.0 else "rear"])

func _fallback_visual(parent: Node3D, path: String) -> Node3D:
    # This is only a missing-asset recovery path. Normal builds use the fetched glTF PBR files.
    var fallback := Node3D.new()
    fallback.name = "missing asset fallback " + path.get_file()
    parent.add_child(fallback)
    var body_material := _pbr("fallback body", Color("#d58b35"), 0.4, 0.34)
    _cylinder(fallback, 0.42, 0.46, Vector3(0, 0.34, 0), body_material, "fallback chassis")
    for x in [-0.36, 0.36]:
        for z in [-0.28, 0.28]:
            var wheel := _cylinder(fallback, 0.13, 0.12, Vector3(x, 0.22, z), _pbr("fallback rubber", Color("#20252a"), 0.0, 0.78), "fallback wheel")
            wheel.rotation_degrees = Vector3(90, 0, 0)
    return fallback

func _route(points: Array[Vector3]) -> Array[Vector3]:
    return points

func _build_agents() -> void:
    var car_routes := [
        _route([Vector3(-34, 0.55, -4), Vector3(34, 0.55, -4), Vector3(34, 0.55, 4), Vector3(-34, 0.55, 4)]),
        _route([Vector3(-30, 0.55, 6), Vector3(30, 0.55, 6), Vector3(30, 0.55, 10), Vector3(-30, 0.55, 10)]),
        _route([Vector3(-24, 0.55, -4), Vector3(24, 0.55, -4), Vector3(24, 0.55, 4), Vector3(-24, 0.55, 4)]),
        _route([Vector3(16, 0.55, 4), Vector3(-16, 0.55, 4), Vector3(-16, 0.55, -4), Vector3(16, 0.55, -4)]),
        _route([Vector3(-5, 0.55, -4), Vector3(5, 0.55, -4), Vector3(5, 0.55, 4), Vector3(-5, 0.55, 4)]),
        _route([Vector3(29, 0.55, -4), Vector3(29, 0.55, 4), Vector3(-29, 0.55, 4), Vector3(-29, 0.55, -4)])
    ]
    for index in car_routes.size():
        _spawn_agent("car-%02d" % (index + 1), "car", car_routes[index][0] + Vector3(0, 0.0, float(index) * 0.4), car_routes[index], "res://assets/vehicle_cesium_milk_truck.glb", 0.42, PI)

    var robot_routes := [
        _route([Vector3(-15, 0.46, -18), Vector3(-15, 0.46, 15), Vector3(-9, 0.46, 15), Vector3(-9, 0.46, -18)]),
        _route([Vector3(-5, 0.46, -18), Vector3(-5, 0.46, 15), Vector3(3, 0.46, 15), Vector3(3, 0.46, -18)]),
        _route([Vector3(9, 0.46, 15), Vector3(9, 0.46, -18), Vector3(15, 0.46, -18), Vector3(15, 0.46, 15)]),
        _route([Vector3(20, 0.46, 15), Vector3(20, 0.46, -18), Vector3(28, 0.46, -18), Vector3(28, 0.46, 15)]),
        _route([Vector3(-4, 0.46, 15), Vector3(28, 0.46, 15), Vector3(28, 0.46, 20), Vector3(-4, 0.46, 20)])
    ]
    for index in robot_routes.size():
        _spawn_agent("robot-%02d" % (index + 1), "robot", robot_routes[index][0], robot_routes[index], "res://assets/robot_amr.glb", 1.0, PI / 2.0)

    var drone_routes := [
        _route([Vector3(-24, 6.0, -13), Vector3(24, 7.0, -13), Vector3(24, 8.0, 13), Vector3(-24, 7.0, 13)]),
        _route([Vector3(-15, 9.0, 12), Vector3(15, 8.0, 12), Vector3(15, 10.0, -12), Vector3(-15, 8.0, -12)]),
        _route([Vector3(0, 12.0, -18), Vector3(30, 10.0, 0), Vector3(0, 11.0, 18), Vector3(-30, 10.0, 0)]),
        _route([Vector3(-30, 5.0, 0), Vector3(-18, 11.0, 18), Vector3(18, 11.0, 18), Vector3(30, 5.0, 0)]),
        _route([Vector3(0, 7.0, 0), Vector3(0, 13.0, -20), Vector3(25, 9.0, 0), Vector3(0, 13.0, 20)])
    ]
    for index in drone_routes.size():
        _spawn_agent("drone-%02d" % (index + 1), "drone", drone_routes[index][0], drone_routes[index], "res://assets/quadcopter_aerometric.glb", 3.0, PI)

func _spawn_agent(id: String, kind: String, at: Vector3, route: Array[Vector3], asset: String, visual_scale: float, yaw_correction := 0.0) -> void:
    var body := CharacterBody3D.new()
    body.name = id
    body.position = at
    if route.size() > 1:
        var initial_direction := (route[1] - at).normalized()
        body.rotation.y = atan2(-initial_direction.x, -initial_direction.z)
    body.collision_layer = 1
    body.collision_mask = 1
    var collision := CollisionShape3D.new()
    if kind == "drone":
        var sphere := SphereShape3D.new()
        sphere.radius = 0.55
        collision.shape = sphere
    else:
        var capsule := CapsuleShape3D.new()
        capsule.radius = 0.52 if kind == "car" else 0.48
        capsule.height = 1.25 if kind == "car" else 0.85
        collision.shape = capsule
    collision.position.y = 0.55
    body.add_child(collision)
    var visual := _load_visual(asset, body, visual_scale, yaw_correction)
    add_child(body)
    var camera := _make_agent_camera(body, id, kind)
    var rotor_nodes: Array[Node] = []
    for node in visual.find_children("ROTOR_*", "Node3D", true, false):
        rotor_nodes.append(node)
    agents.append({
        "id": id, "kind": kind, "body": body, "home": at, "home_rotation": body.rotation, "route": route, "route_index": 0,
        "asset": asset, "visual": visual, "camera": camera, "rotors": rotor_nodes,
        "teleop": false, "control": {}, "cmd_seq": null,
        "stuck": 0.0, "last_progress": at, "last_yaw": 0.0, "respawns": 0
    })

func _make_agent_camera(body: Node3D, id: String, kind: String) -> Dictionary:
    var result := {}
    for rendition in ["sd", "hd"]:
        var viewport := SubViewport.new()
        viewport.name = "%s_%s" % [id, rendition]
        viewport.size = Vector2i(426, 240) if rendition == "sd" else Vector2i(1280, 720)
        viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED
        viewport.render_target_clear_mode = SubViewport.CLEAR_MODE_ALWAYS
        viewport.world_3d = get_world_3d()
        viewport.transparent_bg = false
        var camera := Camera3D.new()
        camera.name = "%s %s POV" % [id, rendition]
        camera.fov = 72.0 if kind != "drone" else 78.0
        camera.near = 0.05
        camera.far = 180.0
        camera.position = Vector3(0, 1.25 if kind != "drone" else 0.35, -2.1 if kind != "drone" else -0.55)
        camera.rotation_degrees = Vector3(-5.0 if kind != "drone" else -12.0, 0, 0)
        viewport.add_child(camera)
        add_child(viewport)
        result[rendition] = {"viewport": viewport, "camera": camera, "mount": camera.transform, "active": false}
    return result

func _build_overview_camera() -> void:
    overview_camera = Camera3D.new()
    overview_camera.name = "Yard overview camera"
    overview_camera.fov = 58.0
    overview_camera.near = 0.1
    overview_camera.far = 200.0
    add_child(overview_camera)
    overview_camera.position = Vector3(0, 34, 42)
    overview_camera.look_at(Vector3(0, 1.5, 0), Vector3.UP)
    overview_camera.current = true

func _listen() -> bool:
    # Listening replaces any socket at the path. That is right for a crashed simulator's, but
    # never take a live one.
    if _is_listening(socket_path):
        push_error("another simulator owns %s" % socket_path)
        return false
    var server := UDSServer.new()
    var result := server.listen(socket_path)
    if result != OK:
        push_error("could not listen on %s: %s" % [socket_path, error_string(result)])
        return false
    FileAccess.set_unix_permissions(socket_path, 0x180) # 0600
    ipc_server = server
    return true

## Asks the kernel, since connecting would make a live simulator drop its worker.
func _is_listening(path: String) -> bool:
    var sockets := FileAccess.open("/proc/net/unix", FileAccess.READ)
    while sockets != null and not sockets.eof_reached():
        if sockets.get_line().ends_with(" " + path):
            return true
    return false

func _exit_tree() -> void:
    if ipc_server != null:
        ipc_server.stop()

func _open_gpu_bridge() -> bool:
    # The headless display driver never draws a frame, so it has nothing to capture or to wait for.
    if DisplayServer.get_name() == "headless":
        return true
    if not Engine.has_singleton("FleetBridge"):
        # Stock Godot can preview the scene, but a supervised stack requires capture.
        if _argument("--bridge-socket", OS.get_environment("FLEET_BRIDGE_SOCKET")).is_empty():
            return true
        push_error("FleetBridge is missing")
        return false
    await RenderingServer.frame_post_draw
    bridge = Engine.get_singleton("FleetBridge")
    if not bridge.call("open", bridge_socket, bridge_backend, encoder_pairs):
        push_error("FleetBridge failed to open")
        return false
    for agent in agents:
        for rendition in ["sd", "hd"]:
            var camera: Dictionary = agent["camera"][rendition]
            var stream := "%s/front" % agent["id"]
            if not bridge.call("add_camera", camera["viewport"].get_viewport_rid(), stream):
                push_error("FleetBridge rejected camera %s/%s" % [stream, rendition])
                return false
    gpu_bridge_ready = true
    return _poll_bridge_demand()

func _process(_delta: float) -> void:
    _poll_ipc()
    if not _poll_bridge_demand():
        get_tree().quit(1)
        return
    if not capture_dir.is_empty() and not capture_done and not Engine.is_editor_hint():
        if Engine.get_process_frames() > 30:
            _capture_demo_views()

func _poll_bridge_demand() -> bool:
    if not gpu_bridge_ready:
        return true
    if not bridge.call("healthy"):
        return _bridge_failed("FleetBridge is unhealthy")
    for agent in agents:
        for rendition in ["sd", "hd"]:
            var camera: Dictionary = agent["camera"][rendition]
            var wanted := int(bridge.call("camera_wanted", camera["viewport"].get_viewport_rid()))
            if wanted < 0:
                return _bridge_failed("FleetBridge lost %s/front/%s" % [agent["id"], rendition])
            camera["active"] = wanted > 0
            (camera["viewport"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_ALWAYS if wanted > 0 and not parked else SubViewport.UPDATE_DISABLED

    return true

# quit() takes effect at the end of the frame. Stop even viewports enabled earlier this frame.
func _bridge_failed(message: String) -> bool:
    push_error(message)
    for agent in agents:
        for camera in agent["camera"].values():
            camera["active"] = false
            (camera["viewport"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_DISABLED
    return false

func _poll_ipc() -> void:
    if ipc_server == null:
        return
    while ipc_server.is_connection_available():
        # The newest worker wins. Hand back whatever the previous one was driving first.
        var incoming := ipc_server.take_connection()
        if ipc_peer != null:
            _disconnect()
        print("Fleet IPC connected")
        ipc_peer = incoming
        _send_pose()
    if ipc_peer == null:
        return
    # Everything the worker sent before leaving is moot, since leaving hands back every agent.
    ipc_peer.poll()
    while ipc_peer != null and ipc_peer.get_status() == StreamPeerSocket.STATUS_CONNECTED:
        var received: Array = ipc_peer.get_partial_data(65536)
        if received[0] != OK or received[1].is_empty():
            break
        ipc_buffer.append_array(received[1])
        _read_lines()
        if ipc_buffer.size() > IPC_MAX_LINE:
            _send_error("IPC frame exceeded limit")
            _disconnect()
            return
    if ipc_peer != null:
        _flush()

func _read_lines() -> void:
    var start := 0
    var end := ipc_buffer.find(10)
    while end >= 0:
        var message = JSON.parse_string(ipc_buffer.slice(start, end).get_string_from_utf8())
        if message is Dictionary:
            _handle_message(message)
        else:
            _send_error("IPC frame must be a JSON object")
        start = end + 1
        end = ipc_buffer.find(10, start)
    ipc_buffer = ipc_buffer.slice(start)

## Write what the worker has room for, and drop a worker that stopped reading.
func _flush() -> void:
    if ipc_peer.get_status() == StreamPeerSocket.STATUS_CONNECTED and not ipc_outbox.is_empty():
        var sent: Array = ipc_peer.put_partial_data(ipc_outbox)
        if sent[0] == OK:
            ipc_outbox = ipc_outbox.slice(sent[1])
    if ipc_peer.get_status() != StreamPeerSocket.STATUS_CONNECTED or ipc_outbox.size() > IPC_MAX_LINE:
        _disconnect()

func _send_json(message: Dictionary) -> void:
    if ipc_peer == null:
        return
    ipc_outbox.append_array((JSON.stringify(message) + "\n").to_utf8_buffer())
    _flush()

func _disconnect() -> void:
    print("Fleet IPC disconnected")
    ipc_peer.disconnect_from_host()
    ipc_peer = null
    ipc_buffer.clear()
    ipc_outbox.clear()
    _disconnect_safety()

func _send_error(message: String) -> void:
    push_warning("Fleet IPC: " + message)

func _handle_message(message: Dictionary) -> void:
    var message_type := str(message.get("type", ""))
    if message_type == "park":
        if bool(message.get("active", false)):
            _park_world()
        else:
            _wake_world()
        return
    if message_type == "release":
        _release_agent(str(message.get("agent", "")))
        return
    if message_type == "respawn":
        _respawn_agent(str(message.get("agent", "")))
        return
    if message_type == "control":
        _control_agent(message)
        return
    push_warning("unknown fleet IPC command type %s" % message_type)

func _find_agent(id: String) -> Dictionary:
    for agent in agents:
        if agent["id"] == id:
            return agent
    return {}

func _control_agent(message: Dictionary) -> void:
    var agent := _find_agent(str(message.get("agent", "")))
    if agent.is_empty():
        _send_error("unknown agent")
        return
    var kind := str(message.get("kind", agent["kind"]))
    if kind != agent["kind"]:
        _send_error("agent kind mismatch")
        return
    var values := {}
    if kind == "car":
        values = {"throttle": clampf(float(message.get("throttle", 0.0)), -1.0, 1.0), "steer": clampf(float(message.get("steer", 0.0)), -1.0, 1.0), "brake": clampf(float(message.get("brake", 0.0)), 0.0, 1.0)}
    elif kind == "robot":
        values = {"linear": clampf(float(message.get("linear", 0.0)), -1.0, 1.0), "angular": clampf(float(message.get("angular", 0.0)), -1.0, 1.0)}
    elif kind == "drone":
        values = {"vx": clampf(float(message.get("vx", 0.0)), -1.0, 1.0), "vy": clampf(float(message.get("vy", 0.0)), -1.0, 1.0), "vz": clampf(float(message.get("vz", 0.0)), -1.0, 1.0), "yaw_rate": clampf(float(message.get("yaw_rate", 0.0)), -1.0, 1.0)}
    else:
        _send_error("unsupported agent kind")
        return
    agent["teleop"] = true
    agent["control"] = values
    agent["cmd_seq"] = int(message.get("cmd_seq", 0))

func _release_agent(id: String) -> void:
    var agent := _find_agent(id)
    if agent.is_empty(): return
    agent["teleop"] = false
    agent["control"] = {}
    agent["cmd_seq"] = null

func _respawn_agent(id: String) -> void:
    var agent := _find_agent(id)
    if agent.is_empty(): return
    var body: CharacterBody3D = agent["body"]
    body.position = agent["home"]
    body.velocity = Vector3.ZERO
    body.rotation = agent["home_rotation"]
    agent["route_index"] = 0
    agent["stuck"] = 0.0
    agent["last_progress"] = body.position
    # A pilot keeps the agent, which waits for their next command.
    agent["control"] = {}
    agent["respawns"] += 1

func _park_world() -> void:
    if parked: return
    parked = true
    set_physics_process(false)
    for agent in agents:
        for rendition in ["sd", "hd"]:
            (agent["camera"][rendition]["viewport"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_DISABLED
    _send_pose()
    print("Fleet parked")

func _wake_world() -> void:
    if not parked: return
    parked = false
    for agent in agents:
        for rendition in ["sd", "hd"]:
            var camera: Dictionary = agent["camera"][rendition]
            if camera["active"]:
                (camera["viewport"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_ALWAYS
    set_physics_process(true)
    _send_pose()
    print("Fleet active")

func _disconnect_safety() -> void:
    for agent in agents:
        agent["teleop"] = false
        agent["control"] = {}
        agent["cmd_seq"] = null
    _park_world()

func _sync_cameras() -> void:
    for agent in agents:
        var body: Node3D = agent["body"]
        for rendition in ["sd", "hd"]:
            var camera: Dictionary = agent["camera"][rendition]
            var target: Camera3D = camera["camera"]
            target.global_transform = body.global_transform * camera["mount"]

func _physics_process(delta: float) -> void:
    # Engine.physics_ticks_per_second is fixed above. Do not use wall-clock delta for autonomy.
    simulation_seconds += STEP
    simulation_us += 33333
    for index in agents.size():
        _step_agent(agents[index], STEP, index)
    _sync_cameras()
    sequence += 1
    _send_pose()

func _step_agent(agent: Dictionary, delta: float, index: int) -> void:
    var body: CharacterBody3D = agent["body"]
    var kind: String = agent["kind"]
    var control: Dictionary = agent["control"]
    if agent["teleop"]:
        if control.is_empty():
            body.velocity = Vector3.ZERO
            return
        if kind == "car":
            var forward_speed := float(control["throttle"]) * CAR_SPEED * (1.0 - float(control["brake"]))
            body.rotation.y += float(control["steer"]) * 1.5 * delta * sign(forward_speed)
            var drive := -body.global_transform.basis.z * forward_speed
            body.velocity = Vector3(drive.x, 0, drive.z)
        elif kind == "robot":
            body.rotation.y += float(control["angular"]) * 2.4 * delta
            var drive_robot := -body.global_transform.basis.z * float(control["linear"]) * ROBOT_SPEED
            body.velocity = Vector3(drive_robot.x, 0, drive_robot.z)
        else:
            body.rotation.y += float(control["yaw_rate"]) * 1.8 * delta
            var local_velocity := Vector3(float(control["vx"]), float(control["vy"]), float(control["vz"])) * DRONE_SPEED
            body.velocity = body.global_transform.basis * local_velocity
        _animate_rotors(agent, delta)
        if kind == "drone":
            body.position += body.velocity * delta
        else:
            body.move_and_slide()
        _clamp_to_bounds(agent)
        return

    var route: Array[Vector3] = agent["route"]
    var route_index: int = agent["route_index"]
    var target: Vector3 = route[route_index]
    if body.position.distance_to(target) < (1.2 if kind == "drone" else 1.0):
        route_index = (route_index + 1) % route.size()
        agent["route_index"] = route_index
        target = route[route_index]
    var desired := target - body.position
    if kind != "drone": desired.y = 0
    var direction := desired.normalized()
    var avoidance := Vector3.ZERO
    for other in agents:
        if other["id"] == agent["id"]: continue
        var offset: Vector3 = body.position - other["body"].position
        if kind != "drone": offset.y = 0
        var distance := offset.length()
        var clearance := 2.4 if kind == "car" else 1.5
        if distance > 0.01 and distance < clearance:
            avoidance += offset.normalized() * ((clearance - distance) / clearance)
    direction = (direction + avoidance * 1.8).normalized()
    var speed := CAR_SPEED if kind == "car" else (ROBOT_SPEED if kind == "robot" else DRONE_SPEED)
    var desired_velocity := direction * speed
    if kind == "drone":
        body.velocity = body.velocity.lerp(desired_velocity, minf(1.0, delta * 2.5))
        body.position += body.velocity * delta
    else:
        body.velocity = Vector3(desired_velocity.x, 0, desired_velocity.z)
        body.move_and_slide()
    if direction.length() > 0.01:
        var desired_yaw := atan2(-direction.x, -direction.z)
        body.rotation.y = lerp_angle(body.rotation.y, desired_yaw, minf(1.0, delta * 4.0))
    _animate_rotors(agent, delta)
    _clamp_to_bounds(agent)
    if body.position.distance_to(agent["last_progress"]) < 0.025:
        agent["stuck"] += delta
    else:
        agent["stuck"] = 0.0
        agent["last_progress"] = body.position
    if agent["stuck"] > 2.5:
        _respawn_agent(agent["id"])

func _animate_rotors(agent: Dictionary, delta: float) -> void:
    for rotor in agent["rotors"]:
        if is_instance_valid(rotor):
            rotor.rotate_y(18.0 * delta)

func _clamp_to_bounds(agent: Dictionary) -> void:
    var body: CharacterBody3D = agent["body"]
    var pos := body.position
    pos.x = clampf(pos.x, DEFAULT_BOUNDS.position.x + 1.0, DEFAULT_BOUNDS.end.x - 1.0)
    pos.z = clampf(pos.z, DEFAULT_BOUNDS.position.z + 1.0, DEFAULT_BOUNDS.end.z - 1.0)
    if agent["kind"] == "drone":
        pos.y = clampf(pos.y, 2.0, DEFAULT_BOUNDS.end.y - 1.0)
    else:
        pos.y = 0.55 if agent["kind"] == "car" else 0.46
    body.position = pos

func _send_pose() -> void:
    if ipc_peer == null:
        return
    var output_agents: Array[Dictionary] = []
    for agent in agents:
        var body: CharacterBody3D = agent["body"]
        var rotation := body.rotation
        var horizontal_speed := Vector2(body.velocity.x, body.velocity.z).length()
        output_agents.append({"id": agent["id"], "kind": agent["kind"], "x": body.position.x, "y": body.position.y, "z": body.position.z, "yaw": rotation.y, "pitch": rotation.x, "roll": rotation.z, "speed": body.velocity.length() if agent["kind"] == "drone" else horizontal_speed, "cmd_seq": agent["cmd_seq"]})
    _send_json({"type": "pose", "seq": sequence, "timestamp_us": simulation_us, "parked": parked, "agents": output_agents})

func _capture_demo_views() -> void:
    capture_done = true
    if parked:
        _wake_world()
    _sync_cameras()
    var directory := capture_dir
    DirAccess.make_dir_recursive_absolute(directory)
    var chosen := {"car": "car-01", "drone": "drone-01", "robot": "robot-01"}
    for kind in chosen:
        var agent := _find_agent(chosen[kind])
        if agent.is_empty(): continue
        var body: Node3D = agent["body"]
        var camera: Camera3D = agent["camera"]["hd"]["camera"]
        overview_camera.global_transform = camera.global_transform
        overview_camera.current = true
        await get_tree().process_frame
        _save_capture(directory.path_join("%s_pov.png" % kind))
    var robot_agent := _find_agent("robot-01")
    if not robot_agent.is_empty():
        var robot_body: Node3D = robot_agent["body"]
        overview_camera.position = robot_body.global_position + Vector3(5.0, 2.3, 0.0)
        overview_camera.look_at(robot_body.global_position + Vector3(0, 0.45, 0), Vector3.UP)
        await get_tree().process_frame
        _save_capture(directory.path_join("robot_side.png"))
    overview_camera.position = Vector3(0, 34, 42)
    overview_camera.look_at(Vector3(0, 1.5, 0), Vector3.UP)
    await get_tree().process_frame
    _save_capture(directory.path_join("yard_overview.png"))
    print("Fleet screenshots written to %s" % directory)
    get_tree().quit()

func _save_capture(path: String) -> void:
    var texture := get_viewport().get_texture()
    if texture == null:
        push_warning("Screenshot unavailable because the active display driver has no render target")
        return
    var image := texture.get_image()
    if image == null or image.is_empty():
        push_warning("Screenshot unavailable because the render target returned no pixels")
        return
    var result := image.save_png(path)
    if result != OK:
        push_warning("Could not save screenshot %s" % path)

func run_sanity_checks() -> Dictionary:
    var result := {"agents": agents.size(), "cars": 0, "robots": 0, "drones": 0, "physics_hz": Engine.physics_ticks_per_second, "passed": true}
    for agent in agents:
        result[agent["kind"] + "s"] += 1
    result["passed"] = agents.size() >= 16 and result["cars"] >= 1 and result["robots"] >= 1 and result["drones"] >= 1 and Engine.physics_ticks_per_second == SIM_HZ
    return result
