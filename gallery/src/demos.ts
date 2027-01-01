/**
 * Every demo in this repository. demo.moq.dev, its `/demos.json` and the README's table follow this list, and a test
 * fails when a demo's directory is missing from it.
 */

/** The public relay the demos run on. */
export const RELAY = "https://cdn.kixel.ai/demo";

interface Entry {
	title: string;
	summary: string;
	/** Its directory in this repository. */
	source: string;
}

/** A demo anyone can use right now. */
interface Live extends Entry {
	slug: string;
	/** The path on the demo relay whose announcement means it is running. Unset when it runs elsewhere. */
	broadcast?: string;
}

/** A demo with a page of its own here. */
export interface Page extends Live {
	kind: "page";
	/** The custom element, registered by `elements.ts`. */
	tag: "moq-boy" | "moq-fleet" | "moq-stage";
	attributes?: Record<string, string>;
	/** The published package holding the element. */
	package: string;
	controls: readonly string[];
	facts: readonly string[];
}

/** A demo that lives on another site. */
export interface Link extends Live {
	kind: "link";
	href: string;
}

export type Demo = Page | Link;

/** In display order. The first page plays live at the top of the index. */
export const demos: readonly Demo[] = [
	{
		kind: "page",
		slug: "stage",
		title: "Stage",
		summary:
			"A robot arm and a rover, simulated in MuJoCo and drawn on your GPU. Look around, or take control of either one.",
		source: "stage",
		broadcast: "stage/bay",
		tag: "moq-stage",
		package: "@moq/demo-stage",
		controls: [
			"Pick a robot, then Take control.",
			"Drive the rover with WASD, the arrow keys or a gamepad.",
			"Free cam orbits on drag, pans on right drag and flies with WASD.",
		],
		facts: [
			"The scene's glTF meshes and Gaussian splats download once, over MoQ.",
			"After that only poses are streamed, 30 times a second.",
			"The screen on the wall is live video from the arm's wrist camera, used as a texture.",
			"The simulation stops when nobody is watching.",
		],
	},
	{
		kind: "page",
		slug: "fleet",
		title: "Fleet",
		summary: "Sixteen cars, robots and drones share one yard. Pick one to see through its camera, then drive it.",
		source: "fleet",
		broadcast: "fleet/status",
		tag: "moq-fleet",
		package: "@moq/demo-fleet",
		controls: [
			"Pick a vehicle, then click its camera.",
			"Drive with WASD, the arrow keys or a gamepad. Space brakes.",
			"Drones climb with Shift, descend with Space and turn with Q and E.",
		],
		facts: [
			"One Godot 4 simulation renders every camera.",
			"A camera is only rendered and encoded while somebody watches it.",
			"Video is encoded on the GPU without copying frames to the CPU.",
			"One person drives a vehicle at a time. Let go and it drives itself again.",
		],
	},
	{
		kind: "page",
		slug: "boy",
		title: "MoQ Boy",
		summary: "Multiplayer (anarchy) Game Boy. Everyone watching a game shares the same controller.",
		source: "boy",
		broadcast: "boy",
		tag: "moq-boy",
		attributes: { "prefix-game": "boy", "prefix-viewer": "viewer/boy" },
		package: "@moq/demo-boy",
		controls: ["Click a game to play it.", "Use the keyboard, a gamepad or the buttons on screen."],
		facts: [
			"The emulators run on a remote server, not in your browser.",
			"Video, audio, button presses and the player list are all MoQ tracks.",
			"Games are discovered from the relay's announcements, with no other server involved.",
			"Nothing is emulated or encoded until somebody watches.",
		],
	},
	{
		kind: "link",
		slug: "voice",
		title: "Voice AI",
		summary: "Talk to a Pipecat voice agent. It sends its reply faster than real-time, and you can interrupt it.",
		source: "voice",
		href: "https://moq.dev/voice/",
	},
	{
		kind: "link",
		slug: "carla",
		title: "CARLA",
		summary: "Steer simulated trucks around a city. Cameras stream on demand, with controls on the same connection.",
		source: "carla",
		broadcast: "carla",
		href: "https://moq.dev/carla/",
	},
	{
		kind: "link",
		slug: "hang",
		title: "hang.live",
		summary: "A conferencing app with no WebRTC. You'll need a friend, or at least another tab.",
		source: "hang",
		href: "https://hang.live/",
	},
	{
		kind: "link",
		slug: "watch",
		title: "Big Buck Bunny",
		summary: 'A "live" broadcast of everybody\'s favorite rodent friend, in the moq.watch player.',
		source: "sites",
		broadcast: "bbb.hang",
		href: "https://moq.watch/demo/bbb.hang",
	},
	{
		kind: "link",
		slug: "publish",
		title: "Publish",
		summary: "Go live with your camera, microphone or screen, and share the link or QR code.",
		source: "sites",
		href: "https://moq.pub/",
	},
];

/** Demos with no public instance. Move one to `demos` once it runs in production. */
export const local: readonly Entry[] = [
	{
		title: "World",
		summary: "An interactive 3D world for testing world-model control and latency.",
		source: "world",
	},
	{
		title: "Point Cloud",
		summary: "A LiDAR and RGB-D warehouse, streamed as tiles for wherever you look.",
		source: "pointcloud",
	},
];
