# Embedding a demo

Every interactive demo is a custom element another page can mount on a small stage: no page chrome, no `<iframe>`, and the page's own colors.

```html
<script type="module">
	import "@moq/demo-boy/element";
</script>

<moq-boy compact url="https://relay.example.com/demo"></moq-boy>
```

| Package | `./element` | `./embed` |
| --- | --- | --- |
| `@moq/demo-boy` | `<moq-boy>` | `Game`, `players`, `KEY_MAP`, `Gamepads` |
| `@moq/demo-carla` | `<moq-carla>` | `Truck`, `Interaction`, `applyKeys`, `CAMERAS` |
| `@moq/demo-stage` | `<moq-stage>` | `Stage`, `decodeState`, `Manifest` |
| `@moq/demo-voice` | `<moq-voice>` | `VoiceSession`, `CallLog`, `Timeline`, `STATUS`, `caller`, `agent` |
| `@moq/demo-fleet` | `<moq-fleet>` | `FleetController`, `FleetControl`, `mapKeyboard`, `mapGamepad` |

- `./element` registers the element and default-exports its class. Import it in the browser only: it needs `HTMLElement`.
- `./embed` is the demo without its UI, for a page that draws its own controls. It registers nothing and touches no DOM.

Import only these subpaths. Files under `src/` move without notice.

## Attributes

Each element adds its own attributes, listed on its class. All of them share three:

| Attribute | Meaning |
| --- | --- |
| `url` | Relay URL of the element's own connection. Unset, it dials nothing. |
| `compact` | Fill a 16:9 stage instead of laying out a page section. |
| `paused` | Stay idle and show a play button, which removes the attribute. |

Each is also a property (`el.url`, `el.compact`, `el.paused`). The demo-specific properties are `prefixPath` (the `prefix` attribute), `prefixGame`, and `prefixViewer` on Boy, `broadcast` on Stage, and `siteKey` and `tokenUrl` on Voice.

On compact-default elements, `full` selects the full layout. If both `full` and `compact` are present when the browser upgrades existing markup, `full` wins. After construction, the last layout write wins even before attachment.

An invalid URL or path immediately stops playback, even on a lent connection. JavaScript setters throw synchronously. The browser reports exceptions from HTML attribute changes to the page's error handler. Correct or clear each invalid input to resume. Assign `undefined` to reset a path or URL. Setting `el.url` only updates the element's own relay and does not copy the URL into the markup.

## When it plays

An idle element dials nothing, subscribes to nothing, publishes nothing, and listens for no input. It is idle while any of these hold:

- it is outside the document,
- it is `paused`,
- an attribute holds an invalid value,
- it is `compact` and off screen,
- the tab is hidden (`document.hidden`), except a full-layout element with active background audio (`<moq-voice full>`, and `<moq-boy>` while its sound is on).

Going idle releases held controls and ends a voice call. Start a stage `paused` to spend nothing until the visitor asks.

A compact stage shares its page, so it also:

- starts without sound,
- takes keys only when aimed at it and gamepads only while it has focus, and never takes focus by itself,
- leaves the page's URL alone,
- asks for a microphone only after a click.

## Lending a connection

A page with its own `Moq.Connection` can lend it, so several demos share one session:

```ts
const stage = document.createElement("moq-fleet");
stage.compact = true;
stage.connection = connection; // assign undefined to take it back
```

The element never dials, configures, or closes a lent connection. Its own connection is allocated only when needed (never when a lent connection is assigned before mounting or reading `el.connection`) and closed when the element disconnects or receives a lent connection. The page keeps the connection open for as long as it wants the demo to play, and its URL and token must reach the demo's paths. Lend the connection before adding the element to the document, or the element dials its `url` first.

The page retains the original `Moq.Connection` through `el.connection`. A player receives a frozen `BorrowedConnection` through `stage.connection`. It can observe `url`, `status`, `error`, `origin`, `probe`, `transport`, `liveness`, `sample`, `viewers`, and `allocator`, and call `announced()` or `stats()`. Disconnected readings may be undefined. Subscribe to `probe` only while showing RTT and to `sample` only while showing detailed transport counters. The shared `NetworkStatsHud` from `@moq/demo-ui/stats` manages those subscriptions for its parent effect. URL reads return copies. The view exposes no way to close, disable, or retarget the relay.

## Size

A compact element fills its container's width at 16:9 and is laid out for 400px and up. Size it like any element; the page's rules win over the element's own:

```css
moq-boy {
	height: 100%;
	aspect-ratio: auto;
}
```

Never put padding on a compact element. It shrinks the stage.

## Theme

Set these on any ancestor, usually `:root`, and the demo takes them on. Each falls back to Midnight Tide.

| Tokens | Used for |
| --- | --- |
| `--color-bg`, `--color-surface`, `--color-surface-2` | Backgrounds |
| `--color-line`, `--color-line-strong` | Borders |
| `--color-ink`, `--color-ink-2`, `--color-ink-3` | Text, strongest first |
| `--color-accent`, `--color-accent-ink`, `--color-accent-soft`, `--color-on-accent` | Actions, live state, and text on them |
| `--color-marker` | Other people and warnings (optional) |
| `--font-sans`, `--font-display`, `--font-mono` | Type |

Tailwind drops theme variables that no class uses, and a demo's shadow root is not scanned. Declare them with `@theme static`.

`EmbedElement` prepends [`embed.css`](src/embed.css) to every demo stylesheet. Its [`theme.css`](src/theme.css) reads each token once into a private alias (`--_bg: var(--color-bg, #06121f)`). Style with the aliases. The constructor rejects demo stylesheets that declare `--color-*` or `--font-*`, since a declaration on `:host` overrides the page's branding. References and comments are fine.

A demo that mounts `NetworkStatsHud` places it with these properties, set on any ancestor of the HUD.

| Property | Default |
| --- | --- |
| `--_stats-position`, `--_stats-inset` | `absolute`, in the top right corner |
| `--_stats-pill-height` | `2rem`, or `44px` on a touch screen |
| `--_stats-pill-radius` | `2rem` |
| `--_stats-label` | `inline`. Set `none` to show only the pill's icon. |
| `--_stats-panel-inset` | Below the pill, aligned to its right edge |
| `--_stats-panel-height` | The tallest the open panel may grow |

Its styles are in `@layer network-stats`, so an unlayered rule in the demo's stylesheet always wins. That includes a bare `button` rule: put resets like it in a layer of their own.

## Host build

### Use published npm packages

A host can install the five published npm packages (`@moq/demo-ui` and the four active demo embeds) without a git submodule:

```sh
bun add @moq/demo-ui @moq/demo-boy @moq/demo-voice @moq/demo-fleet @moq/demo-stage
```

Import the same `./element` and `./embed` subpaths shown above. Keep one lockfile
for the host and inspect it after every update. There must be one resolved
`@moq/net` entry shared by `@moq/demo-ui` and the demo packages, with no linked
workspace copies. The host still owns the `/assets/` deployment (needed both
under a strict CSP that disallows `blob:` worklets and for the `@moq/libav`
audio fallback in browsers without native WebCodecs audio): configure the
`@moq/watch` and `@moq/publish` asset helpers before mounting an element and
serve the generated files from the origin's `/assets/` path as described below.

Voice hosts also need to deploy `@moq/demo-voice/worker` at `/voice/token`, pass
the `url` and `site-key` attributes, and keep the Turnstile and Worker routes on
the same origin. A Wrangler dry run should include that Worker before a host
release.

### Use a git submodule

Hosts such as moq.dev and kixel.ai can alternatively pin the demos to a commit and bundle their TypeScript source with Vite. The source uses Vite's `?inline` and `?raw` imports.

```sh
git submodule add https://github.com/moq-dev/demos.git demos
# On a fresh checkout, including CI
git submodule update --init demos
```

Add `shared/ui` and the demos you use to the host's workspace. For example, merge these fields into the host's `package.json` for MoQ Boy with Bun.

```json
{
  "workspaces": ["demos/shared/ui", "demos/boy/web"],
  "dependencies": {
    "@moq/demo-ui": "workspace:*",
    "@moq/demo-boy": "workspace:*"
  }
}
```

Run `bun install` once at the host root and commit the host lockfile with the submodule pin. A separate install inside `demos/` can give the elements a second copy of `@moq/net`. A lent `Moq.Connection` must come from the same module instance the element uses.

If the host also pins `moq/` as a submodule, include its JS packages in that same workspace (for example, `moq/js/net` and `moq/js/signals`). Use `workspace:*` for the host's direct dependencies and align the submodule revisions so the local versions satisfy the demos' `@moq/*` ranges. Check the lockfile for duplicate resolutions after each update. In particular, `@moq/net` must resolve to the same file from the host, `demos/shared/ui`, and the demo.

### Host media under a strict CSP

For a page that disallows `blob:` worklets, add the media packages the page uses as direct dependencies of the Vite app. Use their published packages or, for a local `moq/` checkout, register their built `moq/js/watch/dist` and `moq/js/publish/dist` packages as workspaces in place of the source packages. The plugin resolves each package from Vite's `root` and needs an `assets/` directory beside its entry point.

```ts
// vite.config.ts
import { media } from "@moq/demo-ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [media("@moq/watch", "@moq/publish")],
});
```

In the browser, configure each package once before registering elements that might start media. Omit unused packages from both snippets.

```ts
import { assets as publishAssets } from "@moq/publish";
import { assets as watchAssets } from "@moq/watch";

watchAssets("/assets/");
publishAssets("/assets/");
await import("@moq/demo-boy/element");
```

The plugin serves `/assets/` in development and emits the same files under `dist/assets/` on build. Identical files are shared. Conflicting filenames or missing assets stop startup or build. Deploy that directory at the origin's `/assets/` on every upgrade. Allow same-origin scripts, workers, and fetches in the CSP and serve `.js` and `.mjs` as JavaScript and `.wasm` as `application/wasm`. The libav fallback also needs permission to compile WebAssembly (`'wasm-unsafe-eval'` in `script-src`).

### Voice

- `<moq-voice>` defaults to a compact 16:9 stage with the cat, reply buffer, and latest caption. Set `full` for a page section with the complete transcript, packet underlines, and legend. The full layout stays active off screen and in a hidden tab so voice calls carry on in the background. Both layouts use plain DOM and the shared theme.
- `url`, or the lent connection, is the voice relay project, read only for whether the agent is free. Each call dials its own connection with a one-call token.
- Tokens come from `@moq/demo-voice/worker`, served by the page's own origin at `token-url` (default `/voice/token`). The Worker sends no CORS headers.
- `site-key` is the page's Turnstile site key. The widget renders in the element's light DOM, where Turnstile can find it.
- Import `@moq/demo-voice/element` to register the element and choose the layout and worklet location yourself.

For custom controls, import `VoiceSession` from `@moq/demo-voice/embed`. It starts following capacity immediately. Pass the host's connection and an async `challenge(signal)` function that renders Turnstile, resolves with its token, and removes the widget when the signal aborts. The controller posts the token to `tokenUrl` and handles the call. No element registration is needed.

```ts
const session = new VoiceSession({ connection, challenge });
const unsubscribe = session.state.watch(showCallState);
// Invoke session.start() on a user gesture. session.stop() allows another call.
// When the host unmounts, release the status subscription too.
unsubscribe();
session.close();
```

`session.agent`, `remaining`, `transcript`, `voice`, `outcome`, and `log` are also readable signals. The log updates in place and remains available after hangup. An optional `replyOrigin(effect, connection, name)` may supply the player's read origin for the duration of a call.

`session.callConnection` exposes a frozen borrowed view during a call, with the token removed from its URL. `session.mediaStats()` reads current caller and agent counters. The HUD returns to the status connection after hangup.

`session.freeze(durationMs)` pauses incoming reply media while buffered audio keeps playing, and `freezeRemaining` counts down the seconds. It works only while `freezeAvailable` is true, which it never is with a custom `replyOrigin`.

## Adding a demo

1. Extend `EmbedElement` from `@moq/demo-ui/embed`. Pass a `connect` that creates its connection and a `play` that renders into the stage and returns a cleanup. Use the stage's borrowed connection. If mounting throws, the base disables its own connection before rethrowing.
2. Declare demo attributes with `Attr.path(defaultPath?)`, `Attr.flag()`, or `Attr.string(validate?)`. A validator throws to refuse a value. Pass the descriptor map as `attributes` and include every key alongside `EMBED_ATTRIBUTES` in `static observedAttributes`. Construction fails if any are missing. Read the parsed signals from `this.values` and route property setters through `this.setValue`. The base owns `attributeChangedCallback` and handles refusal and recovery.
3. Choose a `layout`. The default, `full-default`, fills a page unless `compact` is set. Use `compact-only` for a stage with no full layout. Use `compact-default` to start compact and let hosts select the full layout with `full` or `el.compact = false`. Set `backgroundAudio` (a boolean or reactive `Getter<boolean>`) only when the full layout should keep playing while `document.hidden` is true.
4. Pass only the demo's CSS. Lay out the compact stage under `:host([compact])`, with `@container embed` queries for narrow ones.
5. Export `./element` and `./embed`, and run `testEmbedContract` from [`shared/test/test-dom.ts`](../test/test-dom.ts) (import it by relative path) over both in `src/contract.isolated.test.ts`. It checks this page's promises: idling, the lent connection, and the theme.

For example, a player can subscribe to `this.values.broadcast` for the lifetime of a stage.

```ts
const attributes = { broadcast: Attr.path("demo/live") };

class Demo extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor() {
		super({
			name: "Demo", css, attributes,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (stage) => mount(stage, this.values.broadcast),
		});
	}

	get broadcast() {
		return this.values.broadcast.peek();
	}

	set broadcast(value: string | undefined) {
		this.setValue("broadcast", value);
	}
}
```
