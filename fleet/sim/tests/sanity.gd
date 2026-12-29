extends SceneTree
## Headless scene/autonomy smoke test. It does not need a display or a GPU.

func _init() -> void:
    var simulator := preload("res://fleet_simulator.gd").new()
    root.add_child(simulator)
    await process_frame
    var report: Dictionary = simulator.run_sanity_checks()
    assert(report["passed"], "fleet composition failed: %s" % report)
    assert(report["agents"] >= 16, "expected at least 16 agents")
    for agent in simulator.agents:
        if agent["kind"] == "drone":
            assert(agent["rotors"].size() == 4, "drone rotor animation nodes missing")
        elif agent["kind"] == "robot":
            var wheels: Array[Node] = agent["visual"].find_children("wheel_*", "MeshInstance3D", true, false)
            assert(wheels.size() == 4, "AMR wheel geometry missing")
            assert(absf(float(agent["visual"].position.y) + 0.51) < 0.001, "AMR visual is not grounded")
            assert(absf(float(agent["visual"].rotation.y) - PI / 2.0) < 0.001, "AMR yaw correction missing")
    simulator._wake_world()
    for _frame in 90:
        simulator._physics_process(1.0 / 30.0)
    assert(simulator.sequence == 90, "simulation did not advance at fixed 30 Hz")
    simulator._control_agent({"type": "control", "agent": "car-01", "kind": "car", "cmd_seq": 7, "throttle": 0.5, "steer": 0.1, "brake": 0.0})
    var car := simulator._find_agent("car-01")
    assert(car["teleop"] and car["cmd_seq"] == 7, "car teleop command was not accepted")
    simulator._release_agent("car-01")
    assert(not car["teleop"] and car["cmd_seq"] == null, "release did not return to autonomy")
    var turned_drone := simulator._find_agent("drone-01")
    var drone_body: CharacterBody3D = turned_drone["body"]
    drone_body.position = Vector3.ZERO
    drone_body.rotation.y = PI / 2.0
    turned_drone["teleop"] = true
    turned_drone["control"] = {"vx": 0.0, "vy": 0.0, "vz": -1.0, "yaw_rate": 0.0}
    simulator._step_agent(turned_drone, 1.0 / 30.0, 0)
    assert(drone_body.position.x < -0.01, "drone forward velocity ignored its yaw")
    simulator._set_estop("drone-01", true)
    assert(simulator._find_agent("drone-01")["estopped"], "drone estop was not latched")
    simulator._respawn_agent("drone-01")
    assert(not simulator._find_agent("drone-01")["estopped"], "respawn did not clear estop")
    simulator._disconnect_safety()
    for agent in simulator.agents:
        assert(not agent["teleop"] and not agent["estopped"], "disconnect safety left control active")
    simulator._wake_world()
    simulator._park_world()
    assert(simulator.parked and not simulator.is_physics_processing(), "park did not stop physics")
    print("Fleet headless sanity passed: %s" % report)
    quit(0)
