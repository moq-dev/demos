#include <chrono>
#include <condition_variable>
#include <cstdlib>
#include <mutex>
#include <thread>

#include "register_types.h"
#include "godot_gpu_bridge_module.h"

#include "core/config/engine.h"
#include "core/object/class_db.h"
#include "core/os/os.h"
#include "servers/rendering/renderer_rd/storage_rd/texture_storage.h"
#include "servers/rendering/rendering_server.h"

class FleetBridge : public Object {
    GDCLASS(FleetBridge, Object)

    GpuBridge *bridge = nullptr;
    HashMap<RID, Camera *> cameras;

protected:
    static void _bind_methods() {
        ClassDB::bind_method(D_METHOD("open", "socket", "backend", "encoder_pairs"), &FleetBridge::open);
        ClassDB::bind_method(D_METHOD("add_camera", "viewport", "stream"), &FleetBridge::add_camera);
        ClassDB::bind_method(D_METHOD("healthy"), &FleetBridge::healthy);
        ClassDB::bind_method(D_METHOD("camera_wanted", "viewport"), &FleetBridge::camera_wanted);
        ClassDB::bind_method(D_METHOD("close"), &FleetBridge::close);
    }

public:
    /// Reserve at most `encoder_pairs` HD and as many SD encoders.
    bool open(const String &socket, const String &backend, int encoder_pairs) {
        ERR_FAIL_COND_V(encoder_pairs < 1, false);
        ERR_FAIL_COND_V(!RS::get_singleton()->is_on_render_thread() || bridge, false);
        ERR_FAIL_COND_V(!RD::get_singleton() || OS::get_singleton()->get_current_rendering_driver_name() != "vulkan", false);
        ERR_FAIL_COND_V(backend != "vulkan" && backend != "nvenc", false);
        CharString path = socket.utf8();
        GpuBridgeConfig config = GPU_BRIDGE_CONFIG_INIT;
        config.socket = path.get_data();
        config.backend = backend == "vulkan" ? GPU_BRIDGE_BACKEND_VULKAN : GPU_BRIDGE_BACKEND_NVENC;
        config.capacity_mode = GPU_BRIDGE_CAPACITY_EXPLICIT;
        config.hd = config.sd = encoder_pairs;
        bridge = gpu_bridge_open(GPU_BRIDGE_ABI_VERSION, &config);
        ERR_FAIL_NULL_V_MSG(bridge, false, String::utf8(gpu_bridge_error()));
        return true;
    }

    int camera_wanted(RID viewport) const {
        ERR_FAIL_COND_V(!RS::get_singleton()->is_on_render_thread(), -1);
        Camera *const *camera = cameras.getptr(viewport);
        if (!camera) return -1;
        return gpu_bridge_source_wanted((*camera)->source);
    }

    bool add_camera(RID viewport, const String &stream) {
        ERR_FAIL_COND_V(!RS::get_singleton()->is_on_render_thread() || !bridge || cameras.has(viewport), false);
        RID target = RS::get_singleton()->viewport_get_render_target(viewport);
        ERR_FAIL_COND_V(!target.is_valid(), false);
        RID texture = RendererRD::TextureStorage::get_singleton()->render_target_get_rd_texture(target);
        Camera *camera = memnew(Camera);
        if (!camera->open(bridge, stream, texture)) {
            memdelete(camera);
            return false;
        }
        cameras.insert(viewport, camera);
        return true;
    }

    void drawn(RID viewport, RID target) {
        Camera **camera = cameras.getptr(viewport);
        if (camera) {
            (*camera)->draw(RendererRD::TextureStorage::get_singleton()->render_target_get_rd_texture(target));
        }
    }

    bool healthy() const {
        ERR_FAIL_COND_V(!RS::get_singleton()->is_on_render_thread(), false);
        for (const auto &entry : cameras) {
            if (entry.value->failed) return false;
        }
        return bridge != nullptr;
    }

    void close() {
        shutdown();
    }

    void shutdown() {
        if (!bridge) return;
        // Late module teardown may lack a rendering device or a render thread.
        // Keep the bridge and callback userdata alive until process exit then.
        RD *rd = RD::get_singleton();
        ERR_FAIL_COND(!rd || !RS::get_singleton() || !RS::get_singleton()->is_on_render_thread());
        // Also bound a stalled graph flush or driver call inside source close.
        std::mutex mutex;
        std::condition_variable finished;
        bool done = false;
        std::thread watchdog([&] {
            std::unique_lock<std::mutex> lock(mutex);
            if (!finished.wait_for(lock, std::chrono::seconds(15), [&] { return done; })) {
                std::abort();
            }
        });
        // A queued driver callback still owns its Camera userdata. On the
        // main device sync() is illegal and vkDeviceWaitIdle misses unsubmitted
        // work. Flush the graph on the render thread before closing any source.
        for (const auto &entry : cameras) {
            if (entry.value->lease.token != 0) {
                rd->_flush_and_stall_for_all_frames();
                break;
            }
        }
        for (const auto &entry : cameras) {
            if (entry.value->lease.token != 0) std::abort();
            memdelete(entry.value);
        }
        cameras.clear();
        gpu_bridge_close(bridge);
        bridge = nullptr;
        {
            std::lock_guard<std::mutex> lock(mutex);
            done = true;
        }
        finished.notify_one();
        watchdog.join();
    }
};

static FleetBridge *fleet = nullptr;

void fleet_viewport_drawn(RID viewport, RID target) {
    if (fleet) fleet->drawn(viewport, target);
}

void initialize_fleet_bridge_module(ModuleInitializationLevel level) {
    if (level == MODULE_INITIALIZATION_LEVEL_SCENE) {
        GDREGISTER_CLASS(FleetBridge);
        fleet = memnew(FleetBridge);
        Engine::get_singleton()->add_singleton(Engine::Singleton("FleetBridge", fleet));
    }
}

void uninitialize_fleet_bridge_module(ModuleInitializationLevel level) {
    if (level == MODULE_INITIALIZATION_LEVEL_SCENE) {
        Engine::get_singleton()->remove_singleton("FleetBridge");
        fleet->shutdown();
        memdelete(fleet);
        fleet = nullptr;
    }
}
