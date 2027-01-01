extends Node3D
class_name FleetSimulator
## Deterministic 30 Hz fleet world. The scene runs in stock Godot 4.6+ too, and registers its
## SubViewport targets with the FleetBridge engine module when the engine has one.

const SIM_HZ := 30
const STEP := 1.0 / SIM_HZ
const MAX_AGENTS := 24
const IPC_MAX_LINE := 256 * 1024
const DEFAULT_SOCKET := "fleet-sim/sim.sock"
const Paint = preload("res://paint.gd")
const Yard = preload("res://yard.gd")
const Patrol = preload("res://patrol.gd")
const CAR_SPEED := 5.5
const MAX_STEER := 0.53
const WHEELBASE := 1.35
const ROBOT_SPEED := 2.5
const DRONE_SPEED := 4.5

var layout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://yard_layout.json"))
var socket_path := ""
var sensor_socket := ""
var sensor_server: UDSServer
var lidar := preload("res://lidar.gd").new()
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
var world_environment: WorldEnvironment
var sun: DirectionalLight3D
var simulation_seconds := 0.0
var simulation_us: int = 0
var sequence: int = 0
var overlay_count := 0
var gpu_bridge_ready := false
var _materials: Dictionary = {}

func _ready() -> void:
    Engine.physics_ticks_per_second = SIM_HZ
    Engine.max_fps = SIM_HZ
    process_mode = Node.PROCESS_MODE_ALWAYS
    socket_path = _argument("--sim-socket", OS.get_environment("FLEET_SIM_SOCKET"))
    if socket_path.is_empty():
        socket_path = _default_socket_path()
    sensor_socket = _argument("--sensor-socket", OS.get_environment("FLEET_SENSOR_SOCKET"))
    if sensor_socket.is_empty():
        sensor_socket = socket_path.get_base_dir().path_join("sensor.sock")
    bridge_socket = _argument("--bridge-socket", OS.get_environment("FLEET_BRIDGE_SOCKET"))
    if bridge_socket.is_empty():
        bridge_socket = socket_path.get_base_dir().path_join("bridge.sock")
    bridge_backend = _argument("--bridge-backend", "vulkan")
    capture_dir = _argument("--capture-dir", "")
    # The worker and the capture pass both use off-screen targets.
    get_viewport().disable_3d = true
    _build_environment()
    var yard := Yard.new()
    add_child(yard)
    yard.build(layout)
    _build_agents(yard)
    yard.finish()
    # By default, enough to watch every camera at once.
    encoder_pairs = int(_argument("--encoder-pairs", str(agents.filter(func(a): return not a.camera.is_empty()).size())))
    _sync_cameras()
    set_physics_process(false)
    if capture_dir.is_empty():
        call_deferred("_start")
    else:
        # Offline captures never listen on the worker sockets or probe the encoders.
        set_process(false)
        call_deferred("_capture_demo_views")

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
    var material := Paint.solid(color, metallic, roughness)
    material.resource_name = name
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
    sky_material.sky_horizon_color = Color("#e9ceb0")
    sky_material.ground_bottom_color = Color("#111820")
    sky_material.ground_horizon_color = Color("#a7bfdf")
    sky_material.sun_angle_max = 12.0
    sky.sky_material = sky_material
    environment.sky = sky
    environment.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
    environment.ambient_light_energy = 1.12
    environment.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
    environment.tonemap_mode = Environment.TONE_MAPPER_ACES
    environment.tonemap_exposure = 0.80
    environment.fog_enabled = true
    environment.fog_light_color = Color("#adc0cf")
    environment.fog_density = 0.006
    environment.fog_aerial_perspective = 0.55
    world_environment.environment = environment
    add_child(world_environment)

    sun = DirectionalLight3D.new()
    sun.name = "Warm afternoon sun"
    sun.rotation_degrees = Vector3(-33.0, -51.0, 0.0)
    sun.light_color = Color("#ffdeb1")
    sun.light_energy = 1.7
    sun.shadow_enabled = true
    sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS
    sun.directional_shadow_max_distance = 65.0
    sun.directional_shadow_split_1 = 0.24
    sun.shadow_bias = 0.045
    sun.shadow_normal_bias = 0.85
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

# In body space +Z is aft, including after the source models' yaw corrections.
const LIVERIES := {
    "car": ["#ff541e", "#2796fa", "#ffb50a", "#7043f6", "#17ca8d", "#ed335a"],
    "robot": ["#05c5cd", "#ff7620", "#a2cf15", "#ec4696", "#4367ff"],
    "drone": ["#ffca15", "#00d59e", "#fa3535", "#ae64ff", "#0cbaff"]
}

var contact := Paint.contact()
var headlight := Paint.glow(Color("#deffff"), 4.0)
var cargo := Paint.solid(Color("#c39257"))
var rubber := Paint.solid(Color("#142333"))

func _label(parent: Node3D, at: Vector3, size: Vector2, mat: Material, top := false) -> void:
    var quad := QuadMesh.new()
    quad.size = size
    var plate := _mesh_instance(parent, quad, at, mat, "ID")
    if top: plate.rotation.x = -PI / 2
    plate.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

func _dress(chassis: Node3D, visual: Node3D, id: String, kind: String, height: float) -> StandardMaterial3D:
    var number := id.get_slice("-", 1)
    var color := Color(LIVERIES[kind][number.to_int() - 1])
    var enamel := Paint.solid(color, 0.16, 0.34)
    var label := Paint.placard(number, color)
    var rear := Paint.glow(Color("#ff1808"))
    if kind == "drone":
        for mesh in visual.find_children("Body_*", "MeshInstance3D", true, false):
            mesh.material_override = enamel
        _label(chassis, Vector3(0, 0.502, 0.045), Vector2(0.235, 0.28), label, true)
        for side in [-1, 1]:
            _cylinder(chassis, 0.073, 0.065, Vector3(side * 0.642, 0.396, 0.47), rear, "aft navigation")
            _cylinder(chassis, 0.073, 0.065, Vector3(side * 0.642, 0.396, -0.49), headlight, "forward navigation")
        return rear
    var shadow := PlaneMesh.new()
    shadow.size = Vector2(1.72, 2.58) if kind == "car" else Vector2(1.78, 1.95)
    # Follow the body directly to stay level as the chassis leans.
    var patch := _mesh_instance(chassis.get_parent() as Node3D, shadow, Vector3.UP * (0.058 - height), contact, "contact")
    patch.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
    if kind == "car":
        # Replace the source logo texture on the painted surface. Keep glass, wheels and trim.
        var truck := visual.find_child("Cesium_Milk_Truck", true, false) as MeshInstance3D
        if truck: truck.set_surface_override_material(0, enamel)
        _label(chassis, Vector3(0, 0.15, 1.008), Vector2(0.68, 0.45), label)
        _label(chassis, Vector3(0, 0.54, 0.215), Vector2(0.68, 0.81), label, true)
        _box(chassis, Vector3(0.94, 0.16, 0.054), Vector3(0, -0.31, 0.994), rubber, "bumper")
        _box(chassis, Vector3(0.32, 0.055, 0.024), Vector3(0, -0.303, 1.018), headlight, "reflector")
        for side in [-1, 1]:
            _box(chassis, Vector3(0.12, 0.055, 0.04), Vector3(side * 0.329, -0.26, -1.017), headlight, "headlight")
            _box(chassis, Vector3(0.15, 0.07, 0.04), Vector3(side * 0.343, -0.314, 1.018), rear, "tail")
            _box(chassis, Vector3(0.018, 0.104, 1.46), Vector3(side * 0.465, -0.07, 0.205), _pbr("stripe", Color.WHITE), "stripe")
    else:
        for mesh in visual.find_children("*", "MeshInstance3D", true, false):
            match mesh.name:
                "base": mesh.material_override = enamel
                "deck": mesh.material_override = _pbr("deck", Color("#283643"))
                "payload": mesh.material_override = cargo
        _label(chassis, Vector3(0, 0.565, 0.405), Vector2(0.53, 0.355), label)
        _label(chassis, Vector3(0, 0.864, 0), Vector2(0.52, 0.54), label, true)
        _box(chassis, Vector3(1.105, 0.105, 1.507), Vector3(0, -0.295, 0), rubber, "bumper")
        for side in [-1, 1]:
            _box(chassis, Vector3(0.043, 0.56, 0.81), Vector3(side * 0.31, 0.588, 0), enamel, "cargo strap")
            _box(chassis, Vector3(0.78, 0.07, 0.02), Vector3(0, 0.01, side * 0.75), rear if side > 0 else headlight, "LED")
            _box(chassis, Vector3(0.15, 0.07, 1.32), Vector3(side * 0.485, 0.10, 0), enamel, "rail")
    return rear

func _build_agents(yard: Yard) -> void:
    var marked := {}
    for id in layout.agents:
        var spec: Dictionary = layout.agents[id]
        var kind: String = id.get_slice("-", 0)
        var at := _vector(spec.home)
        var patrol := Patrol.new(layout.lanes[spec.lane], at.y)
        if kind != "drone" and not marked.has(spec.lane):
            yard.mark_lane(patrol.path, kind == "car")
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
    var rear := _dress(chassis, visual, id, kind, at.y)
    var light := Paint.glow(Color("#00eaff"), 0.85)
    light.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
    # Keep the pilot light ahead of the number when seen from the chase arm.
    var mount := Vector3(0, 0.73, -0.42)
    if kind == "robot": mount = Vector3(0, 0.98, -0.34)
    if kind == "drone": mount = Vector3(0, 0.63, -0.28)
    var beacon := _cylinder(chassis, 0.15 if kind == "drone" else 0.19, 0.13, mount, light, "pilot")
    beacon.visible = false
    add_child(body)
    var camera := _make_agent_camera(id) if "front" in layout.agents[id].cameras else {}
    var rotor_nodes: Array[Node] = []
    for node in visual.find_children("ROTOR_*", "Node3D", true, false):
        rotor_nodes.append(node)
    var query := PhysicsShapeQueryParameters3D.new()
    query.shape = collision.shape
    query.exclude = [body.get_rid()]
    agents.append({
        "id": id, "kind": kind, "body": body, "home": at, "patrol": patrol,
        "overlay": false, "lidar": false, "last_scan": -2, "phase": 0, "chase": Transform3D.IDENTITY,
        "asset": asset, "visual": visual, "camera": camera, "rotors": rotor_nodes, "collision": collision,
        "chassis": chassis, "rear": rear, "beacon": beacon, "query": query, "arm": Vector3.ZERO,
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
        viewport.positional_shadow_atlas_size = 0
        var camera := Camera3D.new()
        camera.name = "%s %s POV" % [id, rendition]
        camera.fov = 60.0
        camera.near = 0.05
        camera.far = 180.0
        viewport.add_child(camera)
        add_child(viewport)
        result[rendition] = {"viewport": viewport, "camera": camera, "active": false}
    return result

func _listen() -> bool:
    sensor_server = _server(sensor_socket)
    if not sensor_server: return false
    ipc_server = _server(socket_path)
    return ipc_server != null

func _server(path: String) -> UDSServer:
    # Listening replaces any socket at the path. That is right for a crashed simulator's, but
    # never take a live one.
    if _is_listening(path):
        push_error("another simulator owns %s" % path)
        return null
    var server := UDSServer.new()
    var result := server.listen(path)
    if result != OK:
        push_error("could not listen on %s: %s" % [path, error_string(result)])
        return null
    if FileAccess.set_unix_permissions(path, 0x180) != OK: # 0600
        server.stop()
        return null
    return server

## Asks the kernel, since connecting would make a live simulator drop its worker.
func _is_listening(path: String) -> bool:
    var sockets := FileAccess.open("/proc/net/unix", FileAccess.READ)
    while sockets != null and not sockets.eof_reached():
        if sockets.get_line().ends_with(" " + path):
            return true
    return false

func _exit_tree() -> void:
    if sensor_server: sensor_server.stop()
    if ipc_server: ipc_server.stop()

func _open_gpu_bridge() -> bool:
    if Engine.has_singleton("FleetBridge"):
        bridge = Engine.get_singleton("FleetBridge")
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
    if not bridge.call("open", bridge_socket, bridge_backend, encoder_pairs):
        push_error("FleetBridge failed to open")
        return false
    for agent in agents:
        for rendition in agent.camera:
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

func _poll_bridge_demand() -> bool:
    if not gpu_bridge_ready:
        return true
    if not bridge.call("healthy"):
        return _bridge_failed("FleetBridge is unhealthy")
    for agent in agents:
        for rendition in agent.camera:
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
    lidar.poll(sensor_server, agents)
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
    lidar.disconnect_peer(agents)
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
    if message_type == "sensor_demand":
        var agent := _find_agent(str(message.get("agent", "")))
        if not parked and not agent.is_empty():
            for sensor in layout.agents[agent.id].sensors:
                agent[sensor] = message.get(sensor) is bool and message[sensor]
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
    lidar.reset(agents)
    for agent in agents:
        agent.overlay = false
    if parked: return
    parked = true
    set_physics_process(false)
    for agent in agents:
        for rendition in agent.camera:
            (agent["camera"][rendition]["viewport"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_DISABLED
    _send_pose()
    print("Fleet parked")

func _wake_world() -> void:
    if not parked: return
    parked = false
    for agent in agents:
        for rendition in agent.camera:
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
        if agent.camera.is_empty() and not agent.lidar: continue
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
        agent.chase = pose
        for camera in agent.camera.values():
            camera.camera.global_transform = pose

func _physics_process(_delta: float) -> void:
    simulation_seconds += STEP
    simulation_us += 33333
    for agent in agents:
        _step_agent(agent, STEP)
    _sync_cameras()
    lidar.tick(agents, sequence, get_world_3d().direct_space_state, bridge)
    # Stagger the 10 Hz updates and skip optional work if the worker is behind.
    for i in range(sequence % 3, agents.size(), 3):
        if agents[i].overlay and ipc_peer and ipc_outbox.is_empty():
            _send_overlay(agents[i])
    sequence += 1
    _send_pose()

func _xyz(point: Vector3) -> Array:
    return [snappedf(point.x, 0.01), snappedf(point.y, 0.01), snappedf(point.z, 0.01)]

func _send_overlay(agent: Dictionary) -> void:
    var body: CharacterBody3D = agent.body
    var patrol: Patrol = agent.patrol
    var at := body.position
    var yaw := body.rotation.y
    var state := "piloted"
    var path := []
    if not agent.teleop:
        state = "yielding" if patrol.yielding else ("passing" if not patrol.passing.is_empty() else "patrol")
        # Include any passing manoeuvre before rejoining the rounded lane.
        var start := at
        for target in patrol.passing:
            path.append(_xyz(target))
            start = target
        var offset := patrol.path.get_closest_offset(start)
        var spacing := 1.0 if agent.kind == "robot" else 2.0
        for i in 10 - path.size():
            var distance := fposmod(offset + (i + 1) * spacing, patrol.path.get_baked_length())
            path.append(_xyz(patrol.path.sample_baked(distance)))

    # Clockwise from the nose. Sample the centre and both sides of each 30° sector.
    var space := get_world_3d().direct_space_state
    var ray := PhysicsRayQueryParameters3D.create(at, at, 1, [body.get_rid()])
    var proximity := []
    for sector in 12:
        var distance := 12.0
        for sample in range(-1, 2):
            var angle := deg_to_rad(sector * 30 + sample * 10) - yaw
            ray.to = at + Vector3(sin(angle), 0, -cos(angle)) * 12.0
            var hit := space.intersect_ray(ray)
            if not hit.is_empty():
                distance = minf(distance, at.distance_to(hit.position))
        proximity.append(snappedf(distance, 0.01))
    overlay_count += 1
    _send_json({"type": "overlay", "version": 1, "agent": agent.id, "timestamp_us": bridge.call("monotonic_time_us"),
        "origin": _xyz(at), "yaw": yaw, "state": state, "path": path, "proximity": proximity})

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
        var slowing: bool = not agent.teleop and speed < agent.speed - 0.05
        var energy := 8.0 if slowing else 2.0 + 6.0 * brake
        if agent.rear.emission_energy_multiplier != energy:
            agent.rear.emission_energy_multiplier = energy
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
        output_agents.append({"cameras": layout.agents[agent.id].cameras, "sensors": layout.agents[agent.id].sensors, "id": agent["id"], "kind": agent["kind"], "x": body.position.x, "y": body.position.y, "z": body.position.z, "yaw": rotation.y, "pitch": rotation.x, "roll": rotation.z, "speed": body.velocity.length() if agent["kind"] == "drone" else horizontal_speed, "cmd_seq": agent["cmd_seq"]})
    _send_json({"type": "pose", "seq": sequence, "timestamp_us": simulation_us, "parked": parked, "agents": output_agents})

func _capture_demo_views() -> void:
    if DisplayServer.get_name() == "headless":
        push_error("Fleet captures need a rendering device")
        get_tree().quit(1)
        return
    # Wait for physics to register every solid before evaluating the chase arms.
    await get_tree().physics_frame
    _sync_cameras()
    DirAccess.make_dir_recursive_absolute(capture_dir)
    var view := SubViewport.new()
    view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
    add_child(view)
    var camera := Camera3D.new()
    view.add_child(camera)
    camera.fov = 60
    camera.far = 180
    for kind in ["car", "robot", "drone"]:
        camera.transform = _find_agent(kind + "-01").camera.hd.camera.transform
        if not await _capture_pair(view, kind + "_pov"): return
    var robot: Node3D = _find_agent("robot-01").body
    camera.position = robot.position + robot.basis.x * 4.2 + Vector3.UP * 1.6
    camera.look_at(robot.position + Vector3.UP * 0.45)
    if not await _capture_pair(view, "robot_side"): return
    camera.position = Vector3(0, 34, 42)
    camera.look_at(Vector3(0, 1.5, 0))
    if not await _capture_pair(view, "yard_overview"): return
    _prepare_aerial(camera, view)
    var image := await _pixels(view)
    # Leave the render callback before running the external image encoder.
    await get_tree().process_frame
    if image == null or not _save_aerial(image):
        get_tree().quit(1)
        return
    print("Fleet screenshots written to %s" % capture_dir)
    get_tree().quit()

func _capture_pair(view: SubViewport, stem: String) -> bool:
    for sd in [false, true]:
        view.size = Vector2i(426, 240) if sd else Vector2i(1280, 720)
        var image := await _pixels(view)
        var path := capture_dir.path_join(stem + ("_sd.png" if sd else ".png"))
        if image == null or image.save_png(path) != OK:
            push_error("Could not save " + path)
            get_tree().quit(1)
            return false
    return true

func _pixels(view: SubViewport) -> Image:
    await RenderingServer.frame_post_draw
    var texture := view.get_texture()
    if texture == null: return null
    return texture.get_image()

func _prepare_aerial(camera: Camera3D, view: SubViewport) -> void:
    # Every visual (including the beacon and ground shadow) descends from its body.
    for agent in agents:
        agent.body.hide()
    var b: Dictionary = layout.bounds
    var span := Vector2(b.maxX - b.minX, b.maxZ - b.minZ)
    view.size = Vector2i(span * 12)
    camera.projection = Camera3D.PROJECTION_ORTHOGONAL
    camera.size = span.y
    camera.far = b.ceiling + 30
    camera.position = Vector3(b.minX + span.x / 2, b.ceiling + 20, b.minZ + span.y / 2)
    camera.rotation = Vector3(-PI / 2, 0, 0)
    sun.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
    sun.directional_shadow_max_distance = 100.0
    world_environment.environment.fog_enabled = false

func _save_aerial(image: Image) -> bool:
    var png := capture_dir.path_join("yard_aerial.png")
    var webp := capture_dir.path_join("yard_aerial.webp")
    # The minimal release template has no WebP module. cwebp is only needed for captures.
    if image.save_png(png) != OK or OS.execute("cwebp", ["-quiet", "-q", "84", png, "-o", webp]) != 0:
        push_error("Aerial export failed. Check the output directory and cwebp on PATH.")
        return false
    var file := FileAccess.open(capture_dir.path_join("yard_aerial.json"), FileAccess.WRITE)
    if not file: return false
    var b: Dictionary = layout.bounds
    file.store_line(JSON.stringify({"minX": b.minX, "maxX": b.maxX, "minZ": b.minZ, "maxZ": b.maxZ}, "\t"))
    return file.get_error() == OK

func run_sanity_checks() -> Dictionary:
    var result := {"agents": agents.size(), "cars": 0, "robots": 0, "drones": 0, "physics_hz": Engine.physics_ticks_per_second, "passed": true}
    for agent in agents:
        result[agent["kind"] + "s"] += 1
    result["passed"] = agents.size() >= 16 and result["cars"] >= 1 and result["robots"] >= 1 and result["drones"] >= 1 and Engine.physics_ticks_per_second == SIM_HZ
    return result
