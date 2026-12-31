# [S] Clean up @moq/demo-voice pre-publish API surface

## Goal

Remove the temporary Astro SSR shim from `voice/src/cat.ts` (`#123`) and delete the unused `@moq/demo-voice` `"."` root export (`voice/src/index.ts`) along with the Voice-specific `import.meta.env.PUBLIC_VOICE_*` / `PUBLIC_TURNSTILE_SITE_KEY` defines in `shared/package.ts` before `@moq/demo-voice@0.1.0` is published to npm.

Non-goals: changing `<moq-voice>`, `<moq-cat>`, `mountCat`, `@moq/demo-voice/embed`, `@moq/demo-voice/lib`, or `@moq/demo-voice/worker` runtime behavior.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Remove both the temporary Astro `{ t: string }` SSR shim in `voice/src/cat.ts` (`#123`) and the unused `@moq/demo-voice` `"."` root export (`voice/src/index.ts`) before publishing v0.1.0 to npm so `@moq/demo-voice` matches `@moq/demo-{boy,fleet,stage}` (`./element`, `./embed`, plus `./cat`, `./lib`, `./worker`) without an immediate post-publish breaking change or Voice-specific defines in `shared/package.ts` (rejected: deleting only the Cat SSR shim while keeping `"."`; deferring `#123` until after initial npm publish).

Context:
- `moq-dev/moq.dev#447` is closed: `moq.dev/src/components/cat.astro` already mounts `<moq-cat babble>` with `import "@moq/demo-voice/cat"`, and `moq.dev/src/components/voice-demo.astro` already mounts `<moq-voice full>` with `import("@moq/demo-voice/element")`.
- Code search across `moq-dev` and `kixel-ai` confirmed zero remaining callers of `@moq/demo-voice` root (`.`) or `Cat()`'s `{ t: string }` SSR return.
- `voice/src/index.ts` is the only file in the five npm packages referencing `import.meta.env.PUBLIC_VOICE_*` / `PUBLIC_TURNSTILE_SITE_KEY`, which forced hardcoded Voice `define` entries into `shared/package.ts`.

Implementation guidance:
- **`voice/src/cat.ts`:** Delete the `export default function Cat(...)` Astro `{ t: string }` SSR shim; keep `mountCat` and the `<moq-cat>` custom element registration intact. Update `voice/src/mouth.isolated.test.ts` to test `<moq-cat>` / `mountCat` directly without the removed default factory.
- **`voice/src/index.ts` & `voice/package.json`:** Delete `voice/src/index.ts` and remove `"."` from `exports` and `./src/index.ts` from `sideEffects` in `voice/package.json`. Remove `VoiceDemo` wrapper assertions from `voice/src/element.isolated.test.ts` and `shared/test/consumer/browser.ts` while keeping full coverage of `@moq/demo-voice/element`, `/embed`, `/cat`, `/lib`, and `/worker`.
- **`shared/package.ts`:** Delete the three hardcoded `import.meta.env.PUBLIC_VOICE_PROJECT`, `PUBLIC_VOICE_RELAY_URL`, and `PUBLIC_TURNSTILE_SITE_KEY` `define` lines in `stage()` (`validate()` continues to reject any `import.meta.env` in staged package output).
- **Docs & verification:** Update any `voice/README.md` or `shared/ui/EMBED.md` examples referencing the removed `"."` root import, then run `just ci`, `just check-pack-consumer`, and `just voice-smoke`.

## Closes

- [#123](https://github.com/moq-dev/demos/issues/123)

## Related

- [Publish @moq/demo-ui and active @moq/demo-* embeds to npm](/quest/m2/npm-embed-publish.md) - gated on this cleanup before publishing `@moq/demo-voice@0.1.0`
