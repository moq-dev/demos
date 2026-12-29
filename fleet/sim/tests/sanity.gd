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
        # The source-only checkout downloads models explicitly with fetch_assets.sh.
        # Keep the composition and autonomy smoke test useful before that fetch too.
        if not FileAccess.file_exists(agent["asset"]):
            continue
        if agent["kind"] == "drone":
            assert(agent["rotors"].size() == 4, "drone rotor animation nodes missing")
        elif agent["kind"] == "robot":
            var robot_visual: Node3D = agent["visual"]
            var robot_body: Node3D = agent["body"]
            var wheels: Array[Node] = robot_visual.find_children("wheel_*", "MeshInstance3D", true, false)
            assert(wheels.size() == 4, "AMR wheel geometry missing")
            assert(absf(robot_visual.rotation.y - PI / 2.0) < 0.001, "AMR yaw correction missing")
            for wheel_node in wheels:
                var wheel: Node3D = wheel_node
                assert(absf(absf(wheel.position.x) - 0.5) < 0.001, "AMR wheel axle station is wrong")
                assert(absf(wheel.position.y - 0.17) < 0.001, "AMR wheel height is wrong")
                assert(absf(absf(wheel.position.z) - 0.6) < 0.001, "AMR wheel side station is wrong")
                assert(absf(absf(wheel.transform.basis.y.z) - 1.0) < 0.001, "AMR wheel axle is not body-space lateral")
                assert(absf(wheel.global_position.y - 0.19) < 0.01, "AMR wheel does not contact the ground")
            assert(absf(robot_body.position.y + robot_visual.position.y - 0.02) < 0.001, "AMR chassis clearance is wrong")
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
