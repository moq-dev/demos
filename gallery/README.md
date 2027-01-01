# demo.moq.dev

One page for every demo in this repository, at [demo.moq.dev](https://demo.moq.dev). Fleet and MoQ Boy have full-width pages here. The rest link to where they live.

[`src/demos.ts`](src/demos.ts) is the list. The pages, navigation and [`/demos.json`](https://demo.moq.dev/demos.json) (for agents and other sites) are rendered from it at build time, and a test fails when a demo's directory is missing from it.

## List a demo

1. Add an entry to `demos` in `src/demos.ts`: `kind: "link"` for a demo on another site, or `kind: "page"` for an [embed](../shared/ui/EMBED.md) to mount here. A demo with no public instance goes in `local`.
2. For a new embed, add its package to `package.json` and its loader to `src/elements.ts`.
3. Save a 1280×720 picture of it as `public/posters/<slug>.jpg`. The first page in the list is featured, and its poster stands in until it plays.

`broadcast` is the demo's path on the relay. The index shows a **Live** badge while the relay announces something there. A hidden tab stops watching, and corrects its badges when it is shown again.

## Commands

From the repository root:

```bash
just gallery-dev     # dev server, playing the live demos. Set VITE_RELAY_URL to use another relay
just gallery-smoke   # open every page through a private relay in headless Chromium
just gallery-build
```

Check a deployment with `nix develop .#smoke --command bun run --cwd gallery smoke https://demo.moq.dev`.

## Deploy

[Deploy Gallery](../.github/workflows/deploy-gallery.yml) runs on pushes to `main` that change this site or a demo it mounts. It uploads a version that takes no traffic, smokes it on its preview URL, and only then sends visitors to it. The smoke needs the relay and a running demo, but no other site: it blocks every site we link to. To roll back, promote an earlier version:

```bash
nix develop .#web --command wrangler versions list --cwd gallery --env live
nix develop .#web --command wrangler versions deploy <version-id>@100% --cwd gallery --env live --yes
```
