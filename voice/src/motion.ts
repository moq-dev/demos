// One switch for every looping animation. The motion toggle sets `.still`
// (paused) or `.moving` (played) on <html>; with neither, the OS reduced-motion setting decides.

const reducedMotion = () =>
	typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : undefined;

export function isStill() {
	if (typeof document === "undefined") return false;
	const root = document.documentElement;
	return root.classList.contains("still") || (!!reducedMotion()?.matches && !root.classList.contains("moving"));
}

export function whileLive(el: Element, run: (live: boolean) => void): () => void {
	let visible = false;
	let live: boolean | undefined;
	let stopped = false;
	const sync = () => {
		const next = visible && !document.hidden && !isStill();
		if (next === live) return;
		live = next;
		run(next);
	};
	const observer = new IntersectionObserver(([entry]) => {
		if (stopped) return;
		visible = entry.isIntersecting;
		sync();
	});
	observer.observe(el);
	const reduced = reducedMotion();
	document.addEventListener("visibilitychange", sync);
	document.addEventListener("motion", sync);
	reduced?.addEventListener("change", sync);
	sync();
	return () => {
		stopped = true;
		observer.disconnect();
		document.removeEventListener("visibilitychange", sync);
		document.removeEventListener("motion", sync);
		reduced?.removeEventListener("change", sync);
	};
}
