//! Frozen CARLA v1 ABI. Only this plugin uses process-lifetime NVENC and
//! two-phase imports. Keep carla/include/carla_bridge.h unchanged.
use super::*;
use parking_lot::Mutex;
use std::path::Path;

static BRIDGE: Mutex<Option<Bridge>> = Mutex::new(None);

/// `CarlaBridgeAcquired` in the header, filled in by `carla_bridge_source_acquire`.
#[repr(C)]
pub struct CarlaBridgeAcquired {
	pub(super) slot: u32,
	pub(super) previous: u32,
	pub(super) wait: u64,
	pub(super) ready: u64,
}

/// The C ABI version this library implements; matches `CARLA_BRIDGE_ABI_VERSION` in `include/carla_bridge.h`.
#[unsafe(no_mangle)]
pub extern "C" fn carla_bridge_abi_version() -> u32 {
	guard(0, || Ok(1))
}

/// Register a camera; see `include/carla_bridge.h`.
///
/// # Safety
/// `socket` and `stream` are NUL-terminated strings, and `device_uuid` and
/// `driver_uuid` each point at 16 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_open(
	socket: *const c_char,
	stream: *const c_char,
	device_uuid: *const u8,
	driver_uuid: *const u8,
	width: u32,
	height: u32,
	channels: u32,
	slots: u32,
) -> *mut Source {
	guard(std::ptr::null_mut(), || {
		init_log();
		// SAFETY: forwarded from the caller.
		let socket = unsafe { text(socket, "socket") }?;
		// SAFETY: forwarded from the caller.
		let stream = unsafe { text(stream, "stream") }?;
		if device_uuid.is_null() || driver_uuid.is_null() {
			bail!("device or driver UUID is NULL");
		}
		// SAFETY: the caller passes 16 readable bytes for each.
		let device = device(unsafe { *device_uuid.cast::<[u8; 16]>() }, unsafe {
			*driver_uuid.cast::<[u8; 16]>()
		})?;
		let format = format(channels)?;
		validate_stream(stream)?;
		if socket.is_empty() {
			bail!("empty socket path");
		}

		let mut bridge = BRIDGE.lock();
		let bridge = match &mut *bridge {
			Some(bridge) if bridge.path() == Path::new(socket) => bridge,
			Some(bridge) => bail!("the bridge already listens on {}", bridge.path().display()),
			// The Python v1 worker waits for configs before sending demand.
			None => bridge.insert(Bridge::start(
				socket,
				Options {
					hardware: Hardware::NvidiaNvenc,
					capacity: None,
					probe_capacity: false,
				},
			)?),
		};
		let source = bridge.source(stream, device, Size::new(width, height), format, slots as usize)?;
		Ok(Box::into_raw(Box::new(source)))
	})
}

/// # Safety
/// `source` is a live source; the descriptors are owned by the caller and
/// consumed by this call whatever it returns. They export the image and
/// timeline semaphore the header describes, kept alive until the source closes
/// and the producer's own last copy into the slot has finished.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_import(
	source_: *mut Source,
	slot: u32,
	memory_fd: c_int,
	timeline_fd: c_int,
	allocation_size: u64,
	memory_type: u32,
) -> c_int {
	guard(-1, || {
		let mut pair = [memory_fd, timeline_fd];
		// SAFETY: the caller transfers both descriptors, even on error.
		let [memory, timeline] = unsafe { take_fds(&mut pair) }?.try_into().unwrap();
		// SAFETY: forwarded from the caller, including `Source::import`'s contract.
		unsafe { source(source_)?.import(slot as usize, memory, timeline, allocation_size, memory_type) }?;
		Ok(0)
	})
}

/// # Safety
/// `source` is a live source.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_wanted(source_: *const Source) -> bool {
	// SAFETY: forwarded from the caller.
	guard(false, || Ok(unsafe { source(source_) }?.wanted()))
}

/// # Safety
/// `source` is a live source and `acquired` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_acquire(
	source_: *mut Source,
	acquired: *mut CarlaBridgeAcquired,
) -> c_int {
	guard(-1, || {
		if acquired.is_null() {
			bail!("output pointer is NULL");
		}
		// SAFETY: forwarded from the caller.
		let Some(slot) = unsafe { source(source_) }?.acquire()? else {
			return Ok(0);
		};
		let (previous, wait) = previous(slot.previous);
		// SAFETY: the caller passes a writable output.
		unsafe {
			acquired.write(CarlaBridgeAcquired {
				slot: slot.index as u32,
				previous,
				wait,
				ready: slot.ready,
			});
		}
		Ok(1)
	})
}

/// # Safety
/// `source` is a live source, and the producer queued the slot's handoff as
/// the header's per-frame sequence describes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_submit(
	source_: *mut Source,
	slot: u32,
	frame: u64,
	timestamp_us: u64,
) -> c_int {
	guard(-1, || {
		// SAFETY: forwarded from the caller, including `Source::submit`'s contract.
		unsafe { source(source_)?.submit(slot as usize, frame, timestamp_us) }?;
		Ok(0)
	})
}

/// # Safety
/// `source` is a live source.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_cancel(source_: *mut Source, slot: u32) -> c_int {
	guard(-1, || {
		// SAFETY: forwarded from the caller.
		unsafe { source(source_) }?.cancel(slot as usize)?;
		Ok(0)
	})
}

/// Report that the producer can no longer feed a camera; see
/// `include/carla_bridge.h`.
///
/// # Safety
/// `source` is a live source and `message` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_fail(source_: *mut Source, message: *const c_char) -> c_int {
	// SAFETY: same handle and message contract.
	unsafe { gpu_bridge_source_fail(source_, message) }
}

/// # Safety
/// `source` is NULL or a live source, which this call frees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn carla_bridge_source_close(source_: *mut Source) {
	// SAFETY: same handle ownership.
	unsafe { gpu_bridge_source_close(source_) }
}

#[unsafe(no_mangle)]
pub extern "C" fn carla_bridge_error() -> *const c_char {
	gpu_bridge_error()
}
