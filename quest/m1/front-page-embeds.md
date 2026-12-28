# [M] Standardize embeddable front-page demo surfaces

## Goal

Every interactive demo package in `moq-dev/demos` (`@moq/demo-carla`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-world`) exports a clean, documented embeddable entry point that fits a compact front-page stage (such as `moq.pro`'s 16:9 Kit TV or `kixel.ai` / `moq.dev` hero slots) without page chrome, scaled `<iframe>` wrappers, or deep relative imports into internal source files, and automatically inherits `moq.pro` or `moq.dev` semantic CSS branding.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Optimize every demo to be anonymously tryable in 5 seconds and directly mountable on the front pages of `moq.pro`, `moq.dev`, and `kixel.ai` (robots + AI + interactive media), styled with the shared semantic CSS tokens (`--color-bg`, `--color-surface`, `--color-surface-2`, `--color-line`, `--color-line-strong`, `--color-ink`, `--color-ink-2`, `--color-ink-3`, `--color-accent`, `--color-accent-ink`, `--color-accent-soft`, `--color-on-accent`, `--font-sans`, `--font-display`, `--font-mono`) and Midnight Tide (`#06121f` / `#6de3ff` / `#ffc14a`) standalone defaults so embeds inherit `moq.pro` or `moq.dev` branding automatically through Shadow DOM (rejected: keeping `moq.pro`'s private `../../../../moq/demo/*` imports and scaled iframe embed; hardcoding one-off per-demo palettes).

Implementation guidance:
- Write the lasting embed contract in `shared/ui/EMBED.md` and shared theme helpers in `shared/ui/src/theme.css`:
  - **Shadow DOM inheritance rule:** Never declare `--color-*` or `--font-*` defaults directly on `:host` (which overrides values inherited from `moq.pro` or `moq.dev`). Instead, define private aliases on `:host` using `var(--color-bg, #06121f)`-style fallbacks (e.g. `--_bg: var(--color-bg, #06121f)`) and style internal elements with those private aliases. Update `boy/web/src/ui/styles/variables.css` and sibling demos accordingly.
- Audit how `moq.pro` (`app/src/lib/kit/Television.svelte` and `channel.svelte.ts`) and `moq.dev` mount demos today:
  - `@moq/demo-boy` and `@moq/demo-carla` already split non-UI controllers (`Game`, `Truck`, `Interaction`, `input`, `paths`) from custom elements, but need explicit, typed public subpath exports (e.g. `@moq/demo-boy/embed`, `@moq/demo-carla/embed`) plus a compact/chromeless attribute or mode on `<moq-boy>` / `<moq-carla>` so host pages can borrow a shared `Moq.Connection` and never auto-connect while off-screen or paused.
  - `@moq/demo-voice` needs a compact/embeddable variant (or custom element `<moq-voice compact>`) that fits inside a 16:9 TV viewport (down to ~400px wide) without clipping the Start button or requiring a 66%-scaled cross-origin `<iframe>`, keeping the mic prompt strictly click-gated.
  - `@moq/demo-world` should follow the same compact/borrowed-connection export convention so future demos (`@moq/demo-pointcloud`, fleet teleop) inherit one pattern.
- Add build/typecheck + export-surface tests across all four packages, plus a CSS test confirming host-defined `--color-bg`/`--color-accent` override the Midnight Tide fallback inside Shadow DOM.
- Do not modify `moq.pro` in this PR; cross-repo adoption in `moq.pro` is tracked in [moq-dev/moq.pro#7852](https://github.com/moq-dev/moq.pro/issues/7852).

## Related

- [moq-dev/moq.pro#7852](https://github.com/moq-dev/moq.pro/issues/7852) - adopt embeddable demo surfaces in `moq.pro` Kit TV
- [Visualize Voice AI buffer-ahead lead](/quest/m1/voice-buffer-visualizer.md)
- [Add optional 2-4P NES core to MoQ Boy](/quest/m1/boy-nes-multiplayer.md)
- [Build moq-pointcloud client-rendered WebGL2/WebGPU viewer](/quest/m2/pointcloud/viewer.md)
