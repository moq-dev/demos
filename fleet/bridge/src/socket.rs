//! Local Unix socket carrying camera demand and encoded H.264 packets.

use crate::capacity::{Admission, Decision, EncoderCapacity, Rendition, capacity_from_env};
use crate::protocol::{self, Event, Rendition as WireRendition, Request};
use anyhow::{Context, Result, bail};
use bytes::Bytes;
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::net::Shutdown;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError, sync_channel};
use std::thread::{self, JoinHandle};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraDemand {
	pub sd: bool,
	pub hd: bool,
}
impl CameraDemand {
	pub fn mask(self) -> u8 {
		u8::from(self.sd) | (u8::from(self.hd) << 1)
	}
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamConfig {
	pub name: String,
	pub renditions: Vec<WireRendition>,
}
#[derive(Default)]
struct State {
	demands: HashMap<u32, CameraDemand>,
	configs: HashMap<u32, StreamConfig>,
	allocations: HashMap<u32, Vec<Decision>>,
	owners: HashMap<u32, u64>,
	keyframes: HashSet<(u32, u8)>,
	admission: Admission,
}
impl State {
	fn close(&mut self, id: u32, owner: u64) -> bool {
		if self.owners.get(&id).copied() != Some(owner) {
			return false;
		}
		if let Some(allocations) = self.allocations.remove(&id) {
			for decision in allocations {
				self.admission.release(decision);
			}
		}
		self.demands.remove(&id);
		self.configs.remove(&id);
		self.owners.remove(&id);
		self.keyframes.retain(|(stream, _)| *stream != id);
		true
	}
}
struct Client {
	tx: SyncSender<Bytes>,
	socket: Arc<UnixStream>,
	owner: u64,
}
impl Client {
	fn close(&self) {
		let _ = self.socket.shutdown(Shutdown::Both);
	}
}
#[derive(Default)]
pub struct Output {
	clients: Mutex<Vec<Arc<Client>>>,
}
impl Output {
	fn add(&self, stream: &UnixStream, owner: u64) -> std::io::Result<Arc<Client>> {
		let (tx, rx) = sync_channel::<Bytes>(32);
		let writer = stream.try_clone()?;
		let socket = Arc::new(stream.try_clone()?);
		thread::Builder::new()
			.name("fleet-bridge:writer".into())
			.spawn(move || {
				let mut writer = writer;
				while let Ok(message) = rx.recv() {
					if protocol::write(&mut writer, &message).is_err() {
						let _ = writer.shutdown(Shutdown::Both);
						break;
					}
				}
			})
			.expect("start bridge writer");
		let client = Arc::new(Client { tx, socket, owner });
		self.clients.lock().push(client.clone());
		Ok(client)
	}
	fn send_for(&self, owner: u64, event: Event) {
		let bytes = event.encode();
		self.clients.lock().retain(|client| {
			if client.owner != owner {
				return true;
			}
			match client.tx.try_send(bytes.clone()) {
				Ok(()) => true,
				Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
					client.close();
					false
				}
			}
		});
	}
	fn remove(&self, client: &Arc<Client>) {
		self.clients.lock().retain(|candidate| !Arc::ptr_eq(candidate, client));
		client.close();
	}
	fn direct(&self, client: &Client, event: Event) -> bool {
		let sent = client.tx.try_send(event.encode()).is_ok();
		if !sent {
			client.close();
		}
		sent
	}
}

pub struct BridgeServer {
	path: PathBuf,
	listener: Option<JoinHandle<()>>,
	output: Arc<Output>,
	state: Arc<Mutex<State>>,
	closing: Arc<AtomicBool>,
	_lock: File,
}
impl BridgeServer {
	pub fn listen(path: impl Into<PathBuf>) -> Result<Self> {
		// Until the Godot handoff supplies a real Vulkan device, no encoder
		// session is admitted. Operators may provide measured startup capacity
		// explicitly for a standalone producer with FLEET_ENCODER_* variables.
		Self::listen_with_capacity(path, capacity_from_env(EncoderCapacity::new(0, 0)))
	}
	pub fn listen_with_capacity(path: impl Into<PathBuf>, capacity: EncoderCapacity) -> Result<Self> {
		let path = path.into();
		let mut lock_path = path.clone().into_os_string();
		lock_path.push(".lock");
		let lock_path = PathBuf::from(lock_path);
		let lock = File::options()
			.write(true)
			.create(true)
			.truncate(false)
			.open(&lock_path)
			.with_context(|| format!("open {}", lock_path.display()))?;
		use std::os::unix::io::AsRawFd;
		if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
			bail!("another fleet bridge owns {}", path.display());
		}
		match std::fs::symlink_metadata(&path) {
			Ok(meta) if meta.file_type().is_socket() => std::fs::remove_file(&path)?,
			Ok(_) => bail!("{} exists and is not a socket", path.display()),
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
			Err(e) => return Err(e.into()),
		}
		let listener = UnixListener::bind(&path)?;
		listener.set_nonblocking(true)?;
		let output = Arc::new(Output::default());
		let state = Arc::new(Mutex::new(State {
			admission: Admission::new(capacity),
			..State::default()
		}));
		let thread_output = output.clone();
		let thread_state = state.clone();
		let next_owner = Arc::new(AtomicU64::new(1));
		let thread_next_owner = next_owner.clone();
		let thread_path = path.clone();
		let closing = Arc::new(AtomicBool::new(false));
		let thread_closing = closing.clone();
		let listener = thread::Builder::new()
			.name("fleet-bridge:listen".into())
			.spawn(move || {
				while !thread_closing.load(Ordering::Acquire) {
					match listener.accept() {
						Ok((stream, _)) => {
							let output = thread_output.clone();
							let state = thread_state.clone();
							let owner = thread_next_owner.fetch_add(1, Ordering::Relaxed);
							thread::spawn(move || handle(stream, output, state, owner));
						}
						Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
							thread::sleep(std::time::Duration::from_millis(2))
						}
						Err(_) => break,
					}
				}
				let _ = std::fs::remove_file(thread_path);
			})?;
		Ok(Self {
			path,
			listener: Some(listener),
			output,
			state,
			closing,
			_lock: lock,
		})
	}
	pub fn path(&self) -> &Path {
		&self.path
	}
	pub fn demand(&self, id: u32) -> CameraDemand {
		self.state
			.lock()
			.demands
			.get(&id)
			.cloned()
			.unwrap_or(CameraDemand { sd: false, hd: false })
	}
	pub fn config(&self, id: u32) -> Option<StreamConfig> {
		self.state.lock().configs.get(&id).cloned()
	}
	pub fn publish(&self, frame: protocol::Frame) {
		self.send_to(frame.id, Event::Frame(frame));
	}
	pub fn publish_config(&self, id: u32, rendition: u8, init: Bytes) {
		self.send_to(id, Event::Config { id, rendition, init });
	}
	pub fn take_keyframe(&self, id: u32, rendition: u8) -> bool {
		self.state.lock().keyframes.remove(&(id, rendition))
	}
	pub fn status(&self, id: u32, demand: CameraDemand, message: impl Into<String>) {
		self.send_to(
			id,
			Event::Status {
				id,
				sd: demand.sd,
				hd: demand.hd,
				message: message.into(),
			},
		);
	}
	fn send_to(&self, id: u32, event: Event) {
		let Some(owner) = self.state.lock().owners.get(&id).copied() else {
			return;
		};
		self.output.send_for(owner, event);
	}
}
impl Drop for BridgeServer {
	fn drop(&mut self) {
		self.closing.store(true, Ordering::Release);
		let _ = UnixStream::connect(&self.path);
		if let Some(thread) = self.listener.take() {
			let _ = thread.join();
		}
		let _ = std::fs::remove_file(&self.path);
	}
}

fn handle(mut stream: UnixStream, output: Arc<Output>, state: Arc<Mutex<State>>, owner: u64) {
	let client = match output.add(&stream, owner) {
		Ok(client) => client,
		Err(_) => return,
	};
	let mut owned = HashSet::new();
	loop {
		let Some((kind, body)) = (match protocol::read(&mut stream) {
			Ok(value) => value,
			Err(error) => {
				output.direct(
					&client,
					Event::Error {
						id: 0,
						message: error.to_string(),
					},
				);
				None
			}
		}) else {
			break;
		};
		let request = match Request::decode(kind, body) {
			Ok(request) => request,
			Err(error) => {
				output.direct(
					&client,
					Event::Error {
						id: 0,
						message: error.to_string(),
					},
				);
				break;
			}
		};
		match request {
			Request::Hello { version } if version == protocol::VERSION => {
				output.direct(&client, Event::Hello { version });
			}
			Request::Hello { version } => {
				output.direct(
					&client,
					Event::Error {
						id: 0,
						message: format!("protocol version {version} unsupported"),
					},
				);
				break;
			}
			Request::Open { id, name, renditions } => {
				let mut shared = state.lock();
				if let Some(existing) = shared.owners.get(&id).copied() {
					if existing == owner {
						shared.close(id, owner);
					} else {
						output.direct(
							&client,
							Event::Error {
								id,
								message: "stream id is already open on another connection".into(),
							},
						);
						continue;
					}
				}
				shared.configs.insert(
					id,
					StreamConfig {
						name,
						renditions: renditions.clone(),
					},
				);
				shared.owners.insert(id, owner);
				owned.insert(id);
			}
			Request::Demand { id, renditions } => {
				let mut shared = state.lock();
				if !owned.contains(&id) {
					output.direct(
						&client,
						Event::Error {
							id,
							message: "demand for a stream not opened on this connection".into(),
						},
					);
					continue;
				}
				let Some(config) = shared.configs.get(&id).cloned() else {
					continue;
				};
				let valid_mask = if config.renditions.len() == 8 {
					u8::MAX
				} else {
					(1u8 << config.renditions.len()) - 1
				};
				if renditions & !valid_mask != 0 {
					output.direct(
						&client,
						Event::Error {
							id,
							message: "demand contains a rendition index not present in Open".into(),
						},
					);
					continue;
				}
				if let Some(previous) = shared.allocations.remove(&id) {
					for decision in previous {
						shared.admission.release(decision);
					}
				}
				let mut actual = CameraDemand { sd: false, hd: false };
				let mut allocations = Vec::new();
				let mut messages = Vec::new();
				let wants = |name: &str| {
					config
						.renditions
						.iter()
						.enumerate()
						.any(|(index, rendition)| renditions & (1 << index) != 0 && rendition.name == name)
				};
				if wants("hd") {
					let has_sd_fallback = config.renditions.iter().any(|rendition| rendition.name == "sd");
					match shared.admission.request_with_fallback(true, has_sd_fallback) {
						Decision::Dedicated(Rendition::Hd) => {
							actual.hd = true;
							allocations.push(Decision::Dedicated(Rendition::Hd));
						}
						Decision::Dedicated(Rendition::Sd) => {
							actual.sd = true;
							allocations.push(Decision::Dedicated(Rendition::Sd));
							{
								messages.push("hd downgraded to sd");
							}
						}
						Decision::Refused => messages.push("hd refused: encoder capacity exhausted"),
						Decision::Shared(_) => unreachable!(),
					}
				}
				if wants("sd") && !actual.sd {
					match shared.admission.request(false) {
						Decision::Dedicated(Rendition::Sd) => {
							actual.sd = true;
							allocations.push(Decision::Dedicated(Rendition::Sd));
						}
						Decision::Refused => messages.push("sd refused: encoder capacity exhausted"),
						Decision::Dedicated(Rendition::Hd) | Decision::Shared(_) => unreachable!(),
					}
				}
				let message = if messages.is_empty() {
					"demand admitted".into()
				} else {
					messages.join("; ")
				};
				shared.demands.insert(id, actual.clone());
				shared.allocations.insert(id, allocations);
				output.direct(
					&client,
					Event::Status {
						id,
						sd: actual.sd,
						hd: actual.hd,
						message,
					},
				);
			}
			Request::Keyframe { id, rendition } => {
				if !owned.contains(&id) {
					output.direct(
						&client,
						Event::Error {
							id,
							message: "keyframe for a stream not opened on this connection".into(),
						},
					);
				} else if state
					.lock()
					.configs
					.get(&id)
					.is_none_or(|config| rendition as usize >= config.renditions.len())
				{
					output.direct(
						&client,
						Event::Error {
							id,
							message: "unknown rendition".into(),
						},
					);
				} else {
					state.lock().keyframes.insert((id, rendition));
				}
			}
			Request::Close { id } => {
				state.lock().close(id, owner);
				owned.remove(&id);
				output.direct(
					&client,
					Event::Status {
						id,
						sd: false,
						hd: false,
						message: "camera parked".into(),
					},
				);
			}
		}
	}
	for id in owned {
		state.lock().close(id, owner);
	}
	output.remove(&client);
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::protocol::{self, Request};
	use std::io::Write;
	#[test]
	fn demand_updates_and_parks() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(1, 1)).unwrap();
		let mut client = UnixStream::connect(server.path()).unwrap();
		client
			.write_all(
				&Request::Hello {
					version: protocol::VERSION,
				}
				.encode(),
			)
			.unwrap();
		client
			.write_all(
				&Request::Open {
					id: 4,
					name: "agent/front".into(),
					renditions: vec![protocol::Rendition::sd(), protocol::Rendition::hd()],
				}
				.encode(),
			)
			.unwrap();
		client
			.write_all(&Request::Demand { id: 4, renditions: 3 }.encode())
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.demand(4).mask(), 3);
		client.write_all(&Request::Close { id: 4 }.encode()).unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.demand(4).mask(), 0);
	}
	#[test]
	fn saturation_downgrades_or_refuses() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(0, 0)).unwrap();
		let mut client = UnixStream::connect(server.path()).unwrap();
		client
			.write_all(
				&Request::Open {
					id: 1,
					name: "x".into(),
					renditions: vec![protocol::Rendition::hd(), protocol::Rendition::sd()],
				}
				.encode(),
			)
			.unwrap();
		client
			.write_all(&Request::Demand { id: 1, renditions: 1 }.encode())
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.demand(1).mask(), 0);
	}
	#[test]
	fn hd_only_open_does_not_reserve_an_unopened_sd_fallback() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(0, 1)).unwrap();
		let mut client = UnixStream::connect(server.path()).unwrap();
		client
			.write_all(
				&Request::Open {
					id: 5,
					name: "x".into(),
					renditions: vec![protocol::Rendition::hd()],
				}
				.encode(),
			)
			.unwrap();
		client
			.write_all(&Request::Demand { id: 5, renditions: 1 }.encode())
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.demand(5).mask(), 0);
	}
	#[test]
	fn demand_cannot_select_an_unopened_rendition() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(1, 1)).unwrap();
		let mut client = UnixStream::connect(server.path()).unwrap();
		client
			.write_all(
				&Request::Open {
					id: 2,
					name: "x".into(),
					renditions: vec![protocol::Rendition::sd()],
				}
				.encode(),
			)
			.unwrap();
		client
			.write_all(&Request::Demand { id: 2, renditions: 2 }.encode())
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.demand(2).mask(), 0);
	}
	#[test]
	fn stream_id_is_owned_by_one_connection() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(1, 1)).unwrap();
		let mut first = UnixStream::connect(server.path()).unwrap();
		first
			.write_all(
				&Request::Open {
					id: 3,
					name: "first".into(),
					renditions: vec![protocol::Rendition::sd()],
				}
				.encode(),
			)
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		let mut second = UnixStream::connect(server.path()).unwrap();
		second
			.write_all(
				&Request::Open {
					id: 3,
					name: "second".into(),
					renditions: vec![protocol::Rendition::hd()],
				}
				.encode(),
			)
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert_eq!(server.config(3).unwrap().name, "first");
	}
	#[test]
	fn keyframe_requests_are_queued_for_the_encoder() {
		let dir = tempfile::tempdir().unwrap();
		let server =
			BridgeServer::listen_with_capacity(dir.path().join("bridge.sock"), EncoderCapacity::new(1, 1)).unwrap();
		let mut client = UnixStream::connect(server.path()).unwrap();
		client
			.write_all(
				&Request::Open {
					id: 4,
					name: "x".into(),
					renditions: vec![protocol::Rendition::sd()],
				}
				.encode(),
			)
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		client
			.write_all(&Request::Keyframe { id: 4, rendition: 0 }.encode())
			.unwrap();
		std::thread::sleep(std::time::Duration::from_millis(20));
		assert!(server.take_keyframe(4, 0));
		assert!(!server.take_keyframe(4, 0));
	}
}
