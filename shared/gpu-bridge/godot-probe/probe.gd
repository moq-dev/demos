extends Node

var viewport := SubViewport.new()
var background := ColorRect.new()
var marker := ColorRect.new()
var ticks := 0
var started := false

func _ready():
    viewport.size = Vector2i(1280, 720)
    viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
    add_child(viewport)
    # Sample the capture after the copy. Leaving the main canvas empty also
    # causes a Godot uniform buffer to be updated repeatedly without a draw.
    var preview := TextureRect.new()
    preview.texture = viewport.get_texture()
    preview.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
    preview.size = Vector2(64, 64)
    add_child(preview)
    background.size = viewport.size
    viewport.add_child(background)
    marker.size = Vector2(110, 720)
    marker.color = Color.WHITE
    viewport.add_child(marker)
    await RenderingServer.frame_post_draw
    if not FleetBridge.open(OS.get_environment("FLEET_SOCKET"), OS.get_environment("GPU_BRIDGE_BACKEND"), 1):
        get_tree().quit(1)
        return
    if not FleetBridge.add_camera(viewport.get_viewport_rid(), "front"):
        get_tree().quit(1)
        return
    started = true
    FileAccess.open(OS.get_environment("FLEET_RUNTIME") + "/ready", FileAccess.WRITE).close()

func _process(_delta):
    ticks += 1
    background.color = Color.RED if ticks % 30 < 15 else Color.BLUE
    marker.position.x = (ticks * 17) % 1170
    if started and (not FleetBridge.healthy() or FileAccess.file_exists(OS.get_environment("FLEET_DONE"))):
        var result = 0 if FleetBridge.healthy() and FleetBridge.camera_wanted(viewport.get_viewport_rid()) == 1 else 1
        FleetBridge.close()
        get_tree().quit(result)
