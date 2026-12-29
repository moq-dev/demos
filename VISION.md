# Vision

`moq-dev/demos` is the home for every live showcase app and toy built on [Media over QUIC](https://moq.dev): CARLA teleoperation, MoQ Boy, MoQ World, MoQ Point Cloud, [hang.live](https://hang.live), [moq.pub](https://moq.pub), [moq.watch](https://moq.watch), and Voice AI.

## North Star

- **Dogfood published `moq-dev/moq` packages.** Every demo consumes published crates.io, npm, and PyPI releases—never private internal shims or path hacks into `moq`. If building a demo feels awkward, fix the public API upstream in `moq-dev/moq` and delete local workarounds.
- **Make MoQ undeniable in five seconds, solo and anonymous.** Optimize for an evaluator landing on `moq.dev`, `moq.pro`, or `kixel.ai`: open a page with zero login, steer a robot/vehicle, inspect a live 3D point cloud, play anarchy retro multiplayer, talk to a voice AI with visible buffer-ahead and instant barge-in, test a spatial video room on `hang.live`, or scan a `moq.pub` QR code on their phone—and be excited enough to send the link to a coworker.
- **Front-page embeddable everywhere, matching `moq.pro` / `moq.dev` branding.** Every interactive demo exposes a clean embeddable surface (compact custom element / headless controller borrowing an existing `Moq.Connection`, idle until activated) styled via the shared semantic CSS custom properties (`--color-bg`, `--color-surface`, `--color-surface-2`, `--color-line`, `--color-ink`, `--color-accent`, `--font-sans`, `--font-display`, `--font-mono`) with `moq.pro`'s Midnight Tide palette (`#06121f` / `#6de3ff` / `#ffc14a`) as standalone default—so `moq.dev` (dark slate + Signal Green), `moq.pro` (Midnight Tide), and `kixel.ai` can drop robots, AI, spatial 3D, or games straight onto their front pages without scaled iframes or private relative imports.
- **Keep `moq-dev/moq` and `moq-dev/moq.dev` lean.** Core protocol/media crates stay in `moq-dev/moq`; docs and the blog stay in `moq-dev/moq.dev` (thinly mounting components from here); demos evolve, ship, and retire freely here.

## Anti-Goals

- **No product sprawl.** Demos prove the protocol; production CDN and SaaS products live outside this repo.
- **No CARLA / UE4.26 over-hardening.** Keep CARLA healthy in appliance mode until replaced by a faster, open-source robotics/world-model demo.
- **No duplicate libraries.** Generic media, transport, and GPU primitives belong upstream in `moq-dev/moq`.
