extends RefCounted
## Split the fixed ray budget across two alternating sets of watched vehicles.
## Each sweep has one pose and one capture time, with no rolling distortion.

const COLUMNS := 128
const ELEVATIONS := [-36, -18, -10, -6, -4, -2, -1, 0, 1, 2, 4, 8]
const MAX_RAYS := 1536
const RANGE := 55.0
const HEADER := 84
const STRIDE := 10
const LOW := Vector3(-44, -1, -32)
const HIGH := Vector3(44, 24, 32)

var cursor := 0
var rays := 0
var peer: StreamPeerUDS
var pending := PackedByteArray()
var directions := PackedVector3Array()

func _init() -> void:
    if COLUMNS * ELEVATIONS.size() > MAX_RAYS:
        push_error("LiDAR exceeds the fleet ray budget")
        return
    for degrees in ELEVATIONS:
        var elevation := deg_to_rad(degrees)
        for column in COLUMNS:
            var angle := column * TAU / COLUMNS
            directions.append(Vector3(sin(angle) * cos(elevation), sin(elevation), -cos(angle) * cos(elevation)))

func reset(agents: Array[Dictionary]) -> void:
    for agent in agents:
        agent.lidar = false

func disconnect_peer(agents: Array[Dictionary]) -> void:
    reset(agents)
    if peer:
        peer.disconnect_from_host()
        peer = null
    pending.clear()

func poll(server: UDSServer, agents: Array[Dictionary]) -> void:
    while server.is_connection_available():
        if peer:
            disconnect_peer(agents)
        peer = server.take_connection()
    if not peer: return
    peer.poll()
    if peer.get_status() != StreamPeerSocket.STATUS_CONNECTED:
        disconnect_peer(agents)
    elif not pending.is_empty():
        _flush(agents)

func _flush(agents: Array[Dictionary]) -> void:
    var sent := peer.put_partial_data(pending)
    if sent[0] != OK:
        disconnect_peer(agents)
    else:
        pending = pending.slice(sent[1])

func tick(agents: Array[Dictionary], sequence: int, space: PhysicsDirectSpaceState3D, bridge: Object) -> void:
    # Never queue behind a partial write. A slow reader simply gets fewer sweeps.
    if not peer or not pending.is_empty() or not bridge: return
    var watched := 0
    for agent in agents:
        if agent.lidar: watched += 1
    if not watched: return
    var batch: Array[int] = []
    for offset in agents.size():
        var index := (cursor + offset) % agents.size()
        var agent := agents[index]
        if not agent.lidar or sequence - agent.last_scan < 2: continue
        batch.append(index)
        if batch.size() * 2 >= watched: break
    for index in batch:
        var agent := agents[index]
        cursor = (index + 1) % agents.size()
        agent.last_scan = sequence
        pending = scan(index, agent, space, bridge.call("monotonic_time_us"), batch.size())
        _flush(agents)
        if not peer or not pending.is_empty(): return

func scan(index: int, agent: Dictionary, space: PhysicsDirectSpaceState3D, timestamp: int, step: int) -> PackedByteArray:
    var body: CharacterBody3D = agent.body
    var origin := body.position + Vector3.UP * 0.85
    var camera: Transform3D = agent.chase
    var q := camera.basis.get_rotation_quaternion()
    var packet := PackedByteArray()
    packet.resize(6 + HEADER + directions.size() * STRIDE)
    packet.encode_u16(0, index)
    packet[6] = 1
    packet[7] = 0
    packet.encode_u64(8, timestamp)
    var values := PackedFloat32Array([origin.x, origin.y, origin.z, body.rotation.y,
        camera.origin.x, camera.origin.y, camera.origin.z, q.x, q.y, q.z, q.w, 60.0,
        LOW.x, LOW.y, LOW.z, HIGH.x, HIGH.y, HIGH.z])
    for i in values.size():
        packet.encode_float(16 + i * 4, values[i])
    var at := 6 + HEADER
    var ray := PhysicsRayQueryParameters3D.create(origin, origin, 1, [body.get_rid()])
    # Sample every elevation around the full circle. Interleave four azimuth
    # offsets so the 3D viewer's four-sweep history fills in the gaps.
    var rotation := body.basis.rotated(Vector3.UP, agent.phase * step * TAU / (COLUMNS * 4))
    agent.phase = (agent.phase + 1) % 4
    for i in range(step - 1, directions.size(), step):
        var delta := rotation * directions[i] * RANGE
        # The yard's asphalt is visual only. Clip the ray at its plane.
        var ground := delta.y < -origin.y
        ray.to = origin + (delta * (-origin.y / delta.y) if ground else delta)
        var hit := space.intersect_ray(ray)
        rays += 1
        if hit.is_empty() and not ground: continue
        var point: Vector3 = ray.to if hit.is_empty() else hit.position
        var unit := (point - LOW) / (HIGH - LOW)
        var distance := origin.distance_to(point)
        packet.encode_u16(at, roundi(unit.x * 65535))
        packet.encode_u16(at + 2, roundi(unit.y * 65535))
        packet.encode_u16(at + 4, roundi(unit.z * 65535))
        packet[at + 6] = clampi(roundi(point.y * 32), 0, 255)
        packet[at + 7] = clampi(roundi(distance * 255 / RANGE), 0, 255)
        packet[at + 8] = 0 if hit.is_empty() else (2 if hit.collider is CharacterBody3D else 1)
        packet[at + 9] = clampi(roundi(255 * (1.0 - distance / RANGE) * (0.4 if hit.is_empty() else 1.0)), 0, 255)
        at += STRIDE
    packet.encode_u16(6 + HEADER - 2, (at - 6 - HEADER) / STRIDE)
    packet.encode_u32(2, at - 6)
    packet.resize(at)
    return packet
