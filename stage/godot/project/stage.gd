extends Node3D

## Stock, headless Stage exporter. Only socket processing runs while parked.
const HZ := 30
const MAX_ASSET := 24 * 1024 * 1024
const START := Vector3(-2, 0.25, 1.7)
const STEEL := Color("283649")
const AMBER := Color("ffb135")
const TEAL := Color("1ad2bd")

var socket := StreamPeerTCP.new()
var connected := false
var pending := PackedByteArray()
var actors: Array[Node3D] = []
var entities: Array[Dictionary] = []
var cameras: Array[Camera3D] = []
var screen_id: int
var rover: CharacterBody3D
var pilot := false
var drive := Vector2.ZERO
var simulation_time := 0.0
var wake := false
var sample_start := 0
var samples := 0
var video_broadcast := ""
var environment_spz := ""

func _ready() -> void:
	Engine.physics_ticks_per_second = HZ
	set_physics_process(false)
	var port := 4777
	var args := OS.get_cmdline_user_args()
	while not args.is_empty():
		var option := args[0].split("=", true, 1)
		args = args.slice(1)
		if option.size() == 1:
			if args.is_empty():
				_fail("Missing value for " + option[0])
				return
			option.append(args[0])
			args = args.slice(1)
		match option[0]:
			"--engine-port": port = int(option[1])
			"--video-broadcast": video_broadcast = option[1]
			"--environment-spz": environment_spz = option[1]
			_:
				_fail("Unknown argument " + option[0])
				return
	if not video_broadcast.is_empty() and not video_broadcast.ends_with(".hang"):
		_fail("Expected a .hang broadcast path")
		return
	_build_yard()
	if socket.connect_to_host("127.0.0.1", port) != OK:
		_fail("Cannot connect to the Stage publisher")

func _fail(message: String) -> void:
	push_error(message)
	set_physics_process(false)
	set_process(false)
	get_tree().quit(1)

func _send(message: Dictionary) -> bool:
	if socket.put_data((JSON.stringify(message, "", false, true) + "\n").to_utf8_buffer()) != OK:
		_fail("Stage socket write failed")
		return false
	return true

func _process(_delta: float) -> void:
	socket.poll()
	match socket.get_status():
		StreamPeerTCP.STATUS_CONNECTING: return
		StreamPeerTCP.STATUS_CONNECTED:
			if not connected:
				connected = true
				socket.set_no_delay(true)
				if not _export_scene():
					_fail("Could not register the complete stage")
					return
		_:
			_fail("Stage publisher unavailable or disconnected")
			return
	while socket.get_available_bytes() > 0:
		var part := socket.get_partial_data(socket.get_available_bytes())
		if part[0] != OK:
			_fail("Stage socket read failed")
			return
		pending.append_array(part[1])
		var end := pending.find(10)
		while end >= 0:
			var message = JSON.parse_string(pending.slice(0, end).get_string_from_utf8())
			pending = pending.slice(end + 1)
			if not message is Dictionary:
				_fail("Invalid publisher message")
				return
			_handle(message)
			end = pending.find(10)
		if pending.size() > 4096:
			_fail("Oversized publisher message")
			return

func _handle(message: Dictionary) -> void:
	match message.type:
		"Demand":
			wake = message.active
			samples = 0
			sample_start = Time.get_ticks_usec()
			set_physics_process(message.active)
			print("Stage active" if message.active else "Stage parked")
		"release":
			pilot = false
			drive = Vector2.ZERO
		"teleopCommand":
			if message.agentId != "rover":
				_fail("Unexpected control target")
				return
			# Rust owns the stop latch. Hold still until a fresh, accepted drive.
			pilot = true
			drive = Vector2.ZERO
			match message.kind:
				"drive": drive = Vector2(message.values.linear, message.values.angular)
				"respawn": rover.transform = Transform3D(Basis.IDENTITY, START)
				"estop", "reset_estop": pass
				_: _fail("Unexpected rover command")
		_: _fail("Unknown publisher message")

func _actor(label: String, kind: String, at: Vector3) -> PhysicsBody3D:
	var body: PhysicsBody3D = StaticBody3D.new() if kind in ["static", "screen"] else CharacterBody3D.new()
	body.name = label
	add_child(body)
	body.position = at
	actors.append(body)
	entities.append({"id": actors.size(), "name": label, "kind": kind,
		"assetId": label.to_lower(), "initialTransform": _pose(body)})
	return body

func _box(body: Node3D, size: Vector3, at: Vector3, color: Color) -> void:
	var mesh := MeshInstance3D.new()
	var box := BoxMesh.new()
	box.size = size
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	box.material = material
	mesh.mesh = box
	mesh.position = at
	body.add_child(mesh, true)

func _vehicle(label: String, at: Vector3, color: Color, kind := "dynamic") -> CharacterBody3D:
	var body := _actor(label, kind, at) as CharacterBody3D
	_box(body, Vector3(0.74, 0.31, 0.92), Vector3.ZERO, color)
	_box(body, Vector3(0.65, 0.09, 0.79), Vector3(0, 0.18, 0), STEEL)
	_box(body, Vector3(0.48, 0.06, 0.04), Vector3(0, 0.05, -0.46), Color.WHITE)
	for x in [-0.37, 0.37]:
		for z in [-0.28, 0.28]:
			_box(body, Vector3(0.12, 0.25, 0.26), Vector3(x, -0.125, z), STEEL)
	if kind == "dynamic":
		_box(body, Vector3(0.46, 0.38, 0.52), Vector3(0, 0.41, 0), Color("cb9354"))
		_box(body, Vector3(0.08, 0.39, 0.53), Vector3(0, 0.41, 0), Color("ffe3ae"))
	else:
		_box(body, Vector3(0.11, 0.25, 0.11), Vector3(0, 0.32, 0), STEEL)
		_box(body, Vector3(0.35, 0.14, 0.18), Vector3(0, 0.49, 0), color)
		_box(body, Vector3(0.26, 0.08, 0.04), Vector3(0, 0.49, -0.09), STEEL)
	return body

func _build_yard() -> void:
	var yard := _actor("Depot", "static", Vector3.ZERO)
	_box(yard, Vector3(12, 0.1, 10), Vector3(0, -0.05, 0), Color("506076"))
	for x in [-5.0, 5.0]:
		for z in [-3.8, -2.1, -0.4, 1.3]:
			for side in [-0.65, 0.65]:
				_box(yard, Vector3(0.1, 2.3, 0.1), Vector3(x, 1.15, z + side), STEEL)
			for y in [0.12, 1.11, 2.1]:
				_box(yard, Vector3(1.35, 0.08, 1.5), Vector3(x, y, z), AMBER)
				if y < 2:
					_box(yard, Vector3(0.96, 0.71, 1.04), Vector3(x, y + 0.4, z), Color("bd8758"))
		for z in range(-4, 5):
			_box(yard, Vector3(0.06, 0.01, 0.64), Vector3(x * 0.8, 0, z), AMBER)
	for z in [-2.85, -1.15]:
		_box(yard, Vector3(7.9, 0.01, 0.05), Vector3(0, 0, z), Color.WHITE)
	_box(yard, Vector3(4, 2.4, 0.2), Vector3(0, 1.7, -4.6), STEEL)
	var screen := _actor("Screen", "screen", Vector3(0, 1.7, -4.46))
	screen_id = entities.back().id
	_box(screen, Vector3(3.84, 2.16, 0.04), Vector3.ZERO, Color("126172"))
	_vehicle("Courier", Vector3(-1, 0.25, -2), AMBER)
	_vehicle("Carrier", Vector3(3, 0.25, 1.5), Color("f16c63"))
	rover = _vehicle("Rover", START, TEAL, "robot")
	entities.back()["controllable"] = {"agentId": "rover", "kind": "drive"}
	for label in ["Director", "Follow"]:
		var camera := Camera3D.new()
		camera.name = label
		camera.fov = 60
		camera.near = 0.125
		camera.far = 100
		add_child(camera)
		cameras.append(camera)
	cameras[0].position = Vector3(0, 8, 8.5)
	cameras[0].look_at(Vector3(0, 0, -0.4))
	_follow()

func _register(id: String, kind: String, bytes: PackedByteArray) -> bool:
	if bytes.is_empty() or bytes.size() > MAX_ASSET:
		push_error("Invalid size for " + id)
		return false
	return _send({"type": "registerAsset", "assetId": id, "kind": kind,
		"lod": "fine", "bytes": Marshalls.raw_to_base64(bytes)})

func _export_scene() -> bool:
	for i in actors.size():
		var actor := actors[i]
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		# Keep the GLB in local space. The manifest and state own placement.
		var placement := actor.transform
		actor.transform = Transform3D.IDENTITY
		var result := document.append_from_scene(actor, state)
		actor.transform = placement
		if result != OK:
			push_error("GLTFDocument failed for %s: %s" % [actor.name, result])
			return false
		if not _register(entities[i].assetId, "glb", document.generate_buffer(state)):
			return false
	var environment := {"skyColor": [0.04, 0.07, 0.11], "ambientIntensity": 1.2,
		"directionalLight": {"direction": [-0.4, -1, -0.3], "color": [1, 0.96, 0.9], "intensity": 2.0}}
	if not environment_spz.is_empty():
		var file := FileAccess.open(environment_spz, FileAccess.READ)
		if file == null or file.get_length() > MAX_ASSET:
			push_error("Invalid SPZ file " + environment_spz)
			return false
		var bytes := file.get_buffer(file.get_length())
		if bytes.size() != file.get_length() or not _register("environment", "spz", bytes):
			return false
		environment["splatAssetId"] = "environment"
	var videos := []
	if not video_broadcast.is_empty():
		videos.append({"id": "screen", "targetEntityId": screen_id,
			"broadcast": video_broadcast, "aspect": 16.0 / 9.0})
	var views := []
	for camera in cameras:
		var view := _projection(camera)
		view.merge({"label": camera.name, "id": camera.name.to_lower()})
		views.append(view)
	return _send({"type": "setManifest", "manifest": {
		"version": 1, "targetHz": HZ, "bounds": {"min": [-6, -0.1, -5], "max": [6, 9, 9]},
		"cameraPolicy": {"defaultCamera": "director", "allowFreeCam": true},
		"environment": environment, "entities": entities, "cameras": views, "videoTextures": videos}})

func _projection(camera: Camera3D) -> Dictionary:
	return {"fovDeg": camera.fov, "near": camera.near, "far": camera.far}

func _pose(node: Node3D) -> Dictionary:
	var p := node.global_position
	var q := node.global_transform.basis.get_rotation_quaternion()
	return {"pos": [p.x, p.y, p.z], "quat": [q.x, q.y, q.z, q.w], "uniformScale": 1}

func _follow() -> void:
	cameras[1].position = rover.to_global(Vector3(0, 1.65, 2.6))
	cameras[1].look_at(rover.global_position)

func _physics_process(delta: float) -> void:
	simulation_time += delta
	$Courier.position.x = 2.9 * sin(simulation_time * 0.6)
	$Carrier.position.z = 1.25 + 1.35 * cos(simulation_time * 0.8)
	if pilot:
		rover.rotate_y(drive.y * delta)
		if samples == 0:
			rover.basis = rover.basis.orthonormalized()
		rover.translate(Vector3(0, 0, -drive.x * delta))
		rover.position = rover.position.clamp(Vector3(-3.5, 0.25, -3.7), Vector3(3.5, 0.25, 4.2))
	else:
		var target := START + Vector3(sin(simulation_time * 0.7), 0, 0)
		rover.position = rover.position.move_toward(target, delta)
		rover.rotation.y = rotate_toward(rover.rotation.y, 0, delta)
	_follow()
	var poses := []
	for i in actors.size():
		if actors[i] is CharacterBody3D:
			var pose := _pose(actors[i])
			pose.merge({"entityId": entities[i].id, "flags": 1})
			poses.append(pose)
	var views := []
	for i in cameras.size():
		var view := _pose(cameras[i])
		view.erase("uniformScale")
		view.merge(_projection(cameras[i]))
		view.merge({"cameraIndex": i, "flags": int(i == 0)})
		views.append(view)
	var now := Time.get_ticks_usec()
	_send({"type": "poseFrame", "timestampUs": now, "keyframe": wake,
		"entities": poses, "cameras": views})
	wake = false
	samples += 1
	if samples >= HZ and now > sample_start:
		# Match the contract fixture's 1080p30 video estimate. Only tickHz is measured.
		_send({"type": "telemetry", "tickHz": samples * 1e6 / (now - sample_start),
			"equivalentVideoKbps": 6000})
		samples = 0
		sample_start = now
