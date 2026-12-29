//! Linux producer ABI in include/gpu_bridge.h, plus the frozen CARLA adapter.
//! The caller supplies live handles, valid arrays and NUL-terminated strings,
//! and upholds the Vulkan ownership and synchronization contract in the header.
mod carla;
#[cfg(test)]
mod test;

use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::{CStr, CString, c_char, c_int};
use std::mem::size_of;
use std::os::fd::{FromRawFd, OwnedFd};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Once;

use anyhow::{Context, Result, bail};
use moq_video::frame::vulkan::Handles;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

use crate::{Bridge, Device, Format, Hardware, Options, Previous, Size, Source};

thread_local! {
	static ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

/// Channel order and previous use have the same values in both headers.
const RGBA: u32 = 0;
const BGRA: u32 = 1;

const SLOT_FRESH: u32 = 0;
const SLOT_ENCODED: u32 = 1;
const SLOT_SKIPPED: u32 = 2;

/// Log to the simulator's stderr as `RUST_LOG` says, else at info.
///
/// Unreal installs no subscriber, and without one every event is dropped. A
/// Rust host that installed its own keeps it.
fn init_log() {
	static INIT: Once = Once::new();
	INIT.call_once(|| {
		let filter = EnvFilter::builder()
			.with_default_directive(LevelFilter::INFO.into())
			.from_env_lossy();
		let _ = tracing_subscriber::fmt()
			.with_env_filter(filter)
			.with_writer(std::io::stderr)
			.try_init();
	});
}

fn guard<T>(failed: T, body: impl FnOnce() -> Result<T>) -> T {
	// Clear the TLS slot but keep its allocation alive for callers forwarding
	// gpu_bridge_error() directly to source_fail.
	let _previous = ERROR.take();
	let error = match catch_unwind(AssertUnwindSafe(body)) {
		Ok(Ok(value)) => return value,
		Ok(Err(err)) => format!("{err:#}"),
		Err(panic) => {
			let message = panic
				.downcast_ref::<&str>()
				.map(|s| s.to_string())
				.or_else(|| panic.downcast_ref::<String>().cloned())
				.unwrap_or_default();
			format!("GPU bridge panicked: {message}")
		}
	};
	tracing::error!(%error, "GPU bridge call failed");
	let error = CString::new(error.replace('\0', " ")).expect("NULs replaced");
	ERROR.set(Some(error));
	failed
}

/// # Safety
/// `value` is NULL or a NUL-terminated string.
unsafe fn text<'a>(value: *const c_char, what: &str) -> Result<&'a str> {
	if value.is_null() {
		bail!("{what} is NULL");
	}
	// SAFETY: the caller passes a NUL-terminated string.
	unsafe { CStr::from_ptr(value) }
		.to_str()
		.with_context(|| format!("{what} is not UTF-8"))
}

#[repr(C)]
pub struct GpuBridgeConfig {
	struct_size: u32,
	backend: u32,
	socket: *const c_char,
	capacity_mode: u32,
	hd: u32,
	sd: u32,
}

#[repr(C)]
pub struct GpuBridgeSourceConfig {
	struct_size: u32,
	channels: u32,
	stream: *const c_char,
	device_uuid: [u8; 16],
	driver_uuid: [u8; 16],
	width: u32,
	height: u32,
}

#[repr(C)]
pub struct GpuBridgeSlotImport {
	memory_fd: c_int,
	timeline_fd: c_int,
	allocation_size: u64,
	memory_type: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GpuBridgeLease {
	token: u64,
	slot: u32,
	previous: u32,
	wait: u64,
	ready: u64,
}

const V2_ABI: u32 = 2;
const V2_CAPACITY_UNLIMITED: u32 = 0;
const V2_CAPACITY_EXPLICIT: u32 = 1;
const V2_CAPACITY_PROBE: u32 = 2;

const V2_BACKEND_AUTO: u32 = 0;
const V2_BACKEND_NVENC: u32 = 1;
const V2_BACKEND_VULKAN: u32 = 2;

fn device(device_uuid: [u8; 16], driver_uuid: [u8; 16]) -> Result<Device> {
	if device_uuid == [0; 16] || driver_uuid == [0; 16] {
		bail!("device and driver UUIDs must both be non-zero");
	}
	Ok(Device {
		device_uuid,
		driver_uuid,
		render_node: None,
	})
}

fn format(channels: u32) -> Result<Format> {
	match channels {
		RGBA => Ok(Format::Rgba8),
		BGRA => Ok(Format::Bgra8),
		other => bail!("unknown channel order {other}"),
	}
}

fn previous(value: Previous) -> (u32, u64) {
	match value {
		Previous::Fresh => (SLOT_FRESH, 0),
		Previous::Encoded { complete } => (SLOT_ENCODED, complete),
		Previous::Skipped { ready } => (SLOT_SKIPPED, ready),
	}
}

fn validate_stream(stream: &str) -> Result<()> {
	if stream.is_empty() || stream.len() > u16::MAX as usize {
		bail!("stream name must fit a nonempty protocol string");
	}
	Ok(())
}

/// # Safety
/// The caller transfers exclusive ownership of every distinct open FD.
unsafe fn take_fds<'a>(fields: impl IntoIterator<Item = &'a mut c_int>) -> Result<Vec<OwnedFd>> {
	let mut seen = HashSet::new();
	let mut owned = Vec::new();
	let mut invalid = false;
	// Never short-circuit. Keep all owners alive until the last field is
	// cleared, so a repeated number cannot refer to a newly opened file.
	for field in fields {
		let fd = std::mem::replace(field, -1);
		// SAFETY: F_GETFD takes no additional argument and tests for EBADF.
		if fd < 0 || !seen.insert(fd) || unsafe { libc::fcntl(fd, libc::F_GETFD) } < 0 {
			invalid = true;
			continue;
		}
		// SAFETY: first occurrence of an open descriptor transferred by the caller.
		owned.push(unsafe { OwnedFd::from_raw_fd(fd) });
	}
	if invalid {
		bail!("invalid or duplicate slot file descriptor");
	}
	Ok(owned)
}

/// # Safety
/// A non-null pointer begins with a readable size field and is a valid T
/// when that field matches. Only used for the two repr(C) configs below.
unsafe fn config<'a, T>(ptr: *const T) -> Result<&'a T> {
	if ptr.is_null() {
		bail!("config is NULL");
	}
	// Don't create a reference to an entire config until its size is known.
	let size = unsafe { ptr.cast::<u32>().read() };
	if size as usize != size_of::<T>() {
		bail!("invalid config size {size}, expected {}", size_of::<T>());
	}
	Ok(unsafe { &*ptr })
}

/// # Safety
/// The pointer is NULL or a live source.
unsafe fn source<'a>(ptr: *const Source) -> Result<&'a Source> {
	unsafe { ptr.as_ref() }.context("source is NULL")
}

fn v2_backend(value: u32) -> Result<Hardware> {
	match value {
		V2_BACKEND_AUTO => Ok(Hardware::default()),
		V2_BACKEND_NVENC => Ok(Hardware::NvidiaNvenc),
		V2_BACKEND_VULKAN => Ok(Hardware::AmdRadv),
		other => bail!("unknown GPU bridge backend {other}"),
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_open(abi_version: u32, cfg: *const GpuBridgeConfig) -> *mut Bridge {
	guard(std::ptr::null_mut(), || {
		if abi_version != V2_ABI {
			bail!("unsupported GPU bridge ABI {abi_version}");
		}

		let config = unsafe { config(cfg) }?;
		let socket = unsafe { text(config.socket, "socket") }?;
		if socket.is_empty() {
			bail!("empty socket path");
		}
		let hardware = v2_backend(config.backend)?;
		let (capacity, probe_capacity) = match config.capacity_mode {
			V2_CAPACITY_UNLIMITED if config.hd == 0 && config.sd == 0 => (None, false),
			V2_CAPACITY_EXPLICIT => (
				Some(crate::EncoderCapacity {
					hd: config.hd as usize,
					sd: config.sd as usize,
				}),
				false,
			),
			V2_CAPACITY_PROBE if config.hd == 0 && config.sd == 0 => (None, true),
			_ => bail!("invalid capacity configuration"),
		};
		init_log();
		Ok(Box::into_raw(Box::new(Bridge::start(
			socket,
			Options {
				hardware,
				capacity,
				probe_capacity,
			},
		)?)))
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_close(bridge: *mut Bridge) {
	guard((), || {
		if !bridge.is_null() {
			drop(unsafe { Box::from_raw(bridge) });
		}
		Ok(())
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_open(
	bridge: *mut Bridge,
	cfg: *const GpuBridgeSourceConfig,
	slots: *mut GpuBridgeSlotImport,
	slot_count: u32,
) -> *mut Source {
	guard(std::ptr::null_mut(), || {
		if slot_count == 0 || slots.is_null() {
			bail!("source needs non-empty slots");
		}
		// SAFETY: the caller transfers this entire writable array on entry.
		let entries = unsafe { std::slice::from_raw_parts_mut(slots, slot_count as usize) };
		let fields = entries
			.iter_mut()
			.flat_map(|entry| [&mut entry.memory_fd, &mut entry.timeline_fd]);
		let mut owned = unsafe { take_fds(fields) }?.into_iter();
		let bridge = unsafe { bridge.as_ref() }.context("bridge is NULL")?;
		let config = unsafe { config(cfg) }?;
		let stream = unsafe { text(config.stream, "stream") }?;
		validate_stream(stream)?;
		let device = device(config.device_uuid, config.driver_uuid)?;
		let format = format(config.channels)?;
		let size = Size::new(config.width, config.height);
		Source::validate_size(size)?;
		let mut imports = Vec::with_capacity(entries.len());
		for (index, entry) in entries.iter().enumerate() {
			// take_fds only succeeds with exactly two owners per entry.
			let handles = Handles {
				memory: owned.next().unwrap(),
				timeline: owned.next().unwrap(),
			};
			imports.push(
				Source::slot(device, size, format, handles, entry.allocation_size, entry.memory_type)
					.with_context(|| format!("import slot {index}"))?,
			);
		}
		bridge.shared.admission.probe(bridge.shared.hardware, device)?;
		let stream = bridge.shared.stream(stream)?;
		let source = Source::register(stream, device, size, format, imports.into_iter().map(Some))?;
		Ok(Box::into_raw(Box::new(source)))
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_wanted(ptr: *const Source) -> c_int {
	guard(-1, || {
		let source = unsafe { source(ptr) }?;
		source.check()?;
		Ok(c_int::from(source.wanted()))
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_acquire(ptr: *mut Source, lease: *mut GpuBridgeLease) -> c_int {
	guard(-1, || {
		if lease.is_null() {
			bail!("lease is NULL");
		}
		let Some((slot, token)) = unsafe { source(ptr) }?.acquire_lease()? else {
			return Ok(0);
		};
		let (previous, wait) = previous(slot.previous);
		// SAFETY: the output need not be initialized.
		unsafe {
			lease.write(GpuBridgeLease {
				token,
				slot: slot.index as u32,
				previous,
				wait,
				ready: slot.ready,
			});
		}
		Ok(1)
	})
}

fn consume(lease: Option<&mut GpuBridgeLease>, op: impl FnOnce(usize, Option<u64>) -> Result<()>) -> Result<c_int> {
	let lease = lease.context("lease is NULL")?;
	if lease.token == 0 {
		bail!("lease token is zero");
	}
	op(lease.slot as usize, Some(lease.token))?;
	lease.token = 0;
	Ok(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_submit(
	ptr: *mut Source,
	lease: *mut GpuBridgeLease,
	frame: u64,
	timestamp_us: u64,
) -> c_int {
	guard(-1, || {
		let source = unsafe { source(ptr) }?;
		// SAFETY: the producer queued the handoff described in gpu_bridge.h.
		consume(unsafe { lease.as_mut() }, |slot, token| unsafe {
			source.submit_lease(slot, token, frame, timestamp_us)
		})
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_cancel(ptr: *mut Source, lease: *mut GpuBridgeLease) -> c_int {
	guard(-1, || {
		let source = unsafe { source(ptr) }?;
		consume(unsafe { lease.as_mut() }, |slot, token| {
			source.cancel_lease(slot, token)
		})
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_fail(ptr: *mut Source, message: *const c_char) -> c_int {
	guard(-1, || {
		let source = unsafe { source(ptr) }?;
		source.check()?;
		source.fail(unsafe { text(message, "message") }?);
		Ok(0)
	})
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpu_bridge_source_close(ptr: *mut Source) {
	guard((), || {
		if !ptr.is_null() {
			drop(unsafe { Box::from_raw(ptr) });
		}
		Ok(())
	})
}

#[unsafe(no_mangle)]
pub extern "C" fn gpu_bridge_error() -> *const c_char {
	ERROR.with_borrow(|slot| slot.as_deref().unwrap_or(c"").as_ptr())
}
