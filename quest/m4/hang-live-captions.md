# [M] Live captions from kixel.ai transcripts

## Goal

A viewer who turns on captions in `hang.live` sees each remote participant's speech as captions on that participant's tile, trailing their audio by no more than the transcriber's measured lag. The text comes from the transcript rendition `kixel.ai` publishes for each Hang broadcast, not from anything running in the speaker's browser. Captions are off by default for every viewer.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/live-captions.md` (updated for `moq-dev/demos` consuming published `@moq/*` packages).

Decided 2026-11-26 (maintainer, `/quest-run`):
- ✅ Close [moq-dev/hang.live#65](https://github.com/moq-dev/hang.live/pull/65) (in-browser Whisper captions) and carry its watch-side UI into this quest (rejected: land in-browser captions as an interim; strip #65 to its watch side only). Why: speech-to-text comes from `kixel.ai` transcription (`moq-transcribe`), so #65's publisher would be deleted soon after landing.
- ✅ Source-language captions first, translation once the upstream translator runs on `kixel.ai`; one transcription rule for every Hang room, with captions off by default per viewer; no captions in encrypted rooms (rejected: a per-room opt-in; holding captions until translation lands).

Decided 2026-12-12 (maintainer, `/quest-run`):
- ✅ Re-root room tokens at `RELAY_PREFIX`, granting subscribe on `<room>` plus wherever `kixel.ai` announces that room's transcripts, and publish on `<room>/<identity>` (rejected: having `kixel.ai` announce transcripts beneath the room root; opening a second subscribe-only connection for transcripts). Version the join contract so an already-joined tab keeps receiving grants under the old room root at renewal and only updated clients opt into the new root. If upstream names the derivative beneath its source (like `<source>/transcode.hang`), existing tokens already cover it and no re-root is needed.

Implementation guidance:
- Watch each remote tile's derivative catalog `transcript` text rendition (`role: "caption"`) while captions are on, rendering with `@moq/watch`'s `Text.Renderer` into a DOM overlay that follows the tile; turning captions off drops the subscription so `kixel.ai` stops transcribing on demand.
- Reuse the watch-side UI pieces from `moq-dev/hang.live` commit `7d1f56f` (CC toggle defaulting to off under a fresh storage key, per-tile overlay + language picker, and keeping audio decoding on the tile's clock while captions show even when room audio is muted).
- Name `kixel.ai` and its launch STT backend (Deepgram Nova-3) as transcription processors on `hang/app/src/privacy.tsx`.
- Measure real caption lag (phrase audio playout to caption render) and add a scheduled/post-deploy check verifying transcript frames arrive against the production relay.

## Waiting

- kixel.ai: run hosted transcription with a rule matching Hang's broadcasts. The maintainer advances it. Check: subscribing to a Hang broadcast's derivative catalog on the production relay lists a transcript rendition.
