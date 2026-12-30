import { media } from "@moq/demo-ui/vite-plugin-moq-assets";
import { defineConfig } from "vite";

export default defineConfig({
	plugins: [media("@moq/watch", "@moq/publish")],
	build: { rolldownOptions: { input: "main.ts" } },
});
