import { media } from "@moq/demo-ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";
import { routing } from "../lib/dev";

// moq.watch — a static Vite build of the @moq/watch player. The Worker in
// ../lib/worker.ts serves the dist/ output.
export default defineConfig({
	// Both dev servers can run at once, and by default would overwrite each other's optimized dependencies.
	cacheDir: "node_modules/.vite",
	// Both sites read the same public settings from sites/.env.*.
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
