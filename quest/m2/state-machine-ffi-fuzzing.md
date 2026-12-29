# [M] Add property-based state-machine, C-FFI, and Worker security oracles

## Goal

Prove exclusive-lease/demand state-machine invariants (`shared/rs`, `fleet/worker`, `stage/`), C-FFI memory/FD/lease safety (`shared/gpu-bridge`), and Cloudflare Worker token-scoping/secret-redaction invariants (`hang/app/worker`, `voice/worker`, `sites/lib/worker`) under arbitrary adversarial operation sequences using `proptest` state-machine models, Miri/fuzz harnesses, and `fast-check` Worker property suites.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Split property/fuzz verification into two parallel `[M]` quests—[`wire-differential-fuzzing.md`](/quest/m2/wire-differential-fuzzing.md) for cross-language wire protocols and this quest for stateful leases, unsafe C-FFI, and Worker security oracles.

Implementation guidance:
- **Lease & demand state-machine oracle (`shared/rs`):**
  - Add a `proptest` model-checking test over `ExclusiveLease` and `DemandGate` (`shared/rs/src/{lease,demand}.rs`) driving arbitrary sequences of: viewer joins/leaves, spoofing attempts (same `driverId`/`pilotId` with a different publisher identity), control heartbeats, `estop`/`reset`/`respawn`, monotonic clock advances across the 1 s heartbeat watchdog and 30 s unchanged-input idle deadline, and abrupt disconnects.
  - Assert against a small reference model at every step: at most one active owner per agent, spoofed publishers never renew/command/release an active lease, disconnect or expiry always clears `estop` and pending motion, unchanged heartbeats never reclaim an idle-expired lease, and `DemandGate` parks iff active demand count is zero.
- **C-FFI & Unix-socket safety harness (`shared/gpu-bridge`):**
  - Add a `proptest` state-machine test in `shared/gpu-bridge` driving arbitrary valid-lifetime sequences of `gpu_bridge_open`, `gpu_bridge_source_open`, `wanted`, `acquire`, `submit`, `cancel`, `fail`, `source_close`, and `bridge_close` (strictly respecting `gpu_bridge.h`'s C pointer-lifetime rules: invoke only on live handles, close every source before its bridge, and close each handle at most once, while fuzzing NULL pointers, bad `struct_size`, double-submit/double-cancel, zero/reused lease tokens, post-fail calls, and FD arrays built strictly from test-opened descriptors plus `-1` and duplicates—never arbitrary unowned process FD numbers).
  - Assert: `guard()` never unwinds across FFI, every FD passed to `gpu_bridge_source_open` is consumed and overwritten with `-1` even on failure (zero FD leaks), linear lease tokens can be consumed at most once, and slot accounting remains balanced.
  - Add `proptest` coverage for `shared/gpu-bridge/src/protocol.rs` Unix-socket binary framing against arbitrary/corrupted byte streams, plus a `just gpu-bridge-miri` (or optional Miri check) recipe running Miri over the pure-Rust FFI config/lease/protocol unit tests that do not require Linux Vulkan syscalls.
- **Worker security & secret-redaction property tests (`hang/app/worker`, `voice/worker`, `sites/lib`):**
  - Add `fast-check` property tests throwing arbitrary unicode, percent-encoded, dot-segment (`..`), slash-injected, control-char, and oversized room names / URLs / query strings / fragments at `hang/app/worker/room.ts`, `voice/worker/voice.ts`, and `sites/lib/worker.ts`.
  - Assert mechanically across all generated inputs: every minted JWT's `publish` and `subscribe` grants are strictly bounded to the validated room/session prefix (never parent/wildcard escapes); malformed requests matching a token-minting route (`POST /room/:room/(join|external)`, `POST /voice/token`) fail closed with `4xx`, while non-matching/fallback paths (e.g. `/room/a/b/join` returning `undefined` to static assets or `sites` SPA fallback) never mint a token; and raw signing keys, Turnstile secrets, `#jwt=` fragments, or query tokens never appear in HTTP response bodies, `console.error`/`console.warn` calls, or response headers—exempting `sites/lib/route.ts`'s intended legacy `302` redirect `Location` header (`/?project=...&name=...&jwt=...` -> `/<project>/<name>?jwt=...`) and asserting `Cache-Control: no-store` on authenticated redirects instead.
- **Keep `just ci` fast and deterministic:** Pin default seeds/case counts in `just ci` while supporting larger stress counts via env vars (`PROPTEST_CASES`, `FUZZ_CASES`).
- **Verification:** Run `just ci` and confirm all new `proptest` and `fast-check` suites pass cleanly without warnings or flakes.

## Related

- [Add cross-language differential and property tests for wire protocols](/quest/m2/wire-differential-fuzzing.md) - companion property/differential suite for binary & JSON wire formats
- [Add transparent, control-free OBS Browser Source mode to moq.watch](/quest/m2/moq-watch-obs-source.md) - adds strict `#jwt=` fragment auth and secret-redaction paths in `sites/`
