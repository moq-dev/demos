import { media } from "@moq/demo-ui/vite-plugin-moq-assets";
import { defineConfig, loadEnv } from "vite";
import { RELAY } from "./src/demos.ts";
import { pages } from "./src/plugin.ts";

export default defineConfig(({ mode }) => ({
	appType: "mpa",
	plugins: [
		pages(loadEnv(mode, import.meta.dirname, "VITE_").VITE_RELAY_URL ?? RELAY),
		// Stage, Fleet and Boy all play media through this package.
		media("@moq/watch"),
	],
	build: { target: "esnext" },
	server: {
		port: Number(process.env.PORT || 5173),
		strictPort: Boolean(process.env.PORT),
	},
	// The rendered pages are not files the scanner can find, and a dependency found late reloads the page.
	optimizeDeps: { entries: ["src/main.ts"], exclude: ["@moq/libav"] },
}));
