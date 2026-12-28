import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
	plugins: [solid()],
	build: { target: "esnext" },
	server: { hmr: false },
	optimizeDeps: { exclude: ["@moq/libav"] },
});
