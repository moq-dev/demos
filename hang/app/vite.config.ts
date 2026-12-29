import * as path from "node:path";
import solid from "@solidjs/vite-plugin";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import glsl from "vite-plugin-glsl";

import { roomTokens } from "./dev/room-tokens.ts";

// https://vite.dev/config/
export default defineConfig(() => {
	return {
		build: {
			target: "esnext",
			sourcemap: process.env.NODE_ENV === "production" ? false : ("inline" as const),
			rolldownOptions: {
				input: "index.html",
			},
		},
		optimizeDeps: {
			exclude: ["@moq/libav"],
		},

		worker: {
			format: "es" as const,
		},

		plugins: [
			glsl({
				minify: process.env.NODE_ENV === "production",
			}),
			solid(),
			tailwindcss(),
			roomTokens(),
		],

		resolve: {
			dedupe: ["solid-js", "@solidjs/web"],
		},

		server: {
			port: Number(process.env.PORT || 1420),
			open: true,
			strictPort: Boolean(process.env.PORT),
			hmr: false,
			fs: {
				allow: [
					".",
					// Allow access to workspace node_modules
					path.resolve("../../node_modules"),
				],
			},
		},
	};
});
