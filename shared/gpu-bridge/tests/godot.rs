#![cfg(target_os = "linux")]
//! The standalone test worker and subscriber. All pixels here are decoded
//! downstream of the relay. The producer never maps its render target.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;

use anyhow::{Context, Result, bail, ensure};
use gpu_bridge::fleet_profiles;
use gpu_bridge::protocol::{self, Event, Frame, Request, VERSION};

const SAMPLES: usize = 120;

struct Process(Child);

impl Drop for Process {
	fn drop(&mut self) {
		let _ = self.0.kill();
		let _ = self.0.wait();
	}
}

fn monotonic_us() -> u64 {
	let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
	// SAFETY: time is a writable timespec. The producer uses the same Linux clock.
	assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) }, 0);
	time.tv_sec as u64 * 1_000_000 + time.tv_nsec as u64 / 1_000
}

fn stats(name: &str, stage: &str, mut samples: Vec<u64>) {
	samples.sort_unstable();
	let percentile = |p: usize| samples[(p * samples.len()).div_ceil(100) - 1] as f64 / 1000.0;
	println!(
		"{name} capture to {stage} ({} frames) p50 {:.3} p95 {:.3} p99 {:.3} ms",
		samples.len(),
		percentile(50),
		percentile(95),
		percentile(99)
	);
}

fn receive(name: &str, mut output: impl Read, frames: mpsc::Receiver<Frame>, file: PathBuf) -> Result<()> {
	let mut received = std::fs::File::create(file)?;
	let mut samples = Vec::new();
	for frame in frames {
		let mut packet = vec![0; frame.payload.len()];
		output.read_exact(&mut packet).context("incomplete moq export")?;
		let elapsed = monotonic_us()
			.checked_sub(frame.timestamp_us)
			.context("invalid capture clock")?;
		ensure!(
			packet == frame.payload,
			"{name}: access unit {} changed in transit",
			frame.frame
		);
		received.write_all(&packet)?;
		samples.push(elapsed);
	}
	ensure!(samples.len() == SAMPLES, "not enough relayed {name} frames");
	stats(name, "MoQ subscriber", samples);
	Ok(())
}

#[test]
#[ignore = "requires the patched Godot, Vulkan hardware, Weston and a local relay"]
fn godot_to_moq() -> Result<()> {
	let dir = PathBuf::from(std::env::var("FLEET_RUNTIME")?);
	let mut socket = UnixStream::connect(dir.join("bridge"))?;
	let profiles = fleet_profiles();
	let mut children = Vec::new();
	let mut publishers = Vec::new();
	let mut readers = Vec::new();
	let mut expected = Vec::new();
	for profile in &profiles {
		let name = profile.name.clone();
		let params = [
			"--log-level",
			"warn",
			"--connect",
			&format!("unix://{}/relay", dir.display()),
			"--broadcast",
			&format!("fleet-{name}.hang"),
		];
		let mut subscriber = Process(
			Command::new("moq")
				.args(params)
				.args(["export", "h264"])
				.stdout(Stdio::piped())
				.spawn()?,
		);
		let output = subscriber.0.stdout.take().unwrap();
		let (tx, rx) = mpsc::sync_channel(SAMPLES);
		expected.push(tx);
		let path = dir.join(format!("{name}.h264"));
		readers.push(thread::spawn(move || receive(&name, output, rx, path)));
		children.push(subscriber);
		let mut publisher = Process(
			Command::new("moq")
				.args(params)
				.args(["import", "h264"])
				.stdin(Stdio::piped())
				.spawn()?,
		);
		publishers.push(publisher.0.stdin.take().unwrap());
		children.push(publisher);
	}
	for request in [
		Request::Hello { version: VERSION },
		Request::Open {
			id: 1,
			name: "front".into(),
			renditions: profiles.to_vec(),
		},
		Request::Demand { id: 1, renditions: 3 },
	] {
		socket.write_all(&request.encode()?)?;
	}
	let mut initialized = [false; 2];
	let mut admitted = false;
	let mut encoded = [Vec::new(), Vec::new()];
	// Annex-B import needs a subsequent start code to delimit the last NAL.
	// Send a final picture to flush the measured interval.
	while encoded.iter().any(|v| v.len() <= SAMPLES) {
		let (kind, body) = protocol::read(&mut socket)?.context("GPU bridge hung up")?;
		match Event::decode(kind, body)? {
			Event::Hello { version: VERSION } => {}
			Event::Status {
				id: 1,
				sd: true,
				hd: true,
				..
			} => admitted = true,
			Event::Config { id: 1, rendition, init } if !init.is_empty() => initialized[rendition as usize] = true,
			Event::Frame(frame) if frame.id == 1 => {
				let index = frame.rendition as usize;
				let track = &mut encoded[index];
				ensure!(
					initialized[index] && (!track.is_empty() || frame.keyframe),
					"missing config or first IDR"
				);
				if track.len() <= SAMPLES {
					track.push(
						monotonic_us()
							.checked_sub(frame.timestamp_us)
							.context("invalid capture clock")?,
					);
					publishers[index].write_all(&frame.payload)?;
					if track.len() <= SAMPLES {
						expected[index]
							.send(frame)
							.map_err(|_| anyhow::anyhow!("subscriber stopped"))?;
					}
				}
			}
			other => bail!("unexpected bridge event: {other:?}"),
		}
	}
	ensure!(admitted, "missing capacity admission");
	drop(expected);
	for (profile, mut times) in profiles.iter().zip(encoded) {
		times.truncate(SAMPLES);
		stats(&profile.name, "encoded packet", times);
	}
	for reader in readers {
		reader.join().expect("subscriber panicked")?;
	}
	// Keep both tracks live until the renderer closes its sources and joins
	// the connected worker. A wedged GPU or reader must fail the probe.
	socket.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
	let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
	std::fs::write(dir.join("done"), [])?;
	while let Some((kind, body)) = protocol::read(&mut socket)? {
		ensure!(std::time::Instant::now() < deadline, "renderer did not shut down");
		match Event::decode(kind, body)? {
			Event::Frame(_)
			| Event::Status {
				id: 1,
				reply: false,
				sd: false,
				hd: false,
				..
			} => {}
			other => bail!("unexpected event during shutdown: {other:?}"),
		}
	}
	Ok(())
}
