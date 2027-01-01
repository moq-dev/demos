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
    Engine.max_fps = 0
    await physics_frame
    check_solids(simulator)
    await check_patrol(simulator, false)
    await reset_world(simulator)
    await check_patrol(simulator, true)
    await reset_world(simulator)
    await check_bends(simulator)
    await check_blocked_pass(simulator)
    await check_wall_steering(simulator)
    await check_flight_limits(simulator)
    await check_driving(simulator)
    await check_impacts(simulator)
    await check_respawn_and_camera(simulator)
    simulator._wake_world()
    var first_tick := simulator.sequence
    for _frame in 90:
        await physics_frame
    check(simulator.sequence == first_tick + 90, "simulation did not advance at fixed 30 Hz")
    simulator._control_agent({"type": "control", "agent": "car-01", "kind": "car", "cmd_seq": 7, "throttle": 0.5, "steer": 0.1, "brake": 0.0})
    var car := simulator._find_agent("car-01")
    check(car["teleop"] and car["cmd_seq"] == 7, "car teleop command was not accepted")
    simulator._release_agent("car-01")
    check(not car["teleop"] and car["cmd_seq"] == null, "release did not return to autonomy")
    var turned_drone := simulator._find_agent("drone-01")
    var drone_body: CharacterBody3D = turned_drone["body"]
    drone_body.position = Vector3(0, 6, 0)
    drone_body.velocity = Vector3.ZERO
    drone_body.rotation.y = PI / 2.0
    simulator._control_agent({"agent": turned_drone.id, "vz": -1.0})
    for tick in 4:
        await physics_frame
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
    check_visuals(simulator)
    check_camera_failure(simulator)
    if failures == 0:
        print("Fleet headless sanity passed: %s" % report)
    quit(mini(failures, 1))

func check_visuals(sim: Node) -> void:
    var colors := {}
    for agent in sim.agents:
        var color: String = sim.LIVERIES[agent.kind][agent.id.get_slice("-", 1).to_int() - 1]
        check(not colors.has(color), "duplicate livery on " + agent.id)
        colors[color] = true
        check(agent.body.find_child("ID", true, false) != null, agent.id + " missing number")
        var patch: Node = agent.body.find_child("contact", true, false)
        check((patch != null) == (agent.kind != "drone"), "wrong contact patch on " + agent.id)
        agent.beacon.show()
        for camera in agent.camera.values():
            check(camera.viewport.positional_shadow_atlas_size == 0, "unused shadow atlas")
    var lamps := sim.find_children("*", "OmniLight3D", true, false)
    check(lamps.size() == 4 and lamps.all(func(light): return not light.shadow_enabled), "yard fill lights")
    check(not sim.world_environment.environment.volumetric_fog_enabled, "volumetric fog on")
    var view := SubViewport.new()
    sim.add_child(view)
    var camera := Camera3D.new()
    view.add_child(camera)
    sim._prepare_aerial(camera, view)
    for agent in sim.agents:
        for mesh in agent.body.find_children("*", "GeometryInstance3D", true, false):
            check(not mesh.is_visible_in_tree(), agent.id + " leaked into the map")
    var b: Dictionary = sim.layout.bounds
    for x in [b.minX, b.maxX]:
        for z in [b.minZ, b.maxZ]:
            var corner := Vector2(x - b.minX, z - b.minZ) * 12
            var pixel := camera.unproject_position(Vector3(x, b.floor, z))
            check(pixel.distance_to(corner) < 0.01, "world corner %s projected to %s" % [corner, pixel])

## Run each tick in a fresh physics frame so Godot updates its collision broad phase.
## The packaged sanity command uses --fixed-fps 30, independent of the host's load.
func check_patrol(sim: Node, blocked: bool) -> void:
    var parked_car: Dictionary = sim._find_agent("car-01")
    if blocked:
        sim._control_agent({"agent": parked_car.id, "brake": 1})
    var previous := {}
    var passed := {}
    var saw_braking := false
    var waited := {}
    var travelled := {}
    var velocities := {}
    var bounds: Dictionary = sim.layout.bounds
    for a in sim.agents:
        travelled[a.id] = 0.0
        previous[a.id] = a.body.transform
    for tick in 1800:
        await physics_frame
        sim._physics_process(STEP)
        for a in sim.agents:
            var body: CharacterBody3D = a.body
            var at := body.position
            var before: Transform3D = previous[a.id]
            var velocity: Vector3 = (at - before.origin) / STEP
            var acceleration := velocity.distance_to(velocities.get(a.id, Vector3.ZERO)) / STEP
            var yaw_rate := absf(angle_difference(before.basis.get_euler().y, body.rotation.y)) / STEP
            var outside: bool = (at.x < bounds.minX or at.x > bounds.maxX or at.z < bounds.minZ
                or at.z > bounds.maxZ or at.y > bounds.ceiling or (a.kind == "drone" and at.y < 1.5))
            if not sim._clear(a, body.transform) or a.respawns or outside:
                check(false, "%s collided, escaped or respawned at %s tick %d" % [a.id, at, tick])
                return
            if acceleration > 5.1 or yaw_rate > 1.85:
                check(false, "%s acceleration %f yaw rate %f tick %d" % [a.id, acceleration, yaw_rate, tick])
                return
            velocities[a.id] = velocity
            previous[a.id] = body.transform
            travelled[a.id] += velocity.length() * STEP
            if a.kind == "car" and not a.teleop and a.rear.emission_energy_multiplier > 2:
                saw_braking = true
            if a.patrol.waiting >= 3.0:
                waited[a.id] = true
            if waited.has(a.id) and at.x > parked_car.home.x + 5 and absf(at.z - parked_car.home.z) < 0.75:
                passed[a.id] = true
    for a in sim.agents:
        if not a.teleop:
            check(travelled[a.id] > 75, "%s failed to patrol (%f m)" % [a.id, travelled[a.id]])
    if blocked:
        check(saw_braking, "no patrol brake lights behind the blocker")
        check(parked_car.body.position.is_equal_approx(parked_car.home), "the blocker moved")
        for id in ["car-02", "car-03", "car-04"]:
            check(passed.has(id), id + " did not wait, pass the pilot and rejoin")
    print("Fleet: 60 seconds of patrol, parked blocker=", blocked, ", passed=", passed.keys())

func reset_world(sim: Node) -> void:
    # Clear the lanes first, so an agent crossing a peer's home cannot affect test setup.
    for a in sim.agents:
        a.body.position = Vector3(0, 50, 0)
    await physics_frame
    for a in sim.agents:
        sim._release_agent(a.id)
        sim._respawn_agent(a.id)
        a.respawns = 0
    await physics_frame

func check_solids(sim: Node) -> void:
    var solids := sim.get_node("UrbanWarehouseYard").find_children("*", "StaticBody3D", false, false)
    var expected := 4
    for group in sim.layout.boxes:
        expected += group.centers.size()
    for post in sim.layout.posts:
        expected += post.xs.size()
    check(solids.size() == expected, "missing solid yard geometry")
    # Overlap each actual collider with every type, including at heights below the flight floor.
    for kind in ["car", "robot", "drone"]:
        var a: Dictionary = sim._find_agent(kind + "-01")
        var query: PhysicsShapeQueryParameters3D = a.query
        for solid in solids:
            query.transform = solid.global_transform
            var hits: Array = sim.get_world_3d().direct_space_state.intersect_shape(query)
            check(hits.any(func(hit): return hit.collider == solid), "%s missed %s" % [kind, solid.name])

## Vary the parked pilot's position through the straights and bends of both road loops.
func check_bends(sim: Node) -> void:
    for ids in [["car-01", "car-02"], ["car-05", "car-06"]]:
        for a in sim.agents:
            a.body.position.y = 50
        await physics_frame
        var lead: Dictionary = sim._find_agent(ids[0])
        var tail: Dictionary = sim._find_agent(ids[1])
        var lane = lead.patrol
        sim._control_agent({"agent": lead.id})
        for i in 24:
            var distance: float = i * lane.path.get_baked_length() / 24
            var at: Vector3 = lane.ahead(lead.home, distance)
            var start: Vector3 = lane.ahead(lead.home, distance - 14)
            lead.body.transform = Transform3D(Basis.looking_at(lane.ahead(at, 0.2) - at), at)
            tail.body.transform = Transform3D(Basis.looking_at(lane.ahead(start, 0.2) - start), start)
            tail.patrol.reset()
            tail.speed = 0
            tail.steer = 0
            tail.body.velocity = Vector3.ZERO
            var goal: Vector3 = lane.ahead(at, 10)
            var passed := false
            for tick in 750:
                await physics_frame
                sim._step_agent(tail, STEP)
                if tail.respawns or not sim._clear(tail, tail.body.transform):
                    break
                if tail.body.position.distance_to(goal) < 2.5:
                    passed = true
                    break
            check(passed, "%s could not pass a pilot parked at %s" % [tail.id, at])
    await reset_world(sim)

func check_blocked_pass(sim: Node) -> void:
    # Bollards force the outer truck inward. A second pilot is stopped on the adjacent lane.
    var lead: Dictionary = sim._find_agent("car-03")
    var side: Dictionary = sim._find_agent("car-06")
    var tail: Dictionary = sim._find_agent("car-04")
    lead.body.position = Vector3(0, 0.55, 14)
    side.body.position = Vector3(0, 0.55, 8)
    tail.body.position = Vector3(14, 0.55, 14)
    sim._control_agent({"agent": lead.id})
    sim._control_agent({"agent": side.id})
    var passed := false
    for tick in 750:
        await physics_frame
        sim._step_agent(tail, STEP)
        if not sim._clear(tail, tail.body.transform) or tail.respawns:
            break
        if tail.body.position.x < -8:
            passed = true
            break
    check(passed, "stopped inner pilot stranded passing truck at %s" % tail.body.position)
    await reset_world(sim)
    # Nose-to-nose after handback: if neither side has clearance, recover a genuine wedge.
    lead.body.position = Vector3(-1.2, 0.55, 14)
    lead.body.rotation.y = -PI / 2
    tail.body.position = Vector3(1.2, 0.55, 14)
    for tick in 450:
        await physics_frame
        sim._step_agent(tail, STEP)
        sim._step_agent(lead, STEP)
        if lead.respawns or tail.respawns or tail.body.position.x < -5:
            break
    check(lead.body.position.distance_to(tail.body.position) > 4, "head-on wedge did not clear")
    await reset_world(sim)

func check_wall_steering(sim: Node) -> void:
    var car: Dictionary = sim._find_agent("car-01")
    var body: CharacterBody3D = car.body
    body.position = Vector3(41.29, 0.55, 14)
    body.rotation.y = -0.01
    car.speed = 5.5
    sim._control_agent({"agent": car.id, "throttle": 1})
    for tick in 70:
        await physics_frame
        sim._step_agent(car, STEP)
    check(body.position.x > 41.2, "missed shallow contact")
    sim._control_agent({"agent": car.id, "throttle": 1, "steer": 1})
    for tick in 30:
        await physics_frame
        sim._step_agent(car, STEP)
        check(sim._clear(car, body.transform), "steering swung the tail through the wall")
    check(body.position.x < 40.5, "could not steer off wall at speed: %s" % body.position)
    await reset_world(sim)

func check_flight_limits(sim: Node) -> void:
    var a: Dictionary = sim._find_agent("drone-01")
    for direction in [-1, 1]:
        var limit: float = 1.5 if direction < 0 else sim.layout.bounds.ceiling
        sim._control_agent({"agent": a.id, "vy": direction})
        for tick in 165:
            await physics_frame
            sim._step_agent(a, STEP)
            check(a.body.position.y >= 1.5 and a.body.position.y <= sim.layout.bounds.ceiling, "drone escaped airspace")
        check(is_equal_approx(a.body.position.y, limit), "drone missed flight limit")
    # Rise into the underside of the projecting warehouse roof.
    a.body.position = Vector3(12, 6, -16)
    for tick in 60:
        await physics_frame
        sim._step_agent(a, STEP)
        check(sim._clear(a, a.body.transform) and a.body.position.y < 8.5, "drone penetrated roof")
    sim._sync_cameras()
    var camera: Camera3D = a.camera.hd.camera
    check(camera.position.distance_to(a.body.position) > 3 and camera.position.y < 8.5, "camera collapsed under roof")
    await reset_world(sim)

func check_impacts(sim: Node) -> void:
    # Start a few metres south of each face, nose towards -Z, and keep applying power.
    for kind in ["car", "robot", "drone"]:
        var a: Dictionary = sim._find_agent(kind + "-01")
        var body: CharacterBody3D = a.body
        var height: float = 1.7 if kind == "drone" else a.home.y
        var targets := {
            "container": Vector2(-26, -15.825), "perimeter": Vector2(0, -30),
            "warehouse": Vector2(34, -24.725), "pole": Vector2(20, 2.12)
        }
        if kind != "drone":
            targets.bollard = Vector2(-10, 16.18)
            targets.pallet = Vector2(2, 21.55)
            targets.dock = Vector2(17, -20.9)
        var other: Dictionary = sim._find_agent(kind + "-02")
        other.body.position = Vector3(0, height, -5)
        other.body.rotation = Vector3.ZERO
        targets.peer = Vector2(0, -5)
        for target in targets:
            sim._respawn_agent(a.id)
            body.position = Vector3(targets[target].x, height, targets[target].y + 4)
            body.rotation = Vector3.ZERO
            sim._control_agent({"agent": a.id, "linear": 1, "throttle": 1, "vz": -1})
            var hit := false
            for tick in 90:
                await physics_frame
                sim._step_agent(a, STEP)
                hit = hit or body.get_slide_collision_count() > 0
                if body.position.z < targets[target].y or not sim._clear(a, body.transform):
                    check(false, "%s penetrated %s at %s" % [kind, target, body.position])
                    break
            check(hit and body.position.z < targets[target].y + 2.4 and body.velocity.length() < 0.2,
                "%s did not stop at %s: %s %s" % [kind, target, body.position, body.velocity])
        await reset_world(sim)

func check_driving(sim: Node) -> void:
    for kind in ["car", "robot", "drone"]:
        var a: Dictionary = sim._find_agent(kind + "-01")
        var body: CharacterBody3D = a.body
        var start := body.rotation.y
        sim._control_agent({"agent": a.id, "steer": 1, "angular": 1, "yaw_rate": 1})
        check(a.beacon.visible, kind + " has no pilot beacon")
        for tick in 75:
            await physics_frame
            if tick == 12:
                sim._control_agent({"agent": a.id, "throttle": 1, "steer": 1, "linear": 1, "angular": 1, "yaw_rate": 1, "vz": -1})
                if kind == "car":
                    check(is_equal_approx(body.rotation.y, start), "car turned in place")
                else:
                    check(body.rotation.y > start, kind + " cannot yaw in place")
            if tick == 36:
                sim._control_agent({"agent": a.id, "brake": 1})
            var before := body.velocity
            var yaw := body.rotation.y
            sim._step_agent(a, STEP)
            check(before.distance_to(body.velocity) <= 7.5 * STEP, kind + " unbounded drive acceleration")
            check(absf(angle_difference(yaw, body.rotation.y)) <= 2.41 * STEP, kind + " unbounded turn")
        check(body.rotation.y > start + 0.2, kind + " did not steer")
        check(body.velocity.length() < 0.01, kind + " did not stop")
        sim._release_agent(a.id)
        check(not a.beacon.visible, kind + " beacon stayed on")
        sim._respawn_agent(a.id)

func check_respawn_and_camera(sim: Node) -> void:
    var car: Dictionary = sim._find_agent("car-01")
    var other: Dictionary = sim._find_agent("car-02")
    car.body.position = Vector3(-40.6, 0.55, 0)
    other.body.position = car.home
    await physics_frame
    sim._sync_cameras()
    var camera: Camera3D = car.camera.hd.camera
    check(camera.global_transform == car.camera.sd.camera.global_transform, "SD and HD mounts diverged")
    check(camera.position.x > sim.layout.bounds.minX and car.arm.length() < 4, "chase camera went through the wall")
    var ray := PhysicsRayQueryParameters3D.create(car.body.position + Vector3.UP * 0.4, camera.position, 1, [car.body.get_rid()])
    check(sim.get_world_3d().direct_space_state.intersect_ray(ray).is_empty(), "wall obscures car")
    sim._respawn_agent(car.id)
    check(car.body.position.distance_to(car.home) > 2 and car.body.position.distance_to(car.home) < 5, "occupied home fallback failed")
    check(sim._clear(car, car.body.transform), "respawn penetrated another body")
    await reset_world(sim)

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
            "sensor_demand":
                check(target.lidar == command.lidar and target.overlay == command.overlay, "wrong demand for " + line)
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
func pose(client: StreamPeerUDS, accept: Callable, kind := "pose") -> Dictionary:
    var buffer := PackedByteArray()
    for _tick in 600:
        await process_frame
        client.poll()
        buffer.append_array(client.get_partial_data(65536)[1])
        var end := buffer.find(10)
        while end >= 0:
            var message: Dictionary = JSON.parse_string(buffer.slice(0, end).get_string_from_utf8())
            buffer = buffer.slice(end + 1)
            if message.type == kind and accept.call(message):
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
    rival.sensor_socket = simulator.sensor_socket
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

    check(simulator.overlay_count == 0, "overlays without demand")
    for item in first.agents:
        check("overlay" in item.sensors, "missing overlay for " + item.id)
    send(client, {"type":"sensor_demand", "agent":"drone-01", "overlay":true})
    var frame := await pose(client, func(_o): return true, "overlay")
    check(frame.get("version") == 1 and frame.get("agent") == "drone-01" and frame.get("timestamp_us", 0) > 0, "missing drone overlay")
    check(frame.get("state") == "patrol" and frame.path.size() == 10 and frame.origin.size() == 3, "wrong plan")
    check(frame.get("proximity", []).size() == 12 and frame.proximity.all(func(d): return d >= 0 and d <= 12), "bad sectors")
    send(client, {"type":"sensor_demand", "agent":"drone-01", "overlay":false})
    for tick in 4: await physics_frame
    var stopped: int = simulator.overlay_count
    for tick in 6: await physics_frame
    check(simulator.overlay_count == stopped, "overlay did not stop")
    check(simulator.lidar.rays == 0, "raycasts without demand")
    check(FileAccess.get_unix_permissions(simulator.sensor_socket) == 0x180, "sensor socket permissions")
    var sensors := StreamPeerUDS.new()
    check(sensors.connect_to_host(simulator.sensor_socket) == OK, "cannot connect sensor socket")
    var robot: Dictionary = simulator._find_agent("robot-04")
    check(robot.camera.is_empty() and agent(first, robot.id).cameras.is_empty(), "LiDAR robot has cameras")
    send(client, {"type":"sensor_demand", "agent":robot.id, "lidar":true, "overlay":true})
    for tick in 8:
        await physics_frame
    sensors.poll()
    var packet: PackedByteArray = sensors.get_partial_data(65536)[1]
    check(packet.size() > 90 and packet.decode_u16(0) == simulator.agents.find(robot), "no robot sweep")
    if packet.size() > 90:
        var count := packet.decode_u16(88)
        check(packet.decode_u32(2) == 84 + count * 10 and packet[6] == 1 and count <= 1536, "invalid envelope")
        var solid := false
        for i in count:
            if packet[90 + i * 10 + 8] != 0: solid = true
        check(solid, "no yard solids in sweep")
    send(client, {"type":"park", "active":true})
    await pose(client, func(p): return p.parked)
    check(not robot.lidar and not robot.overlay and simulator.parked, "park left sensors on")
    send(client, {"type":"park", "active":false})
    for item in first.agents:
        if "lidar" in item.sensors:
            send(client, {"type":"sensor_demand", "agent":item.id, "lidar":true})
    await pose(client, func(p): return not p.parked)
    await physics_frame
    var begin: int = simulator.sequence
    var start: int = simulator.bridge.call("monotonic_time_us")
    for tick in 90:
        var before: int = simulator.lidar.rays
        await physics_frame
        sensors.poll()
        sensors.get_partial_data(65536)
        client.get_partial_data(65536)
        check(simulator.lidar.rays - before <= 1536, "fleet ray budget exceeded")
        if tick >= 2:
            for item in simulator.agents:
                if item.kind != "drone":
                    check(simulator.sequence - item.last_scan <= 2, "missed 15 Hz sweep for " + item.id)
    var elapsed: int = simulator.bridge.call("monotonic_time_us") - start
    check(simulator.sequence == begin + 90 and elapsed < 3000000, "expected 90 ticks in under 3s, got %d in %d us" % [simulator.sequence - begin, elapsed])

    # A worker that vanishes while piloting must not leave anything held.
    var hold: Dictionary = commands["car-01"].duplicate()
    hold.merge({"type": "control", "agent": "car-01", "cmd_seq": 42})
    send(client, hold)
    send(client, {"type":"sensor_demand", "agent":"car-01", "lidar":true, "overlay":true})
    var manual := await pose(client, func(o): return o.state == "piloted", "overlay")
    check(manual.get("agent") == "car-01" and manual.path.is_empty(), "pilot got an autonomous plan")
    var held := await pose(client, func(p): return agent(p, "car-01")["cmd_seq"] == 42)
    check(not held.is_empty(), "no pilot before disconnect")
    client.disconnect_from_host()
    client = StreamPeerUDS.new()
    client.connect_to_host(simulator.socket_path)
    var after := await pose(client, func(_pose): return true)
    check(after.get("parked") == true, "a lost worker left the world running")
    check(simulator.agents.all(func(a): return not a.lidar and not a.overlay), "disconnect left sensors on")
    for item in after["agents"]:
        check(item["cmd_seq"] == null, "%s is still held" % item["id"])

func agent(message: Dictionary, id: String) -> Dictionary:
    for item in message["agents"]:
        if item["id"] == id:
            return item
    return {}
