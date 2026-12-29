extends Node3D

## A stock Godot 4 headless Stage v1 exporter.
##
## The exporter deliberately uses only scene-tree and GLTFDocument APIs. It can run with
## `--headless` on a CPU and emits world-space poses over the documented newline JSON socket.

const TARGET_HZ := 30.0
const SOCKET_HOST := "127.0.0.1"
const SOCKET_PORT := 4777
const MAX_ASSET_BYTES := 24 * 1024 * 1024

var socket := StreamPeerTCP.new()
var connected := false
var demanded := false
var receive_buffer := ""
var accumulator := 0.0
var timestamp_us := 0
var robots: Array[Node3D] = []
var cameras: Array[Camera3D] = []
var assets: Dictionary = {}
var rover_estopped := false
var teleop: Dictionary = {}
var arm_estopped := false
var pilot_drive := Vector2.ZERO
var video_broadcast := ""
var environment_spz := ""

func _ready() -> void:
	_build_yard()
	_connect_engine()

func _process(delta: float) -> void:
	_read_engine()
	if not connected or not demanded:
		return
	accumulator += delta
	while accumulator >= 1.0 / TARGET_HZ:
		accumulator -= 1.0 / TARGET_HZ
		_simulate(1.0 / TARGET_HZ)
		_publish_pose(false)

func _connect_engine() -> void:
	var host := SOCKET_HOST
	var port := SOCKET_PORT
	for arg in OS.get_cmdline_args():
		if arg.begins_with("--video-broadcast="):
			video_broadcast = arg.trim_prefix("--video-broadcast=")
		elif arg.begins_with("--environment-spz="):
			environment_spz = arg.trim_prefix("--environment-spz=")
		if arg.begins_with("--engine-socket="):
			var address := arg.trim_prefix("--engine-socket=").split(":")
			if address.size() == 2:
				host = address[0]
				port = int(address[1])
	var result := socket.connect_to_host(host, port)
	if result != OK:
		push_error("unable to connect to moq-stage-godot: %s:%s" % [host, port])
		return
	# `connect_to_host` is asynchronous. Assets and the manifest are sent only after polling
	# reaches STATUS_CONNECTED, so startup cannot race the Rust listener.
	connected = false

func _send(message: Dictionary) -> void:
	if not connected:
		return
	var line := JSON.stringify(message) + "\n"
	socket.put_data(line.to_utf8_buffer())

func _read_engine() -> void:
	socket.poll()
	var status := socket.get_status()
	if status == StreamPeerTCP.STATUS_CONNECTED and not connected:
		connected = true
		_publish_assets()
		_send_manifest()
	elif status == StreamPeerTCP.STATUS_ERROR or status == StreamPeerTCP.STATUS_NONE:
		if connected:
			push_error("moq-stage-godot disconnected")
			get_tree().quit(1)
		return
	if not connected:
		return
	while socket.get_available_bytes() > 0:
		receive_buffer += socket.get_utf8_string(socket.get_available_bytes())
		while receive_buffer.contains("\n"):
			var split := receive_buffer.find("\n")
			var encoded := receive_buffer.left(split).strip_edges()
			receive_buffer = receive_buffer.substr(split + 1)
			if encoded.is_empty():
				continue
			var parsed = JSON.parse_string(encoded)
			if parsed is Dictionary and parsed.get("type", "") == "Demand":
				demanded = bool(parsed.get("active", false))
			elif parsed is Dictionary and parsed.get("type", "") == "teleopCommand":
				_apply_teleop(parsed)

func _build_yard() -> void:
	var ground := _box("Ground", Vector3(10, 0.1, 10), Vector3(0, -0.1, 0), Color(0.14, 0.18, 0.2))
	var bench := _box("Bench", Vector3(1.5, 0.5, 0.7), Vector3(1, 0.25, 0), Color(0.45, 0.3, 0.15))
	var rover := _box("Rover", Vector3(0.8, 0.35, 0.6), Vector3(-2, 0.35, 1), Color(0.1, 0.55, 0.8))
	var arm := _box("Arm", Vector3(0.35, 1.2, 0.35), Vector3(0.25, 0.6, 0), Color(0.85, 0.65, 0.1))
	robots = [arm, rover]
	_box("BotA", Vector3(0.45, 0.4, 0.45), Vector3(-1, 0.4, -1), Color(0.2, 0.75, 0.35))
	_box("BotB", Vector3(0.45, 0.4, 0.45), Vector3(1.5, 0.4, -1.5), Color(0.75, 0.25, 0.3))
	var director := Camera3D.new()
	director.name = "Director"
	director.position = Vector3(0, 4, 6)
	director.rotation_degrees = Vector3(-25, 0, 0)
	director.fov = 60
	director.near = 0.125
	director.far = 100
	add_child(director)
	director.current = true
	cameras.append(director)
	var follow := Camera3D.new()
	follow.name = "Follow"
	follow.position = Vector3(-2, 2, 3)
	follow.rotation_degrees = Vector3(-15, -30, 0)
	follow.fov = 60
	follow.near = 0.125
	follow.far = 100
	add_child(follow)
	cameras.append(follow)

func _box(name: String, size: Vector3, at: Vector3, color: Color) -> Node3D:
	var body := Node3D.new()
	body.name = name
	body.position = at
	var mesh := MeshInstance3D.new()
	var box := BoxMesh.new()
	box.size = size
	mesh.mesh = box
	var material := StandardMaterial3D.new()
	material.albedo_color = color
	mesh.material_override = material
	body.add_child(mesh)
	add_child(body)
	return body

func _publish_assets() -> void:
	# GLTFDocument is Godot's built-in exporter. Each actor is self-contained and gets a digest
	# track. The procedural scene has no third-party binary assets to attribute.
	for node in [get_node("Ground"), get_node("Bench"), get_node("BotA"), get_node("BotB"), robots[0], robots[1]]:
		var path := "user://%s.glb" % node.name.to_lower()
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		var error := document.append_from_scene(node, state)
		if error != OK:
			push_error("GLTFDocument export failed for %s: %s" % [node.name, error])
			get_tree().quit(1)
			return
		error = document.write_to_filesystem(state, path)
		if error != OK:
			push_error("GLB write failed for %s: %s" % [node.name, error])
			get_tree().quit(1)
			return
		var file := FileAccess.open(path, FileAccess.READ)
		if file == null:
			push_error("unable to read GLB for %s" % node.name)
			get_tree().quit(1)
			return
		var bytes := file.get_buffer(file.get_length())
		if bytes.size() <= 0 or bytes.size() > MAX_ASSET_BYTES:
			push_error("GLB has an invalid size for %s" % node.name)
			get_tree().quit(1)
			return
		assets[node.name.to_lower()] = {"kind": "glb", "lod": "fine", "bytes": bytes}
		_send({"type":"registerAsset", "assetId":node.name.to_lower(), "kind":"glb", "lod":"fine", "bytes":Marshalls.raw_to_base64(bytes)})
	if not environment_spz.is_empty():
		var file := FileAccess.open(environment_spz, FileAccess.READ)
		if file == null or file.get_length() > MAX_ASSET_BYTES:
			push_error("invalid SPZ environment: %s" % environment_spz)
			get_tree().quit(1)
			return
		var bytes := file.get_buffer(file.get_length())
		_send({"type":"registerAsset", "assetId":"environment", "kind":"spz", "lod":"fine", "bytes":Marshalls.raw_to_base64(bytes)})

func _send_manifest() -> void:
	var environment := {"skyColor":[0.04,0.07,0.11],"ambientIntensity":0.5}
	if not environment_spz.is_empty(): environment["splatAssetId"] = "environment"
	var videos := []
	if not video_broadcast.is_empty(): videos.append({"id":"screen","targetEntityId":1,"broadcast":video_broadcast,"aspect":1.7777778})
	var entity_list := [
		{"id":1,"name":"Bench","kind":"static","assetId":"bench","initialTransform":_transform(Vector3(1,0.25,0))},
		{"id":2,"name":"BotA","kind":"dynamic","assetId":"bota","initialTransform":_transform(Vector3(-1,0.4,-1))},
		{"id":3,"name":"Arm","kind":"robot","assetId":"arm","initialTransform":_transform(Vector3(0.25,0.6,0)),"controllable":{"agentId":"arm","kind":"ik_target","bounds":{"min":[0,0.5,-1],"max":[2,2,1]}}},
		{"id":4,"name":"Rover","kind":"robot","assetId":"rover","initialTransform":_transform(Vector3(-2,0.35,1)),"controllable":{"agentId":"rover","kind":"drive"}},
	]
	_send({"type":"setManifest","manifest":{"version":1,"revision":1,"bounds":{"min":[-5,0,-5],"max":[5,5,5]},"targetHz":TARGET_HZ,"cameraPolicy":{"defaultCamera":"director","allowFreeCam":true},"assets":{},"environment":environment,"entities":entity_list,"cameras":[{"id":"director","label":"Director","fovDeg":60,"near":0.125,"far":100},{"id":"follow","label":"Follow","fovDeg":60,"near":0.125,"far":100}],"videoTextures":videos}})

func _transform(at: Vector3) -> Dictionary:
	return {"pos":[at.x,at.y,at.z],"quat":[0,0,0,1],"uniformScale":1}

func _simulate(delta: float) -> void:
	var t := float(Time.get_ticks_msec()) / 1000.0
	if not rover_estopped:
		if pilot_drive != Vector2.ZERO:
			robots[1].rotate_y(pilot_drive.y * delta)
			robots[1].translate(Vector3(0, 0, -pilot_drive.x * delta))
		else:
			robots[1].position.x = -2.0 + sin(t * 0.7) * 0.5
	if not arm_estopped:
		robots[0].rotation.y = sin(t * 0.5) * 0.4
	get_node("BotA").position.x = -1.0 + sin(t * 0.6)
	get_node("BotB").position.z = -1.5 + cos(t * 0.6)
	cameras[1].global_position = robots[1].global_position + Vector3(0, 1.5, 2.5)
	cameras[1].look_at(robots[1].global_position, Vector3.UP)

func _pose(node: Node3D) -> Dictionary:
	var q := node.global_transform.basis.get_rotation_quaternion()
	return {"pos":[node.global_position.x,node.global_position.y,node.global_position.z],"quat":[q.x,q.y,q.z,q.w],"uniformScale":node.scale.x,"flags":1}

func _publish_pose(keyframe: bool) -> void:
	timestamp_us = Time.get_ticks_usec()
	_send({"type":"poseFrame","timestampUs":timestamp_us,"keyframe":keyframe,"entities":[{"entityId":2,"pos":_pose(get_node("BotA")).pos,"quat":_pose(get_node("BotA")).quat,"uniformScale":1,"flags":1},{"entityId":3,"pos":_pose(robots[0]).pos,"quat":_pose(robots[0]).quat,"uniformScale":1,"flags":1},{"entityId":4,"pos":_pose(robots[1]).pos,"quat":_pose(robots[1]).quat,"uniformScale":1,"flags":1}],"cameras":[{"cameraIndex":0,"flags":1,"pos":_pose(cameras[0]).pos,"quat":_pose(cameras[0]).quat,"fovDeg":cameras[0].fov,"near":cameras[0].near,"far":cameras[0].far},{"cameraIndex":1,"flags":0,"pos":_pose(cameras[1]).pos,"quat":_pose(cameras[1]).quat,"fovDeg":cameras[1].fov,"near":cameras[1].near,"far":cameras[1].far}]})

func _apply_teleop(command: Dictionary) -> void:
	var kind := String(command.get("kind", ""))
	var agent := String(command.get("agentId", ""))
	if agent == "arm":
		if kind == "estop": arm_estopped = true
		elif kind == "reset_estop" or kind == "respawn": arm_estopped = false
		elif kind == "ik_target" and not arm_estopped:
			var values: Dictionary = command.get("values", {})
			robots[0].position = Vector3(clamp(float(values.get("x", 0)), 0, 2), clamp(float(values.get("y", 0.5)), 0.5, 2), clamp(float(values.get("z", 0)), -1, 1))
		return
	if agent != "rover": return
	if kind == "estop":
		rover_estopped = true
		pilot_drive = Vector2.ZERO
	elif kind == "reset_estop" or kind == "respawn":
		rover_estopped = false
		pilot_drive = Vector2.ZERO
		if kind == "respawn":
			robots[1].position = Vector3(-2, 0.35, 1)
			robots[1].rotation = Vector3.ZERO
	elif kind == "drive" and not rover_estopped:
		teleop = command.get("values", {})
		pilot_drive = Vector2(float(teleop.get("linear", 0)), float(teleop.get("angular", 0)))
