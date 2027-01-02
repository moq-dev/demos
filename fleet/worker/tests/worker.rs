//! The whole worker against mock simulator and GPU bridge sockets, and an in-process origin.
//!
//! The mock simulator only sends poses a test asks for, so each is one renewal tick.
#![cfg(target_os = "linux")]

use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use bytes::{Buf, Bytes};
use gpu_bridge::protocol::{Event, Frame, Request, VERSION};
use moq_fleet_worker::worker::{self, Options};
use moq_net::{Timescale, Timestamp, broadcast, origin, track};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

const SD: u8 = 0b01;
const HD: u8 = 0b10;

/// High profile parameter sets at `level`, as an encoder repeats them on every IDR.
fn parameter_sets(level: u8) -> Vec<u8> {
	let mut sets = vec![0, 0, 0, 1, 0x67, 0x64, 0x00, level];
	sets.extend([
		0xac, 0x24, 0x84, 0x01, 0x40, 0x16, 0xec, 0x04, 0x40, 0x00, 0x00, 0x03, 0x00, 0x40, 0x00, 0x00, 0x0c, 0x23,
		0xc6, 0x0c, 0x92,
	]);
	sets.extend([0, 0, 0, 1, 0x68, 0xee, 0x32, 0xc8, 0xb0]);
	sets
}

const LEVEL: u8 = 0x1f;

/// Fail a stuck test with a name instead of hanging it.
async fn soon<T>(what: &str, future: impl Future<Output = T>) -> T {
	tokio::time::timeout(Duration::from_secs(10), future)
		.await
		.unwrap_or_else(|_| panic!("timed out waiting for {what}"))
}

struct Sim {
	commands: Lines<BufReader<OwnedReadHalf>>,
	writer: OwnedWriteHalf,
	agents: Vec<Value>,
	seq: u64,
}

impl Sim {
	fn new(socket: UnixStream, agents: &[(&str, &str)]) -> Self {
		let (reader, writer) = socket.into_split();
		let agents = agents
			.iter()
			.map(|(id, kind)| {
				json!({"id":id,"kind":kind,"x":1.5,"y":0,"z":-2,"yaw":0,"pitch":0,"roll":0,"speed":3,
					"cmd_seq":null,"cameras": if *id == "robot-04" {vec![]} else {vec!["front"]},"sensors":["lidar","overlay"]})
			})
			.collect();
		Self {
			commands: BufReader::new(reader).lines(),
			writer,
			agents,
			seq: 0,
		}
	}

	async fn pose(&mut self) {
		self.seq += 1;
		let pose =
			json!({"type":"pose","seq":self.seq,"timestamp_us":self.seq * 33_333,"parked":false,"agents":self.agents});
		self.writer.write_all(format!("{pose}\n").as_bytes()).await.unwrap();
	}

	async fn command(&mut self) -> Value {
		let line = soon("a simulator command", self.commands.next_line()).await.unwrap();
		serde_json::from_str(&line.expect("the worker hung up")).unwrap()
	}
}

struct Bridge {
	reader: BufReader<OwnedReadHalf>,
	writer: OwnedWriteHalf,
	frame: u64,
}

impl Bridge {
	async fn new(socket: UnixStream) -> Self {
		let (reader, writer) = socket.into_split();
		let mut bridge = Self {
			reader: BufReader::new(reader),
			writer,
			frame: 0,
		};
		assert_eq!(bridge.request().await, Request::Hello { version: VERSION });
		bridge.send(Event::Hello { version: VERSION }).await;
		bridge
	}

	async fn send(&mut self, event: Event) {
		self.writer.write_all(&event.encode()).await.unwrap();
	}

	async fn read(&mut self) -> Request {
		let length = self.reader.read_u32_le().await.unwrap();
		let mut message = vec![0; length as usize];
		self.reader.read_exact(&mut message).await.unwrap();
		let mut message = Bytes::from(message);
		let kind = message.get_u8();
		Request::decode(kind, message).unwrap()
	}

	async fn request(&mut self) -> Request {
		soon("a bridge request", self.read()).await
	}

	/// The next request, which must be a demand.
	async fn demand(&mut self) -> (u32, u8) {
		match self.request().await {
			Request::Demand { id, renditions } => (id, renditions),
			other => panic!("expected a demand, got {other:?}"),
		}
	}

	/// A player switch may briefly want both tracks before shedding the old one.
	async fn switched(&mut self, id: u32, mask: u8) {
		let mut demand = self.demand().await;
		if demand == (id, SD | HD) {
			self.status(id, SD | HD).await;
			demand = self.demand().await;
		}
		assert_eq!(demand, (id, mask));
	}

	async fn status(&mut self, id: u32, granted: u8) {
		self.admission(id, granted, true).await;
	}

	async fn admission(&mut self, id: u32, granted: u8, reply: bool) {
		self.send(Event::Status {
			reply,
			id,
			sd: granted & SD != 0,
			hd: granted & HD != 0,
			message: String::new(),
		})
		.await;
	}

	async fn config(&mut self, id: u32, rendition: u8, level: u8) {
		self.send(Event::Config {
			id,
			rendition,
			init: parameter_sets(level).into(),
		})
		.await;
	}

	/// One IDR whose slice carries `marker`.
	async fn idr(&mut self, id: u32, rendition: u8, marker: u8) {
		self.frame += 1;
		let mut payload = parameter_sets(LEVEL);
		payload.extend([0, 0, 0, 1, 0x65, 0x88, 0x84, marker]);
		self.send(Event::Frame(Frame {
			id,
			rendition,
			frame: self.frame,
			timestamp_us: self.frame * 33_333,
			keyframe: true,
			payload: payload.into(),
		}))
		.await;
	}
}

struct Rig {
	sensor: UnixStream,
	sim: Sim,
	bridge: Bridge,
	published: origin::Consumer,
	viewers: origin::Producer,
	worker: JoinHandle<Result<()>>,
	_dir: tempfile::TempDir,
}

/// Start a worker, and leave it parked with every camera open.
async fn start(agents: &[(&str, &str)]) -> Rig {
	start_with(agents, Duration::from_secs(30)).await
}

async fn start_with(agents: &[(&str, &str)], idle: Duration) -> Rig {
	let dir = tempfile::tempdir().unwrap();
	let listen = |name: &str| UnixListener::bind(dir.path().join(name)).unwrap();
	let (sim_listener, bridge_listener) = (listen("sim"), listen("bridge"));
	let sensor = listen("sensor");
	let publish = moq_tokio::origin::spawn();
	let viewers = moq_tokio::origin::spawn();
	let mut entry = moq_mux::codec::h264::config(&parameter_sets(LEVEL)).unwrap();
	// A probe knows these. The parameter sets do not.
	entry.bitrate = Some(800_000);
	entry.framerate = Some(30.);
	let options = Options {
		sim_socket: dir.path().join("sim"),
		bridge_socket: dir.path().join("bridge"),
		sensor_socket: dir.path().join("sensor"),
		catalog: [entry.clone(), entry],
		// Slack for a busy machine. The unit tests cover the real second.
		watchdog: Duration::from_secs(3),
		idle,
	};
	let published = publish.consume();
	let incoming = viewers.consume();
	let worker = tokio::spawn(async move { worker::run(options, &publish, &incoming).await });

	let mut sim = Sim::new(sim_listener.accept().await.unwrap().0, agents);
	let mut bridge = Bridge::new(bridge_listener.accept().await.unwrap().0).await;
	assert_eq!(sim.command().await, json!({"type":"park","active":false}));
	sim.pose().await;
	for (index, (agent, _)) in agents.iter().filter(|(id, _)| *id != "robot-04").enumerate() {
		let Request::Open { id, name, renditions } = bridge.request().await else {
			panic!("expected an open");
		};
		assert_eq!((id, name), (index as u32 + 1, format!("{agent}/front")));
		assert_eq!(renditions, gpu_bridge::fleet_profiles());
	}
	assert_eq!(sim.command().await, json!({"type":"park","active":true}));
	Rig {
		sensor: sensor.accept().await.unwrap().0,
		sim,
		bridge,
		published,
		viewers,
		worker,
		_dir: dir,
	}
}

impl Rig {
	async fn broadcast(&self, path: &str) -> broadcast::Consumer {
		let mut following = self.published.follow(path, None).unwrap();
		soon(path, async {
			loop {
				if let Some(broadcast) = following.available().await.unwrap() {
					return broadcast;
				}
			}
		})
		.await
	}

	/// Subscribe to `fleet/status`, which wakes the simulator.
	async fn status(&mut self) -> Status {
		let mut status = self.status_quietly().await;
		assert_eq!(status.next().await["parked"], true);
		assert_eq!(self.sim.command().await, json!({"type":"park","active":false}));
		status
	}

	async fn status_quietly(&self) -> Status {
		let track = self.broadcast("fleet/status").await.track("status").unwrap();
		Status(moq_json::snapshot::Consumer::new(track, Default::default()))
	}

	async fn watch(&self, agent: &str, rendition: &str) -> track::Subscriber {
		let camera = self.broadcast(&format!("fleet/{agent}/front.hang")).await;
		soon("a subscription", camera.track(rendition).unwrap().subscribe(None))
			.await
			.unwrap()
	}

	/// Send a pose and return the status it produced.
	async fn tick(&mut self, status: &mut Status) -> Value {
		self.sim.pose().await;
		let timestamp_us = self.sim.seq * 33_333;
		status.until(|value| value["timestamp_us"] == timestamp_us).await
	}

	/// Tick until the status satisfies `done`.
	async fn tick_until(&mut self, status: &mut Status, done: impl Fn(&Value) -> bool) -> Value {
		for _ in 0..200 {
			let value = self.tick(status).await;
			if done(&value) {
				return value;
			}
			tokio::time::sleep(Duration::from_millis(5)).await;
		}
		panic!("the status never settled");
	}

	/// The bridge has nothing more to read, even after a few ticks.
	async fn no_demand(&mut self) {
		for _ in 0..3 {
			self.sim.pose().await;
		}
		let extra = tokio::time::timeout(Duration::from_millis(100), self.bridge.read()).await;
		assert!(extra.is_err(), "unexpected {extra:?}");
	}
}

struct Status(moq_json::snapshot::Consumer<Value>);

impl Status {
	async fn next(&mut self) -> Value {
		soon("a status", self.0.next())
			.await
			.unwrap()
			.expect("status ended")
			.value
	}

	async fn until(&mut self, done: impl Fn(&Value) -> bool) -> Value {
		loop {
			let value = self.next().await;
			if done(&value) {
				return value;
			}
		}
	}
}

fn video_state(status: &Value, agent: usize) -> &str {
	status["agents"][agent]["cameras"][0]["video_state"].as_str().unwrap()
}

/// A browser driving one agent.
struct Driver {
	demand: track::Demand,
	route: origin::Route,
	control: moq_json::snapshot::Producer<Value>,
	seq: u64,
}

impl Driver {
	fn new(viewers: &origin::Producer, path: &str) -> Self {
		let route = viewers
			.route(format!("viewer/fleet/{path}"), origin::RouteOptions::hidden())
			.unwrap();
		let info = track::Info::default()
			.with_timescale(Timescale::MICRO)
			.with_max_age(Duration::from_millis(250));
		let track = route.broadcast().create_track("control", info).unwrap();
		let config = moq_json::snapshot::Config::default().with_deltas(false);
		route.announce().unwrap();
		Self {
			demand: track.demand(),
			route,
			control: moq_json::snapshot::Producer::new(track, config),
			seq: 0,
		}
	}

	fn send(&mut self, mut value: Value) {
		self.seq += 1;
		value["seq"] = self.seq.into();
		value["sent_ms"] = (self.seq * 1000).into();
		self.control
			.update(&value, Timestamp::from_micros(self.seq * 1000).unwrap())
			.unwrap();
	}

	fn throttle(&mut self, throttle: f32) {
		self.send(json!({"type":"control","kind":"car","throttle":throttle,"steer":0,"brake":0}));
	}
}

async fn lidar(rig: &mut Rig, id: &str) -> track::Subscriber {
	let sensors = rig.broadcast(&format!("fleet/{id}/sensors")).await;
	let subscription = sensors.track("lidar").unwrap().subscribe(None).await.unwrap();
	assert_eq!(
		rig.sim.command().await,
		json!({"type":"sensor_demand","agent":id,"lidar":true,"overlay":false})
	);
	subscription
}

#[tokio::test]
async fn lidar_only_wakes_and_parks_without_opening_video() {
	let mut rig = start(&[("robot-04", "robot"), ("car1", "car")]).await;
	let broadcast = rig.broadcast("fleet/robot-04/sensors").await;
	let sub = broadcast.track("lidar").unwrap().subscribe(None).await.unwrap();
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":false}));
	assert_eq!(
		rig.sim.command().await,
		json!({"type":"sensor_demand","agent":"robot-04","lidar":true,"overlay":false})
	);
	rig.no_demand().await;
	drop(sub);
	assert_eq!(
		rig.sim.command().await,
		json!({"type":"sensor_demand","agent":"robot-04","lidar":false,"overlay":false})
	);
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
}

#[tokio::test]
async fn overlay_wakes_alone_and_tracks_lidar_independently() {
	let mut rig = start(&[("car-01", "car")]).await;
	let sensors = rig.broadcast("fleet/car-01/sensors").await;
	let mut sub = sensors.track("overlay").unwrap().subscribe(None).await.unwrap();
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":false}));
	let demand = |lidar, overlay| json!({"type":"sensor_demand","agent":"car-01","lidar":lidar,"overlay":overlay});
	assert_eq!(rig.sim.command().await, demand(false, true));
	rig.no_demand().await;
	let vectors: Value = serde_json::from_str(include_str!("../../fixtures/overlay.json")).unwrap();
	let mut expected = vectors["valid"][0].clone();
	rig.sim
		.writer
		.write_all(format!("{expected}\n").as_bytes())
		.await
		.unwrap();
	let mut group = soon("overlay", sub.newest_group()).await.unwrap().unwrap();
	let frame = group.read_frame().await.unwrap().unwrap();
	expected["timestamp_us"] = json!(frame.timestamp.as_micros().unwrap());
	assert_eq!(serde_json::from_slice::<Value>(&frame.payload).unwrap(), expected);
	assert!(group.read_frame().await.unwrap().is_none(), "one frame per group");
	let scan = sensors.track("lidar").unwrap().subscribe(None).await.unwrap();
	assert_eq!(rig.sim.command().await, demand(true, true));
	drop(sub);
	assert_eq!(rig.sim.command().await, demand(true, false));
	drop(scan);
	assert_eq!(rig.sim.command().await, demand(false, false));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
}

async fn paired(rig: &mut Rig, video: Timestamp) {
	let mut sub = lidar(rig, "car1").await;
	let fixture: Value = serde_json::from_str(include_str!("../../fixtures/lidar.json")).unwrap();
	let mut bytes = hex::decode(fixture["valid"].as_str().unwrap()).unwrap();
	bytes[8..16].copy_from_slice(&(rig.bridge.frame * 33333 + 666).to_le_bytes());
	rig.sensor.write_all(&bytes).await.unwrap();
	soon("paired scan", async {
		loop {
			let mut group = sub.newest_group().await.unwrap().unwrap();
			let scan = group.read_frame().await.unwrap().unwrap();
			if scan.timestamp <= video {
				continue;
			}
			assert_eq!(scan.timestamp.as_micros().unwrap() - video.as_micros().unwrap(), 666);
			assert_eq!(
				u64::from_le_bytes(scan.payload[2..10].try_into().unwrap()) as u128,
				scan.timestamp.as_micros().unwrap() as u128
			);
			break;
		}
	})
	.await;
	drop(sub);
	assert_eq!(
		rig.sim.command().await,
		json!({"type":"sensor_demand","agent":"car1","lidar":false,"overlay":false})
	);
}

#[tokio::test]
async fn video_is_advertised_before_it_exists_and_encoded_only_on_demand() {
	let mut rig = start(&[("car1", "car")]).await;
	// The bridge has said nothing about this camera, yet a viewer can choose a rendition.
	let camera = rig.broadcast("fleet/car1/front.hang").await;
	let catalog = camera.track(hang::Catalog::DEFAULT_NAME).unwrap();
	let mut catalog = soon("the catalog", catalog.subscribe(None)).await.unwrap();
	let mut group = soon("the catalog", catalog.newest_group()).await.unwrap().unwrap();
	let catalog = soon("the catalog", group.read_frame()).await.unwrap().unwrap();
	let catalog: Value = serde_json::from_slice(&catalog.payload).unwrap();
	let renditions = catalog["video"]["renditions"].as_object().unwrap();
	assert_eq!(renditions.keys().collect::<Vec<_>>(), ["hd", "sd"]);
	assert_eq!(renditions["sd"]["bitrate"], 800_000);
	rig.no_demand().await;

	let mut hd = rig.watch("car1", "hd").await;
	assert_eq!(rig.bridge.demand().await, (1, HD));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":false}));
	rig.bridge.status(1, HD).await;
	rig.bridge.config(1, 1, LEVEL).await;
	rig.bridge.idr(1, 1, 0xab).await;
	let mut group = soon("video", hd.newest_group()).await.unwrap().unwrap();
	let frame = soon("video", group.read_frame()).await.unwrap().unwrap();
	assert_eq!(frame.payload.last(), Some(&0xab));

	let before = frame.timestamp;
	paired(&mut rig, before).await;
	drop((hd, group));
	assert_eq!(rig.bridge.demand().await, (1, 0));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
	rig.bridge.status(1, 0).await;

	// A late IDR must not anchor the new timebase before simulation resumes.
	rig.bridge.idr(1, 1, 0xee).await;
	// Simulation time stood still meanwhile, but the track's did not.
	tokio::time::sleep(Duration::from_millis(300)).await;
	let mut hd = rig.watch("car1", "hd").await;
	assert_eq!(rig.bridge.demand().await, (1, HD));
	rig.bridge.status(1, HD).await;
	rig.bridge.idr(1, 1, 0xcd).await;
	let frame = soon("resumed video", async {
		loop {
			let mut group = hd.newest_group().await.unwrap().unwrap();
			let frame = group.read_frame().await.unwrap().unwrap();
			if frame.payload.last() == Some(&0xcd) {
				return frame;
			}
		}
	})
	.await;
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":false}));
	paired(&mut rig, frame.timestamp).await;
	let elapsed = frame.timestamp.as_micros().unwrap() - before.as_micros().unwrap();
	assert!(elapsed >= 300_000, "resumed only {elapsed} us later");
}

#[tokio::test]
async fn refused_cameras_recover_in_turn_without_a_new_subscriber() {
	let mut rig = start(&[("car1", "car"), ("bot1", "robot"), ("fly1", "drone")]).await;
	let mut status = rig.status().await;
	let first = rig.watch("car1", "hd").await;
	assert_eq!(rig.bridge.demand().await, (1, HD));
	let _second = rig.watch("bot1", "hd").await;
	assert_eq!(rig.bridge.demand().await, (2, HD));
	let third = rig.watch("fly1", "sd").await;
	assert_eq!(rig.bridge.demand().await, (3, SD));
	// No renewal while the first answer is outstanding.
	rig.no_demand().await;

	// Another camera's encoders are still draining.
	rig.bridge.status(1, 0).await;
	rig.bridge.status(2, SD).await;
	rig.bridge.status(3, 0).await;
	let value = rig
		.tick_until(&mut status, |value| {
			(0..3)
				.map(|agent| video_state(value, agent))
				.eq(["unavailable", "sd_fallback", "unavailable"])
		})
		.await;
	assert_eq!(
		value["capacity"],
		json!({"hd_active":0,"hd_max":null,"sd_active":1,"sd_max":null,"degraded":true})
	);

	// Everyone gets a turn, one per tick, and only after an answer.
	for _ in 0..3 {
		rig.sim.pose().await;
	}
	let mut asked = Vec::new();
	for _ in 0..3 {
		asked.push(rig.bridge.demand().await);
	}
	asked.sort();
	assert_eq!(asked, [(1, HD), (2, HD), (3, SD)]);
	rig.no_demand().await;

	// The slots free up. The same masks are granted, and nobody asks again.
	rig.bridge.status(1, HD).await;
	rig.bridge.status(2, HD).await;
	let value = rig
		.tick_until(&mut status, |value| value["capacity"]["hd_active"] == 2)
		.await;
	assert_eq!((video_state(&value, 0), video_state(&value, 1)), ("ok", "ok"));
	assert_eq!(value["capacity"]["degraded"], true, "the drone is still waiting");
	rig.no_demand().await;

	// Losing the last subscriber ends the renewals, though the camera was never admitted.
	drop(third);
	assert_eq!(rig.bridge.demand().await, (3, 0));
	rig.bridge.status(3, 0).await;
	rig.no_demand().await;

	// So does parking.
	drop(first);
	assert_eq!(rig.bridge.demand().await, (1, 0));
	rig.bridge.admission(2, 0, false).await;
	rig.tick_until(&mut status, |value| video_state(value, 1) == "unavailable")
		.await;
	assert_eq!(rig.bridge.demand().await, (2, HD));
	rig.bridge.status(2, 0).await;
	drop((status, _second));
	assert_eq!(rig.bridge.demand().await, (2, 0));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
	rig.no_demand().await;
}

#[tokio::test]
async fn a_parked_fleet_says_so_once() {
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let value = rig.tick(&mut status).await;
	assert_eq!((&value["parked"], &value["version"]), (&json!(false), &json!(1)));
	assert_eq!(value["agents"][0]["pose"]["x"], 1.5);
	assert_eq!(value["agents"][0]["lease"]["mode"], "autonomous");
	let awake = value["seq"].as_u64().unwrap();
	drop(status);
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
	// Poses already in flight must not move the snapshot.
	for _ in 0..5 {
		rig.sim.pose().await;
	}
	tokio::time::sleep(Duration::from_millis(400)).await;
	let mut status = rig.status_quietly().await;
	let value = status.next().await;
	assert_eq!((&value["parked"], &value["seq"]), (&json!(true), &json!(awake + 1)));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":false}));
	assert_eq!(rig.tick(&mut status).await["seq"], awake + 2);
}

#[tokio::test]
async fn an_encoder_that_breaks_the_catalogs_promise_is_never_published() {
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let mut sd = rig.watch("car1", "sd").await;
	assert_eq!(rig.bridge.demand().await, (1, SD));
	rig.bridge.status(1, SD).await;
	rig.bridge.config(1, 0, LEVEL + 1).await;
	rig.bridge.idr(1, 0, 0xab).await;
	assert_eq!(rig.bridge.request().await, Request::Close { id: 1 });
	let value = rig.tick(&mut status).await;
	assert_eq!(video_state(&value, 0), "unavailable");
	assert_eq!(value["capacity"]["degraded"], true);
	let video = tokio::time::timeout(Duration::from_millis(100), sd.newest_group()).await;
	assert!(video.is_err(), "published a mismatched frame");
}

#[tokio::test]
async fn a_failed_camera_reopens_while_it_is_wanted() {
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let mut sd = rig.watch("car1", "sd").await;
	assert_eq!(rig.bridge.demand().await, (1, SD));
	rig.bridge
		.send(Event::Error {
			id: 1,
			message: "device lost".into(),
		})
		.await;
	assert_eq!(rig.bridge.request().await, Request::Close { id: 1 });
	assert_eq!(video_state(&rig.tick(&mut status).await, 0), "unavailable");
	assert!(matches!(rig.bridge.request().await, Request::Open { id: 2, .. }));
	assert_eq!(rig.bridge.demand().await, (2, SD));
	// Left over from the failed stream.
	rig.bridge.status(1, 0).await;
	rig.bridge.status(2, SD).await;
	rig.bridge.config(2, 0, LEVEL).await;
	rig.bridge.idr(2, 0, 0xcd).await;
	soon("video", sd.newest_group()).await.unwrap().unwrap();
	assert_eq!(video_state(&rig.tick(&mut status).await, 0), "ok");
}

#[tokio::test]
async fn one_driver_at_a_time_and_the_echo_measures_the_simulator() {
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let mut ann = Driver::new(&rig.viewers, "car1/ann");
	ann.throttle(9.);
	let command = rig.sim.command().await;
	assert_eq!(
		command,
		json!({"type":"control","agent":"car1","cmd_seq":1,"kind":"car","throttle":1.0,"steer":0.0,"brake":0.0})
	);
	let value = rig.tick(&mut status).await;
	assert_eq!(value["agents"][0]["lease"]["cmd_seq"], Value::Null, "not applied yet");
	rig.sim.agents[0]["cmd_seq"] = command["cmd_seq"].clone();
	let value = rig.tick(&mut status).await;
	assert_eq!(
		value["agents"][0]["lease"],
		json!({"mode":"piloted","driver_id":"ann","cmd_seq":1,"cmd_sent_ms":1000})
	);
	let identity = ann.route.identity().to_string();
	assert!(!value.to_string().contains(&identity), "leaked {identity}");

	// A spectator, and an impostor who read the driver's name in the status.
	let mut bob = Driver::new(&rig.viewers, "car1/bob");
	bob.throttle(-1.);
	bob.send(json!({"type":"release"}));
	let mut impostor = Driver::new(&rig.viewers, "car1/ann");
	impostor.throttle(-1.);
	impostor.send(json!({"type":"respawn"}));
	let hijack = tokio::time::timeout(Duration::from_millis(300), rig.sim.commands.next_line()).await;
	assert!(hijack.is_err(), "accepted {hijack:?}");
	assert_eq!(rig.tick(&mut status).await["agents"][0]["lease"]["driver_id"], "ann");
	// The path now belongs to the impostor, so the owner's lease ends on its watchdog.
	assert_eq!(rig.sim.command().await, json!({"type":"release","agent":"car1"}));
	assert_eq!(rig.tick(&mut status).await["agents"][0]["lease"]["mode"], "autonomous");
}

#[tokio::test]
async fn silence_ends_the_lease_even_without_poses() {
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let mut ann = Driver::new(&rig.viewers, "car1/ann");
	ann.throttle(1.);
	assert_eq!(rig.sim.command().await["type"], "control");
	assert_eq!(rig.tick(&mut status).await["agents"][0]["lease"]["mode"], "piloted");
	// No poses arrive meanwhile: the watchdog does not depend on the simulator.
	assert_eq!(rig.sim.command().await, json!({"type":"release","agent":"car1"}));
	assert_eq!(rig.tick(&mut status).await["agents"][0]["lease"]["mode"], "autonomous");

	// Closing the page does not wait for the watchdog.
	ann.throttle(1.);
	assert_eq!(rig.sim.command().await["type"], "control");
	drop(ann);
	let released = tokio::time::timeout(Duration::from_secs(2), rig.sim.command()).await;
	assert_eq!(
		released.expect("a prompt release"),
		json!({"type":"release","agent":"car1"})
	);
}

#[tokio::test]
async fn an_unattended_driver_is_handed_back() {
	let mut rig = start_with(&[("car1", "car")], Duration::from_millis(1500)).await;
	let _status = rig.status().await;
	let mut ann = Driver::new(&rig.viewers, "car1/ann");
	let released = soon("the idle release", async {
		loop {
			ann.throttle(1.);
			tokio::select! {
				_ = tokio::time::sleep(Duration::from_millis(250)) => {}
				line = rig.sim.commands.next_line() => {
					let command: Value = serde_json::from_str(&line.unwrap().unwrap()).unwrap();
					if command["type"] == "release" {
						return ann.seq;
					}
				}
			}
			tokio::time::sleep(Duration::from_millis(100)).await;
		}
	})
	.await;
	assert!(
		released > 4,
		"heartbeats kept the lease until it went idle, not {released}"
	);
	// The same held command does not take the agent back.
	ann.throttle(1.);
	let line = tokio::time::timeout(Duration::from_millis(400), rig.sim.commands.next_line()).await;
	assert!(line.is_err(), "accepted {line:?}");
	ann.throttle(0.5);
	assert_eq!(rig.sim.command().await["throttle"], 0.5);
}

#[tokio::test]
async fn parking_hands_back_a_driver_nobody_can_see() {
	let mut rig = start(&[("car1", "car")]).await;
	let status = rig.status().await;
	let mut ann = Driver::new(&rig.viewers, "car1/ann");
	ann.throttle(1.);
	assert_eq!(rig.sim.command().await["type"], "control");
	drop(status);
	assert_eq!(rig.sim.command().await, json!({"type":"release","agent":"car1"}));
	assert_eq!(rig.sim.command().await, json!({"type":"park","active":true}));
	ann.throttle(0.5);
	let line = tokio::time::timeout(Duration::from_millis(300), rig.sim.commands.next_line()).await;
	assert!(line.is_err(), "drove a parked fleet: {line:?}");
}

#[tokio::test]
async fn losing_either_socket_ends_the_worker_and_the_other() {
	let Rig {
		sensor: _sensor,
		sim,
		bridge,
		worker,
		viewers: _viewers,
		..
	} = start(&[("car1", "car")]).await;
	drop(bridge);
	let err = soon("the worker", worker).await.unwrap().unwrap_err();
	assert!(format!("{err:#}").contains("GPU bridge"), "{err:#}");
	let mut commands = sim.commands;
	let end = soon("the simulator's hangup", commands.next_line()).await.unwrap();
	assert_eq!(end, None);

	let Rig {
		sensor: _sensor,
		sim,
		bridge: _bridge,
		worker,
		viewers: _viewers,
		..
	} = start(&[("car1", "car")]).await;
	drop(sim);
	let err = soon("the worker", worker).await.unwrap().unwrap_err();
	assert!(format!("{err:#}").contains("simulator"), "{err:#}");
}

#[tokio::test]
async fn a_missing_socket_is_named() {
	let options = Options {
		sim_socket: Path::new("/nonexistent/sim.sock").into(),
		bridge_socket: Path::new("/nonexistent/bridge.sock").into(),
		sensor_socket: Path::new("/nonexistent/sensor.sock").into(),
		catalog: [(); 2].map(|()| moq_mux::codec::h264::config(&parameter_sets(LEVEL)).unwrap()),
		watchdog: Duration::from_secs(1),
		idle: Duration::from_secs(30),
	};
	let origin = moq_tokio::origin::spawn();
	let err = worker::run(options, &origin, &origin.consume()).await.unwrap_err();
	assert!(format!("{err:#}").contains("/nonexistent/sim.sock"), "{err:#}");
}

/// Feed each real fleet/status snapshot to the web controller. Mirror the player's target
/// and the independent HD demand handle onto the worker's in-process origin.
struct Browser {
	input: tokio::process::ChildStdin,
	output: Lines<BufReader<tokio::process::ChildStdout>>,
	hd: Option<track::Subscriber>,
	sd: Option<track::Subscriber>,
}

impl Browser {
	async fn update(&mut self, rig: &Rig, snapshot: Value, focus: bool) {
		let message = json!({"snapshot": snapshot, "focus": focus});
		self.input.write_all(format!("{message}\n").as_bytes()).await.unwrap();
		let line = soon("FleetController", self.output.next_line()).await.unwrap().unwrap();
		let reply: Value = serde_json::from_str(&line).unwrap();
		// Like Watch, join the new track before letting go of its predecessor.
		let sd = reply["target"] == "sd";
		let hd = reply["target"] == "hd" || reply["hold"] == true;
		if sd && self.sd.is_none() {
			self.sd = Some(rig.watch("car1", "sd").await);
		}
		if hd && self.hd.is_none() {
			self.hd = Some(rig.watch("car1", "hd").await);
		}
		if !sd {
			self.sd = None;
		}
		if !hd {
			self.hd = None;
		}
	}

	async fn marker(&mut self, hd: bool) -> u8 {
		let track = if hd { &mut self.hd } else { &mut self.sd };
		soon("opening IDR", async {
			loop {
				let mut group = track.as_mut().unwrap().newest_group().await.unwrap().unwrap();
				let frame = group.read_frame().await.unwrap().unwrap();
				// A returning viewer may see the previous run's discontinuity first.
				if let [.., 0x65, 0x88, 0x84, marker] = frame.payload.as_ref() {
					return *marker;
				}
			}
		})
		.await
	}
}

#[tokio::test]
#[ignore = "just check-rs runs this separately with the web workspace installed"]
async fn browser_admission() {
	use std::process::Stdio;
	let mut peer = tokio::process::Command::new("bun")
		.arg("../web/test/admission.ts")
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.kill_on_drop(true)
		.spawn()
		.unwrap();
	let mut browser = Browser {
		input: peer.stdin.take().unwrap(),
		output: BufReader::new(peer.stdout.take().unwrap()).lines(),
		hd: None,
		sd: None,
	};
	let mut rig = start(&[("car1", "car")]).await;
	let mut status = rig.status().await;
	let snapshot = rig.tick(&mut status).await;
	browser.update(&rig, snapshot, true).await;
	assert_eq!(rig.bridge.demand().await, (1, HD));
	// A camera change updates capacity but cannot answer the pending request or start renewals.
	rig.bridge.admission(1, SD, false).await;
	let attached = rig.tick_until(&mut status, |v| v["capacity"]["sd_active"] == 1).await;
	assert_eq!(video_state(&attached, 0), "ok");
	browser.update(&rig, attached, true).await;
	rig.no_demand().await;
	rig.bridge.status(1, SD).await;
	rig.bridge.config(1, 0, LEVEL).await;
	rig.bridge.idr(1, 0, 0xaa).await;
	let fallback = rig
		.tick_until(&mut status, |v| video_state(v, 0) == "sd_fallback")
		.await;
	assert_eq!(rig.bridge.demand().await, (1, HD)); // renewal
	browser.update(&rig, fallback, true).await;
	assert_eq!(rig.bridge.demand().await, (1, SD | HD));
	assert_eq!(browser.marker(false).await, 0xaa);
	// Adding SD doesn't end the shortfall, even if demand replies trail poses.
	let pending = rig.tick(&mut status).await;
	assert_eq!(video_state(&pending, 0), "sd_fallback");
	browser.update(&rig, pending, true).await;
	rig.bridge.status(1, SD).await;
	rig.bridge.status(1, SD | HD).await;
	let recovered = rig
		.tick_until(&mut status, |v| {
			video_state(v, 0) == "ok" && v["capacity"]["hd_active"] == 1
		})
		.await;
	browser.update(&rig, recovered, true).await;
	assert_eq!(rig.bridge.demand().await, (1, HD));
	rig.bridge.status(1, HD).await;
	rig.bridge
		.send(Event::Error {
			id: 1,
			message: "encoder failed".into(),
		})
		.await;
	assert_eq!(rig.bridge.request().await, Request::Close { id: 1 });
	let failed = rig.tick(&mut status).await;
	assert_eq!(video_state(&failed, 0), "unavailable");
	browser.update(&rig, failed, true).await;
	assert!(matches!(rig.bridge.request().await, Request::Open { id: 2, .. }));
	assert_eq!(rig.bridge.demand().await, (2, HD));
	rig.bridge.status(2, HD).await;
	rig.bridge.config(2, 1, LEVEL).await;
	rig.bridge.idr(2, 1, 0xbb).await;
	assert_eq!(browser.marker(true).await, 0xbb);

	// Switch back to preview. A late HD keyframe with a far-future timestamp
	// would suppress the next real HD group after a stop.
	let live = rig.tick(&mut status).await;
	assert_eq!(video_state(&live, 0), "ok");
	browser.update(&rig, live, false).await;
	rig.bridge.switched(2, SD).await;
	rig.bridge.frame = 10_000;
	rig.bridge.idr(2, 1, 0xdd).await;
	rig.bridge.frame = 5;
	rig.bridge.status(2, SD).await;
	rig.bridge.config(2, 0, LEVEL).await;
	rig.bridge.idr(2, 0, 0xcc).await;
	assert_eq!(browser.marker(false).await, 0xcc);
	let preview = rig.tick(&mut status).await;
	browser.update(&rig, preview, true).await;
	rig.bridge.switched(2, HD).await;
	rig.bridge.status(2, HD).await;
	rig.bridge.idr(2, 1, 0xee).await;
	assert_eq!(browser.marker(true).await, 0xee);
	drop(browser);
	assert!(soon("browser exit", peer.wait()).await.unwrap().success());
}

#[tokio::test]
async fn control_readers_share_a_fleet_limit_and_departures_free_slots() {
	let mut rig = start(&[("car1", "car"), ("car2", "car")]).await;
	let _status = rig.status().await;
	let mut pilot = Driver::new(&rig.viewers, "car1/pilot");
	pilot.throttle(1.);
	assert_eq!(rig.sim.command().await["agent"], "car1");
	let mut others: Vec<_> = (0..63)
		.map(|i| Driver::new(&rig.viewers, &format!("car1/v{i}")))
		.collect();
	soon("all control slots occupied", async {
		for driver in &mut others {
			while !driver.demand.wanted_changed().await.unwrap() {}
		}
	})
	.await;
	let mut next = Driver::new(&rig.viewers, "car2/next");
	for _ in 0..4 {
		for driver in &mut others {
			driver.throttle(-1.);
		}
		tokio::task::yield_now().await;
	}
	assert!(!next.demand.wanted());
	drop(pilot);
	assert_eq!(rig.sim.command().await, json!({"type":"release","agent":"car1"}));
	soon("a reader admitted from the wait list", async {
		while !next.demand.wanted_changed().await.unwrap() {}
	})
	.await;
}

#[tokio::test]
async fn silent_control_publications_yield_their_slots_while_still_announced() {
	let rig = start_with(&[("car1", "car")], Duration::from_secs(1)).await;
	let mut silent: Vec<_> = (0..64)
		.map(|i| Driver::new(&rig.viewers, &format!("car1/silent{i}")))
		.collect();
	soon("silent readers", async {
		for driver in &mut silent {
			while !driver.demand.wanted_changed().await.unwrap() {}
		}
	})
	.await;
	let mut next = Driver::new(&rig.viewers, "car1/next");
	soon("admission after silence", async {
		while !next.demand.wanted_changed().await.unwrap() {}
	})
	.await;
	assert!(silent.iter().any(|driver| !driver.demand.wanted()));
}
