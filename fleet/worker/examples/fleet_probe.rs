//! Measures a running fleet for `fleet/run/acceptance.py`.
//!
//! Sits between the worker and the GPU bridge to note when each picture was captured and
//! encoded, then subscribes through the relay like any viewer and matches what arrives by its
//! bytes. All three clocks are this host's CLOCK_MONOTONIC.
//!
//! Usage: fleet_probe RELAY_URL BRIDGE_SOCKET LISTEN_SOCKET NAME:AGENTS:SECONDS...
//!
//! Each stage watches both renditions of that many agents and prints a `begin` line once
//! warm, then an `end` line with its results.
#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
	probe::main().await
}

#[cfg(target_os = "linux")]
mod probe {
	use std::collections::{BTreeMap, HashMap};
	use std::hash::{DefaultHasher, Hasher};
	use std::io::{BufReader, Write};
	use std::net::Shutdown;
	use std::os::unix::net::{UnixListener, UnixStream};
	use std::path::PathBuf;
	use std::sync::{Arc, Mutex};
	use std::thread;
	use std::time::Duration;

	use anyhow::{Context, Result, ensure};
	use gpu_bridge::protocol::{self, Event, Request};
	use moq_net::{broadcast, origin};
	use serde_json::{Value, json};
	use tokio::task::JoinSet;

	const RENDITIONS: [&str; 2] = ["sd", "hd"];
	const LIDAR: u8 = 2;
	/// Encoders, subscriptions and exposure settle before a stage counts.
	const WARMUP: Duration = Duration::from_secs(4);

	/// Agent, rendition and a hash of the whole picture. Any part of one can repeat, since
	/// encoders pad pictures to hold their bitrate.
	type Key = (String, u8, u64);

	#[derive(Clone, Copy)]
	struct Captured {
		capture_us: u64,
		encoded_us: u64,
	}

	#[derive(Clone, Default)]
	struct Captures(Arc<Mutex<HashMap<Key, Captured>>>);

	/// One picture a subscriber received.
	struct Received {
		rendition: u8,
		bytes: usize,
		/// On the broadcast's own clock.
		timestamp_us: u64,
		arrived_us: u64,
		captured: Option<Captured>,
	}

	fn clock(id: libc::clockid_t) -> u64 {
		let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
		// SAFETY: time is a writable timespec.
		assert_eq!(unsafe { libc::clock_gettime(id, &mut time) }, 0);
		time.tv_sec as u64 * 1_000_000 + time.tv_nsec as u64 / 1_000
	}

	/// The clock Godot stamps captures with.
	fn now() -> u64 {
		clock(libc::CLOCK_MONOTONIC)
	}

	/// Hash the Annex-B picture, past the timestamp its MoQ container puts first.
	fn digest(payload: &[u8]) -> u64 {
		let start = payload.windows(4).position(|bytes| bytes == [0, 0, 0, 1]);
		let mut hasher = DefaultHasher::new();
		hasher.write(&payload[start.unwrap_or(0)..]);
		hasher.finish()
	}

	/// Relay one worker connection to the bridge until either side hangs up.
	fn proxy(worker: UnixStream, bridge: UnixStream, captures: Captures) -> Result<()> {
		let names = Arc::new(Mutex::new(HashMap::new()));
		let (mut to_bridge, from_worker) = (bridge.try_clone()?, worker.try_clone()?);
		let opened = names.clone();
		let requests = thread::spawn(move || -> Result<()> {
			let mut reader = BufReader::new(from_worker);
			while let Some((kind, body)) = protocol::read(&mut reader)? {
				let request = Request::decode(kind, body)?;
				if let Request::Open { id, name, .. } = &request {
					let agent = name.split_once('/').context("a camera without an agent")?.0;
					opened.lock().unwrap().insert(*id, agent.to_owned());
				}
				to_bridge.write_all(&request.encode()?)?;
			}
			to_bridge.shutdown(Shutdown::Both)?;
			Ok(())
		});
		let (mut to_worker, mut reader) = (worker, BufReader::new(bridge));
		while let Some((kind, body)) = protocol::read(&mut reader)? {
			let event = Event::decode(kind, body)?;
			if let Event::Frame(frame) = &event {
				let agent = names.lock().unwrap()[&frame.id].clone();
				let captured = Captured {
					capture_us: frame.timestamp_us,
					encoded_us: now(),
				};
				let mut captures = captures.0.lock().unwrap();
				captures.insert((agent, frame.rendition, digest(&frame.payload)), captured);
			}
			to_worker.write_all(&event.encode())?;
		}
		to_worker.shutdown(Shutdown::Both)?;
		requests.join().expect("the proxy panicked")
	}

	async fn follow(fleet: &origin::Consumer, path: &str) -> Result<broadcast::Consumer> {
		let mut following = fleet.follow(path, None)?;
		loop {
			if let Some(broadcast) = following.available().await? {
				return Ok(broadcast);
			}
		}
	}

	/// Receive one track forever, noting every picture.
	async fn watch(
		broadcast: broadcast::Consumer,
		agent: String,
		rendition: u8,
		captures: Captures,
		received: Arc<Mutex<Vec<(String, Received)>>>,
	) -> Result<()> {
		let name = if rendition == LIDAR {
			"lidar"
		} else {
			RENDITIONS[usize::from(rendition)]
		};
		let mut track = broadcast.track(name)?.subscribe(None).await?;
		while let Some(mut group) = kio::wait(|waiter| track.poll_recv_group(waiter)).await? {
			loop {
				let frame = match group.read_frame().await {
					Ok(Some(frame)) => frame,
					// A newer group replaced it. Anything lost shows up in the frame rate.
					Ok(None) | Err(moq_net::Error::Stream(moq_net::StreamError::Old)) => break,
					Err(err) => return Err(err.into()),
				};
				let arrived_us = now();
				let captured = if rendition == LIDAR {
					let micros = moq_fleet_worker::lidar::validate(&frame.payload)?;
					ensure!(
						frame.payload.len() > 84 && frame.timestamp == moq_net::Timestamp::from_micros(micros)?,
						"empty or mistimed sweep"
					);
					None
				} else {
					let key = (agent.clone(), rendition, digest(&frame.payload));
					captures.0.lock().unwrap().remove(&key)
				};
				let picture = Received {
					rendition,
					bytes: frame.payload.len(),
					timestamp_us: frame.timestamp.as_micros()?.try_into()?,
					arrived_us,
					captured,
				};
				received.lock().unwrap().push((agent.clone(), picture));
			}
		}
		Ok(())
	}

	fn percentiles(mut samples: Vec<u64>) -> Value {
		samples.sort_unstable();
		if samples.is_empty() {
			return Value::Null;
		}
		let at = |p: usize| samples[(p * samples.len()).div_ceil(100) - 1] as f64 / 1000.;
		json!({"samples": samples.len(), "p50": at(50), "p95": at(95), "p99": at(99)})
	}

	/// The gaps between consecutive captures, in microseconds.
	fn gaps(mut times: Vec<u64>) -> Vec<u64> {
		times.sort_unstable();
		times.windows(2).map(|pair| pair[1] - pair[0]).collect()
	}

	fn summarize(rendition: u8, received: &[(String, Received)], seconds: f64) -> Value {
		let mut streams = BTreeMap::<&str, Vec<&Received>>::new();
		for (agent, picture) in received {
			if picture.rendition == rendition {
				streams.entry(agent).or_default().push(picture);
			}
		}
		let pictures: Vec<_> = streams.values().flatten().collect();
		let matched: Vec<_> = pictures
			.iter()
			.filter_map(|picture| Some((picture.arrived_us, picture.captured?)))
			.collect();
		let intervals = streams
			.values()
			.flat_map(|pictures| gaps(pictures.iter().filter_map(|p| Some(p.captured?.capture_us)).collect()));
		let rate = |pictures: &Vec<&Received>| pictures.len() as f64 / seconds;
		json!({
			"streams": streams.len(),
			"kbps": streams.iter().map(|(id,pictures)|(*id,pictures.iter().map(|p| p.bytes).sum::<usize>() as f64 * 0.008 / seconds)).collect::<BTreeMap<_,_>>(),
			"agents": streams.keys().collect::<Vec<_>>(),
			"fps_min": streams.values().map(rate).reduce(f64::min),
			"fps_mean": (!streams.is_empty()).then(|| pictures.len() as f64 / seconds / streams.len() as f64),
			"mbps": pictures.iter().map(|picture| picture.bytes).sum::<usize>() as f64 * 8e-6 / seconds,
			"unmatched": pictures.len() - matched.len(),
			"interval_ms": percentiles(intervals.collect()),
			"encoded_ms": percentiles(matched.iter().map(|(_, c)| c.encoded_us - c.capture_us).collect()),
			"subscriber_ms": percentiles(matched.iter().map(|(at, c)| at - c.capture_us).collect()),
		})
	}

	fn sensor<'a>(agent: &'a Value, id: &str) -> Option<&'a Value> {
		agent["sensors"].as_array()?.iter().find(|sensor| sensor["id"] == id)
	}

	fn report(value: Value) {
		println!("{value}");
	}

	async fn stage(fleet: &origin::Consumer, captures: &Captures, spec: &str) -> Result<()> {
		let mut parts = spec.split(':');
		let (name, agents, seconds) = (|| Some((parts.next()?, parts.next()?, parts.next()?)))()
			.with_context(|| format!("expected NAME:AGENTS:SECONDS, got {spec:?}"))?;
		let agents: usize = agents.parse()?;
		let duration = Duration::from_secs(seconds.parse()?);
		if agents == 0 {
			kio::clock::sleep(WARMUP).await;
			report(json!({"event": "begin", "stage": name}));
			kio::clock::sleep(duration).await;
			let encoded = captures.0.lock().unwrap().len();
			report(json!({"event": "end", "stage": name, "agents": 0, "encoded_unwatched": encoded}));
			return Ok(());
		}

		let status = follow(fleet, "fleet/status").await?.track("status")?;
		let mut status = moq_json::snapshot::Consumer::<Value>::new(status, Default::default());
		let first = status.next().await?.context("no status")?.value;
		let roster = first["agents"].as_array().context("no agents")?;
		ensure!(roster.len() == 16, "unexpected roster");
		let received = Arc::new(Mutex::new(Vec::new()));
		let mut tasks = JoinSet::new();
		let mut cameras = 0;
		let mut sensors = 0;
		for agent in roster.iter().take(agents) {
			let id = agent["id"].as_str().context("no id")?.to_owned();
			let only = matches!(id.as_str(), "robot-04" | "robot-05");
			let lidar = sensor(agent, "lidar").is_some();
			ensure!(lidar == !id.starts_with("drone-"), "bad sensor manifest for {id}");
			if lidar && (name == "lidar" || (name == "single" && id == "robot-04")) {
				let broadcast = follow(fleet, &format!("fleet/{id}/sensors")).await?;
				tasks.spawn(watch(broadcast, id.clone(), LIDAR, captures.clone(), received.clone()));
				sensors += 1;
			}
			if only {
				ensure!(agent["cameras"] == json!([]), "unexpected camera on {id}");
				continue;
			}
			ensure!(agent["cameras"][0]["id"] == "front", "missing front camera on {id}");
			cameras += 1;
			let broadcast = follow(fleet, &format!("fleet/{id}/front.hang")).await?;
			for rendition in 0..RENDITIONS.len() as u8 {
				tasks.spawn(watch(
					broadcast.clone(),
					id.clone(),
					rendition,
					captures.clone(),
					received.clone(),
				));
			}
		}

		// Status arrives with every simulated step while someone watches.
		let steps = Arc::new(Mutex::new((Vec::new(), Value::Null)));
		let seen = steps.clone();
		tasks.spawn(async move {
			while let Some(update) = status.next().await? {
				let mut seen = seen.lock().unwrap();
				seen.0.push(now());
				seen.1 = update.value;
			}
			Ok(())
		});

		kio::clock::sleep(WARMUP).await;
		received.lock().unwrap().clear();
		steps.lock().unwrap().0.clear();
		let begin = now();
		report(json!({"event": "begin", "stage": name}));
		tokio::select! {
			() = kio::clock::sleep(duration) => {}
			// Subscriptions last until dropped, so one that ends has failed. A refused
			// rendition stays silent instead.
			Some(ended) = tasks.join_next() => { ended??; anyhow::bail!("a track ended during {name}") }
		}
		let seconds = (now() - begin) as f64 / 1e6;
		let received = std::mem::take(&mut *received.lock().unwrap());
		let (steps, last) = std::mem::take(&mut *steps.lock().unwrap());
		tasks.shutdown().await;

		let mut states = BTreeMap::<&str, usize>::new();
		for agent in last["agents"].as_array().context("no status")?.iter().take(agents) {
			if agent["cameras"] == json!([]) {
				continue;
			}
			let state = agent["cameras"][0]["video_state"].as_str().context("no video_state")?;
			*states.entry(state).or_default() += 1;
		}
		// Broadcast time to wall time, for a browser that stamps paints with Date.now().
		let wall = clock(libc::CLOCK_REALTIME) as i64 - now() as i64;
		let offsets: BTreeMap<_, _> = received
			.iter()
			.filter_map(|(agent, picture)| {
				let captured = picture.captured?.capture_us as i64;
				Some((agent, wall + captured - picture.timestamp_us as i64))
			})
			.collect();
		report(json!({
			"event": "end",
			"stage": name,
			"agents": agents,
			"demanded": cameras * RENDITIONS.len(),
			"sensors": sensors,
			"lidar": summarize(LIDAR,&received,seconds),
			"active_sensors": last["agents"]
				.as_array()
				.unwrap()
				.iter()
				.filter(|a| sensor(a, "lidar").is_some_and(|s| s["active"] == true))
				.count(),
			"seconds": seconds,
			"steps_per_second": steps.len() as f64 / seconds,
			"step_ms": percentiles(gaps(steps)),
			"capacity": last["capacity"],
			"video_states": states,
			"sd": summarize(0, &received, seconds),
			"hd": summarize(1, &received, seconds),
			"wall_offset_us": offsets,
		}));
		captures.0.lock().unwrap().clear();
		// Let the encoders drain and the fleet park before the next stage.
		kio::clock::sleep(Duration::from_secs(2)).await;
		captures.0.lock().unwrap().clear();
		Ok(())
	}

	pub async fn main() -> Result<()> {
		let mut args = std::env::args().skip(1);
		let mut next = |name: &str| args.next().with_context(|| format!("missing {name}"));
		let url = moq_tokio::connect::Addr::new(next("RELAY_URL")?.parse()?);
		let upstream = PathBuf::from(next("BRIDGE_SOCKET")?);
		let listener = UnixListener::bind(next("LISTEN_SOCKET")?)?;
		let stages: Vec<String> = args.collect();

		let captures = Captures::default();
		let shared = captures.clone();
		thread::spawn(move || {
			for worker in listener.incoming() {
				let result = worker.map_err(Into::into).and_then(|worker| {
					let bridge = UnixStream::connect(&upstream)?;
					proxy(worker, bridge, shared.clone())
				});
				if let Err(err) = result {
					eprintln!("fleet_probe: the worker's connection ended: {err:#}");
				}
			}
		});

		let incoming = moq_tokio::origin::spawn();
		let fleet = incoming.consume();
		let client = moq_tokio::connect::Peer::default().init(Default::default())?;
		let _connection = client.with_subscriber(incoming).connect(url).await?;
		// The worker announces the fleet once it has met the simulator.
		follow(&fleet, "fleet/status").await?;
		for spec in &stages {
			stage(&fleet, &captures, spec).await?;
		}
		Ok(())
	}

	#[cfg(test)]
	mod tests {
		use super::*;

		#[test]
		fn sensor_lookup_finds_lidar_regardless_of_manifest_order() {
			let drone = json!({"id": "drone-01", "sensors": [{"id": "overlay", "active": true}]});
			let car = json!({"id": "car-01", "sensors": [{"id": "overlay", "active": false}, {"id": "lidar", "active": true}]});
			let robot = json!({"id": "robot-04", "sensors": [{"id": "lidar", "active": false}]});
			assert!(sensor(&drone, "lidar").is_none());
			assert_eq!(sensor(&car, "lidar").unwrap()["active"], true);
			assert_eq!(sensor(&robot, "lidar").unwrap()["active"], false);
			let active = [&drone, &car, &robot]
				.into_iter()
				.filter(|a| sensor(a, "lidar").is_some_and(|s| s["active"] == true))
				.count();
			assert_eq!(active, 1);
		}
	}
}
