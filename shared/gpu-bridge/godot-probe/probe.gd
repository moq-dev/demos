extends Node

func _ready():
    print("godot_version=" + str(Engine.get_version_info()))
    var viewport := SubViewport.new()
    viewport.size = Vector2i(64, 64)
    viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
    add_child(viewport)
    await get_tree().process_frame
    var texture := viewport.get_texture()
    # One additional frame is enough to allocate the target while avoiding a
    # frame_post_draw wait that can never fire on a headless Wayland surface.
    await get_tree().process_frame
    var rid := RenderingServer.texture_get_rd_texture(texture.get_rid())
    print("texture_rid=" + str(rid))
    var rd := RenderingServer.get_rendering_device()
    print("rendering_device=" + str(rd))
    if rd:
        print("vk_image=" + str(rd.get_driver_resource(RenderingDevice.DRIVER_RESOURCE_TEXTURE, rid, 0)))
        print("vk_queue=" + str(rd.get_driver_resource(RenderingDevice.DRIVER_RESOURCE_COMMAND_QUEUE, rid, 0)))
        print("vk_queue_family=" + str(rd.get_driver_resource(RenderingDevice.DRIVER_RESOURCE_QUEUE_FAMILY, rid, 0)))
        var format := rd.texture_get_format(rid)
        print("format=" + str(format))
        print("usage_bits=" + str(format.usage_bits))
        print("external_semaphore_api=" + str(rd.has_method("semaphore_create") or rd.has_method("semaphore_import") or rd.has_method("queue_submit")))
        # The pinned RenderingDevice API marks submit() and sync() as
        # local-device-only. Record that exact contract beside the handles. A
        # native call on this renderer-owned device can block the render thread,
        # so the probe must not turn an unsupported operation into a hot-path
        # synchronization experiment.
        print("main_rendering_device_submit_sync=unsupported_local_device_only")
    get_tree().quit(0)
