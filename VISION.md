# Vision

`moq-dev/demos` is the proving ground for [Media over QUIC](https://moq.dev): category-defining live showcases that make MoQ's advantages over WebRTC, HLS, and custom real-time stacks undeniable in five seconds—across multi-agent robotics teleoperation (`fleet/`, retiring `carla/`), crowd-controlled retro gaming (`boy/`), Voice AI (`voice/`), spatial conferencing ([hang.live](https://hang.live)), zero-setup publishing/playback ([moq.pub](https://moq.pub), [moq.watch](https://moq.watch)), and local R&D for viewer-rendered 3D stage streaming (`stage/`, currently offline pending a compelling local-GPU scene; standalone `pointcloud/` retires once Fleet ships LiDAR).

## North Star

- **Go big and prove it with numbers.** Build flagship demos that push what one pull-based QUIC media/data protocol can do—60 fps zero-copy hardware-encoded multi-robot fleets, 90%+ bandwidth savings via client-rendered 3D Gaussian Splats + glTF + live video textures, sub-frame glass-to-glass control latency, visible AI audio buffer-ahead with instant barge-in, and spatial WebGL conferencing with zero WebRTC. Every flagship ships with live, measured benchmarks (latency, bitrate, FPS, idle draw) rather than hand-waving.
- **Undeniable in five seconds, solo and anonymous.** Optimize for an evaluator landing on `demo.moq.dev`, `moq.dev` or `kixel.ai`: zero login, instant interaction—pilot a drone/robot/arm, orbit a live 3D stage or LiDAR warehouse, play anarchy NES/GBC, talk to a voice AI, drop into a spatial room on `hang.live`, or scan a `moq.pub` QR code—and send the link to a coworker.
- **Embeddable front-page components everywhere.** Every interactive demo exposes a clean embed surface (`@moq/demo-ui` `EmbedElement` `./element` + headless `./embed`, borrowing an existing `Moq.Connection`, idle when off-screen/hidden/paused) inheriting semantic CSS tokens (`--color-*`, `--font-*`) with Midnight Tide (`#06121f` / `#6de3ff` / `#ffc14a`) defaults—so `moq.dev` and `kixel.ai` mount live demos directly with no iframes or private imports.
- **Dogfood published `moq-dev/moq` packages—upstream fast, never hoard shims.** Every demo depends strictly on published crates.io, npm, and PyPI releases. When a demo hits an awkward or missing API, land the clean public API upstream in `moq-dev/moq`, publish a release, and delete the local workaround immediately.
- **Prove behavior mechanically and ship with tiny blast radius.** Favor real-relay browser smokes, cross-language golden/differential fuzzing, property-based state-machine tests, deterministic clocks (`@moq/clock`), and automated preview-URL canary deploys with instant rollback—so agents can iterate aggressively without fear.
- **Prune and rewrite ruthlessly.** Demos exist to move fast and stay razor-sharp. Rewrite weak foundations instead of bolting patches onto them, and delete superseded stacks outright—starting with retiring `carla/`, its frozen v1 FFI shim, and the standalone `shared/gpu-bridge` workspace split as soon as `fleet/` passes dual-GPU acceptance and replaces `<moq-carla>` on `moq.dev`.

## Anti-Goals

- **No SaaS/product sprawl.** Production CDN, accounts, billing, and persistent SaaS state live outside this repo.
- **No duplicate protocol or media libraries.** Generic transport, media, health, and GPU primitives belong upstream in `moq-dev/moq`; docs and blog prose stay in `moq-dev/moq.dev`.
- **No legacy life support.** Never over-invest in retiring stacks (`carla/` stays frozen in appliance mode solely until `fleet/` cuts over, then gets deleted).
