import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig({
	root: "src",
	envDir: resolve(import.meta.dirname),
	build: {
		target: "esnext",
		rollupOptions: {
			input: {
				main: resolve(import.meta.dirname, "src/index.html"),
			},
		},
	},
	server: {
		hmr: false,
	},
	optimizeDeps: {
		exclude: ["@moq/libav"],
	},
});
