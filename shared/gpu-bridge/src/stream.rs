//! A stream: the video of one worker broadcast, fed by one or more cameras.
//!
//! Each stream owns a thread, because encoders are thread-confined and the
//! producer's RHI thread must never wait on a conversion or an encode. The
//! stream picks which camera renders: the smallest one covering the largest
//! demanded rendition. Every demanded rendition is scaled on the GPU from that
//! one capture, so SD and HD demand together still render once.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Weak};
use std::thread::JoinHandle;

use anyhow::{Context, Result, bail};
use bytes::Bytes;
use moq_mux::codec::annexb;
use moq_video::encode::Encoder;
use moq_video::frame::vulkan::{self, Device};
use moq_video::{Frame, I420, Size, Surface};
use parking_lot::Mutex;

use crate::Hardware;
use crate::capacity::{Admission, Permits};
use crate::protocol::{self, Event, Rendition};
use crate::server::{Output, Sent};
use crate::source::Job;

/// Identifies one worker `Open`: a stream id is only meaningful on the
/// connection that chose it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SessionId {
	pub connection: u64,
	pub id: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct Session {
	pub key: SessionId,
	pub hardware: Hardware,
	pub admission: Admission,
	pub renditions: Vec<Rendition>,
}

pub(crate) enum Work {
	Open(Session),
	Close(SessionId),
	Frame(Job),
	Demand,
	/// The first camera attached, so a session waiting for its device can open.
	Attached,
	/// Reconcile subscriptions after the previous encoders have drained.
	Readmit,
	/// A camera's producer failed: fail this session.
	Fail(SessionId, String),
	Shutdown,
}

/// Only producers and open worker sessions own this handle. The registry
/// holds weak references and the encoder thread owns just the channel.
pub(crate) struct Stream {
	channel: Arc<Channel>,
	owner: Weak<crate::Shared>,
	thread: Mutex<Option<JoinHandle<()>>>,
}

impl std::ops::Deref for Stream {
	type Target = Channel;
	fn deref(&self) -> &Channel {
		&self.channel
	}
}

impl Drop for Stream {
	fn drop(&mut self) {
		if let Some(owner) = self.owner.upgrade() {
			// A concurrent open may already have replaced this expired entry.
			let mut streams = owner.streams.lock();
			if streams
				.get(self.name())
				.is_some_and(|entry| std::ptr::eq(entry.stream.as_ptr(), self) && entry.failed.lock().is_none())
			{
				streams.remove(self.name());
			}
		}
		self.shutdown();
	}
}

pub(crate) struct Channel {
	name: String,
	state: Mutex<State>,
	work: mpsc::Sender<Work>,
	output: Arc<Output>,
}

struct State {
	permits: Permits,
	session: Option<Session>,
	/// Latest subscription, retained while no camera is attached.
	requested: u8,
	/// Admitted subset of the subscription.
	demand: u8,
	/// At most one wakeup queued while the encoder thread is busy.
	demand_pending: bool,
	/// Renditions whose next frame must be an IDR.
	resync: u8,
	sources: Vec<Attached>,
	/// The Vulkan device every camera renders on, learned from the first. The
	/// encoders import on it, so a stream cannot open before a camera attaches.
	device: Option<Device>,
	/// Why a camera's producer failed, until another camera attaches. Every
	/// session opened meanwhile fails with it rather than wait on video that
	/// may never come.
	failed: Arc<Mutex<Option<String>>>,
	/// The camera currently rendering.
	target: Option<u64>,
	/// Bumped whenever the target changes, so pictures submitted before a
	/// camera switch are never encoded after it.
	generation: u64,
	/// The simulation time each rendition last encoded. Every camera captures
	/// on the same tick, so a switch can offer a rendition the same instant
	/// twice; its timestamps must strictly increase.
	latest: Vec<Option<u64>>,
}

struct Attached {
	id: u64,
	size: Size,
	wanted: Arc<AtomicBool>,
}

impl Attached {
	fn coverage(&self, tracks: &[Rendition]) -> u8 {
		tracks.iter().enumerate().fold(0, |mask, (index, track)| {
			if self.size.width >= track.width && self.size.height >= track.height {
				mask | (1 << index)
			} else {
				mask
			}
		})
	}
}

/// What to encode from one picture.
struct Plan {
	permits: Permits,
	demand: u8,
	session: SessionId,
	renditions: Vec<Planned>,
}

struct Planned {
	index: usize,
	keyframe: bool,
}

impl Stream {
	#[cfg(test)]
	pub fn spawn(name: String, output: Arc<Output>) -> Result<Arc<Self>> {
		Self::start(name, output, Weak::new(), Arc::default())
	}

	pub fn start(
		name: String,
		output: Arc<Output>,
		owner: Weak<crate::Shared>,
		failed: Arc<Mutex<Option<String>>>,
	) -> Result<Arc<Self>> {
		// No C producer can register one, and naming the thread after it would panic.
		if name.contains('\0') {
			bail!("stream name {name:?} contains NUL");
		}
		let (work, receiver) = mpsc::channel();
		let channel = Arc::new(Channel {
			name,
			state: Mutex::new(State {
				permits: Permits::default(),
				session: None,
				requested: 0,
				demand: 0,
				demand_pending: false,
				resync: 0,
				sources: Vec::new(),
				device: None,
				failed,
				target: None,
				generation: 0,
				latest: Vec::new(),
			}),
			work,
			output,
		});
		let thread = std::thread::Builder::new()
			.name(format!("gpu-bridge:{}", channel.name))
			.spawn({
				let channel = channel.clone();
				move || run(&channel, &channel.output, receiver)
			})
			.context("start the stream thread")?;
		Ok(Arc::new(Self {
			channel,
			owner,
			thread: Mutex::new(Some(thread)),
		}))
	}

	pub fn shutdown(&self) {
		if let Some(thread) = self.thread.lock().take() {
			self.send(Work::Shutdown);
			let _ = thread.join();
		}
	}
}

impl Channel {
	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn send(&self, work: Work) {
		// Fails only after shutdown, when dropping the work is the right thing:
		// a job hands its slot back as it drops.
		let _ = self.work.send(work);
	}

	pub fn generation(&self) -> u64 {
		self.state.lock().generation
	}

	pub fn attach(&self, id: u64, device: Device, size: Size, wanted: Arc<AtomicBool>) -> Result<()> {
		let mut state = self.state.lock();
		match state.device {
			Some(current) if current != device => {
				bail!(
					"camera renders on {device}, but stream {} encodes on {current}",
					self.name
				)
			}
			Some(_) => {}
			None => {
				state.device = Some(device);
				self.send(Work::Attached);
			}
		}
		*state.failed.lock() = None;
		state.sources.push(Attached { id, size, wanted });
		if state.limited() && state.requested != 0 {
			// A previous detach may still be draining its encoders.
			self.send(Work::Readmit);
			state.retarget();
		} else {
			self.refresh(&mut state, false);
		}
		Ok(())
	}

	fn device(&self) -> Option<Device> {
		self.state.lock().device
	}

	pub fn detach(&self, id: u64) {
		let mut state = self.state.lock();
		let Some(index) = state.sources.iter().position(|source| source.id == id) else {
			return;
		};
		state.sources.remove(index).wanted.store(false, Ordering::Release);
		self.refresh(&mut state, false);
	}

	/// A camera's producer can no longer feed it: stop wanting its pictures and
	/// fail the open session, so the worker errors instead of waiting on video
	/// that will not come.
	pub fn fail_producer(&self, id: u64, message: &str) {
		self.detach(id);
		let message = format!("camera failed: {message}");
		let key = {
			let state = self.state.lock();
			*state.failed.lock() = Some(message.clone());
			state.session.as_ref().map(|session| session.key)
		};
		if let Some(key) = key {
			self.send(Work::Fail(key, message));
		}
	}

	pub fn open(&self, session: Session) {
		let mut state = self.state.lock();
		state.permits = Permits::default();
		state.latest = vec![None; session.renditions.len()];
		state.session = Some(session.clone());
		state.requested = 0;
		state.demand = 0;
		state.resync = 0;
		state.retarget();
		if let Some(message) = &*state.failed.lock() {
			self.send(Work::Fail(session.key, message.clone()));
		} else {
			self.send(Work::Open(session));
		}
	}

	pub fn close(&self, key: SessionId) {
		self.end(key);
		self.send(Work::Close(key));
	}

	/// Stop wanting pictures for a session, keeping its encoders until the
	/// thread sees the matching close.
	fn end(&self, key: SessionId) {
		let mut state = self.state.lock();
		if state.session.as_ref().is_some_and(|session| session.key == key) {
			state.permits = Permits::default();
			state.session = None;
			state.requested = 0;
			state.demand = 0;
			state.resync = 0;
			state.retarget();
		}
	}

	pub fn demand(&self, key: SessionId, renditions: u8) -> Result<Option<Event>> {
		let mut state = self.state.lock();
		let count = state.renditions(key)?;
		if u32::from(renditions) >> count != 0 {
			bail!("demand mask {renditions:#b} names renditions beyond {count}");
		}
		state.requested = renditions;
		Ok(self.refresh(&mut state, true))
	}

	/// Enqueue under the state lock so a detach cannot be overtaken by an
	/// older grant, even when Demand and Readmit race on different threads.
	fn refresh(&self, state: &mut State, reply: bool) -> Option<Event> {
		let previous = state.demand;
		let status = state.admit(reply);
		state.retarget();
		if state.demand != previous {
			self.wake_demand(state);
		}
		if let Some((key, event)) = status {
			if reply || previous != state.demand || state.sources.is_empty() {
				self.output.send(key.connection, event.clone());
			}
			return Some(event);
		}
		None
	}

	// Parking or detaching the last camera leaves no next frame to release its encoders.
	fn wake_demand(&self, state: &mut State) {
		if !state.demand_pending {
			state.demand_pending = true;
			self.send(Work::Demand);
		}
	}

	pub fn keyframe(&self, key: SessionId, rendition: u8) -> Result<()> {
		let mut state = self.state.lock();
		let count = state.renditions(key)?;
		if usize::from(rendition) >= count {
			bail!("rendition {rendition} is beyond {count}");
		}
		state.resync |= 1 << rendition;
		Ok(())
	}

	fn resync(&self, key: SessionId, rendition: usize) {
		let mut state = self.state.lock();
		if state.session.as_ref().is_some_and(|session| session.key == key) {
			state.resync |= 1 << rendition;
		}
	}

	fn plan(&self, source: u64, generation: u64, timestamp_us: u64) -> Option<Plan> {
		self.state.lock().plan(source, generation, timestamp_us)
	}
}

impl State {
	fn limited(&self) -> bool {
		self.session.as_ref().is_some_and(|s| s.admission.limited())
	}

	/// One capture feeds all tracks. Choose the source covering the most
	/// requested tracks, preferring one that can also supply the SD fallback.
	fn admit(&mut self, reply: bool) -> Option<(SessionId, Event)> {
		let session = self.session.as_ref()?;
		let covered = self
			.sources
			.iter()
			.map(|source| source.coverage(&session.renditions))
			.max_by_key(|mask| ((mask & self.requested).count_ones(), mask.count_ones()))
			.unwrap_or(0);
		let (mask, status) = session.admission.update(
			session.key.id,
			&session.renditions,
			&mut self.permits,
			self.requested,
			covered,
			reply,
		);
		self.resync |= mask & !self.demand;
		self.demand = mask;
		Some((session.key, status?))
	}

	fn encoder_demand(&self) -> (u8, Permits) {
		(self.demand, self.permits.clone())
	}

	fn take_demand(&mut self) -> Option<(SessionId, u8, Permits)> {
		self.demand_pending = false;
		let (mask, permits) = self.encoder_demand();
		Some((self.session.as_ref()?.key, mask, permits))
	}

	fn renditions(&self, key: SessionId) -> Result<usize> {
		match &self.session {
			Some(session) if session.key == key => Ok(session.renditions.len()),
			_ => bail!("stream {} is not open", key.id),
		}
	}

	/// What to encode from a picture of `source` at `timestamp_us`, taken at
	/// `generation`, or `None` when nothing should: no session, nobody watching,
	/// or a picture from a camera the stream has since switched away from.
	fn plan(&mut self, source: u64, generation: u64, timestamp_us: u64) -> Option<Plan> {
		if self.generation != generation || self.target != Some(source) {
			return None;
		}
		let session = self.session.as_ref()?;
		let mut renditions = Vec::new();
		for index in 0..session.renditions.len() {
			let bit = 1 << index;
			if self.demand & bit == 0 || self.latest[index].is_some_and(|latest| latest >= timestamp_us) {
				continue;
			}
			self.latest[index] = Some(timestamp_us);
			renditions.push(Planned {
				index,
				keyframe: self.resync & bit != 0,
			});
			// Only once planned: a skipped instant leaves the IDR to the next one.
			self.resync &= !bit;
		}
		Some(Plan {
			permits: self.permits.clone(),
			demand: self.demand,
			session: session.key,
			renditions,
		})
	}

	fn retarget(&mut self) {
		let target = self.session.as_ref().filter(|_| self.demand != 0).and_then(|session| {
			self.sources
				.iter()
				.filter(|source| source.coverage(&session.renditions) & self.demand == self.demand)
				.min_by_key(|source| source.size.pixels())
				.map(|source| source.id)
		});
		if target != self.target {
			self.target = target;
			self.generation += 1;
			// Every rendition restarts from the new camera at an IDR.
			self.resync |= self.demand;
		}
		for source in &self.sources {
			source.wanted.store(Some(source.id) == target, Ordering::Release);
		}
	}
}

fn run(stream: &Channel, output: &Output, work: mpsc::Receiver<Work>) {
	let mut encoding: Option<Encoding> = None;
	// A session opened before any camera attached, so before its device is known.
	let mut waiting: Option<Session> = None;
	while let Ok(work) = work.recv() {
		match work {
			Work::Open(session) => {
				encoding = None;
				waiting = None;
				match stream.device() {
					Some(device) => encoding = open(stream, output, session, device),
					None => waiting = Some(session),
				}
			}
			Work::Attached => {
				if let (Some(session), Some(device)) = (waiting.take(), stream.device()) {
					encoding = open(stream, output, session, device);
				}
			}
			Work::Readmit => {
				let mut state = stream.state.lock();
				if state.limited() && state.requested != 0 {
					stream.refresh(&mut state, false);
				}
			}
			Work::Demand => {
				let Some((key, demand, permits)) = stream.state.lock().take_demand() else {
					continue;
				};
				let Some(open) = encoding.as_mut().filter(|open| open.session.key == key) else {
					continue;
				};
				if let Err(err) = open.set_demand(demand, permits) {
					encoding = None;
					fail(stream, output, key, &err);
				}
			}
			Work::Close(key) => {
				if encoding.as_ref().is_some_and(|open| open.session.key == key) {
					encoding = None;
				}
				if waiting.as_ref().is_some_and(|session| session.key == key) {
					waiting = None;
				}
			}
			Work::Frame(job) => {
				if let Err((key, err)) = frame(stream, output, encoding.as_mut(), job) {
					encoding = None;
					fail(stream, output, key, &err);
				}
			}
			Work::Fail(key, message) => {
				if encoding.as_ref().is_some_and(|open| open.session.key == key) {
					encoding = None;
				}
				if waiting.as_ref().is_some_and(|session| session.key == key) {
					waiting = None;
				}
				fail(stream, output, key, &anyhow::anyhow!(message));
			}
			Work::Shutdown => break,
		}
	}
}

/// CARLA waits for all configs at Open. Fleet can demand a track before Config.
fn open(stream: &Channel, output: &Output, session: Session, device: Device) -> Option<Encoding> {
	let key = session.key;
	match Encoding::open(session, device) {
		Ok((mut opened, configs)) => {
			// Demand can arrive before the first camera supplies its device.
			let state = stream.state.lock();
			state.renditions(key).ok()?;
			let (demand, permits) = state.encoder_demand();
			drop(state);
			if let Err(err) = opened.set_demand(demand, permits) {
				fail(stream, output, key, &err);
				return None;
			}
			for (rendition, init) in configs.into_iter().enumerate() {
				output.send(
					key.connection,
					Event::Config {
						id: key.id,
						rendition: rendition as u8,
						init,
					},
				);
			}
			Some(opened)
		}
		Err(err) => {
			fail(stream, output, key, &err);
			None
		}
	}
}

/// Report a stream failure to the worker, which treats it as fatal.
fn fail(stream: &Channel, output: &Output, key: SessionId, err: &anyhow::Error) {
	tracing::error!(stream = stream.name(), err = format!("{err:#}"), "stream failed");
	stream.end(key);
	output.send(
		key.connection,
		Event::Error {
			id: key.id,
			message: format!("{}: {err:#}", stream.name()),
		},
	);
}

fn frame(
	stream: &Channel,
	output: &Output,
	encoding: Option<&mut Encoding>,
	job: Job,
) -> Result<(), (SessionId, anyhow::Error)> {
	let (generation, number, timestamp_us) = (job.generation, job.frame, job.timestamp_us);
	// Publish only a picture an encoder will read: an unread frame never signals
	// completion, which loses its slot. Dropping the job instead returns the
	// slot as skipped, so the producer waits for its own `ready` and reacquires
	// the image before copying into it again.
	let Some(plan) = stream.plan(job.source().id, generation, timestamp_us) else {
		return Ok(());
	};
	let key = plan.session;
	let Some(encoding) = encoding.filter(|open| open.session.key == key) else {
		return Ok(());
	};
	if plan.renditions.is_empty() {
		return Ok(());
	}
	// A queued picture can see new demand before its wakeup reaches us.
	// Finish opening before publishing a slot that must have a GPU reader.
	encoding
		.set_demand(plan.demand, plan.permits.clone())
		.map_err(|err| (key, err))?;
	let image = job.publish().map_err(|err| (key, err))?;
	encoding
		.encode(stream, output, image, plan, number, timestamp_us)
		.map_err(|err| (key, err))
}

struct Encoding {
	session: Session,
	device: Device,
	encoders: Vec<Option<Encoder>>,
	// Field order matters. Return the permits only after dropping encoders.
	permits: Permits,
	/// Renditions waiting for their first external-image IDR.
	pending_config: u8,
	gate: Gate,
}

/// Keeps each rendition's reference chain whole across packets the worker
/// had no room for. A rendition that loses a packet drops everything after it
/// until the IDR requested at the loss is queued, so the worker never receives
/// a frame whose reference is missing.
#[derive(Default)]
struct Gate {
	broken: u8,
}

impl Gate {
	fn admit(&self, rendition: usize, keyframe: bool) -> bool {
		keyframe || self.broken & (1 << rendition) == 0
	}

	/// Record what became of an admitted packet. True when the rendition just
	/// broke and needs an IDR.
	fn sent(&mut self, rendition: usize, keyframe: bool, sent: &Sent) -> bool {
		let bit = 1 << rendition;
		match sent {
			Sent::Queued => {
				if keyframe {
					self.broken &= !bit;
				}
				false
			}
			Sent::Full => {
				self.broken |= bit;
				true
			}
			Sent::Gone => false,
		}
	}
}

/// Release unwanted sessions first so switching renditions needs no spare GPU slot.
fn reconcile<E>(encoders: &mut [Option<E>], demand: u8, mut open: impl FnMut(usize) -> Result<E>) -> Result<()> {
	for (index, encoder) in encoders.iter_mut().enumerate() {
		if demand & (1 << index) == 0 {
			*encoder = None;
		}
	}
	for (index, encoder) in encoders.iter_mut().enumerate() {
		if demand & (1 << index) != 0 && encoder.is_none() {
			*encoder = Some(open(index)?);
		}
	}
	Ok(())
}

impl Encoding {
	fn open(session: Session, device: Device) -> Result<(Self, Vec<Bytes>)> {
		let mut configs = Vec::new();
		let mut pending_config = 0;
		for (index, rendition) in session.renditions.iter().enumerate() {
			// RADV accepts only external Vulkan images. A limited bridge must
			// also avoid spending an unreserved session on a throwaway probe.
			if session.hardware == Hardware::AmdRadv || session.admission.limited() {
				pending_config |= 1 << index;
			} else {
				let init = session.hardware.probe(rendition, device).and_then(probe);
				configs.push(init.with_context(|| format!("probe rendition {}", rendition.name))?);
			}
		}
		Ok((
			Self {
				pending_config,
				permits: Permits::default(),
				encoders: session.renditions.iter().map(|_| None).collect(),
				session,
				device,
				gate: Gate::default(),
			},
			configs,
		))
	}

	fn set_demand(&mut self, demand: u8, permits: Permits) -> Result<()> {
		let result = reconcile(&mut self.encoders, demand, |index| {
			let rendition = &self.session.renditions[index];
			self.session
				.hardware
				.probe(rendition, self.device)
				.with_context(|| format!("open the encoder for {}", rendition.name))
		});
		if result.is_err() {
			// A partial open can own sessions from either set of permits.
			self.encoders.clear();
		}
		self.permits = permits;
		result
	}

	fn encode(
		&mut self,
		stream: &Channel,
		output: &Output,
		image: vulkan::Frame,
		plan: Plan,
		number: u64,
		timestamp_us: u64,
	) -> Result<()> {
		let key = plan.session;
		let timestamp = moq_net::Timestamp::from_micros(timestamp_us).context("capture timestamp")?;
		// The encoders share one conversion of the capture and each scales it to
		// its rendition on the GPU. The slot's completion is signalled once the
		// last of them has read it, after this frame and its clones drop.
		let frame = Frame::new(timestamp, Surface::Vulkan(image));
		for planned in plan.renditions {
			let encoder = self.encoders[planned.index]
				.as_mut()
				.context("missing demanded encoder")?;
			if planned.keyframe {
				encoder.cut().context("request an IDR")?;
			}
			encoder.encode(&frame).context("encode")?;
			while let Some(packet) = encoder.receive().context("encode")? {
				let keyframe = packet.keyframe;
				let bit = 1 << planned.index;
				if self.pending_config & bit != 0 {
					if !keyframe {
						bail!("first packet is not an IDR");
					}
					let init = parameter_sets(&packet.payload)?;
					output.send(
						key.connection,
						Event::Config {
							id: key.id,
							rendition: planned.index as u8,
							init,
						},
					);
					self.pending_config &= !bit;
				}
				if !self.gate.admit(planned.index, keyframe) {
					continue;
				}
				let packet = protocol::Frame {
					id: key.id,
					rendition: planned.index as u8,
					frame: number,
					timestamp_us,
					keyframe,
					payload: packet.payload,
				};
				let sent = output.try_send(key.connection, packet);
				if self.gate.sent(planned.index, keyframe, &sent) {
					tracing::warn!(
						stream = stream.name(),
						frame = number,
						"worker frame queue full; requesting an IDR"
					);
					stream.resync(key, planned.index);
				}
			}
		}
		Ok(())
	}
}

/// CARLA advertises tracks before receiving demand. NVENC accepts a
/// synthetic gray frame on a throwaway session for this purpose.
fn probe(mut encoder: Encoder) -> Result<Bytes> {
	let size = encoder.size();
	let luma = size.width as usize * size.height as usize;
	let gray = I420::new(size, vec![0x80; luma + luma / 2])?;
	encoder.encode(&Frame::new(moq_net::Timestamp::from_micros(0)?, Surface::I420(gray)))?;
	encoder.flush()?;
	let mut payload = Vec::new();
	while let Some(packet) = encoder.receive()? {
		payload.extend_from_slice(&packet.payload);
	}
	parameter_sets(&payload.into())
}

fn parameter_sets(payload: &Bytes) -> Result<Bytes> {
	let mut sets = Vec::new();
	let (mut sps, mut pps) = (false, false);
	for nal in nals(payload)? {
		match nal.first().map(|header| header & 0x1f) {
			Some(7) => sps = true,
			Some(8) => pps = true,
			_ => continue,
		}
		sets.push(nal);
	}
	if !sps || !pps {
		bail!("the encoder emitted incomplete SPS/PPS");
	}
	Ok(annexb::build_prefix(&sets))
}

fn nals(payload: &Bytes) -> Result<Vec<Bytes>> {
	let mut buf = payload.clone();
	let mut iter = annexb::NalIterator::new(&mut buf);
	let mut nals = Vec::new();
	for nal in iter.by_ref() {
		nals.push(nal?);
	}
	nals.extend(iter.flush()?);
	Ok(nals)
}

#[cfg(test)]
mod test;
