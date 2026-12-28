// Vite's `?inline`, for this package's own tests. Consumers use `vite/client`.
declare module "*.css?inline" {
	const css: string;
	export default css;
}
