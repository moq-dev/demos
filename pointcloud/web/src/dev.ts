import "./element.ts";

const element = document.querySelector("moq-pointcloud");
if (element) {
	const params = new URLSearchParams(location.search);
	element.compact = params.has("compact");
	element.paused = params.has("paused");
	const broadcast = params.get("broadcast");
	if (broadcast !== null) element.broadcast = broadcast;
	element.url = params.get("url") ?? import.meta.env.VITE_RELAY_URL ?? "http://localhost:4443";
}
