extends SceneTree
## Headless scene, autonomy and IPC smoke test. It does not need a display or a GPU.

const STEP := 1.0 / 30.0
var failures := 0

## Release templates compile assert() out, so count failures instead.
func check(passed: bool, message: String) -> void:
    if not passed:
        failures += 1
        printerr("FAILED: " + message)

func _init() -> void:
    var simulator := preload("res://fleet_simulator.gd").new()
    root.add_child(simulator)
    for _frame in 60:
        if simulator.ipc_server == null:
            await process_frame
    check(simulator.ipc_server != null, "the simulator never listened")
    var report: Dictionary = simulator.run_sanity_checks()
    check(report["passed"], "fleet composition failed: %s" % report)
    check(report["agents"] >= 16, "expected at least 16 agents")
    for agent in simulator.agents:
        check(FileAccess.file_exists(agent["asset"]), "%s is missing" % agent["asset"])
        if agent["kind"] == "drone":
            check(agent["rotors"].size() == 4, "drone rotor animation nodes missing")
        elif agent["kind"] == "robot":
            var robot_visual: Node3D = agent["visual"]
            var robot_body: Node3D = agent["body"]
            var wheels: Array[Node] = robot_visual.find_children("wheel_*", "MeshInstance3D", true, false)
            check(wheels.size() == 4, "AMR wheel geometry missing")
            check(absf(robot_visual.rotation.y - PI / 2.0) < 0.001, "AMR yaw correction missing")
            for wheel_node in wheels:
                var wheel: Node3D = wheel_node
                check(absf(absf(wheel.position.x) - 0.5) < 0.001, "AMR wheel axle station is wrong")
                check(absf(wheel.position.y - 0.17) < 0.001, "AMR wheel height is wrong")
                check(absf(absf(wheel.position.z) - 0.6) < 0.001, "AMR wheel side station is wrong")
                check(absf(absf(wheel.transform.basis.y.z) - 1.0) < 0.001, "AMR wheel axle is not body-space lateral")
                check(absf(wheel.global_position.y - 0.19) < 0.01, "AMR wheel does not contact the ground")
            check(absf(robot_body.position.y + robot_visual.position.y - 0.02) < 0.001, "AMR chassis clearance is wrong")
    simulator._wake_world()
    for _frame in 90:
        simulator._physics_process(STEP)
    check(simulator.sequence == 90, "simulation did not advance at fixed 30 Hz")
    simulator._control_agent({"type": "control", "agent": "car-01", "kind": "car", "cmd_seq": 7, "throttle": 0.5, "steer": 0.1, "brake": 0.0})
    var car := simulator._find_agent("car-01")
    check(car["teleop"] and car["cmd_seq"] == 7, "car teleop command was not accepted")
    simulator._release_agent("car-01")
    check(not car["teleop"] and car["cmd_seq"] == null, "release did not return to autonomy")
    var turned_drone := simulator._find_agent("drone-01")
    var drone_body: CharacterBody3D = turned_drone["body"]
    drone_body.position = Vector3.ZERO
    drone_body.rotation.y = PI / 2.0
    turned_drone["teleop"] = true
    turned_drone["control"] = {"vx": 0.0, "vy": 0.0, "vz": -1.0, "yaw_rate": 0.0}
    simulator._step_agent(turned_drone, 1.0 / 30.0, 0)
    check(drone_body.position.x < -0.01, "drone forward velocity ignored its yaw")
    simulator._respawn_agent("drone-01")
    check(turned_drone["teleop"] and turned_drone["control"].is_empty(), "respawn did not clear motion for its pilot")
    simulator._disconnect_safety()
    for agent in simulator.agents:
        check(not agent["teleop"] and agent["control"].is_empty(), "disconnect safety left control active")
    simulator._wake_world()
    simulator._park_world()
    check(simulator.parked and not simulator.is_physics_processing(), "park did not stop physics")
    check_commands(simulator)
    await check_ipc(simulator)
    check_camera_failure(simulator)
    if failures == 0:
        print("Fleet headless sanity passed: %s" % report)
    quit(mini(failures, 1))

## Replay the worker's wire vectors, mapping fixture IDs to this scene's zero-padded IDs.
func check_commands(simulator: Node) -> void:
    var path := OS.get_environment("FLEET_IPC_FIXTURE")
    if path.is_empty():
        path = ProjectSettings.globalize_path("res://").path_join("../fixtures/ipc.json")
    var fixture = JSON.parse_string(FileAccess.get_file_as_string(path))
    if not fixture is Dictionary or fixture.get("commands", []).is_empty():
        check(false, "missing IPC fixture at " + path)
        return
    simulator._wake_world()
    for line in fixture["commands"]:
        var command: Dictionary = JSON.parse_string(line)
        if command["type"] == "park":
            simulator._handle_message(command)
            check(simulator.parked == command["active"], "wrong park state for " + line)
            continue
        command["agent"] = command["agent"].replace("-1", "-01")
        var target: Dictionary = simulator._find_agent(command["agent"])
        var respawns: int = target["respawns"]
        simulator._handle_message(command)
        match command["type"]:
            "control":
                check(target["teleop"], "ignored " + line)
                # Godot parses JSON numbers as floats. The u64::MAX wire vector exceeds its integer range.
                if command["cmd_seq"] < 9007199254740992:
                    check(target["cmd_seq"] == command["cmd_seq"], "wrong sequence for " + line)
                for field in ["agent", "kind", "type", "cmd_seq"]:
                    command.erase(field)
                check(target["control"] == command, "wrong axes for " + line)
            "release":
                check(not target["teleop"] and target["cmd_seq"] == null, "ignored " + line)
            "respawn":
                check(target["respawns"] == respawns + 1, "ignored " + line)
            _:
                check(false, "unrecognized fixture " + line)
    simulator._disconnect_safety()

class BrokenBridge:
    var failed := false
    var demand := 1

    func healthy() -> bool:
        return not failed

    func camera_wanted(_rid: RID) -> int:
        return demand

func check_camera_failure(simulator: Node) -> void:
    simulator._wake_world()
    var bridge := BrokenBridge.new()
    simulator.bridge = bridge
    simulator.gpu_bridge_ready = true
    var camera: Dictionary = simulator.agents[0]["camera"]["sd"]
    var viewport: SubViewport = camera["viewport"]
    for failed in [false, true]:
        bridge.failed = false
        bridge.demand = 1
        check(simulator._poll_bridge_demand() and viewport.render_target_update_mode == SubViewport.UPDATE_ALWAYS, "no active camera")
        bridge.failed = failed
        bridge.demand = -1 if not failed else 1
        check(not simulator._poll_bridge_demand(), "fatal camera failure did not request exit")
        check(not camera["active"] and viewport.render_target_update_mode == SubViewport.UPDATE_DISABLED, "failed camera still rendering")
    simulator.gpu_bridge_ready = false

## The next pose that satisfies `accept`, or an empty dictionary after five seconds.
func pose(client: StreamPeerUDS, accept: Callable) -> Dictionary:
    var buffer := PackedByteArray()
    for _tick in 600:
        await process_frame
        client.poll()
        buffer.append_array(client.get_partial_data(65536)[1])
        var end := buffer.find(10)
        while end >= 0:
            var message: Dictionary = JSON.parse_string(buffer.slice(0, end).get_string_from_utf8())
            buffer = buffer.slice(end + 1)
            if accept.call(message):
                return message
            end = buffer.find(10)
    return {}

func send(client: StreamPeerUDS, message: Dictionary) -> void:
    client.put_data((JSON.stringify(message) + "\n").to_utf8_buffer())

## Everything the worker does, over the socket it does it on.
func check_ipc(simulator: Node) -> void:
    check(FileAccess.get_unix_permissions(simulator.socket_path) == 0x180, "the socket is not private")
    var client := StreamPeerUDS.new()
    check(client.connect_to_host(simulator.socket_path) == OK, "could not connect")
    var first := await pose(client, func(_pose): return true)
    check(first.get("parked") == true and first["agents"].size() == 16, "no parked snapshot on connect")

    var rival = preload("res://fleet_simulator.gd").new()
    rival.socket_path = simulator.socket_path
    check(not rival._listen(), "a second simulator took a live socket")
    rival.free()
    # The commands below also prove that it left this worker connected.
    send(client, {"type": "park", "active": false})
    var commands := {
        "car-01": {"kind": "car", "throttle": 1.0, "steer": 0.0, "brake": 0.0},
        "robot-01": {"kind": "robot", "linear": 1.0, "angular": 0.0},
        "drone-01": {"kind": "drone", "vx": 0.0, "vy": 1.0, "vz": 0.0, "yaw_rate": 0.0},
    }
    for id in commands:
        var command: Dictionary = commands[id].duplicate()
        command.merge({"type": "control", "agent": id, "cmd_seq": 41})
        send(client, command)
        var driven := await pose(client, func(p): return agent(p, id)["cmd_seq"] == 41 and agent(p, id)["speed"] > 0)
        check(not driven.is_empty(), "%s ignored its pilot" % id)
        send(client, {"type": "respawn", "agent": id})
        var home: Vector3 = simulator._find_agent(id)["home"]
        # A respawned agent waits at home for its pilot instead of driving off.
        for _repeat in 2:
            var back := await pose(client, func(p): return agent(p, id)["speed"] == 0)
            var at := agent(back, id)
            check(Vector3(at["x"], at["y"], at["z"]).distance_to(home) < 0.05, "%s left home without its pilot" % id)
            check(at["cmd_seq"] == 41, "%s dropped its pilot on respawn" % id)
        send(client, {"type": "release", "agent": id})
        var released := await pose(client, func(p): return agent(p, id)["cmd_seq"] == null and agent(p, id)["speed"] > 0)
        check(not released.is_empty(), "%s did not resume its patrol" % id)

    # A worker that vanishes while piloting must not leave anything held.
    var hold: Dictionary = commands["car-01"].duplicate()
    hold.merge({"type": "control", "agent": "car-01", "cmd_seq": 42})
    send(client, hold)
    var held := await pose(client, func(p): return agent(p, "car-01")["cmd_seq"] == 42)
    check(not held.is_empty(), "no pilot before disconnect")
    client.disconnect_from_host()
    client = StreamPeerUDS.new()
    client.connect_to_host(simulator.socket_path)
    var after := await pose(client, func(_pose): return true)
    check(after.get("parked") == true, "a lost worker left the world running")
    for item in after["agents"]:
        check(item["cmd_seq"] == null, "%s is still held" % item["id"])

func agent(message: Dictionary, id: String) -> Dictionary:
    for item in message["agents"]:
        if item["id"] == id:
            return item
    return {}
