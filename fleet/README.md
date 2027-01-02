# Fleet

Sixteen cars, warehouse robots and drones share one Godot 4 Forward+ yard. Viewers watch any of
them over MoQ and take one over without signing in. Nothing renders or encodes until someone
watches.

Cars and the first three robots have RGB and LiDAR. Robots 04 and 05 use LiDAR alone.
Drones have RGB cameras. Open **Layers** on a small display to switch views, or choose
**LiDAR overlay** to see returns on the RGB picture and the yard map. All 16 vehicles
offer **Path/Radar** independently. Its 10 Hz feed shows the autonomous plan on the map
and nearby obstacles in both views. Each subscribed radar uses 36 horizontal rays per
update. With no radar demand, the simulator skips both the path samples and the rays.

The simulator casts no LiDAR rays without subscribers.
Watched vehicles take turns in two groups, each sweeping at 15 Hz. The vehicles
on each physics tick split a budget of 1,536 rays. With all 11 watched, each
sweep casts 256 or 307 rays across the same 12 elevations and full circle.

| Directory | Contents |
| --- | --- |
| [`sim/`](sim/) | Godot scene, autonomy, and the [license audit](sim/ASSETS.md) of its models |
| [`build/`](build/) | Patched Godot engine and every Nix package |
| [`worker/`](worker/) | Rust worker: relay, exclusive control leases, status |
| [`web/`](web/) | `<moq-fleet>` player, `@moq/demo-fleet` |
| [`run/`](run/) | Supervisor and acceptance benchmark |

[`WIRE.md`](WIRE.md) is the contract between them.

## Run

Everything but the kernel driver comes from [`build/default.nix`](build/default.nix) and
`flake.lock`. The first build compiles Godot. NVIDIA also needs the host's driver libraries.

```bash
just fleet headless      # build the engine and check the scene, without a GPU, display or network
just fleet dev           # run everything against a private relay on http://127.0.0.1:4453
just fleet web           # watch and drive it in a browser
just fleet smoke         # pilot a car, a robot and a drone from headless Chromium
just fleet acceptance    # the benchmark below, with a browser watching
just fleet image         # the same closure as a container, checked with no network or GPU
```

`MOQ_URL=<relay> just fleet worker` publishes to another relay. To keep it running, use
`just fleet service-install`, then `service-enable`, `service-status`, `service-logs` and
`service-disable`.

These commands need a Linux host with an AMD (RADV) or NVIDIA (NVENC) GPU, except `headless`,
`image` and `web`. The user needs access to `/dev/dri/renderD*`, usually through the `render`
group. To run the container on an AMD GPU, add
`--device /dev/dri --group-add keep-groups` to `podman run`.

**Sharing a GPU:** set `FLEET_ENCODER_PAIRS` to cap how many cameras encode at once. The bridge
otherwise admits every camera whose encoder opens. It does not measure rendering, so a busy GPU
can admit every encoder and then miss 30 fps, as [measured below](#nvidia).

## Production

Fleet is live on `https://cdn.kixel.ai/demo` as the broadcast `fleet`, from the `nixos` host (RTX 3070 Ti)
that also runs CARLA. `FLEET_ENCODER_PAIRS=2` caps it there, so two of the fourteen cameras stream
video at once and the other cameras report `unavailable`. Raise the cap only after CARLA retires and
a solo `just fleet acceptance` passes.

### Update `nixos`

Roll out the LiDAR viewer first, including pinned embeds. It hides the switcher on the
previous worker. Version 0.2.0 of `@moq/demo-fleet` still plays RGB and can control all agents,
but shows no live picture for the two camera-free robots. Upgrade the engine, simulator and
worker together using the packaged stack below. The sensor socket and capture clock require
the matching build. Deploy the overlay simulator and worker together too. LiDAR viewers
ignore the extra sensor and the new viewer hides unavailable toggles. No JWT or service changes are needed. Keep `FLEET_ENCODER_PAIRS=2`.

Over SSH, in the standalone clone `~/work/demos-fleet`. The Nix unit, `fleet-worker.service`, runs it.
A linked worktree would not do, since the host removes idle ones.

```bash
git rev-parse HEAD                                    # note it, to roll back
git pull --ff-only
nix build --accept-flake-config --no-link .#fleet     # before the restart, so it stays short
systemctl --user restart fleet-worker.service
just fleet remote-smoke https://cdn.kixel.ai/demo     # from a machine with a browser
```

A new engine or worker compiles for a long time, which costs CARLA frames. Build those on another
x86_64 Linux host and `nix copy --to ssh://nixos` the result first.

If the smoke fails or CARLA stays below 29 fps for several minutes, stop Fleet with `just fleet service-disable`. To roll
back, check out the noted commit, build it and run `just fleet service-enable`. Run `git switch main`
before the next update. The relay credential lives in
`~/.config/moq/fleet.env`, described below, and expires on 2027-12-31.

Measured on 2026-12-31 over 5.5 minutes, with six remote smokes: CARLA stayed at 30.0 fps (minimum
29.9, against 29.97 on average before Fleet started), with 6513 MiB of VRAM in use and about 150 W.
A few minutes later it dipped to 26 fps for about 40 seconds and recovered. It did the same before
Fleet ran, so stop Fleet only for a drop that lasts.

Measured on 2027-01-02, after the LiDAR update, in alternating 30-second phases. CARLA dips on its own,
below 29 fps for 2 to 4% of each day since 2026-12-29, so compare phases rather than single readings.
It averaged 29.7 fps with no Fleet viewer, 29.9 with one camera watched, and 29.6 with the LiDAR
overlay and **Path/Radar** on too (minimum 27.6, 28.9 and 27.8). The previous build averaged 29.6
with no viewer and 29.8 with one camera. Fleet used 5%, 48% and 67% of one CPU core.

### Deploy the container on a cloud GPU VM

Azure GPU VMs and YC-credit GPU VMs are suitable for any further host. Provision the GPU driver,
Vulkan loader, Podman and a user session with access to `/dev/dri/renderD*` (the `render` group is
normally sufficient), then check the host with `vulkaninfo --summary` before deploying.

Build and load the exact pinned appliance from the checkout on the host.

```bash
# Preserve the currently running image before replacing :latest. Skip this on first deploy.
if podman image exists localhost/moq-fleet:latest; then
  podman tag localhost/moq-fleet:latest localhost/moq-fleet:previous
fi
just fleet image
```

`fleet/systemd/fleet-container.service` runs that image under the user systemd manager and keeps
the relay credential in an environment file. Install both the Nix and container units with
`just fleet service-install`, then write `~/.config/moq/fleet.env` with mode `0600`.

```dotenv
MOQ_URL=https://cdn.kixel.ai/demo?jwt=<demo-project-jwt>
FLEET_ENCODER_PAIRS=2
```

The JWT must be scoped to publish `fleet` and subscribe to `viewer/fleet` only. Never put it in a
unit command, shell history or a checked-in file. `FLEET_ENCODER_PAIRS` is a per-GPU ceiling. Keep
the measured value of `2` while CARLA shares the NVIDIA card. An AMD host that has the card to
itself can start at `14`, then lower it if the health checks miss 30 fps. Enable one unit after
loading the image.

```bash
sudo loginctl enable-linger "$USER"
systemctl --user enable --now fleet-container.service
systemctl --user status fleet-container.service
journalctl --user -u fleet-container.service -f
```

The container unit maps `/dev/dri` for AMD. On an NVIDIA host, install the NVIDIA Container
Toolkit and change its `ExecStart` device argument to `--device nvidia.com/gpu=all`, keeping
`--network host` and the same env file. `just fleet image` also provides the offline
`fleet-sanity` check, while the live health gate is the non-disruptive remote check.

```bash
just fleet remote-smoke https://cdn.kixel.ai/demo
```

This checks `fleet/status`, all 16 agents, camera playback, takeover and release.
When sensors are advertised it also checks layer switching and drives robot-04. It
does not kill a worker, park the yard, or respawn an agent. A failed check leaves the service
running so an operator can inspect `journalctl` and `podman logs moq-fleet`.

To roll back, stop the container unit, load the previously verified image tag, and restart the
unit. Keep the env file unchanged so the relay permissions do not change during a rollback.

```bash
systemctl --user stop fleet-container.service
podman tag localhost/moq-fleet:previous localhost/moq-fleet:latest
systemctl --user start fleet-container.service
just fleet remote-smoke https://cdn.kixel.ai/demo
```

After CARLA leaves the NVIDIA machine, remove the temporary encoder ceiling, run the full
`just fleet acceptance` benchmark on that host, and record a new solo NVIDIA measurement here
before increasing `FLEET_ENCODER_PAIRS` for production.

## Acceptance

`just fleet acceptance` starts idle and ramps to all 16 agents. The 14 front cameras
each render once at 1280×720 and encode HD and downscaled SD, for 28 video tracks.
The last two stages keep video demand and add first one, then all 11 LiDAR tracks.
Use `just fleet acceptance --json /tmp/fleet.json` for simulator Hz, per-track kbps and
host measurements. The browser measures canvas latency with zero and 11 LiDAR tracks.

The historical tables below used 16 cameras and 32 encoders on 2026-12-29 before
the chase cameras and yard overhaul. See [the yard comparison](https://github.com/moq-dev/demos/pull/173)
for the newer AMD baseline.

Triples are p50 / p95 / p99. *Encoded* is when the worker receives the H.264, and *subscriber* is
when a client of the local relay does. Both start at the capture timestamp in Godot. CPU is
percent of one thread. GPU, VRAM and power cover the whole card.

### AMD

Radeon RX 9070, Mesa 26.3.2, 24-thread desktop. Other builds were using its CPU. **Passed.**

| Agents | HD + SD encoders | HD fps | HD interval ms | To encoded ms | To subscriber ms | CPU sim / worker / relay | GPU | VRAM | Power |
| ---: | ---: | ---: | --- | --- | --- | --- | ---: | ---: | ---: |
| 0 | 0 + 0 | — | — | — | — | 2% / 0% / 0% | 5% | 832 MiB | 14 W |
| 1 | 1 + 1 | 30.0 | 33.4 / 36.0 / 37.5 | 6.0 / 6.9 / 7.5 | 7.7 / 9.1 / 9.9 | 18% / 7% / 6% | 7% | 884 MiB | 31 W |
| 2 | 2 + 2 | 30.0 | 33.3 / 36.5 / 38.4 | 6.3 / 8.2 / 11.3 | 7.7 / 9.5 / 12.4 | 25% / 9% / 7% | 9% | 892 MiB | 34 W |
| 4 | 4 + 4 | 30.0 | 33.4 / 35.4 / 37.6 | 10.3 / 13.7 / 14.9 | 10.7 / 14.1 / 15.3 | 38% / 6% / 5% | 13% | 908 MiB | 45 W |
| 8 | 8 + 8 | 30.1 | 33.2 / 36.0 / 37.4 | 17.4 / 22.9 / 25.4 | 17.7 / 23.1 / 25.6 | 61% / 8% / 8% | 20% | 1261 MiB | 51 W |
| 16 | 16 + 16 | 30.0 | 33.3 / 35.3 / 37.1 | 31.3 / 39.7 / 43.8 | 31.6 / 40.0 / 44.3 | 110% / 13% / 13% | 27% | 1713 MiB | 66 W |

Capture to browser canvas with all 16 agents watched: **40.6 / 49.1 / 52.0 ms**. This ends when
headless Chromium draws the picture, so it leaves out the display's own delay. No encoder limit
was reached: the default ceiling is 16 + 16. The container passed the same stages without the
browser. Tails move with the host's load: another run at 16 agents gave 29.7 fps, 32.6 / 49.5 /
63.2 ms to the subscriber and 41.0 / 60.2 / 80.0 ms to the canvas.

### NVIDIA

RTX 3070 Ti, driver 580.196.07. The card was also running the live CARLA demo throughout, which by
itself used 70–85% of the GPU, 5522 of 8192 MiB, about 150 W and 4 NVENC sessions. The GPU, VRAM and
power columns include it. **There is no measurement of this card with the fleet alone.**

With `FLEET_ENCODER_PAIRS=2`, **passed**. Past two agents, the bridge refuses the rest, their
cameras report `unavailable`, and the admitted ones keep 30 fps:

| Agents | HD + SD encoders | HD fps | HD interval ms | To encoded ms | To subscriber ms | CPU sim / worker / relay | GPU | VRAM | Power |
| ---: | ---: | ---: | --- | --- | --- | --- | ---: | ---: | ---: |
| 0 | 0 + 0 | — | — | — | — | 2% / 0% / 0% | 85% | 6355 MiB | 151 W |
| 1 | 1 + 1 | 30.0 | 33.3 / 34.9 / 35.1 | 9.2 / 11.4 / 11.7 | 9.5 / 11.7 / 12.0 | 51% / 4% / 3% | 90% | 6563 MiB | 156 W |
| 2 | 2 + 2 | 30.0 | 33.3 / 34.7 / 35.3 | 12.5 / 14.3 / 15.1 | 12.8 / 14.6 / 15.4 | 70% / 4% / 4% | 85% | 6606 MiB | 157 W |
| 4 | 2 + 2 | 30.0 | 33.4 / 34.9 / 35.2 | 14.1 / 16.8 / 18.2 | 14.4 / 17.1 / 18.4 | 73% / 4% / 3% | 85% | 6606 MiB | 156 W |
| 8 | 2 + 2 | 30.0 | 33.3 / 34.7 / 35.4 | 12.4 / 14.3 / 15.2 | 12.7 / 14.8 / 15.6 | 70% / 5% / 4% | 78% | 6608 MiB | 150 W |
| 16 | 2 + 2 | 30.0 | 33.3 / 35.3 / 36.8 | 13.3 / 18.4 / 22.7 | 13.6 / 20.8 / 25.9 | 85% / 5% / 5% | 91% | 6608 MiB | 157 W |

Capture to browser canvas: **21.8 / 31.9 / 35.6 ms**.

Without a ceiling, **failed**: NVENC opened all 32 sessions beside CARLA's 4, but the GPU ran out.

| Agents | HD + SD encoders | HD fps | HD interval ms | To encoded ms | To subscriber ms | CPU sim / worker / relay | GPU | VRAM | Power |
| ---: | ---: | ---: | --- | --- | --- | --- | ---: | ---: | ---: |
| 4 | 4 + 4 | 30.0 | 33.7 / 39.1 / 42.8 | 20.1 / 28.9 / 34.8 | 20.7 / 32.2 / 36.9 | 219% / 6% / 5% | 99% | 6687 MiB | 165 W |
| 8 | 8 + 8 | 29.2 | 33.9 / 40.8 / 43.5 | 35.6 / 46.4 / 51.5 | 38.0 / 51.8 / 56.4 | 430% / 8% / 7% | 99% | 7090 MiB | 164 W |
| 16 | 16 + 16 | **16.3** | 60.3 / 75.4 / 81.0 | 59.0 / 77.7 / 86.8 | 60.9 / 79.6 / 88.6 | 609% / 8% / 7% | 99% | 7749 MiB | 167 W |

CARLA dropped to about 25 fps during that last stage. It stayed near 30 through most of the capped
runs. It also dipped as low as 24 with no fleet running, so its dips cannot all be blamed on the
fleet. Keep the ceiling at 2 on this host until CARLA retires, then measure again.

### Teleoperation

`just fleet smoke` drives the real page against the real stack, and passed on both hosts for a
car, a robot and a drone: takeover, steering, refusing a second driver, `respawn`,
release, and a closed tab. It then kills the worker mid-drive, which releases the car, and leaves,
which parks the yard until the next viewer.

| Host | Watchdog handback | Control round trip |
| --- | --- | --- |
| AMD | 948–968 ms | 47–73 ms |
| NVIDIA | 925–979 ms | 61–74 ms |

## GPU handoff

The module in [`build/module/`](build/module/) calls only the v2 C ABI in
[`gpu_bridge.h`](../shared/gpu-bridge/include/gpu_bridge.h). `just fleet-bridge-gpu` proves the
handoff on a GPU host: it encodes a color-changing scene through the packaged engine and decodes
it from a relay.

`fleet/build/module/fleet_bridge.cpp` allocates three dedicated, single-mip
RGBA8/BGRA8 UNORM images with `TRANSFER_DST | SAMPLED | STORAGE` usage and one
exported timeline semaphore per image. It exports each allocation and semaphore
as an opaque FD and registers the complete batch with `gpu_bridge_source_open`.
The producer keeps those Vulkan objects alive through source close.

For a demanded camera, the module takes a linear lease from
`gpu_bridge_source_acquire`, waits for the previous timeline value when needed,
acquires the image from `VK_QUEUE_FAMILY_EXTERNAL`, copies the SubViewport target
on Godot's graphics queue, restores the target layout, transitions the slot to
`GENERAL`, releases ownership to `VK_QUEUE_FAMILY_EXTERNAL`, and signals the
lease's `ready` value. The bridge only returns the slot after the published
encoder signals the completion value. A failed or partial submission returns the
lease or fails the source. There is no `get_image()`, staging buffer, CPU pixel
copy, or guessed Vulkan handle path.

The module refuses a target unless it has `VK_IMAGE_USAGE_TRANSFER_SRC_BIT` and
is an RGBA8/BGRA8 UNORM image. It also refuses a device without
`VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore_fd`,
`VK_KHR_timeline_semaphore`, and an enabled `timelineSemaphore` feature. The
minimal Godot patch in [`build/patches/`](build/patches/) adds those device
requirements. It adds the private
renderer submission boundary beside the Vulkan driver, so the extension never
pretends that Godot's public main `RenderingDevice` is a local device.

The first camera to register makes the bridge open real encoder sessions, up to the ceiling, and
admit only as many as opened. HD falls back to SD when only SD is left. Every refusal reaches the
worker as a `Status` event.

## Relay worker

[`worker/`](worker/) publishes the fleet over MoQ and drives it. It connects to three
local sockets and exits when any closes so a supervisor restarts it.

- `--sim-socket` (`FLEET_SIM_SOCKET`, default `$XDG_RUNTIME_DIR/fleet-sim/sim.sock`): the
  simulator's newline-delimited JSON poses and commands. The first pose fixes the agents.
- `--bridge-socket` (`FLEET_BRIDGE_SOCKET`, default `$XDG_RUNTIME_DIR/fleet-sim/bridge.sock`):
  the GPU bridge's demand and H.264. The simulator registers each camera as stream
  `{agentId}/{camera}` from the first pose. This replaces the uniform `--cameras` option.
- `--sensor-socket` (`FLEET_SENSOR_SOCKET`, default `sensor.sock` beside `sim.sock`) carries
  the simulator's binary LiDAR scans.

```text
cargo run --release -p moq-fleet-worker -- --connect https://relay.example \
  --encoder vulkan --device-uuid <deviceUUID> --driver-uuid <driverUUID>
```

Both UUIDs come from `vulkaninfo` for the GPU the simulator renders on. At startup the
worker opens one encoder per rendition there to learn the exact catalog entries, because
the bridge encodes nothing until a viewer picks a track. A camera whose first IDR does
not match its entry is reported as `unavailable` rather than published.

A focused viewer plays SD during `sd_fallback` and keeps an HD subscription open so the
worker can retry HD. An `unavailable` camera keeps its subscribers too. A failed stream
reopens after a second while wanted. A failed simulator capture exits for the supervisor
to restart. The worker reads up to 64 control publications across the fleet. Additional
publications wait for a free slot. A control publication that sends no valid command
or heartbeat for 30 seconds yields its slot and must announce afresh to drive again.
This limit does not apply to video viewers.

The worker numbers the commands it sends the simulator itself, and `fleet/status`
translates the simulator's echo back to the driver's own `cmd_seq` and `cmd_sent_ms`.
`capacity.hd_max` and `capacity.sd_max` are `null` because the bridge reports what it
granted, not its limits.

`cargo test -p moq-fleet-worker` runs the worker against mock sockets, without a GPU.

### Conformance

[`fixtures/`](fixtures/) pins each wire boundary with golden and hostile messages. Each side
tests only what it really encodes or decodes:

| Fixture | Encoded by | Decoded by |
| --- | --- | --- |
| [`ipc.json`](fixtures/ipc.json) `poses` | simulator | worker |
| [`ipc.json`](fixtures/ipc.json) `commands` | worker | simulator |
| [`control.json`](fixtures/control.json) | viewer | worker, which turns each input into the listed commands |
| [`overlay.json`](fixtures/overlay.json) | simulator, worker | worker, viewer |
| [`lidar.json`](fixtures/lidar.json) | simulator | worker, viewer (payload) |
| [`status.json`](fixtures/status.json) | worker | viewer |

Lines are strings so they pin exact bytes and can hold invalid JSON. Property tests around
them run in `just ci` with fixed seeds. `just fuzz-wire` searches further.
