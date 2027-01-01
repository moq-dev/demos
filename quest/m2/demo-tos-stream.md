# [XS] Switch moq.watch and hang.live default demo stream to demo/tos.hang

## Goal

Switch the live public demo stream references in `moq.watch` (`sites/watch/src/main.ts`) and `hang.live` (`hang/app/src/room/demo.ts`) from `demo/bbb.hang` (Big Buck Bunny) to `demo/tos.hang` (Tears of Steel) once `demo/tos.hang` is live on `cdn.kixel.ai`, leaving synthetic unit-test fixtures untouched.

## Plan

Settled triage decisions (2026-12-28):
- Include both `moq.watch` (`sites/watch/src/main.ts`) and `hang.live` (`hang/app/src/room/demo.ts`), since both hardcode `bbb.hang` against `cdn.kixel.ai/demo`.
- Wait for the new stream to serve an audio and video catalog before switching.
- Leave synthetic unit-test fixtures untouched (`sites/lib/{route,share,worker}.test.ts and sites/lib/try.isolated.test.ts`, `hang/app/src/components/stream.dom.test.ts`); `hang/app/src/room/demo.dom.test.ts` already imports `Demo.NAME` and `Demo.PATH` dynamically.

Files to update once unblocked:
- `sites/watch/src/main.ts:1` — update header comment `/demo/bbb.hang` → `/demo/tos.hang`
- `sites/watch/src/main.ts:25` — update fallback button `["Watch Big Buck Bunny", "/demo/bbb.hang"]` → `["Watch Tears of Steel", "/demo/tos.hang"]`
- `sites/watch/src/main.ts:61` — update usage link `<a href="/demo/bbb.hang"><code>/demo/bbb.hang</code></a>` → `<a href="/demo/tos.hang"><code>/demo/tos.hang</code></a>`
- `hang/app/src/room/demo.ts:7` — `export const NAME = "Tears of Steel (demo)";`
- `hang/app/src/room/demo.ts:13` — `export const PATH = Moq.Path.from("tos.hang");` (dials `https://cdn.kixel.ai/demo` at line 21)
- `gallery/src/demos.ts` — the `watch` entry's `title`, `summary`, `broadcast: "tos.hang"` and `href: "https://moq.watch/demo/tos.hang"`, plus a new `gallery/public/posters/watch.jpg`

Non-goals:
- Do not churn synthetic unit-test fixtures (`sites/lib/{route,share,worker}.test.ts and sites/lib/try.isolated.test.ts`, `hang/app/src/components/stream.dom.test.ts`).

Verification when executing:
- Confirm `curl -fsS https://cdn.kixel.ai/fetch/demo/tos.hang/catalog.json` returns HTTP 200 with both video and audio tracks.
- Run `just ci`.
- After merging to `main` (which deploys `hang.live` to live and `moq.watch` only to staging via the separate deploy workflows), run the `Deploy Sites` workflow via `workflow_dispatch` with `sites_env=live` so production `moq.watch` updates.
- Confirm the production `moq.watch` landing-page usage link points to `/demo/tos.hang`, and exercise live playback on `moq.watch` (`/demo/tos.hang`) and `hang.live` ("Add demo stream" solo tile) before retiring `bbb.hang`.

## Waiting

- moq-dev/moq.pro: `demo/tos.hang` must be live on `cdn.kixel.ai` (from `moq-dev/moq.pro`'s `quest/m2/yc-launch-wedges/demo-tos-stream.md`) before cutting over `moq.watch` and `hang.live`; verify with `curl -fsS https://cdn.kixel.ai/fetch/demo/tos.hang/catalog.json` returning HTTP 200 with video and audio tracks and confirm live browser playback.

## Closes

- [moq-dev/demos#34](https://github.com/moq-dev/demos/issues/34)
