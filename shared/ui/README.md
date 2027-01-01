# @moq/demo-ui

Build a custom element that shares its host page's theme and Media over QUIC connection. The [embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md) covers playback, connection ownership, styling and a complete element example.

- `@moq/demo-ui/embed` provides `EmbedElement`, attribute parsers and the read-only connection interface.
- `@moq/demo-ui/control` provides `ControlPublisher` and `LeaseClient` for interactive demos.
- `@moq/demo-ui/gamepad` provides `pollGamepads`, which schedules no frame until a gamepad is connected and the demo has focus.
- `@moq/demo-ui/stats` provides `NetworkStatsHud` for a live RTT, bitrate and transport readout with expandable diagnostics.
- `@moq/demo-ui` exports formatting helpers, sparklines and the DOM helpers also available from `@moq/demo-ui/dom`.
- `@moq/demo-ui/theme.css` maps host tokens to theme defaults. `@moq/demo-ui/embed.css` includes that theme and the stage layout.

For pages that host media worklets under a strict content security policy, add the media packages to your app and use the optional Vite plugin in the build config.

```ts
import { media } from "@moq/demo-ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";

export default defineConfig({ plugins: [media("@moq/watch", "@moq/publish")] });
```

Call each media package's `assets("/assets/")` in the browser before starting playback or capture. See [hosting media under a strict CSP](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md#host-media-under-a-strict-csp).
