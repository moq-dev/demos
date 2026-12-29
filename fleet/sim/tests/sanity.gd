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
    simulator._set_estop("drone-01", true)
    check(simulator._find_agent("drone-01")["estopped"], "drone estop was not latched")
    simulator._respawn_agent("drone-01")
    check(not simulator._find_agent("drone-01")["estopped"], "respawn did not clear estop")
    simulator._disconnect_safety()
    for agent in simulator.agents:
        check(not agent["teleop"] and not agent["estopped"], "disconnect safety left control active")
    simulator._wake_world()
    simulator._park_world()
    check(simulator.parked and not simulator.is_physics_processing(), "park did not stop physics")
    await check_ipc(simulator)
    if failures == 0:
        print("Fleet headless sanity passed: %s" % report)
    quit(mini(failures, 1))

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
        send(client, {"type": "estop", "agent": id, "active": true})
        var stopped := await pose(client, func(p): return agent(p, id)["estopped"] and agent(p, id)["speed"] == 0)
        check(not stopped.is_empty(), "%s ignored estop" % id)
        send(client, {"type": "respawn", "agent": id})
        var home: Vector3 = simulator._find_agent(id)["home"]
        # A respawned agent waits at home for its pilot instead of driving off.
        for _repeat in 2:
            var back := await pose(client, func(p): return not agent(p, id)["estopped"])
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
    send(client, {"type": "estop", "agent": "drone-01", "active": true})
    await pose(client, func(p): return agent(p, "drone-01")["estopped"] and agent(p, "car-01")["cmd_seq"] == 42)
    client.disconnect_from_host()
    client = StreamPeerUDS.new()
    client.connect_to_host(simulator.socket_path)
    var after := await pose(client, func(_pose): return true)
    check(after.get("parked") == true, "a lost worker left the world running")
    for item in after["agents"]:
        check(item["cmd_seq"] == null and not item["estopped"], "%s is still held" % item["id"])

func agent(message: Dictionary, id: String) -> Dictionary:
    for item in message["agents"]:
        if item["id"] == id:
            return item
    return {}
