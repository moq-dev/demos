# moq-boy

A crowd-controlled Game Boy Color and NES emulator that streams video and audio over [Media over QUIC](https://moq.dev).

Viewers connect via the `<moq-boy>` element in [`../web/`](../web/) (`@moq/demo-boy`), watch with sub-second latency, and share button inputs. The emulator auto-pauses when nobody is watching. See [`../README.md`](../README.md) for supported consoles, reset voting, controls, and ROM hosting.

## Usage

From the repository root:

```bash
just boy-start path/to/game.gbc
# or directly:
cargo run --bin moq-boy --features openh264 -- --connect http://localhost:4443 --rom path/to/game.gbc
```

The `openh264` feature is required: a console's frame can be below hardware encoders' minimum size, so Cargo refuses to build the binary without the software encoder.

On Linux, the Nix package includes OpenH264 and jemalloc heap profiling. Building it also runs the emulator tests against the workspace lockfile.

```bash
nix build .#moq-boy
./result/bin/moq-boy --connect http://localhost:4443 --rom path/to/game.gbc
```

| Flag | Default | |
| --- | --- | --- |
| `--connect` | *(required)* | MoQ relay URL |
| `--rom` | *(required)* | path to `.gb`, `.gbc`, or `.nes` ROM |
| `--controllers` | `1` (GB/GBC) or `2` (NES) | controllers viewers can pick between (1–4 for NES) |
| `--name` | ROM filename stem | single-segment session name in the broadcast path |
| `--prefix` | `boy` | base path prefix deriving game and viewer prefixes |
| `--prefix-game` | `{prefix}/game` | prefix for game broadcasts (`{prefix-game}/{name}`) |
| `--prefix-viewer` | `{prefix}/viewer` | prefix for viewer broadcasts (`{prefix-viewer}/{name}/{viewer}`) |
| `--location` | | location label shown in viewer stats (e.g. `Dallas, TX`) |

## License

Dual-licensed under [Apache-2.0](../../LICENSE-APACHE) or [MIT](../../LICENSE-MIT), at your option.
