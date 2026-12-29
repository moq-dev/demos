import { media } from "@moq-demos/ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";
import { routing } from "../lib/dev";

// moq.watch — a static Vite build of the @moq/watch player. The Worker in
// ../lib/worker.ts serves the dist/ output.
export default defineConfig({
	// Both dev servers can run at once, and by default would overwrite each other's optimized dependencies.
	cacheDir: "node_modules/.vite",
	// Share the repo-root .env files with the Astro site, which means Astro's
	// PUBLIC_ prefix rather than Vite's default VITE_.
	envDir: "..",
	envPrefix: "PUBLIC_",
	plugins: [routing({ obs: true }), media("@moq/watch")],
	build: {
		target: "esnext",
		outDir: "dist",
		emptyOutDir: true,
		rollupOptions: {
			input: { index: "index.html", obs: "obs.html" },
		},
	},
	server: {
		port: Number(process.env.PORT || 5173),
		strictPort: Boolean(process.env.PORT),
		// sites/lib is shared with moq.pub, so it lives outside this root.
		fs: { allow: ["../.."] },
	},
});
