# [XS] Add a QR code for the watch link on moq.pub

## Goal

When `moq.pub` creates a private `try` broadcast, it renders a compact inline SVG QR code alongside the `Watch link (share this)` bar encoding only the bare `moq.watch` URL (never the `?jwt=` publish URL), so an evaluator publishing from a laptop can scan with their phone and verify sub-second glass-to-glass MoQ latency in five seconds.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Add a QR code for the watch link on `moq.pub` and skip multi-stream grid URLs on `moq.watch` (rejected: adding multi-stream mosaic URLs to `moq.watch`).

Implementation guidance:
- Generate the QR code client-side as crisp inline SVG (using a tiny zero-DOM-dep encoder or small module bundled in `sites/`) inside `sites/pub/src/main.ts` when `broadcast.project === "try"` and the share bar is shown.
- Ensure the encoded value is strictly `share.href` (the bare `moq.watch` path without any `?jwt=` publish token) and include a subtle toggle or compact layout so it never crowds small phone viewports or embedded views.
- Add unit tests in `sites/` verifying the QR encodes only the watch URL and omits any publish token.
