extends Node3D
class_name FleetSimulator
## Deterministic 30 Hz fleet world. The scene runs in stock Godot 4.6+ too, and registers its
## SubViewport targets with the FleetBridge engine module when the engine has one.

const SIM_HZ := 30
const STEP := 1.0 / SIM_HZ
const MAX_AGENTS := 24
const IPC_MAX_LINE := 256 * 1024
const DEFAULT_SOCKET := "fleet-sim/sim.sock"
const Patrol = preload("res://patrol.gd")
const CAR_SPEED := 5.5
const MAX_STEER := 0.53
const WHEELBASE := 1.35
const ROBOT_SPEED := 2.5
const DRONE_SPEED := 4.5

var layout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://yard_layout.json"))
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

func _vector(values: Array) -> Vector3:
    return Vector3(values[0], values[1], values[2])

func _solid(parent: Node3D, mesh: MeshInstance3D, shape: Shape3D) -> void:
    var body := StaticBody3D.new()
    body.name = mesh.name + " collision"
    var collision := CollisionShape3D.new()
    collision.shape = shape
    body.position = mesh.position
    body.add_child(collision)
    parent.add_child(body)

func _solid_box(yard: Node3D, size: Vector3, at: Vector3, material: Material, kind: String) -> void:
    var shape := BoxShape3D.new()
    shape.size = size
    _solid(yard, _box(yard, size, at, material, kind), shape)

func _build_yard() -> void:
    var yard := Node3D.new()
    yard.name = "UrbanWarehouseYard"
    add_child(yard)
    var concrete := _pbr("concrete", Color("#7b8587"), 0.0, 0.74)
    var steel := _pbr("roof steel", Color("#30383e"), 0.72, 0.31)
    var yellow := _pbr("safety yellow", Color("#f3b523"), 0.1, 0.38)
    var wood := _pbr("pallet wood", Color("#9e7048"), 0.0, 0.65)
    var materials := {
        "warehouse": _pbr("warehouse cladding", Color("#65727b"), 0.28, 0.42),
        "roof": steel, "door": steel, "bumper": yellow, "dock": concrete, "pallet": wood, "crate": wood
    }
    var b: Dictionary = layout.bounds
    var width: float = b.maxX - b.minX
    var depth: float = b.maxZ - b.minZ
    var center := Vector3(b.minX + width / 2, b.floor, b.minZ + depth / 2)
    _box(yard, Vector3(width, 0.22, depth), center - Vector3.UP * 0.11, _pbr("asphalt", Color("#252c31"), 0.05, 0.88), "asphalt yard")
    _box(yard, _vector(layout.apron.size), _vector(layout.apron.center), concrete, "loading apron")
    # The airspace boundary continues vertically above the visible concrete barrier.
    var t: float = layout.wall.thickness
    var h: float = layout.wall.height
    for axis in [Vector3.RIGHT, Vector3.BACK]:
        var size := Vector3(t, h, depth) if axis == Vector3.RIGHT else Vector3(width, h, t)
        for signum in [-1, 1]:
            var distance := (width if axis == Vector3.RIGHT else depth) / 2 + t / 2
            var at: Vector3 = center + axis * distance * signum
            var wall := _box(yard, size, at + Vector3.UP * h / 2, concrete, "perimeter")
            var shape := BoxShape3D.new()
            shape.size = Vector3(size.x, 2 * b.ceiling, size.z)
            _solid(yard, wall, shape)

    for group in layout.boxes:
        var size := _vector(group.size)
        for point in group.centers:
            var at := _vector(point)
            if group.kind == "container":
                var i := int(at.x / 6) % 3
                var paint := _pbr("container%d" % i, Color.from_hsv(0.52 - i * 0.035, 0.56, 0.5), 0.34, 0.47)
                _solid_box(yard, size, at, paint, group.kind)
                for rib in range(-2, 3):
                    _box(yard, Vector3(0.035, size.y * 0.9, size.z + 0.01), at + Vector3.RIGHT * rib, steel, "container rib")
            else:
                _solid_box(yard, size, at, materials[group.kind], group.kind)
    for post in layout.posts:
        for x in post.xs:
            var at := Vector3(x, post.height / 2, post.z)
            var shape := CylinderShape3D.new()
            shape.height = post.height
            shape.radius = post.radius
            var pole: bool = post.kind == "pole"
            _solid(yard, _cylinder(yard, post.radius, post.height, at, steel if pole else yellow, post.kind), shape)
            if not pole:
                _cylinder(yard, post.radius + 0.001, 0.2, Vector3(x, post.height - 0.1, post.z), _pbr("red", Color("#c74231")), "bollard cap")
                continue
            var lamp := OmniLight3D.new()
            lamp.name = "yard sodium light"
            lamp.position = Vector3(x, post.height - 0.3, post.z)
            lamp.light_color = Color("#ffd18c")
            lamp.light_energy = 5.0
            lamp.omni_range = 18.0
            # The sun supplies contact shadows. Avoid four extra shadow passes per moving view.
            lamp.shadow_enabled = false
            yard.add_child(lamp)

func _mark_lane(path: Curve3D, car: bool) -> void:
    var paint: Material = _pbr("lane paint", Color("#e8e2cc")) if car else _materials["safety yellow"]
    var spacing := 6 if car else 4
    for offset in range(0, int(path.get_baked_length()) - 2, spacing):
        var start := path.sample_baked(offset)
        var end := path.sample_baked(offset + spacing * 0.45)
        var center := (start + end) / 2
        center.y = 0.045
        var dash := _box(self, Vector3(0.12, 0.01, start.distance_to(end)), center, paint, "lane")
        dash.rotation.y = atan2(end.x - start.x, end.z - start.z)
        dash.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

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

func _build_agents() -> void:
    var marked := {}
    for id in layout.agents:
        var spec: Dictionary = layout.agents[id]
        var kind: String = id.get_slice("-", 0)
        var at := _vector(spec.home)
        var patrol := Patrol.new(layout.lanes[spec.lane], at.y)
        if kind != "drone" and not marked.has(spec.lane):
            _mark_lane(patrol.path, kind == "car")
            marked[spec.lane] = true
        _spawn_agent(id, kind, at, patrol)

func _spawn_agent(id: String, kind: String, at: Vector3, patrol: Patrol) -> void:
    var body := CharacterBody3D.new()
    body.name = id
    body.position = at
    var direction := patrol.ahead(at, 0.5) - at
    body.rotation.y = atan2(-direction.x, -direction.z)
    body.safe_margin = 0.02
    body.motion_mode = CharacterBody3D.MOTION_MODE_FLOATING
    var collision := CollisionShape3D.new()
    var asset: String
    var visual_scale := 1.0
    var correction := PI
    # Bounds in body space, including the AMR wheels and spinning rotor tips.
    if kind == "drone":
        asset = "res://assets/quadcopter_aerometric.glb"
        visual_scale = 3.0
        var disk := CylinderShape3D.new()
        disk.radius = 1.1
        disk.height = 0.8
        collision.shape = disk
        collision.position.y = 0.25
    else:
        var box := BoxShape3D.new()
        if kind == "car":
            asset = "res://assets/vehicle_cesium_milk_truck.glb"
            visual_scale = 0.42
            box.size = Vector3(1.2, 1.14, 2.08)
        else:
            asset = "res://assets/robot_amr.glb"
            correction = PI / 2
            box.size = Vector3(1.36, 1.32, 1.52)
        collision.shape = box
        collision.position.y = box.size.y / 2 - at.y
    body.add_child(collision)
    var chassis := Node3D.new()
    body.add_child(chassis)
    var visual := _load_visual(asset, chassis, visual_scale, correction)
    var light := _pbr("pilot", Color.CYAN)
    light.emission_enabled = true
    light.emission = Color.CYAN
    light.emission_energy_multiplier = 5
    var beacon := _cylinder(chassis, 0.23, 0.13, Vector3.UP * (0.98 if kind == "robot" else 0.73), light, "pilot")
    beacon.visible = false
    add_child(body)
    var camera := _make_agent_camera(id)
    var rotor_nodes: Array[Node] = []
    for node in visual.find_children("ROTOR_*", "Node3D", true, false):
        rotor_nodes.append(node)
    var query := PhysicsShapeQueryParameters3D.new()
    query.shape = collision.shape
    query.exclude = [body.get_rid()]
    agents.append({
        "id": id, "kind": kind, "body": body, "home": at, "patrol": patrol,
        "asset": asset, "visual": visual, "camera": camera, "rotors": rotor_nodes, "collision": collision,
        "chassis": chassis, "beacon": beacon, "query": query, "arm": Vector3.ZERO,
        "teleop": false, "control": {}, "cmd_seq": null, "speed": 0.0, "steer": 0.0, "yaw_rate": 0.0,
        "stuck": 0.0, "last_progress": at, "respawns": 0
    })

func _make_agent_camera(id: String) -> Dictionary:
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
        camera.fov = 60.0
        camera.near = 0.05
        camera.far = 180.0
        viewport.add_child(camera)
        add_child(viewport)
        result[rendition] = {"viewport": viewport, "camera": camera, "active": false}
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
    agent.beacon.visible = true
    agent["teleop"] = true
    agent["control"] = values
    agent["cmd_seq"] = int(message.get("cmd_seq", 0))

func _release_agent(id: String) -> void:
    var agent := _find_agent(id)
    if agent.is_empty(): return
    agent.beacon.visible = false
    agent.patrol.reset()
    agent["teleop"] = false
    agent["control"] = {}
    agent["cmd_seq"] = null

func _clear(agent: Dictionary, pose: Transform3D) -> bool:
    var query: PhysicsShapeQueryParameters3D = agent.query
    query.transform = pose * agent.collision.transform
    return get_world_3d().direct_space_state.intersect_shape(query, 1).is_empty()

func _respawn_agent(id: String) -> void:
    var agent := _find_agent(id)
    if agent.is_empty(): return
    var body: CharacterBody3D = agent.body
    var patrol: Patrol = agent.patrol
    # Search on the same one-way lane. Never force placement when every candidate is occupied.
    for index in 17:
        var distance := ceili(index / 2.0) * 3.0 * (-1 if index % 2 else 1)
        var at := patrol.ahead(agent.home, distance)
        var direction := patrol.ahead(at, 0.5) - at
        var pose := Transform3D(Basis.looking_at(direction), at)
        if not _clear(agent, pose):
            continue
        body.transform = pose
        body.velocity = Vector3.ZERO
        patrol.reset()
        agent.speed = 0.0
        agent.yaw_rate = 0.0
        agent.steer = 0.0
        agent.arm = Vector3.ZERO
        agent.chassis.rotation = Vector3.ZERO
        agent.stuck = 0.0
        agent.last_progress = at
        # A pilot keeps the agent, which waits for their next command.
        agent.control = {}
        agent.respawns += 1
        return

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
        _release_agent(agent.id)
    _park_world()

func _sync_cameras() -> void:
    var space := get_world_3d().direct_space_state
    for agent in agents:
        var body: CharacterBody3D = agent.body
        var drone: bool = agent.kind == "drone"
        var pivot := body.position + Vector3.UP * 0.4
        var desired := body.basis * (Vector3(0, 3.0, 3.8) if drone else Vector3(1.35, 2.8, 4.2))
        var arm: Vector3 = agent.arm
        arm = desired if arm.is_zero_approx() else arm.lerp(desired, 0.23)
        # Snap inward before a cut, then ease out. Lift the boom over the roof when backed up.
        var ray := PhysicsRayQueryParameters3D.create(pivot, pivot + arm, 1, [body.get_rid()])
        var hit := space.intersect_ray(ray)
        # Under an overhang, first flatten the arm so a low ceiling cannot push the
        # eye inside the rotor disk. Still check the new line against walls and peers.
        if drone and not hit.is_empty() and hit.normal.y < -0.5:
            arm.y = hit.position.y - pivot.y - 0.22
            ray.to = pivot + arm
            hit = space.intersect_ray(ray)
        if not hit.is_empty():
            var safe := maxf(0, pivot.distance_to(hit.position) - 0.22)
            arm = arm.limit_length(safe)
            if safe < 3.0:
                ray.to = pivot + arm + Vector3.UP * (3.0 - safe)
                hit = space.intersect_ray(ray)
                arm = ray.to - pivot
                if not hit.is_empty():
                    arm = arm.limit_length(maxf(0, pivot.distance_to(hit.position) - 0.22))
        agent.arm = arm
        var pose := Transform3D(Basis.IDENTITY, pivot + arm)
        var lead := (1.2 if drone else 1.7) * smoothstep(1.0, 4.0, arm.dot(body.basis.z))
        pose = pose.looking_at(pivot - body.basis.z * maxf(0.12, lead))
        for camera in agent.camera.values():
            camera.camera.global_transform = pose

func _physics_process(_delta: float) -> void:
    simulation_seconds += STEP
    simulation_us += 33333
    for agent in agents:
        _step_agent(agent, STEP)
    _sync_cameras()
    sequence += 1
    _send_pose()

func _step_agent(agent: Dictionary, delta: float) -> void:
    var body: CharacterBody3D = agent.body
    var control: Dictionary = agent.control
    var patrol: Patrol = agent.patrol
    var car: bool = agent.kind == "car"
    var drone: bool = agent.kind == "drone"
    var previous := body.velocity
    var drive := Vector3.ZERO
    var turn := 0.0
    var speed := 0.0
    if agent.teleop:
        if drone:
            drive = body.basis * Vector3(control.get("vx", 0), control.get("vy", 0), control.get("vz", 0)).limit_length(1) * DRONE_SPEED
            turn = control.get("yaw_rate", 0) * 1.8
        elif car:
            speed = control.get("throttle", 0) * CAR_SPEED * (1.0 - control.get("brake", 0))
            turn = control.get("steer", 0) * MAX_STEER
        else:
            speed = control.get("linear", 0) * ROBOT_SPEED
            turn = control.get("angular", 0) * 2.4
    else:
        drive = patrol.desired(body, agent.kind, agents, delta)
        speed = drive.length()
        if speed > 0.001:
            var angle := angle_difference(body.rotation.y, atan2(-drive.x, -drive.z))
            if car:
                # Pure pursuit: the arc through a lookahead point has curvature 2 sin(a) / L.
                turn = clampf(atan(2 * WHEELBASE * sin(clampf(angle, -PI / 2, PI / 2)) / 3.5), -MAX_STEER, MAX_STEER)
                speed *= 1 - 0.45 * minf(absf(angle), 1)
            else:
                turn = clampf(angle * 2.8, -1.8, 1.8)
                speed *= maxf(0, cos(angle))

    if car:
        var brake: float = control.get("brake", 0)
        var acceleration := 3.2 if not is_zero_approx(speed) else 2.5
        agent.speed = move_toward(agent.speed, speed, (acceleration + 4.0 * brake) * delta)
        agent.steer = move_toward(agent.steer, turn, 1.7 * delta)
        agent.yaw_rate = agent.speed * tan(agent.steer) / WHEELBASE
    else:
        agent.yaw_rate = move_toward(agent.yaw_rate, turn, (4.5 if drone else 6.0) * delta)
        if not drone:
            agent.speed = move_toward(agent.speed, speed, 2.6 * delta)

    # move_and_slide sweeps translations only. Test rotations first to keep corners out of walls.
    var pose := body.transform
    pose.basis = pose.basis.rotated(Vector3.UP, agent.yaw_rate * delta)
    if not drone and not is_zero_approx(agent.yaw_rate) and not _clear(agent, pose):
        # At grazing contact, a full tick swings the rear corner through the wall.
        # Keep as much of the turn as fits, so the next translation opens clearance.
        var low := 0.0
        var high := 1.0
        for iteration in 8:
            var fraction := (low + high) / 2
            pose.basis = body.basis.rotated(Vector3.UP, agent.yaw_rate * delta * fraction)
            if _clear(agent, pose):
                low = fraction
            else:
                high = fraction
        agent.yaw_rate *= low
        pose.basis = body.basis.rotated(Vector3.UP, agent.yaw_rate * delta)
    body.transform = pose
    if drone:
        body.velocity = previous.move_toward(drive, (4.0 if drive.is_zero_approx() else 5.0) * delta)
        body.velocity.y = clampf(body.velocity.y, (1.5 - body.position.y) / delta, (layout.bounds.ceiling - body.position.y) / delta)
    else:
        body.velocity = -body.basis.z * agent.speed
    var start := body.position
    body.move_and_slide()
    # Floating bodies can retain full commanded velocity even after a dead-on stop.
    for index in body.get_slide_collision_count():
        var normal := body.get_slide_collision(index).get_normal()
        if body.velocity.dot(normal) < 0:
            body.velocity = body.velocity.slide(normal)
        if body.velocity.length() < 0.05:
            body.velocity = Vector3.ZERO
    if not drone:
        body.position.y = agent.home.y
        if body.get_slide_collision_count() > 0:
            agent.speed = body.velocity.dot(-body.basis.z)
            body.velocity = -body.basis.z * agent.speed

    # A cylinder sweep can end millimetres inside a thin face. Discard that
    # translation rather than relying on next tick's depenetration (visible jitter).
    if body.get_slide_collision_count() and not _clear(agent, body.transform):
        body.position = start
        body.velocity = Vector3.ZERO
        agent.speed = 0.0

    var local_accel := body.basis.inverse() * (body.velocity - previous) / delta
    var lean := 0.04 if drone else (0.009 if car else 0.0)
    var bank := Vector3(local_accel.z, 0, -local_accel.x).limit_length(5.0) * lean
    agent.chassis.rotation = agent.chassis.rotation.lerp(bank, 0.18)
    _animate_rotors(agent, delta)
    if agent.teleop or patrol.yielding or body.position.distance_to(agent.last_progress) > 0.15:
        agent.stuck = 0.0
        agent.last_progress = body.position
    else:
        agent.stuck += delta
        if agent.stuck > 7:
            _respawn_agent(agent.id)

func _animate_rotors(agent: Dictionary, delta: float) -> void:
    for rotor in agent["rotors"]:
        if is_instance_valid(rotor):
            rotor.rotate_y(18.0 * delta)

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
        overview_camera.fov = camera.fov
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
