//! Local Unix socket carrying camera demand and encoded H.264 packets.

use crate::protocol::{self, Event, Request};
use anyhow::{Context, Result, bail};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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

#[derive(Default)]
pub struct Output {
	clients: Mutex<Vec<Arc<Mutex<UnixStream>>>>,
}
impl Output {
	fn add(&self, stream: UnixStream) -> Arc<Mutex<UnixStream>> {
		let stream = Arc::new(Mutex::new(stream));
		self.clients.lock().push(stream.clone());
		stream
	}
	pub fn send(&self, event: Event) {
		let bytes = event.encode();
		self.clients
			.lock()
			.retain(|client| protocol::write(&mut *client.lock(), &bytes).is_ok());
	}
}

pub struct BridgeServer {
	path: PathBuf,
	listener: Option<JoinHandle<()>>,
	output: Arc<Output>,
	demands: Arc<Mutex<HashMap<u32, CameraDemand>>>,
	closing: Arc<AtomicBool>,
	_lock: File,
}
impl BridgeServer {
	pub fn listen(path: impl Into<PathBuf>) -> Result<Self> {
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
		let rc = unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
		if rc != 0 {
			bail!("another fleet bridge owns {}", path.display());
		}
		match std::fs::symlink_metadata(&path) {
			Ok(meta) if meta.file_type().is_socket() => std::fs::remove_file(&path)?,
			Ok(_) => bail!("{} exists and is not a socket", path.display()),
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
			Err(e) => return Err(e.into()),
		}
		let listener = UnixListener::bind(&path).with_context(|| format!("bind {}", path.display()))?;
		listener.set_nonblocking(true)?;
		let output = Arc::new(Output::default());
		let demands = Arc::new(Mutex::new(HashMap::new()));
		let thread_output = output.clone();
		let thread_demands = demands.clone();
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
							let demands = thread_demands.clone();
							thread::spawn(move || handle(stream, output, demands));
						}
						Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
							thread::sleep(std::time::Duration::from_millis(2));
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
			demands,
			closing,
			_lock: lock,
		})
	}
	pub fn path(&self) -> &Path {
		&self.path
	}
	pub fn demand(&self, id: u32) -> CameraDemand {
		self.demands
			.lock()
			.get(&id)
			.cloned()
			.unwrap_or(CameraDemand { sd: false, hd: false })
	}
	pub fn publish(&self, frame: protocol::Frame) {
		self.output.send(Event::Frame(frame));
	}
	pub fn status(&self, id: u32, demand: CameraDemand, message: impl Into<String>) {
		self.output.send(Event::Status {
			id,
			sd: demand.sd,
			hd: demand.hd,
			message: message.into(),
		});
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
fn handle(mut stream: UnixStream, output: Arc<Output>, demands: Arc<Mutex<HashMap<u32, CameraDemand>>>) {
	let client = output.add(stream.try_clone().expect("clone Unix stream"));
	loop {
		let Some((kind, body)) = (match protocol::read(&mut stream) {
			Ok(value) => value,
			Err(error) => {
				let _ = protocol::write(
					&mut *client.lock(),
					&Event::Error {
						id: 0,
						message: error.to_string(),
					}
					.encode(),
				);
				break;
			}
		}) else {
			break;
		};
		let request = match Request::decode(kind, body) {
			Ok(request) => request,
			Err(error) => {
				let _ = protocol::write(
					&mut *client.lock(),
					&Event::Error {
						id: 0,
						message: error.to_string(),
					}
					.encode(),
				);
				break;
			}
		};
		match request {
			Request::Hello { version } if version == protocol::VERSION => {
				let _ = protocol::write(&mut *client.lock(), &Event::Hello { version }.encode());
			}
			Request::Hello { version } => {
				let _ = protocol::write(
					&mut *client.lock(),
					&Event::Error {
						id: 0,
						message: format!("protocol version {version} unsupported"),
					}
					.encode(),
				);
				break;
			}
			Request::Demand { id, renditions } => {
				let demand = CameraDemand {
					sd: renditions & 1 != 0,
					hd: renditions & 2 != 0,
				};
				demands.lock().insert(id, demand.clone());
				output.send(Event::Status {
					id,
					sd: demand.sd,
					hd: demand.hd,
					message: "demand updated".into(),
				});
			}
			Request::Close { id } => {
				demands.lock().remove(&id);
				output.send(Event::Status {
					id,
					sd: false,
					hd: false,
					message: "camera parked".into(),
				});
			}
			Request::Open { id, .. } => {
				demands
					.lock()
					.entry(id)
					.or_insert(CameraDemand { sd: false, hd: false });
			}
			Request::Keyframe { .. } => {}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::protocol::{self, Request};
	use std::io::Write;
	#[test]
	fn demand_updates_and_parks() {
		let dir = tempfile::tempdir().unwrap();
		let server = BridgeServer::listen(dir.path().join("bridge.sock")).unwrap();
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
		std::thread::sleep(std::time::Duration::from_millis(10));
		assert_eq!(server.demand(4).mask(), 3);
		client.write_all(&Request::Close { id: 4 }.encode()).unwrap();
		std::thread::sleep(std::time::Duration::from_millis(10));
		assert_eq!(server.demand(4).mask(), 0);
	}
}
