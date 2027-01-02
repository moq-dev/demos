# [XS] Restore Quest reference and update verification triggers in AGENTS.md

## Goal

Restore the canonical Quest reference in `AGENTS.md` via `quest init` so Quest repository hooks and session records run on this checkout, and update `AGENTS.md`'s verification triggers so agents run `just prove` / `snek upload --check` on `rattle/` edits, `just fuzz-wire` on Fleet and `moq-demos-common` wire edits, and `just check-pack-consumer` on root `tsconfig.json` changes.

## Plan

Implementation guidance:
- Run `quest init` and compare the generated root reference, `CLAUDE.md` handoff, and any skill stubs against another opted-in repo; keep only the smallest canonical Quest reference in `AGENTS.md` and drop any unrelated generated changes.
- Update `AGENTS.md`'s verification triggers (keeping the file terse):
  - Add a trigger for `rattle/` and `snek.toml` (`just prove` when changing `.rt`/`.antt` sources, plus `snek upload --check` before pushing so post-merge `check.yml` does not fail).
  - Expand `just fuzz-wire`'s trigger beyond Stage to include Fleet (`fleet/web/src/wire.ts`, `fleet/worker`, `fleet/fixtures/*.json`) and `shared/rs` (`moq-demos-common`), matching `justfile`.
  - Add root `tsconfig.json` to `just check-pack-consumer`'s path trigger.
- Because this PR edits `AGENTS.md`, request maintainer sign-off in the implementing PR before landing.

Verification when executing:
- Run `quest check` and `just ci`.

## Closes

- [#210](https://github.com/moq-dev/demos/issues/210)

## Related

- [Harden CI quest checks, npm release semver guards, pre-push hooks, and invariants](/quest/m2/harden-ci-release-hooks-and-invariants.md) - closes the remaining CI and hook enforcement gaps mechanically
