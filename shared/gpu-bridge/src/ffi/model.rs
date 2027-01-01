//! Model checks for the C ABI: arbitrary call sequences that respect the pointer lifetimes in
//! gpu_bridge.h but get everything else wrong, compared against a reference model after every call.
//!
//! `leases_match_their_model` and the tests above it need no socket or GPU, so
//! `just gpu-bridge-miri` also runs them under Miri.

use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::Arc;

use proptest::prelude::*;
use proptest::sample::Index;
use proptest::test_runner::TestRunner;

use super::*;
use crate::prop::config as settings;
use crate::stream::Stream;

const EMPTY: GpuBridgeLease = GpuBridgeLease {
	token: 0,
	slot: 0,
	previous: 0,
	wait: 0,
	ready: 0,
};

/// The calling thread's error, which must be set exactly when a call fails and never by a panic.
fn check_error(failed: bool) -> Result<(), TestCaseError> {
	// SAFETY: copied before the next bridge call.
	let error = unsafe { CStr::from_ptr(gpu_bridge_error()) }
		.to_str()
		.unwrap()
		.to_owned();
	prop_assert_eq!(!error.is_empty(), failed, "error {:?}", error);
	prop_assert!(!error.contains("panicked"), "{}", error);
	Ok(())
}

#[derive(Clone, Debug)]
enum Pick {
	/// An outstanding lease of this source: the only one it may consume.
	Live(Index),
	Null,
	ZeroToken(Index),
	/// A copy of a lease that was already consumed.
	Spent(Index),
	/// An outstanding lease of another source.
	Foreign(Index),
	/// An outstanding lease renamed to another slot.
	Moved(Index, u32),
}

#[derive(Clone, Debug)]
enum Call {
	Wanted,
	Acquire,
	AcquireNull,
	Finish {
		submit: bool,
		pick: Pick,
	},
	Fail,
	/// NULL, or not UTF-8: refused without failing the source.
	FailBadly(bool),
}

fn call() -> impl Strategy<Value = Call> {
	let index = any::<Index>;
	let pick = prop_oneof![
		8 => index().prop_map(Pick::Live),
		1 => Just(Pick::Null),
		1 => index().prop_map(Pick::ZeroToken),
		2 => index().prop_map(Pick::Spent),
		2 => index().prop_map(Pick::Foreign),
		2 => (index(), prop_oneof![1..4u32, Just(u32::MAX)]).prop_map(|(i, by)| Pick::Moved(i, by)),
	];
	prop_oneof![
		2 => Just(Call::Wanted),
		12 => Just(Call::Acquire),
		1 => Just(Call::AcquireNull),
		12 => (any::<bool>(), pick).prop_map(|(submit, pick)| Call::Finish { submit, pick }),
		1 => Just(Call::Fail),
		1 => any::<bool>().prop_map(Call::FailBadly),
	]
}

#[derive(Clone)]
struct Slot {
	leased: bool,
	/// What the next acquire reports: the previous use and the value to wait for.
	previous: (u32, u64),
	/// The highest timeline value handed out.
	value: u64,
}

struct Camera {
	stream: usize,
	ptr: *mut Source,
	slots: Vec<Slot>,
	leases: Vec<GpuBridgeLease>,
	failed: bool,
	/// The far ends of the slots' descriptors.
	peers: Vec<UnixStream>,
}

impl Camera {
	fn new(ptr: *mut Source, slots: usize, peers: Vec<UnixStream>, stream: usize) -> Self {
		let slot = Slot {
			leased: false,
			previous: (SLOT_FRESH, 0),
			value: 0,
		};
		Self {
			stream,
			ptr,
			slots: vec![slot; slots],
			leases: Vec::new(),
			failed: false,
			peers,
		}
	}

	fn close(self) -> Result<(), TestCaseError> {
		// SAFETY: a live source, closed once.
		unsafe { gpu_bridge_source_close(self.ptr) };
		check_error(false)?;
		closed(self.peers)
	}
}

#[derive(Default)]
struct Cameras {
	live: Vec<Camera>,
	spent: Vec<GpuBridgeLease>,
	/// The last lease token issued, by any source.
	token: u64,
}

impl Cameras {
	fn call(&mut self, camera: usize, call: Call) -> Result<(), TestCaseError> {
		let ptr = self.live[camera].ptr;
		let failed = self.live[camera].failed;
		match call {
			Call::Wanted => {
				// SAFETY: a live source. No worker is connected, so nothing is wanted.
				let wanted = unsafe { gpu_bridge_source_wanted(ptr) };
				prop_assert_eq!(wanted, if failed { -1 } else { 0 });
				check_error(failed)?;
			}
			Call::Acquire => self.acquire(camera)?,
			Call::AcquireNull => {
				// SAFETY: a live source and a NULL output.
				prop_assert_eq!(unsafe { gpu_bridge_source_acquire(ptr, std::ptr::null_mut()) }, -1);
				check_error(true)?;
			}
			Call::Finish { submit, pick } => self.finish(camera, submit, pick)?,
			Call::Fail => {
				// SAFETY: a live source and a NUL-terminated message.
				let result = unsafe { gpu_bridge_source_fail(ptr, c"lost".as_ptr()) };
				prop_assert_eq!(result, if failed { -1 } else { 0 });
				check_error(failed)?;
				self.live[camera].failed = true;
			}
			Call::FailBadly(null) => {
				let message = if null { std::ptr::null() } else { c"\xff".as_ptr() };
				// SAFETY: a live source and a NULL or NUL-terminated message.
				prop_assert_eq!(unsafe { gpu_bridge_source_fail(ptr, message) }, -1);
				check_error(true)?;
			}
		}
		// SAFETY: a live source, used by no other thread's calls.
		let balance = unsafe { &*ptr }.balance();
		let camera = &self.live[camera];
		let leased = camera.slots.iter().filter(|slot| slot.leased).count();
		prop_assert_eq!(leased, camera.leases.len());
		prop_assert_eq!(balance, (camera.slots.len() - leased, leased), "slots leaked");
		Ok(())
	}

	fn acquire(&mut self, camera: usize) -> Result<(), TestCaseError> {
		let camera = &mut self.live[camera];
		let mut lease = EMPTY;
		// SAFETY: a live source and a writable output.
		let result = unsafe { gpu_bridge_source_acquire(camera.ptr, &mut lease) };
		check_error(camera.failed)?;
		let free = camera.slots.iter().position(|slot| !slot.leased);
		let Some(index) = free.filter(|_| !camera.failed) else {
			prop_assert_eq!(result, if camera.failed { -1 } else { 0 });
			prop_assert_eq!(lease.token, 0, "a refused acquire wrote a lease");
			return Ok(());
		};
		prop_assert_eq!(result, 1);
		prop_assert_eq!(lease.slot as usize, index);
		prop_assert!(lease.token > self.token, "token {} was reused", lease.token);
		self.token = lease.token;
		let slot = &mut camera.slots[index];
		prop_assert_eq!((lease.previous, lease.wait), slot.previous);
		prop_assert!(lease.ready > slot.value, "timeline values only grow");
		(slot.leased, slot.value) = (true, lease.ready);
		camera.leases.push(lease);
		Ok(())
	}

	fn finish(&mut self, camera: usize, submit: bool, pick: Pick) -> Result<(), TestCaseError> {
		let choose = |leases: &[GpuBridgeLease], index: Index| (!leases.is_empty()).then(|| *index.get(leases));
		let own = &self.live[camera].leases;
		let mut live = None;
		let lease = match pick {
			Pick::Live(index) => {
				live = (!own.is_empty()).then(|| index.index(own.len()));
				live.map(|live| own[live])
			}
			Pick::Null => None,
			Pick::ZeroToken(index) => choose(own, index).map(|lease| GpuBridgeLease { token: 0, ..lease }),
			Pick::Spent(index) => choose(&self.spent, index),
			Pick::Foreign(index) => {
				let others = self.live.iter().enumerate().filter(|(other, _)| *other != camera);
				let leases: Vec<_> = others.flat_map(|(_, other)| other.leases.clone()).collect();
				choose(&leases, index)
			}
			Pick::Moved(index, by) => choose(own, index).map(|lease| GpuBridgeLease {
				slot: lease.slot.wrapping_add(by),
				..lease
			}),
		};
		let camera = &mut self.live[camera];
		let mut written = lease;
		let out = written.as_mut().map_or(std::ptr::null_mut(), std::ptr::from_mut);
		// SAFETY: a live source and a NULL or writable lease. Nothing reads the stand-in images.
		let result = unsafe {
			if submit {
				gpu_bridge_source_submit(camera.ptr, out, 1, 1)
			} else {
				gpu_bridge_source_cancel(camera.ptr, out)
			}
		};
		let Some(live) = live.filter(|_| !camera.failed) else {
			prop_assert_eq!(result, -1);
			check_error(true)?;
			prop_assert_eq!(
				written.map(|lease| lease.token),
				lease.map(|lease| lease.token),
				"a refused lease was cleared"
			);
			return Ok(());
		};
		prop_assert_eq!(result, 0);
		check_error(false)?;
		prop_assert_eq!(written.unwrap().token, 0, "a consumed lease kept its token");
		let lease = camera.leases.remove(live);
		let slot = &mut camera.slots[lease.slot as usize];
		slot.leased = false;
		if submit {
			// Nobody encodes, so the stream hands the slot straight back.
			slot.previous = (SLOT_SKIPPED, lease.ready);
		}
		self.spent.push(lease);
		Ok(())
	}
}

fn closed(peers: Vec<UnixStream>) -> Result<(), TestCaseError> {
	for mut peer in peers {
		prop_assert_eq!(peer.read(&mut [0]).ok(), Some(0), "a descriptor leaked");
	}
	Ok(())
}

#[test]
fn guard_contains_every_panic() {
	let error = || unsafe { CStr::from_ptr(gpu_bridge_error()) }.to_str().unwrap();
	assert_eq!(guard(-1, || panic!("literal")), -1);
	assert_eq!(error(), "GPU bridge panicked: literal");
	assert_eq!(guard(-1, || panic!("nul {}", '\0')), -1);
	assert_eq!(error(), "GPU bridge panicked: nul  ");
	assert_eq!(guard(-1, || std::panic::panic_any(7)), -1);
	assert_eq!(error(), "GPU bridge panicked: ");
	assert_eq!(guard(-1, || Ok(0)), 0);
	assert_eq!(error(), "");
}

proptest! {
	#![proptest_config(settings(256))]

	#[test]
	fn explicit_limits_survive_the_abi(hd in any::<u32>(), sd in any::<u32>()) {
		prop_assert_eq!(v2_capacity(0, hd, sd).is_ok(), (hd, sd) == (0, 0));
		prop_assert_eq!(v2_capacity(1, hd, sd).unwrap(), Capacity::Limited(crate::EncoderCapacity {
			hd: hd as usize, sd: sd as usize,
		}));
		prop_assert!(v2_capacity(2, hd, sd).is_err());
	}

	/// Only the size word is allocated, so Miri catches any read past it.
	#[test]
	fn a_mismatched_config_is_never_read_past_its_size(size in any::<u32>()) {
		let size = Box::new(size);
		if *size as usize != size_of::<GpuBridgeConfig>() {
			// SAFETY: a readable size word that does not match.
			let result = unsafe { config::<GpuBridgeConfig>((&raw const *size).cast()) };
			prop_assert!(result.is_err());
		}
		if *size as usize != size_of::<GpuBridgeSourceConfig>() {
			// SAFETY: as above.
			let result = unsafe { config::<GpuBridgeSourceConfig>((&raw const *size).cast()) };
			prop_assert!(result.is_err());
		}
	}

	#[test]
	fn text_is_exactly_utf8(bytes in prop::collection::vec(1..=u8::MAX, 0..32)) {
		let value = CString::new(bytes.clone()).unwrap();
		// SAFETY: NUL-terminated and alive through the comparison.
		let text = unsafe { text(value.as_ptr(), "value") };
		prop_assert_eq!(text.ok(), std::str::from_utf8(&bytes).ok());
	}

	#[test]
	fn leases_match_their_model(calls in prop::collection::vec((0..2usize, call()), 1..60)) {
		let device = device([1; 16], [2; 16]).unwrap();
		let size = Size::new(64, 64);
		let streams = ["a", "b"].map(|name| Stream::spawn(name.into(), Arc::default()).unwrap());
		let mut cameras = Cameras::default();
		for (stream, slots) in streams.iter().zip([1, 3]) {
			let handle = || OwnedFd::from(File::open("/dev/null").unwrap());
			let imports: Vec<_> = (0..slots)
				.map(|_| {
					let handles = Handles { memory: handle(), timeline: handle() };
					Some(Source::slot(device, size, Format::Bgra8, handles, 64 * 64 * 4, 0).unwrap())
				})
				.collect();
			let source = Source::register(stream.clone(), device, size, Format::Bgra8, imports.into_iter()).unwrap();
			cameras.live.push(Camera::new(Box::into_raw(Box::new(source)), slots, Vec::new(), 0));
		}
		for (camera, call) in calls {
			cameras.call(camera, call)?;
		}
		for camera in cameras.live {
			camera.close()?;
		}
		for stream in streams {
			stream.shutdown();
		}
	}
}

/// Whether an open is valid, or the one thing wrong with it.
#[derive(Clone, Debug)]
enum BridgeFlaw {
	None,
	Abi(u32),
	NullConfig,
	Size(u32),
	Backend(u32),
	NullSocket,
	EmptySocket,
	BadSocket,
	LongSocket,
	Capacity(u32, u32, u32),
}

#[derive(Clone, Debug)]
enum CameraFlaw {
	None,
	NullBridge,
	NullConfig,
	Size(u32),
	NullStream,
	EmptyStream,
	LongStream,
	BadStream,
	ZeroDevice,
	ZeroDriver,
	Channels(u32),
	Pixels(u32, u32),
	Allocation(Index),
	MemoryType(Index, u32),
}

/// Descriptors only ever come from this test. Any other number could belong to something else.
#[derive(Clone, Debug)]
enum Fd {
	Fresh,
	Missing,
	/// The number an earlier field already holds, if any does.
	Duplicate(Index),
}

#[derive(Clone, Debug)]
enum Op {
	OpenBridge(BridgeFlaw, Option<(u32, u32)>),
	CloseBridge,
	OpenCamera {
		flaw: CameraFlaw,
		stream: usize,
		device: u8,
		slots: Vec<(Fd, Fd)>,
	},
	/// A NULL array, whatever its count.
	OpenNothing(u32),
	CloseCamera(Index),
	Call(Index, Call),
	/// Every call on a NULL handle.
	Null,
}

fn op() -> impl Strategy<Value = Op> {
	let wrong = |right: usize| any::<u32>().prop_filter("the right size", move |size| *size as usize != right);
	let bridge = prop_oneof![
		20 => Just(BridgeFlaw::None),
		1 => any::<u32>().prop_filter("the right ABI", |abi| *abi != V2_ABI).prop_map(BridgeFlaw::Abi),
		1 => Just(BridgeFlaw::NullConfig),
		1 => wrong(size_of::<GpuBridgeConfig>()).prop_map(BridgeFlaw::Size),
		1 => (3..=u32::MAX).prop_map(BridgeFlaw::Backend),
		1 => Just(BridgeFlaw::NullSocket),
		1 => Just(BridgeFlaw::EmptySocket),
		1 => Just(BridgeFlaw::BadSocket),
		1 => Just(BridgeFlaw::LongSocket),
		1 => prop_oneof![
			(Just(0), 1..=u32::MAX, any::<u32>()),
			(Just(0), any::<u32>(), 1..=u32::MAX),
			(2..=u32::MAX, any::<u32>(), any::<u32>()),
		].prop_map(|(mode, hd, sd)| BridgeFlaw::Capacity(mode, hd, sd)),
	];
	let odd = || (0..1000u32).prop_map(|n| 2 * n + 1);
	let camera = prop_oneof![
		20 => Just(CameraFlaw::None),
		1 => Just(CameraFlaw::NullBridge),
		1 => Just(CameraFlaw::NullConfig),
		1 => wrong(size_of::<GpuBridgeSourceConfig>()).prop_map(CameraFlaw::Size),
		1 => Just(CameraFlaw::NullStream),
		1 => Just(CameraFlaw::EmptyStream),
		1 => Just(CameraFlaw::LongStream),
		1 => Just(CameraFlaw::BadStream),
		1 => Just(CameraFlaw::ZeroDevice),
		1 => Just(CameraFlaw::ZeroDriver),
		1 => (2..=u32::MAX).prop_map(CameraFlaw::Channels),
		1 => prop_oneof![(Just(0), Just(64)), (Just(64), Just(0)), (odd(), Just(64)), (Just(64), odd())]
			.prop_map(|(width, height)| CameraFlaw::Pixels(width, height)),
		1 => any::<Index>().prop_map(CameraFlaw::Allocation),
		1 => (any::<Index>(), 32..=u32::MAX).prop_map(|(slot, kind)| CameraFlaw::MemoryType(slot, kind)),
	];
	let fd = || {
		prop_oneof![
			30 => Just(Fd::Fresh),
			1 => Just(Fd::Missing),
			1 => any::<Index>().prop_map(Fd::Duplicate),
		]
	};
	prop_oneof![
		4 => (bridge, any::<Option<(u32, u32)>>()).prop_map(|(flaw, capacity)| Op::OpenBridge(flaw, capacity)),
		1 => Just(Op::CloseBridge),
		8 => (camera, 0..2usize, prop_oneof![6 => Just(1u8), 1 => Just(2u8)], prop::collection::vec((fd(), fd()), 1..5))
			.prop_map(|(flaw, stream, device, slots)| Op::OpenCamera { flaw, stream, device, slots }),
		1 => prop_oneof![Just(0), 1..4u32].prop_map(Op::OpenNothing),
		2 => any::<Index>().prop_map(Op::CloseCamera),
		40 => (any::<Index>(), call()).prop_map(|(camera, call)| Op::Call(camera, call)),
		1 => Just(Op::Null),
	]
}

struct Harness {
	socket: CString,
	bridge: *mut Bridge,
	cameras: Cameras,
	/// The device each stream of this bridge is bound to.
	devices: [Option<u8>; 2],
	limited: bool,
	fleet_device: Option<u8>,
}

impl Harness {
	fn step(&mut self, op: Op) -> Result<(), TestCaseError> {
		match op {
			Op::OpenBridge(flaw, capacity) => self.open_bridge(flaw, capacity),
			Op::CloseBridge => self.close_bridge(),
			Op::OpenCamera {
				flaw,
				stream,
				device,
				slots,
			} => self.open_camera(flaw, stream, device, &slots),
			Op::OpenNothing(count) => {
				let cfg = camera(1);
				// SAFETY: a live or NULL bridge and a NULL array.
				let ptr = unsafe { gpu_bridge_source_open(self.bridge, &cfg, std::ptr::null_mut(), count) };
				prop_assert!(ptr.is_null());
				check_error(true)
			}
			Op::CloseCamera(index) => {
				if self.cameras.live.is_empty() {
					return Ok(());
				}
				let index = index.index(self.cameras.live.len());
				let camera = self.cameras.live.remove(index);
				if !self.cameras.live.iter().any(|other| other.stream == camera.stream) {
					self.devices[camera.stream] = None;
				}
				camera.close()
			}
			Op::Call(index, call) => {
				if self.cameras.live.is_empty() {
					return Ok(());
				}
				self.cameras.call(index.index(self.cameras.live.len()), call)
			}
			Op::Null => self.null(),
		}
	}

	fn null(&self) -> Result<(), TestCaseError> {
		let null = std::ptr::null_mut();
		let mut lease = GpuBridgeLease { token: 1, ..EMPTY };
		// SAFETY: NULL handles are refused, and NULL closes are harmless.
		unsafe {
			for result in [
				gpu_bridge_source_wanted(null),
				gpu_bridge_source_acquire(null, &mut lease),
				gpu_bridge_source_submit(null, &mut lease, 1, 1),
				gpu_bridge_source_cancel(null, &mut lease),
				gpu_bridge_source_fail(null, c"lost".as_ptr()),
			] {
				prop_assert_eq!(result, -1);
			}
			check_error(true)?;
			prop_assert_eq!(lease.token, 1);
			gpu_bridge_source_close(null);
			gpu_bridge_close(std::ptr::null_mut());
		}
		check_error(false)
	}

	fn open_bridge(&mut self, flaw: BridgeFlaw, capacity: Option<(u32, u32)>) -> Result<(), TestCaseError> {
		let (hd, sd) = capacity.unwrap_or_default();
		let mut cfg = GpuBridgeConfig {
			struct_size: size_of::<GpuBridgeConfig>() as u32,
			backend: V2_BACKEND_AUTO,
			socket: self.socket.as_ptr(),
			capacity_mode: capacity.is_some().into(),
			hd,
			sd,
		};
		let long = CString::new(vec![b'x'; 4096]).unwrap();
		let mut abi = V2_ABI;
		let mut null = false;
		let mut valid = false;
		match flaw {
			BridgeFlaw::None => valid = true,
			BridgeFlaw::Abi(value) => abi = value,
			BridgeFlaw::NullConfig => null = true,
			BridgeFlaw::Size(size) => cfg.struct_size = size,
			BridgeFlaw::Backend(backend) => cfg.backend = backend,
			BridgeFlaw::NullSocket => cfg.socket = std::ptr::null(),
			BridgeFlaw::EmptySocket => cfg.socket = c"".as_ptr(),
			BridgeFlaw::BadSocket => cfg.socket = c"\xff".as_ptr(),
			BridgeFlaw::LongSocket => cfg.socket = long.as_ptr(),
			BridgeFlaw::Capacity(mode, hd, sd) => {
				(cfg.capacity_mode, cfg.hd, cfg.sd) = (mode, hd, sd);
			}
		}
		let ptr = if null { std::ptr::null() } else { &raw const cfg };
		// SAFETY: the config is NULL or readable, and its strings outlive the call.
		let bridge = unsafe { gpu_bridge_open(abi, ptr) };
		// A live bridge keeps its socket.
		let expected = valid && self.bridge.is_null();
		check_error(!expected)?;
		prop_assert_eq!(!bridge.is_null(), expected);
		if expected {
			self.bridge = bridge;
			self.limited = capacity.is_some();
			self.fleet_device = None;
		}
		self.check_socket()
	}

	fn check_socket(&self) -> Result<(), TestCaseError> {
		let exists = std::path::Path::new(self.socket.to_str().unwrap()).exists();
		prop_assert_eq!(exists, !self.bridge.is_null());
		Ok(())
	}

	fn close_bridge(&mut self) -> Result<(), TestCaseError> {
		for camera in self.cameras.live.drain(..) {
			camera.close()?;
		}
		// SAFETY: NULL, or a live bridge with no sources left, closed once.
		unsafe { gpu_bridge_close(std::mem::replace(&mut self.bridge, std::ptr::null_mut())) };
		self.devices = [None; 2];
		check_error(false)?;
		self.check_socket()
	}

	fn open_camera(
		&mut self,
		flaw: CameraFlaw,
		stream: usize,
		device: u8,
		fds: &[(Fd, Fd)],
	) -> Result<(), TestCaseError> {
		let mut peers = Vec::new();
		let mut numbers = Vec::new();
		let mut valid = matches!(flaw, CameraFlaw::None) && !self.bridge.is_null();
		for fd in fds.iter().flat_map(|(memory, timeline)| [memory, timeline]) {
			let number = match fd {
				Fd::Duplicate(index) if !numbers.is_empty() => *index.get(&numbers),
				Fd::Missing => -1,
				_ => {
					let (peer, fd) = UnixStream::pair().unwrap();
					peer.set_nonblocking(true).unwrap();
					peers.push(peer);
					fd.into_raw_fd()
				}
			};
			valid &= number != -1 && !numbers.contains(&number);
			numbers.push(number);
		}
		let mut slots: Vec<_> = numbers
			.chunks(2)
			.map(|pair| GpuBridgeSlotImport {
				memory_fd: pair[0],
				timeline_fd: pair[1],
				allocation_size: 64 * 64 * 4,
				memory_type: 0,
			})
			.collect();

		let mut cfg = camera(device);
		cfg.stream = [c"truck1/front", c"truck1/rear"][stream].as_ptr();
		let long = CString::new(vec![b'x'; u16::MAX as usize + 1]).unwrap();
		let mut bridge = self.bridge;
		let mut null = false;
		match flaw {
			CameraFlaw::None => {}
			CameraFlaw::NullBridge => bridge = std::ptr::null_mut(),
			CameraFlaw::NullConfig => null = true,
			CameraFlaw::Size(size) => cfg.struct_size = size,
			CameraFlaw::NullStream => cfg.stream = std::ptr::null(),
			CameraFlaw::EmptyStream => cfg.stream = c"".as_ptr(),
			CameraFlaw::LongStream => cfg.stream = long.as_ptr(),
			CameraFlaw::BadStream => cfg.stream = c"\xff".as_ptr(),
			CameraFlaw::ZeroDevice => cfg.device_uuid.fill(0),
			CameraFlaw::ZeroDriver => cfg.driver_uuid.fill(0),
			CameraFlaw::Channels(channels) => cfg.channels = channels,
			CameraFlaw::Pixels(width, height) => (cfg.width, cfg.height) = (width, height),
			CameraFlaw::Allocation(slot) => slot.get_mut(&mut slots).allocation_size = 0,
			CameraFlaw::MemoryType(slot, kind) => slot.get_mut(&mut slots).memory_type = kind,
		}
		// The first camera binds its stream to a device.
		valid &= !self.limited || self.fleet_device.is_none_or(|bound| bound == device);
		valid &= self.devices[stream].is_none_or(|bound| bound == device);

		let ptr = if null { std::ptr::null() } else { &raw const cfg };
		// SAFETY: a live or NULL bridge, a NULL or readable config, and a writable array whose
		// descriptors all came from the pairs above.
		let source = unsafe { gpu_bridge_source_open(bridge, ptr, slots.as_mut_ptr(), slots.len() as u32) };
		if !source.is_null() {
			let camera = Camera::new(source, slots.len(), peers, stream);
			// Registered before any assertion, so a failure still closes it.
			self.cameras.live.push(camera);
			self.devices[stream] = Some(device);
			self.fleet_device = Some(device);
			for peer in &mut self.cameras.live.last_mut().unwrap().peers {
				let open = peer
					.read(&mut [0])
					.is_err_and(|err| err.kind() == ErrorKind::WouldBlock);
				prop_assert!(open, "a live source closed its descriptor");
			}
		} else {
			closed(peers)?;
		}
		check_error(!valid)?;
		prop_assert_eq!(!source.is_null(), valid);
		prop_assert!(
			slots.iter().all(|slot| slot.memory_fd == -1 && slot.timeline_fd == -1),
			"a descriptor was handed back"
		);
		Ok(())
	}
}

fn camera(device: u8) -> GpuBridgeSourceConfig {
	GpuBridgeSourceConfig {
		struct_size: size_of::<GpuBridgeSourceConfig>() as u32,
		channels: BGRA,
		stream: c"truck1/front".as_ptr(),
		device_uuid: [device; 16],
		driver_uuid: [device; 16],
		width: 64,
		height: 64,
	}
}

/// Descriptors this process holds, plus the one listing them.
fn descriptors() -> usize {
	std::fs::read_dir("/proc/self/fd").unwrap().count()
}

/// A child of its own, like `producer_lifecycle`: another test's fork would briefly hold a copy of
/// a descriptor this one closed. A panic escaping the ABI aborts the child.
#[test]
fn lifecycle_matches_its_model() {
	const ISOLATED: &str = "GPU_BRIDGE_MODEL";
	if std::env::var_os(ISOLATED).is_none() {
		let child = Command::new(std::env::current_exe().unwrap())
			.args(["--exact", "ffi::model::lifecycle_matches_its_model", "--nocapture"])
			.env(ISOLATED, "1")
			.env("RUST_LOG", "off")
			.output()
			.unwrap();
		let log = String::from_utf8_lossy(&child.stderr);
		assert!(child.status.success(), "{:?}\n{log}", child.status);
		return;
	}
	active_worker_shutdown();
	let ops = prop::collection::vec(op(), 1..80);
	TestRunner::new(settings(256))
		.run(&ops, |ops| {
			let before = descriptors();
			let dir = tempfile::tempdir().unwrap();
			let mut harness = Harness {
				socket: CString::new(dir.path().join("test.sock").into_os_string().into_encoded_bytes()).unwrap(),
				bridge: std::ptr::null_mut(),
				cameras: Cameras::default(),
				devices: [None; 2],
				limited: false,
				fleet_device: None,
			};
			// Most sequences start live, so failures early on do not waste them.
			harness.open_bridge(BridgeFlaw::None, None)?;
			let result = ops.into_iter().try_for_each(|op| harness.step(op));
			let closed = harness.close_bridge();
			result.and(closed)?;
			prop_assert_eq!(descriptors(), before, "the bridge leaked a descriptor");
			Ok(())
		})
		.unwrap();
}

/// Run inside the isolated lifecycle child so the descriptor count is exact.
fn active_worker_shutdown() {
	use crate::protocol::{self, Event, Request, VERSION};

	let before = descriptors();
	let dir = tempfile::tempdir().unwrap();
	let mut harness = Harness {
		socket: CString::new(dir.path().join("active.sock").into_os_string().into_encoded_bytes()).unwrap(),
		bridge: std::ptr::null_mut(),
		cameras: Cameras::default(),
		devices: [None; 2],
		limited: false,
		fleet_device: None,
	};
	harness.open_bridge(BridgeFlaw::None, Some((1, 1))).unwrap();
	harness
		.open_camera(CameraFlaw::None, 0, 1, &[(Fd::Fresh, Fd::Fresh)])
		.unwrap();
	// SAFETY: the harness owns this bridge until close_bridge below.
	let bridge = unsafe { &*harness.bridge };
	let shared = Arc::downgrade(&bridge.shared);
	let output = Arc::downgrade(&bridge.shared.output);
	let mut peer = UnixStream::connect(bridge.path()).unwrap();
	peer.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
	let mut send = |request: Request| peer.write_all(&request.encode().unwrap()).unwrap();
	send(Request::Hello { version: VERSION });
	for id in 1..=64 {
		send(Request::Open {
			id,
			name: format!("ephemeral-{id}"),
			renditions: crate::fleet_profiles().into(),
		});
		send(Request::Close { id });
	}
	send(Request::Open {
		id: 65,
		name: "pending".into(),
		renditions: crate::fleet_profiles().into(),
	});
	send(Request::Demand { id: 65, renditions: 3 });
	let mut receive = || {
		let (kind, body) = protocol::read(&mut peer).unwrap().unwrap();
		Event::decode(kind, body).unwrap()
	};
	assert_eq!(receive(), Event::Hello { version: VERSION });
	assert!(matches!(
		receive(),
		Event::Status {
			id: 65,
			reply: true,
			sd: false,
			hd: false,
			..
		}
	));
	assert_eq!(bridge.shared.streams.lock().len(), 2);
	// Leave the reader blocked in a partial header and the writer parked.
	peer.write_all(&[1]).unwrap();
	harness.close_bridge().unwrap();
	assert!(shared.upgrade().is_none(), "listener or reader still live");
	assert!(output.upgrade().is_none(), "writer or stream thread still live");
	assert_eq!(peer.read(&mut [0]).unwrap(), 0);
	drop(peer);
	assert_eq!(descriptors(), before);
}
