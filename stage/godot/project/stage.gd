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
var demanded := true
var accumulator := 0.0
var timestamp_us := 0
var robots: Array[Node3D] = []
var cameras: Array[Camera3D] = []
var assets: Dictionary = {}
var rover_estopped := false
var teleop: Dictionary = {}

func _ready() -> void:
	_build_yard()
	_connect_engine()
	_publish_assets()
	_send_manifest()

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
		if arg.begins_with("--engine-socket="):
			var address := arg.trim_prefix("--engine-socket=").split(":")
			if address.size() == 2:
				host = address[0]
				port = int(address[1])
	var result := socket.connect_to_host(host, port)
	if result != OK:
		push_error("unable to connect to moq-stage-godot: %s:%s" % [host, port])
		return
	connected = true

func _send(message: Dictionary) -> void:
	if not connected:
		return
	var line := JSON.stringify(message) + "\n"
	socket.put_data(line.to_utf8_buffer())

func _read_engine() -> void:
	if not connected:
		return
	socket.poll()
	while socket.get_available_bytes() > 0:
		var line := socket.get_utf8_string(socket.get_available_bytes()).strip_edges()
		for encoded in line.split("\n"):
			if encoded.is_empty():
				continue
			var parsed = JSON.parse_string(encoded)
			if parsed is Dictionary and parsed.get("type", "") == "Demand":
				demanded = bool(parsed.get("active", false))
			elif parsed is Dictionary and parsed.get("type", "") == "TeleopCommand":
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
	add_child(director)
	director.current = true
	cameras.append(director)
	var follow := Camera3D.new()
	follow.name = "Follow"
	follow.position = Vector3(-2, 2, 3)
	follow.rotation_degrees = Vector3(-15, -30, 0)
	follow.fov = 60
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
	box.material = material
	body.add_child(mesh)
	add_child(body)
	return body

func _publish_assets() -> void:
	# GLTFDocument is Godot's built-in exporter. Each actor is self-contained and gets a digest
	# track. The procedural scene has no third-party binary assets to attribute.
	for node in robots:
		var path := "user://%s.glb" % node.name.to_lower()
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		var error := document.append_from_scene(node, state)
		if error != OK:
			continue
		error = document.write_to_filesystem(state, path)
		if error != OK:
			continue
		var file := FileAccess.open(path, FileAccess.READ)
		if file == null:
			continue
		var bytes := file.get_buffer(file.get_length())
		if bytes.size() <= 0 or bytes.size() > MAX_ASSET_BYTES:
			continue
		assets[node.name.to_lower()] = {"kind": "glb", "lod": "fine", "bytes": bytes}
		_send({"type":"registerAsset", "assetId":node.name.to_lower(), "kind":"glb", "lod":"fine", "bytes":Marshalls.raw_to_base64(bytes)})

func _send_manifest() -> void:
	var entity_list := [
		{"id":1,"name":"Bench","kind":"static","assetId":"bench","initialTransform":_transform(Vector3(1,0.25,0))},
		{"id":2,"name":"BotA","kind":"dynamic","initialTransform":_transform(Vector3(-1,0.4,-1))},
		{"id":3,"name":"Arm","kind":"robot","initialTransform":_transform(Vector3(0.25,0.6,0)),"controllable":{"agentId":"arm","kind":"ik_target","bounds":{"min":[0,0.5,-1],"max":[2,2,1]}}},
		{"id":4,"name":"Rover","kind":"robot","initialTransform":_transform(Vector3(-2,0.35,1)),"controllable":{"agentId":"rover","kind":"drive"}},
	]
	_send({"type":"setManifest","manifest":{"version":1,"revision":1,"bounds":{"min":[-5,0,-5],"max":[5,5,5]},"targetHz":TARGET_HZ,"cameraPolicy":{"defaultCamera":"director","allowFreeCam":true},"assets":{},"environment":{"skyColor":[0.04,0.07,0.11],"ambientIntensity":0.5},"entities":entity_list,"cameras":[{"id":"director","label":"Director","fovDeg":60,"near":0.125,"far":100},{"id":"follow","label":"Follow","fovDeg":60,"near":0.125,"far":100}],"videoTextures":[]}})

func _transform(at: Vector3) -> Dictionary:
	return {"pos":[at.x,at.y,at.z],"quat":[0,0,0,1],"uniformScale":1}

func _simulate(delta: float) -> void:
	var t := float(Time.get_ticks_msec()) / 1000.0
	if not rover_estopped:
		robots[1].position.x = -2.0 + sin(t * 0.7) * 0.5
	robots[0].rotation.y = sin(t * 0.5) * 0.4

func _pose(node: Node3D) -> Dictionary:
	var q := node.global_transform.basis.get_rotation_quaternion()
	return {"pos":[node.global_position.x,node.global_position.y,node.global_position.z],"quat":[q.x,q.y,q.z,q.w],"uniformScale":node.scale.x,"flags":1}

func _publish_pose(keyframe: bool) -> void:
	timestamp_us = Time.get_ticks_usec()
	_send({"type":"poseFrame","timestampUs":timestamp_us,"keyframe":keyframe,"entities":[{"entityId":2,"pos":_pose(get_node("BotA")).pos,"quat":_pose(get_node("BotA")).quat,"uniformScale":1,"flags":1},{"entityId":3,"pos":_pose(robots[0]).pos,"quat":_pose(robots[0]).quat,"uniformScale":1,"flags":1},{"entityId":4,"pos":_pose(robots[1]).pos,"quat":_pose(robots[1]).quat,"uniformScale":1,"flags":1}],"cameras":[{"cameraIndex":0,"flags":1,"pos":_pose(cameras[0]).pos,"quat":_pose(cameras[0]).quat,"fovDeg":cameras[0].fov,"near":cameras[0].near,"far":cameras[0].far},{"cameraIndex":1,"flags":0,"pos":_pose(cameras[1]).pos,"quat":_pose(cameras[1]).quat,"fovDeg":cameras[1].fov,"near":cameras[1].near,"far":cameras[1].far}]})

func _apply_teleop(command: Dictionary) -> void:
	var kind := String(command.get("kind", ""))
	if kind == "estop":
		rover_estopped = true
	elif kind == "reset_estop" or kind == "respawn":
		rover_estopped = false
	elif kind == "drive" and not rover_estopped:
		teleop = command.get("values", {})
