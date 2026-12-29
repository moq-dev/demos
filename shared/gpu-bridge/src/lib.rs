//! GPU video bridge for CARLA and Fleet.
//!
//! Producers share exportable Vulkan images with a hardware H.264 encoder.
//! Compressed video reaches a worker over a Unix socket. Raw pixels stay on
//! the GPU. Unsupported devices and failed GPU operations are errors.
//!
//! - [`Bridge`] listens for the worker and owns the streams. The CARLA plugin
//!   holds one per process through `carla/include/carla_bridge.h`. Other
//!   producers own explicit handles via `include/gpu_bridge.h`.
//! - A stream is one worker broadcast (`truck1/front`) with its renditions,
//!   demand and encoders. Cameras register as sources of a stream by name.
//! - A [`Source`] is one camera's bounded set of exportable image slots.
//!
//! The worker protocol is [`protocol`].
//!
//! Linux only; the crate is empty elsewhere.
#![cfg_attr(
	not(target_os = "linux"),
	allow(
		rustdoc::broken_intra_doc_links,
		reason = "the items these docs link to are Linux-only"
	)
)]
#![cfg(target_os = "linux")]

mod backend;
mod capacity;
mod ffi;
#[cfg(test)]
mod prop;
pub mod protocol;
mod server;
mod source;
mod stream;

use std::collections::HashMap;
use std::fs::{File, TryLockError};
use std::os::fd::AsRawFd;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use anyhow::{Context, Result, bail};
use parking_lot::Mutex;

pub use backend::Hardware;
pub use capacity::{EncoderCapacity, fleet_profiles};
pub use moq_video::Size;
pub use moq_video::frame::vulkan::{Device, Format};
pub use source::{Acquired, Previous, Source};

use capacity::Admission;
use server::Output;
use stream::Stream;

/// The bridge: a socket for the worker and the streams it encodes.
pub struct Bridge {
	shared: Arc<Shared>,
	listener: Option<JoinHandle<()>>,
	/// The listening descriptor stays here so shutdown still wakes `accept` if
	/// the socket path is removed while the bridge is live.
	socket: UnixListener,
	/// Held for the bridge's life: whoever holds it owns the socket path, so a
	/// second process refuses the path instead of unlinking a live listener.
	_lock: File,
}

/// Selection for one bridge. Defaults to unlimited NVENC or, in a
/// Vulkan-only build, unlimited RADV.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
	pub hardware: Hardware,
	/// Set only for workers that understand Fleet's Status event. Limited
	/// streams use track names "hd" and "sd" and demand before waiting for config.
	pub capacity: Option<EncoderCapacity>,
	/// Probe real hardware session capacity when the first source registers.
	/// This is disabled for the legacy CARLA path and enabled by the Fleet ABI.
	pub probe_capacity: bool,
}

pub(crate) struct Shared {
	hardware: Hardware,
	admission: Admission,
	path: PathBuf,
	output: Arc<Output>,
	streams: Mutex<HashMap<String, Arc<Stream>>>,
	closing: AtomicBool,
}

impl Bridge {
	/// Listen for the worker at `path`, replacing a socket a previous process
	/// left behind. Another live bridge on `path` is an error.
	pub fn listen(path: impl Into<PathBuf>) -> Result<Self> {
		Self::start(path, Options::default())
	}

	/// Listen with an explicit hardware backend and optional startup budget.
	pub fn start(path: impl Into<PathBuf>, options: Options) -> Result<Self> {
		options.hardware.backend()?;
		if options.probe_capacity && options.capacity.is_some() {
			bail!("cannot combine explicit and probed capacity");
		}
		let path = path.into();
		// A socket file cannot say whether its listener is alive, and probing it
		// with a connection would displace that bridge's worker. An flock beside
		// it can: the kernel releases it when its holder exits.
		let mut lock_path = path.clone().into_os_string();
		lock_path.push(".lock");
		let lock_path = PathBuf::from(lock_path);
		let lock = File::options()
			.write(true)
			.create(true)
			.truncate(false)
			.open(&lock_path)
			.with_context(|| format!("open {}", lock_path.display()))?;
		match lock.try_lock() {
			Ok(()) => {}
			Err(TryLockError::WouldBlock) => {
				bail!("another bridge is listening on {}", path.display())
			}
			Err(TryLockError::Error(err)) => {
				return Err(err).with_context(|| format!("lock {}", lock_path.display()));
			}
		}
		match std::fs::symlink_metadata(&path) {
			Ok(meta) if meta.file_type().is_socket() => {
				std::fs::remove_file(&path).with_context(|| format!("remove the stale socket {}", path.display()))?;
			}
			Ok(_) => bail!("{} exists and is not a socket", path.display()),
			Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
			Err(err) => return Err(err).with_context(|| format!("inspect {}", path.display())),
		}
		let listener = UnixListener::bind(&path).with_context(|| format!("listen on {}", path.display()))?;
		let shared = Arc::new(Shared {
			hardware: options.hardware,
			admission: if options.probe_capacity {
				Admission::measured()
			} else {
				Admission::new(options.capacity)
			},
			path,
			output: Arc::default(),
			streams: Mutex::default(),
			closing: AtomicBool::new(false),
		});
		let socket = listener.try_clone().context("clone the bridge listener")?;
		let listener = std::thread::Builder::new()
			.name("gpu-bridge:listen".into())
			.spawn({
				let shared = shared.clone();
				move || server::listen(&shared, listener)
			})
			.context("start the bridge listener")?;
		Ok(Self {
			shared,
			listener: Some(listener),
			socket,
			_lock: lock,
		})
	}

	/// The socket the worker connects to.
	pub fn path(&self) -> &Path {
		&self.shared.path
	}

	/// Register a camera of `stream` rendering `size` images in `format` on the
	/// Vulkan `device`, with `slots` images to cycle. Every camera of a stream
	/// renders on one device.
	pub fn source(&self, stream: &str, device: Device, size: Size, format: Format, slots: usize) -> Result<Source> {
		self.shared.admission.probe(self.shared.hardware, device)?;
		let stream = self.shared.stream(stream)?;
		Source::new(stream, device, size, format, slots)
	}
}

impl Drop for Bridge {
	fn drop(&mut self) {
		self.shared.closing.store(true, Ordering::Release);
		if let Some(listener) = self.listener.take() {
			// Wake either an accept error backoff or a blocking accept. The path may
			// have been unlinked already, so connecting to it is not sufficient.
			listener.thread().unpark();
			// SAFETY: `self.socket` owns the listening descriptor through this call.
			unsafe { libc::shutdown(self.socket.as_raw_fd(), libc::SHUT_RDWR) };
			let _ = listener.join();
		}
		self.shared.output.shutdown();
		for stream in self.shared.streams.lock().drain().map(|(_, stream)| stream) {
			stream.shutdown();
		}
		let _ = std::fs::remove_file(&self.shared.path);
	}
}

impl Shared {
	fn closing(&self) -> bool {
		self.closing.load(Ordering::Acquire)
	}

	/// The stream called `name`, started on first use by either side.
	fn stream(&self, name: &str) -> Result<Arc<Stream>> {
		let mut streams = self.streams.lock();
		if let Some(stream) = streams.get(name) {
			return Ok(stream.clone());
		}
		let stream = Stream::spawn(name.to_owned(), self.output.clone())?;
		streams.insert(name.to_owned(), stream.clone());
		Ok(stream)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::os::unix::net::UnixStream;

	#[test]
	fn a_live_bridge_keeps_its_socket() {
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("bridge.sock");
		let first = Bridge::listen(&path).unwrap();
		let err = Bridge::listen(&path).err().expect("a second bridge on the path");
		assert!(err.to_string().contains("another bridge"), "{err:#}");
		// The first bridge still owns a socket that accepts connections.
		UnixStream::connect(&path).expect("the first bridge still listens");
		drop(first);
	}

	#[test]
	fn a_stale_socket_is_replaced() {
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("bridge.sock");
		// A listener that exited without unlinking, like a crashed process.
		drop(UnixListener::bind(&path).unwrap());
		let bridge = Bridge::listen(&path).unwrap();
		UnixStream::connect(&path).expect("the new bridge listens");
		drop(bridge);
	}

	#[test]
	fn shutdown_after_unlink() {
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("bridge.sock");
		let bridge = Bridge::listen(&path).unwrap();
		UnixStream::connect(&path).expect("the bridge listens");
		std::fs::remove_file(&path).unwrap();
		drop(bridge);
	}
}
