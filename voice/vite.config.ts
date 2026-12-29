import { defineConfig } from "vite";

export default defineConfig({
	build: { target: "esnext" },
	server: { hmr: false },
	optimizeDeps: { exclude: ["@moq/libav"] },
});
