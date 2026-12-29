import { media } from "@moq-demos/ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";
import { routing } from "../lib/dev";

// moq.pub — a static Vite build of the @moq/publish player. The Worker in
// ../lib/worker.ts serves the dist/ output.
export default defineConfig({
	// Both dev servers can run at once, and by default would overwrite each other's optimized dependencies.
	cacheDir: "node_modules/.vite",
	// Share the repo-root .env files with the Astro site, which means Astro's
	// PUBLIC_ prefix rather than Vite's default VITE_.
	envDir: "..",
	envPrefix: "PUBLIC_",
	plugins: [routing(), media("@moq/publish")],
	build: {
		target: "esnext",
		outDir: "dist",
		emptyOutDir: true,
	},
	server: {
		port: Number(process.env.PORT || 5174),
		strictPort: Boolean(process.env.PORT),
		// sites/lib is shared with moq.watch, so it lives outside this root.
		fs: { allow: ["../.."] },
	},
});
