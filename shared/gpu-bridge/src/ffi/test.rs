use std::io::Write;
use std::mem::offset_of;
use std::process::{Command, Stdio};

use super::carla::*;
use super::*;

/// The plugin compares the header's version with the library's, so the two must agree.
#[test]
fn abi_constants_match_header() {
	assert_eq!(carla_bridge_abi_version(), 1);
	assert_eq!((RGBA, BGRA), (0, 1));
	assert_eq!((SLOT_FRESH, SLOT_ENCODED, SLOT_SKIPPED), (0, 1, 2));
	let header = include_str!("../../../../carla/include/carla_bridge.h");
	for line in [
		"#define CARLA_BRIDGE_ABI_VERSION 1u",
		"uint32_t carla_bridge_abi_version(void);",
		"#define CARLA_BRIDGE_RGBA 0u",
		"#define CARLA_BRIDGE_BGRA 1u",
		"#define CARLA_BRIDGE_SLOT_FRESH 0u",
		"#define CARLA_BRIDGE_SLOT_ENCODED 1u",
		"#define CARLA_BRIDGE_SLOT_SKIPPED 2u",
	] {
		assert!(header.lines().any(|l| l == line), "header lacks `{line}`");
	}
}

#[test]
fn acquired_layout_matches_abi_v1() {
	assert_eq!(size_of::<CarlaBridgeAcquired>(), 24);
	assert_eq!(offset_of!(CarlaBridgeAcquired, slot), 0);
	assert_eq!(offset_of!(CarlaBridgeAcquired, previous), 4);
	assert_eq!(offset_of!(CarlaBridgeAcquired, wait), 8);
	assert_eq!(offset_of!(CarlaBridgeAcquired, ready), 16);

	// Check the plugin's view too, including a header-only field reorder.
	let mut cc = Command::new("cc")
		.args(["-std=c11", "-x", "c", "-fsyntax-only", "-"])
		.stdin(Stdio::piped())
		.spawn()
		.unwrap();
	writeln!(
		cc.stdin.take().unwrap(),
		r#"
		#include <stddef.h>
		{}
		_Static_assert(sizeof(CarlaBridgeAcquired) == 24, "size");
		_Static_assert(offsetof(CarlaBridgeAcquired, slot) == 0, "slot");
		_Static_assert(offsetof(CarlaBridgeAcquired, previous) == 4, "previous");
		_Static_assert(offsetof(CarlaBridgeAcquired, wait) == 8, "wait");
		_Static_assert(offsetof(CarlaBridgeAcquired, ready) == 16, "ready");
	"#,
		include_str!("../../../../carla/include/carla_bridge.h")
	)
	.unwrap();
	assert!(cc.wait().unwrap().success());
}

/// Set only in the child [`open_logs`] spawns.
const CHILD: &str = "CARLA_BRIDGE_TEST_CHILD";

/// Open a source twice in a process whose `RUST_LOG` is `filter`, returning its stderr.
///
/// A process of its own because the subscriber and the environment are
/// process-wide. The socket's directory does not exist, so each open fails.
fn open_logs(filter: Option<&str>) -> String {
	let mut child = Command::new(std::env::current_exe().unwrap());
	child
		.args(["--exact", "ffi::test::open_child", "--nocapture"])
		.env(CHILD, "1")
		.env_remove("RUST_LOG");
	if let Some(filter) = filter {
		child.env("RUST_LOG", filter);
	}
	let output = child.output().unwrap();
	assert!(output.status.success(), "{output:?}");
	String::from_utf8(output.stderr).unwrap()
}

#[test]
fn open_child() {
	if std::env::var_os(CHILD).is_none() {
		return;
	}
	let uuid = [1u8; 16];
	for _ in 0..2 {
		// SAFETY: the strings are NUL-terminated and each UUID is 16 bytes.
		let source = unsafe {
			carla_bridge_source_open(
				c"/nonexistent/bridge.sock".as_ptr(),
				c"truck1/front".as_ptr(),
				uuid.as_ptr(),
				uuid.as_ptr(),
				1280,
				720,
				0,
				3,
			)
		};
		assert!(source.is_null());
	}
	tracing::info!("info event");
	tracing::debug!("debug event");
}

#[test]
fn open_logs_to_stderr_once() {
	let log = open_logs(None);
	assert_eq!(log.matches("GPU bridge call failed").count(), 2, "{log}");
	assert!(log.contains("info event"), "{log}");
	assert!(!log.contains("debug event"), "{log}");
}

#[test]
fn rust_log_filters() {
	let log = open_logs(Some("off"));
	assert!(!log.contains("GPU bridge call failed"), "{log}");
	assert!(open_logs(Some("gpu_bridge=debug")).contains("debug event"));
}

#[test]
fn v2_layout_matches_header() {
	let mut cc = Command::new("cc")
		.args(["-std=c11", "-x", "c", "-fsyntax-only", "-"])
		.stdin(Stdio::piped())
		.spawn()
		.unwrap();
	let mut input = cc.stdin.take().unwrap();
	writeln!(input, "{}", include_str!("../../include/gpu_bridge.h")).unwrap();
	writeln!(
		input,
		"GpuBridgeConfig cfg = GPU_BRIDGE_CONFIG_INIT;
		GpuBridgeSourceConfig source = GPU_BRIDGE_SOURCE_CONFIG_INIT;
		_Static_assert(GPU_BRIDGE_ABI_VERSION == {V2_ABI}, \"version\");
		_Static_assert(GPU_BRIDGE_BACKEND_AUTO == {V2_BACKEND_AUTO}, \"auto\");
		_Static_assert(GPU_BRIDGE_BACKEND_NVENC == {V2_BACKEND_NVENC}, \"nvenc\");
		_Static_assert(GPU_BRIDGE_BACKEND_VULKAN == {V2_BACKEND_VULKAN}, \"vulkan\");
		_Static_assert(GPU_BRIDGE_CAPACITY_UNLIMITED == {V2_CAPACITY_UNLIMITED}, \"unlimited\");
		_Static_assert(GPU_BRIDGE_CAPACITY_EXPLICIT == {V2_CAPACITY_EXPLICIT}, \"explicit\");
		_Static_assert(GPU_BRIDGE_CAPACITY_PROBE == {V2_CAPACITY_PROBE}, \"probe\");
		_Static_assert(GPU_BRIDGE_RGBA == {RGBA} && GPU_BRIDGE_BGRA == {BGRA}, \"format\");
		_Static_assert(GPU_BRIDGE_SLOT_FRESH == {SLOT_FRESH} && GPU_BRIDGE_SLOT_ENCODED == {SLOT_ENCODED}
			&& GPU_BRIDGE_SLOT_SKIPPED == {SLOT_SKIPPED}, \"previous\");"
	)
	.unwrap();
	macro_rules! layout {
		($ty:ident, $($field:ident),+) => {
			writeln!(input, "_Static_assert(sizeof({}) == {}, \"size\");", stringify!($ty), size_of::<$ty>()).unwrap();
			$(writeln!(input, "_Static_assert(offsetof({}, {}) == {}, \"offset\");",
				stringify!($ty), stringify!($field), offset_of!($ty, $field)).unwrap();)+
		}
	}
	layout!(GpuBridgeConfig, struct_size, backend, socket, capacity_mode, hd, sd);
	layout!(
		GpuBridgeSourceConfig,
		struct_size,
		channels,
		stream,
		device_uuid,
		driver_uuid,
		width,
		height
	);
	layout!(
		GpuBridgeSlotImport,
		memory_fd,
		timeline_fd,
		allocation_size,
		memory_type
	);
	layout!(GpuBridgeLease, token, slot, previous, wait, ready);
	drop(input);
	assert!(cc.wait().unwrap().success());
}

fn error() -> String {
	// SAFETY: copy the calling thread's message before any other bridge calls.
	unsafe { CStr::from_ptr(gpu_bridge_error()) }
		.to_str()
		.unwrap()
		.to_owned()
}

fn settings(path: &CStr) -> GpuBridgeConfig {
	GpuBridgeConfig {
		struct_size: size_of::<GpuBridgeConfig>() as u32,
		backend: V2_BACKEND_AUTO,
		socket: path.as_ptr(),
		capacity_mode: 0,
		hd: 0,
		sd: 0,
	}
}

fn camera() -> GpuBridgeSourceConfig {
	GpuBridgeSourceConfig {
		struct_size: size_of::<GpuBridgeSourceConfig>() as u32,
		channels: BGRA,
		stream: c"truck1/front".as_ptr(),
		device_uuid: [1; 16],
		driver_uuid: [2; 16],
		width: 64,
		height: 64,
	}
}

// A concurrent fork (e.g. a C layout test starting cc) can inherit a
// just-closed FD or socket lock until exec. Keep these assertions immediate
// and isolate the process-wide logging subscriber and CARLA singleton too.
#[test]
fn producer_lifecycle() {
	const ISOLATED: &str = "GPU_BRIDGE_ISOLATED";
	if std::env::var_os(ISOLATED).is_none() {
		let child = Command::new(std::env::current_exe().unwrap())
			.args(["--exact", "ffi::test::producer_lifecycle", "--nocapture"])
			.env(ISOLATED, "1")
			.env("RUST_LOG", "error")
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&child.stderr);
		assert!(child.status.success(), "{log}");
		assert!(log.contains("closing source with outstanding acquisition"), "{log}");
		return;
	}
	version_size_backend_capacity_and_shutdown();
	failed_batches_consume_every_fd_without_registering_a_stream();
	lease_consumption_is_bound_to_source_slot_and_acquisition();
	carla_rejects_zero_uuids_and_duplicate_ownership();
}

fn version_size_backend_capacity_and_shutdown() {
	let dir = tempfile::tempdir().unwrap();
	let socket = dir.path().join("test.sock");
	let path = CString::new(socket.as_os_str().as_encoded_bytes()).unwrap();
	let mut cfg = settings(&path);
	// SAFETY: configs and strings live for each call. A short config only
	// provides the size word, as from an incompatible caller.
	unsafe {
		assert!(gpu_bridge_open(1, &cfg).is_null());
		assert!(gpu_bridge_open(V2_ABI, (&4u32 as *const u32).cast()).is_null());
		cfg.backend = 999;
		assert!(gpu_bridge_open(V2_ABI, &cfg).is_null());
		cfg.backend = V2_BACKEND_AUTO;
		cfg.capacity_mode = V2_CAPACITY_PROBE;
		cfg.hd = 1;
		assert!(gpu_bridge_open(V2_ABI, &cfg).is_null());
		cfg.hd = 0;
		let ptr = gpu_bridge_open(V2_ABI, &cfg);
		assert!(!ptr.is_null(), "{}", error());
		assert!((&*ptr).shared.admission.limited());
		gpu_bridge_close(ptr);
		assert!(!socket.exists());
		for mode in [V2_CAPACITY_UNLIMITED, V2_CAPACITY_EXPLICIT] {
			cfg.capacity_mode = mode;
			let ptr = gpu_bridge_open(V2_ABI, &cfg);
			assert!(!ptr.is_null(), "{}", error());
			assert!(error().is_empty());
			assert_eq!((&*ptr).shared.admission.limited(), mode == V2_CAPACITY_EXPLICIT);
			assert!(socket.exists());
			gpu_bridge_close(ptr);
			assert!(!socket.exists());
		}
	}
}

// Socket peers observe EOF when the last owner is dropped, even if another
// test has already reused the same raw descriptor number.
fn descriptor(peers: &mut Vec<std::os::unix::net::UnixStream>) -> c_int {
	use std::os::fd::IntoRawFd;
	let (peer, fd) = std::os::unix::net::UnixStream::pair().unwrap();
	peer.set_nonblocking(true).unwrap();
	peers.push(peer);
	fd.into_raw_fd()
}

fn slot(peers: &mut Vec<std::os::unix::net::UnixStream>) -> GpuBridgeSlotImport {
	GpuBridgeSlotImport {
		memory_fd: descriptor(peers),
		timeline_fd: descriptor(peers),
		allocation_size: 64 * 64 * 4,
		memory_type: 0,
	}
}

fn closed(peers: Vec<std::os::unix::net::UnixStream>) {
	use std::io::Read;
	for mut peer in peers {
		assert_eq!(peer.read(&mut [0]).unwrap(), 0);
	}
}

fn failed_batches_consume_every_fd_without_registering_a_stream() {
	let dir = tempfile::tempdir().unwrap();
	let mut bridge = Bridge::listen(dir.path().join("test.sock")).unwrap();
	for case in 0..9 {
		let mut cfg = camera();
		let mut peers = vec![];
		let mut batch = [slot(&mut peers), slot(&mut peers), slot(&mut peers)];
		match case {
			0 => cfg.struct_size -= 1,
			1 => cfg.device_uuid.fill(0),
			2 => cfg.driver_uuid.fill(0),
			3 => cfg.width = 0,
			4 => cfg.height = 3,
			5 => batch[1].allocation_size = 0,
			_ => {
				// Close the displaced owner before testing a repeated or invalid number.
				// SAFETY: this test owns the original descriptor.
				drop(unsafe { OwnedFd::from_raw_fd(batch[1].timeline_fd) });
				batch[1].timeline_fd = match case {
					6 => batch[1].memory_fd,
					7 => batch[0].memory_fd,
					_ => -1,
				};
			}
		}
		// SAFETY: the whole batch is writable and no worker uses the dummy FDs.
		let ptr = unsafe { gpu_bridge_source_open(&mut bridge, &cfg, batch.as_mut_ptr(), 3) };
		assert!(ptr.is_null(), "case {case}");
		if case == 5 {
			assert!(error().contains("import slot 1"), "{}", error());
		}
		assert!(batch.iter().all(|s| s.memory_fd == -1 && s.timeline_fd == -1));
		closed(peers);
		assert!(bridge.shared.streams.lock().is_empty());
	}
	assert!(unsafe { gpu_bridge_source_open(&mut bridge, &camera(), std::ptr::null_mut(), 0) }.is_null());
}

fn lease_consumption_is_bound_to_source_slot_and_acquisition() {
	let dir = tempfile::tempdir().unwrap();
	let mut bridge = Bridge::listen(dir.path().join("test.sock")).unwrap();
	let mut peers = vec![];
	let mut open = || {
		let mut batch = [slot(&mut peers), slot(&mut peers)];
		// SAFETY: stand-in handles on a bridge with no worker or GPU demand.
		let ptr = unsafe { gpu_bridge_source_open(&mut bridge, &camera(), batch.as_mut_ptr(), 2) };
		assert!(!ptr.is_null(), "{}", error());
		assert!(batch.iter().all(|s| s.memory_fd == -1 && s.timeline_fd == -1));
		ptr
	};
	let (a, b) = (open(), open());
	let mut first = GpuBridgeLease {
		token: 0,
		slot: 0,
		previous: 0,
		wait: 0,
		ready: 0,
	};
	let (mut second, mut other) = (first, first);
	// SAFETY: separate writable outputs, live sources. No worker can publish a frame.
	unsafe {
		assert_eq!(gpu_bridge_source_wanted(std::ptr::null()), -1);
		assert!(error().contains("NULL"));
		assert_eq!(gpu_bridge_source_wanted(a), 0);
		assert!(error().is_empty());
		assert_eq!(gpu_bridge_source_acquire(a, &mut first), 1);
		assert_ne!(first.token, 0);
		assert_eq!(gpu_bridge_source_acquire(a, &mut second), 1);
		assert_eq!(gpu_bridge_source_acquire(a, &mut other), 0);
		assert_eq!(gpu_bridge_source_acquire(b, &mut other), 1);
		assert_eq!(gpu_bridge_source_cancel(b, &mut first), -1);
		let mut wrong = GpuBridgeLease {
			slot: second.slot,
			..first
		};
		assert_eq!(gpu_bridge_source_submit(a, &mut wrong, 1, 1), -1);
		let mut stale = first;
		assert_eq!(gpu_bridge_source_cancel(a, &mut first), 0);
		assert_eq!(first.token, 0);
		assert_eq!(gpu_bridge_source_cancel(a, &mut first), -1);
		assert_eq!(gpu_bridge_source_acquire(a, &mut first), 1);
		assert!(first.token > stale.token);
		assert_eq!(gpu_bridge_source_submit(a, &mut stale, 1, 1), -1);
		assert_eq!(gpu_bridge_source_submit(a, &mut first, 1, 1), 0);
		assert_eq!(first.token, 0);
		assert_eq!(gpu_bridge_source_submit(a, &mut first, 1, 1), -1);
		assert_eq!(gpu_bridge_source_cancel(a, &mut second), 0);
		assert_eq!(gpu_bridge_source_fail(b, c"lost".as_ptr()), 0);
		assert_eq!(gpu_bridge_source_wanted(b), -1);
		assert_eq!(gpu_bridge_source_acquire(b, &mut first), -1);
		assert_eq!(gpu_bridge_source_submit(b, &mut other, 1, 1), -1);
		assert_eq!(gpu_bridge_source_cancel(b, &mut other), -1);
		gpu_bridge_source_close(b);
		gpu_bridge_source_close(a);
	}
	closed(peers);
}

fn carla_rejects_zero_uuids_and_duplicate_ownership() {
	let mut peers = vec![];
	let fd = descriptor(&mut peers);
	// SAFETY: valid strings and UUID buffers. The one FD transfers once.
	unsafe {
		assert!(
			carla_bridge_source_open(
				c"unused".as_ptr(),
				c"cam".as_ptr(),
				[0; 16].as_ptr(),
				[1; 16].as_ptr(),
				64,
				64,
				BGRA,
				1
			)
			.is_null()
		);
		assert!(error().contains("UUID"));
		assert_eq!(carla_bridge_source_import(std::ptr::null_mut(), 0, fd, fd, 1, 0), -1);
		assert!(error().contains("duplicate"));
		assert_eq!(carla_bridge_abi_version(), 1);
		assert!(CStr::from_ptr(carla_bridge_error()).is_empty());
	}
	closed(peers);
}
