# Vision

`moq-dev/demos` is the home for every live showcase app and toy built on [Media over QUIC](https://moq.dev): CARLA teleoperation, MoQ Boy, MoQ World, [hang.live](https://hang.live), [moq.pub](https://moq.pub), [moq.watch](https://moq.watch), and Voice AI.

## North Star

- **Dogfood published `moq-dev/moq` packages.** Every demo consumes published crates.io, npm, and PyPI releases—never private internal shims or path hacks into `moq`. If building a demo feels awkward, fix the public API upstream in `moq-dev/moq` and delete local workarounds.
- **Make MoQ undeniable in five seconds.** Open a page and steer a vehicle, play anarchy Game Boy, talk over a voice AI with instant barge-in, join a spatial video room on `hang.live`, or share a live stream on `moq.pub` / `moq.watch`—zero WebRTC, zero HLS segment walls.
- **Keep `moq-dev/moq` and `moq-dev/moq.dev` lean.** Core protocol/media crates stay in `moq-dev/moq`; docs and the blog stay in `moq-dev/moq.dev` (thinly mounting components from here); demos evolve, ship, and retire freely here.

## Anti-Goals

- **No product sprawl.** Demos prove the protocol; production CDN and SaaS products live outside this repo.
- **No CARLA / UE4.26 over-hardening.** Keep CARLA healthy in appliance mode until replaced by a faster, open-source robotics/world-model demo.
- **No duplicate libraries.** Generic media, transport, and GPU primitives belong upstream in `moq-dev/moq`.
