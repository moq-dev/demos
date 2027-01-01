//! The worker's side of the socket: one connection at a time.
//!
//! The newest connection wins. A restarted worker reconnects while the old
//! socket may still look open, so a new connection shuts the old one down and
//! closes every stream it opened.

use std::collections::{HashMap, VecDeque};
use std::io::{self, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use parking_lot::{Condvar, Mutex};

use crate::Shared;
use crate::protocol::{self, Event, MAX_RENDITIONS, Request, VERSION};
use crate::stream::{Session, SessionId, Stream};

/// Budget for the larger of CARLA (two trucks, up to eight tracks each)
/// and Fleet (16 agents, two cameras with SD and HD each). A simultaneous
/// wake can emit all configs and one status per camera before the writer
/// runs. Leave room for Hello and a final error, even under stream id churn.
const FLEET_CAMERAS: usize = 16 * 2;
const TRACKS: usize = 2 * FLEET_CAMERAS;
const _: () = assert!(TRACKS >= 2 * MAX_RENDITIONS);
const CONTROL_DEPTH: usize = TRACKS + FLEET_CAMERAS + 2;
/// Two ticks of slack at 30 fps (about 67 ms) per (stream, rendition).
const PER_RENDITION: usize = 2;
const FRAME_DEPTH: usize = TRACKS * PER_RENDITION;

/// The connection and its queues change together. Only the writer waits for
/// work, and it never holds the lock during encoding or socket I/O.
#[derive(Default)]
pub(crate) struct Output {
	current: Mutex<Option<Worker>>,
	ready: Condvar,
}

struct Worker {
	key: u64,
	socket: Arc<UnixStream>,
	control: VecDeque<Event>,
	frames: VecDeque<protocol::Frame>,
	draining: bool,
	fleet: bool,
	available: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Sent {
	Queued,
	/// The worker is behind; the message was dropped.
	Full,
	/// That connection is gone; its streams are closing.
	Gone,
}

impl Output {
	pub(crate) fn connect(&self, key: u64, socket: Arc<UnixStream>) {
		let previous = self.current.lock().replace(Worker {
			key,
			socket,
			control: VecDeque::new(),
			frames: VecDeque::new(),
			draining: false,
			fleet: false,
			available: false,
		});
		if let Some(previous) = previous {
			tracing::warn!("a new worker connected; dropping the previous one");
			self.ready.notify_all();
			let _ = previous.socket.shutdown(Shutdown::Both);
		}
	}

	/// Coalesce releases independently of the control queue, including
	/// releases from a previous connection whose sessions are still draining.
	pub fn available(&self) {
		if let Some(worker) = self.current.lock().as_mut().filter(|w| w.fleet && !w.draining) {
			worker.available = true;
			self.ready.notify_one();
		}
	}

	pub fn shutdown(&self) {
		let previous = self.current.lock().take();
		if let Some(previous) = previous {
			self.ready.notify_all();
			let _ = previous.socket.shutdown(Shutdown::Both);
		}
	}

	/// Reject new messages, but let the writer deliver a final protocol error.
	fn finish(&self, key: u64) {
		if let Some(worker) = self.current.lock().as_mut().filter(|w| w.key == key) {
			worker.draining = true;
			self.ready.notify_one();
		}
	}

	/// A full control lane is fatal. Shut down this socket even if the writer
	/// is blocked inside write_all and can't observe a queue closing.
	pub fn send(&self, key: u64, event: Event) {
		let mut current = self.current.lock();
		let Some(worker) = current.as_mut().filter(|w| w.key == key && !w.draining) else {
			return;
		};
		if worker.control.len() == CONTROL_DEPTH {
			let socket = worker.socket.clone();
			*current = None;
			drop(current);
			self.ready.notify_all();
			let _ = socket.shutdown(Shutdown::Both);
			tracing::warn!("worker control queue full; disconnected");
			return;
		}
		worker.control.push_back(event);
		self.ready.notify_one();
	}

	pub fn try_send(&self, key: u64, frame: protocol::Frame) -> Sent {
		let mut current = self.current.lock();
		let Some(worker) = current.as_mut().filter(|w| w.key == key && !w.draining) else {
			return Sent::Gone;
		};
		let frames = &mut worker.frames;
		if frames.len() == FRAME_DEPTH
			|| frames
				.iter()
				.filter(|f| f.id == frame.id && f.rendition == frame.rendition)
				.count() == PER_RENDITION
		{
			return Sent::Full;
		}
		frames.push_back(frame);
		self.ready.notify_one();
		Sent::Queued
	}

	pub(crate) fn next(&self, key: u64) -> Option<Event> {
		let mut current = self.current.lock();
		loop {
			let worker = current.as_mut().filter(|w| w.key == key)?;
			// Choose under the enqueue lock: a Config cannot slip between
			// checking for controls and taking its first frame.
			if let Some(event) = worker.control.pop_front() {
				return Some(event);
			}
			if std::mem::take(&mut worker.available) {
				return Some(Event::Available);
			}
			if let Some(frame) = worker.frames.pop_front() {
				return Some(Event::Frame(frame));
			}
			if worker.draining {
				return None;
			}
			self.ready.wait(&mut current);
		}
	}

	fn write(&self, key: u64, mut socket: &UnixStream) {
		// The worker may be waiting for this event before it requests more.
		while let Some(event) = self.next(key) {
			if let Err(err) = socket.write_all(&event.encode()) {
				tracing::warn!(%err, "worker write failed");
				break;
			}
		}
		self.current.lock().take_if(|worker| worker.key == key);
		let _ = socket.shutdown(Shutdown::Both);
	}
}

pub(crate) fn listen(shared: &Arc<Shared>, listener: UnixListener) {
	let mut incoming = listener.incoming();
	let mut connection = 0u64;
	// A replacement never races the old reader. Join before installing its
	// successor, and on listener exit (Bridge::drop joins the listener).
	let mut threads = Vec::with_capacity(2);
	while let Some(socket) = next_worker(shared, &mut incoming, std::thread::park_timeout) {
		disconnect(&shared.output, &mut threads);
		connection += 1;
		if let Err(err) = accept(shared, connection, socket, &mut threads) {
			disconnect(&shared.output, &mut threads);
			tracing::error!(err = format!("{err:#}"), "start a worker connection");
		}
	}
	disconnect(&shared.output, &mut threads);
}

fn disconnect(output: &Output, threads: &mut Vec<JoinHandle<()>>) {
	output.shutdown();
	for thread in threads.drain(..) {
		let _ = thread.join();
	}
}

fn next_worker(
	shared: &Shared,
	incoming: &mut impl Iterator<Item = io::Result<UnixStream>>,
	mut pause: impl FnMut(Duration),
) -> Option<UnixStream> {
	while !shared.closing() {
		let socket = incoming.next()?;
		// The connection waking a blocked accept during shutdown isn't a worker.
		if shared.closing() {
			break;
		}
		match socket {
			Ok(socket) => return Some(socket),
			Err(err) => {
				tracing::error!(%err, "accept a worker");
				// Bound persistent failures to ten reports per second, and
				// recheck shutdown before blocking on another accept.
				pause(Duration::from_millis(100));
			}
		}
	}
	None
}

fn accept(shared: &Arc<Shared>, connection: u64, socket: UnixStream, threads: &mut Vec<JoinHandle<()>>) -> Result<()> {
	let reader = Arc::new(socket);
	let writer = reader.clone();
	let output = shared.output.clone();
	output.connect(connection, reader.clone());

	threads.push(
		std::thread::Builder::new()
			.name("gpu-bridge:write".into())
			.spawn(move || output.write(connection, &writer))
			.context("start the worker writer")?,
	);

	let shared = shared.clone();
	threads.push(
		std::thread::Builder::new()
			.name("gpu-bridge:read".into())
			.spawn(move || {
				let mut connection = Connection {
					shared: &shared,
					key: connection,
					streams: HashMap::new(),
					hello: false,
				};
				let result = connection.serve(&mut BufReader::new(&*reader));
				if let Err(err) = &result {
					tracing::error!(err = format!("{err:#}"), "worker protocol error");
					shared.output.send(
						connection.key,
						Event::Error {
							id: 0,
							message: format!("{err:#}"),
						},
					);
				}
				connection.finish();
			})
			.context("start the worker reader")?,
	);
	Ok(())
}

struct Connection<'a> {
	shared: &'a Arc<Shared>,
	key: u64,
	streams: HashMap<u32, Arc<Stream>>,
	hello: bool,
}

impl Connection<'_> {
	fn serve(&mut self, reader: &mut impl io::Read) -> Result<()> {
		while let Some((kind, body)) = protocol::read(reader).context("read from the worker")? {
			let request = Request::decode(kind, body).context("decode a worker request")?;
			self.handle(request)?;
		}
		Ok(())
	}

	fn handle(&mut self, request: Request) -> Result<()> {
		// Never hold the output lock while taking stream state or joining
		// a stream. Source changes enqueue status under the state lock.
		if self.shared.output.current.lock().as_ref().map(|w| w.key) != Some(self.key) {
			bail!("superseded by a newer worker connection");
		}
		if !self.hello && !matches!(request, Request::Hello { .. }) {
			bail!("expected hello, got {request:?}");
		}
		match request {
			Request::Hello { version } => {
				if self.hello {
					bail!("repeated hello");
				}
				if version != VERSION {
					bail!("worker speaks protocol {version}, bridge speaks {VERSION}");
				}
				self.hello = true;
				self.shared.output.send(self.key, Event::Hello { version: VERSION });
			}
			Request::Fleet => {
				if !self.streams.is_empty() || self.shared.output.current.lock().as_ref().is_some_and(|w| w.fleet) {
					bail!("Fleet startup must precede Open and occur once");
				}
				let limits = self.shared.admission.startup(self.shared.hardware)?;
				self.shared.output.send(self.key, limits);
				if let Some(worker) = self.shared.output.current.lock().as_mut().filter(|w| w.key == self.key) {
					worker.fleet = true;
				}
			}
			Request::Open { id, name, renditions } => {
				if id == 0 {
					bail!("stream id 0 is reserved for the connection");
				}
				validate(&name, &renditions)?;
				self.shared.admission.validate(&renditions)?;
				if self.streams.contains_key(&id) {
					bail!("stream {id} is already open");
				}
				if self.streams.values().any(|stream| stream.name() == name) {
					bail!("stream {name:?} is already open");
				}
				let stream = self.shared.stream(&name)?;
				stream.open(Session {
					key: self.session(id),
					hardware: self.shared.hardware,
					admission: self.shared.admission.clone(),
					renditions,
				});
				self.streams.insert(id, stream);
			}
			Request::Demand { id, renditions } => {
				self.stream(id)?.demand(self.session(id), renditions)?;
			}
			Request::Keyframe { id, rendition } => self.stream(id)?.keyframe(self.session(id), rendition)?,
			Request::Close { id } => {
				let stream = self
					.streams
					.remove(&id)
					.with_context(|| format!("stream {id} is not open"))?;
				stream.close(self.session(id));
			}
		}
		Ok(())
	}

	fn stream(&self, id: u32) -> Result<&Arc<Stream>> {
		self.streams
			.get(&id)
			.with_context(|| format!("stream {id} is not open"))
	}

	fn session(&self, id: u32) -> SessionId {
		SessionId {
			connection: self.key,
			id,
		}
	}

	/// The worker is gone: stop every stream it opened.
	fn finish(self) {
		self.shared.output.finish(self.key);
		for (id, stream) in self.streams {
			stream.close(SessionId {
				connection: self.key,
				id,
			});
		}
	}
}

fn validate(name: &str, renditions: &[protocol::Rendition]) -> Result<()> {
	if name.is_empty() {
		bail!("stream name is empty");
	}
	if renditions.is_empty() || renditions.len() > MAX_RENDITIONS {
		bail!("stream {name:?} has {} renditions", renditions.len());
	}
	for (index, rendition) in renditions.iter().enumerate() {
		let label = format!("stream {name:?} rendition {:?}", rendition.name);
		if rendition.name.is_empty() {
			bail!("{label}: empty name");
		}
		if renditions[..index].iter().any(|other| other.name == rendition.name) {
			bail!("{label}: duplicate name");
		}
		if rendition.width == 0
			|| rendition.height == 0
			|| !rendition.width.is_multiple_of(2)
			|| !rendition.height.is_multiple_of(2)
		{
			bail!(
				"{label}: size {}x{} must be non-zero and even",
				rendition.width,
				rendition.height
			);
		}
		if rendition.framerate == 0 || rendition.bitrate == 0 {
			bail!("{label}: framerate and bitrate must be non-zero");
		}
	}
	Ok(())
}

#[cfg(test)]
mod test;
