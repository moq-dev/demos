// One switch for every looping animation. The motion toggle sets `.still`
// (paused) or `.moving` (played) on <html>; with neither, the OS reduced-motion setting decides.

const reducedMotion = () =>
	typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : undefined;

export function isStill() {
	if (typeof document === "undefined") return false;
	const root = document.documentElement;
	return root.classList.contains("still") || (!!reducedMotion()?.matches && !root.classList.contains("moving"));
}
