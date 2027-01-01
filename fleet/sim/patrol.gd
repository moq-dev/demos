extends RefCounted
## A clockwise, rounded lane. Measure progress along it in metres, including across the seam.
## Taking the closest point each tick also lets a released pilot rejoin anywhere on the lap.

var path := Curve3D.new()
var stop := -1.0
var stopped := false
var pause := 0.0
var waiting := 0.0
var blocker: CharacterBody3D
var passing: Array[Vector3] = []
var yielding := false
var wedged := false

func _init(lane: Dictionary, height: float) -> void:
    var r: float = lane.radius
    var rect: Array = lane.rect
    var corners := [
        Vector3(rect[2] - r, height, rect[1] + r), Vector3(rect[2] - r, height, rect[3] - r),
        Vector3(rect[0] + r, height, rect[3] - r), Vector3(rect[0] + r, height, rect[1] + r)
    ]
    path.bake_interval = 1.0
    for i in 4:
        for j in 9:
            var angle := (i - 1 + j / 8.0) * PI / 2
            path.add_point(corners[i] + Vector3(cos(angle), 0, sin(angle)) * r)
    path.add_point(path.get_point_position(0))
    if lane.has("stopX"):
        stop = path.get_closest_offset(Vector3(lane.stopX, height, rect[1]))

func ahead(at: Vector3, distance: float) -> Vector3:
    var offset := path.get_closest_offset(at)
    return path.sample_baked(fposmod(offset + distance, path.get_baked_length()))

func reset() -> void:
    stopped = false
    pause = 0
    waiting = 0
    blocker = null
    passing.clear()
    yielding = false
    wedged = false

func _bay_pause(at: Vector3, delta: float) -> bool:
    if stop < 0:
        return false
    var distance := at.distance_to(path.sample_baked(stop))
    if distance > 2.0:
        stopped = false
    elif distance < 0.65 and not stopped:
        stopped = true
        pause = 1.5
    pause = maxf(0, pause - delta)
    return pause > 0

## Sweep a sphere enclosing the turning footprint down both legs of a possible passing lane.
## Bodies remain collidable during the pass, even if the pilot drives off mid-manoeuvre.
func _detour(body: CharacterBody3D, forward: Vector3, car: bool) -> void:
    var space := body.get_world_3d().direct_space_state
    var query := PhysicsShapeQueryParameters3D.new()
    var envelope := SphereShape3D.new()
    envelope.radius = 1.26 if car else 1.08
    query.shape = envelope
    query.exclude = [body.get_rid()]
    # At a bend, follow the lane tangent at the obstacle, not the approach heading.
    var center := ahead(blocker.position, 0)
    var tangent := ahead(center, -1).direction_to(ahead(center, 1))
    if tangent.dot(forward) < 0:
        tangent = -tangent
    var side := tangent.cross(Vector3.UP) * (3.4 if car else 3.0)
    for offset in [-side, side]:
        var entry: Vector3 = blocker.position + offset - tangent * 1.4
        entry.y = body.position.y
        var exit := entry + tangent * 5.0
        query.transform = Transform3D(Basis.IDENTITY, body.position)
        query.motion = entry - body.position
        if space.cast_motion(query)[0] < 1.0:
            continue
        query.transform.origin = entry
        query.motion = exit - entry
        if space.cast_motion(query)[0] == 1.0:
            passing.assign([entry, exit])
            return

func _in_corridor(start: Vector3, point: Vector3) -> bool:
    for end in passing:
        if Geometry3D.get_closest_point_to_segment(point, start, end).distance_to(point) < 2.35:
            return true
        start = end
    return false

## Returns a world-space desired velocity. Steering and traction limits also apply during a pass.
func desired(body: CharacterBody3D, kind: String, agents: Array[Dictionary], delta: float) -> Vector3:
    var car := kind == "car"
    var drone := kind == "drone"
    var speed := 3.5 if car else (2.8 if drone else 1.6)
    var target := ahead(body.position, 3.5 if car or drone else 1.45)
    if not passing.is_empty() and body.position.distance_to(passing[0]) < (1.5 if car else 0.85):
        passing.pop_front()
    if not passing.is_empty():
        target = passing[0]
        speed *= 0.55
    var direction := body.position.direction_to(target)
    var forward := -body.basis.z if not drone else direction
    var gap := 5.5 if car else 3.8
    var nearest := gap + 3.0
    var obstacle: CharacterBody3D
    for other in agents:
        var peer: CharacterBody3D = other.body
        if peer == body or (peer == blocker and not passing.is_empty()):
            continue
        var offset := peer.position - body.position
        var distance := offset.dot(forward)
        if distance <= 0 or distance >= nearest or absf(offset.y) > 1.5:
            continue
        # During a pass the nose points across the neighbouring lane. Only yield to
        # traffic in the remaining corridor, not a truck beyond the next turn.
        if not passing.is_empty() and not _in_corridor(body.position, peer.position):
            continue
        if (offset - forward * distance).length() < 2.35:
            obstacle = peer
            nearest = distance
        elif car and passing.is_empty() and offset.length() < nearest:
            # Watch around a bend even when the lead truck is outside the forward cone.
            if ahead(body.position, offset.length()).distance_to(peer.position) < 1.5:
                obstacle = peer
                nearest = offset.length()
    speed *= smoothstep(gap, gap + 3.0, nearest)
    yielding = speed < 0.25
    if yielding and obstacle and obstacle.velocity.length() < 0.25:
        waiting += delta
        if waiting >= 3.25:
            # Replan even if a second pilot entered a previously clear passing lane.
            passing.clear()
            blocker = obstacle
            _detour(body, forward, car)
            wedged = passing.is_empty()
            waiting = 0
        # When neither side fits, let the no-progress timer recover a genuine wedge.
        yielding = not wedged
    else:
        waiting = 0
        wedged = false
    if _bay_pause(body.position, delta):
        yielding = true
        return Vector3.ZERO
    return direction * speed
