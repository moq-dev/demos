use std::io::Read;

use bytes::Bytes;

use super::*;
use crate::stream::Work;

#[test]
fn accept_backs_off_until_recovery_or_shutdown() {
	let shared = Shared {
		hardware: Default::default(),
		admission: Default::default(),
		path: Default::default(),
		output: Arc::default(),
		streams: Mutex::default(),
		closing: false.into(),
	};
	let (socket, _peer) = UnixStream::pair().unwrap();
	let error = || Err(io::Error::other("accept failed"));
	let mut incoming = [error(), error(), Ok(socket)].into_iter();
	let mut pauses = Vec::new();
	assert!(next_worker(&shared, &mut incoming, |delay| pauses.push(delay)).is_some());
	assert_eq!(pauses, [Duration::from_millis(100); 2]);

	let mut incoming = [error(), error()].into_iter();
	assert!(
		next_worker(&shared, &mut incoming, |_| {
			shared.closing.store(true, std::sync::atomic::Ordering::Release);
		})
		.is_none()
	);
	assert_eq!(incoming.len(), 1);
}

fn frame(id: u32, rendition: u8, number: u64) -> protocol::Frame {
	protocol::Frame {
		id,
		rendition,
		frame: number,
		timestamp_us: number,
		keyframe: number == 0,
		payload: Bytes::from_static(b"frame"),
	}
}

fn connected() -> (Arc<Output>, Arc<UnixStream>, UnixStream) {
	let (socket, peer) = UnixStream::pair().unwrap();
	let socket = Arc::new(socket);
	let output = Arc::new(Output::default());
	output.connect(1, socket.clone());
	(output, socket, peer)
}

#[test]
fn only_fleet_gets_coalesced_releases_after_the_last_permit_holder() {
	use crate::capacity::{Admission, Permits};
	let (output, _socket, _peer) = connected();
	let admission = Admission::with_output(
		crate::Capacity::Limited(crate::EncoderCapacity { sd: 1, hd: 1 }),
		Arc::downgrade(&output),
	);
	let mut permits = Permits::default();
	let tracks = crate::fleet_profiles();
	assert_eq!(admission.update(1, &tracks, &mut permits, 3, 3, true).0, 3);
	drop(permits);
	assert!(!output.current.lock().as_ref().unwrap().available);
	let mut permits = Permits::default();
	assert_eq!(admission.update(1, &tracks, &mut permits, 3, 3, true).0, 3);
	let encoder = permits.clone();
	drop(permits);
	let (socket, _peer) = UnixStream::pair().unwrap();
	output.connect(2, Arc::new(socket));
	output.current.lock().as_mut().unwrap().fleet = true;
	assert!(!output.current.lock().as_ref().unwrap().available);
	drop(encoder);
	output.finish(2);
	assert_eq!(output.next(2), Some(Event::Available));
	assert_eq!(output.next(2), None);
}

#[test]
fn a_live_worker_gets_hello_before_sending_the_next_request() {
	let dir = tempfile::tempdir().unwrap();
	let bridge = crate::Bridge::listen(dir.path().join("bridge.sock")).unwrap();
	let mut peer = UnixStream::connect(bridge.path()).unwrap();
	let hello = Request::Hello { version: VERSION }.encode().unwrap();
	peer.write_all(&hello).unwrap();
	let (kind, body) = protocol::read(&mut peer).unwrap().unwrap();
	assert_eq!(Event::decode(kind, body).unwrap(), Event::Hello { version: VERSION });

	// A repeated Hello ends the connection, but the final error must arrive.
	peer.write_all(&hello).unwrap();
	let (kind, body) = protocol::read(&mut peer).unwrap().unwrap();
	assert!(matches!(Event::decode(kind, body).unwrap(), Event::Error { id: 0, .. }));
	assert!(protocol::read(&mut peer).unwrap().is_none());
}

#[test]
fn writer_drains_control_before_video_including_a_new_streams_first_frame() {
	let (output, socket, mut peer) = connected();
	let hello = Event::Hello { version: VERSION };
	let config = Event::Config {
		id: 2,
		rendition: 0,
		init: Bytes::from_static(b"config"),
	};
	let error = Event::Error {
		id: 3,
		message: "failed".into(),
	};
	output.send(1, hello.clone());
	assert_eq!(output.try_send(1, frame(1, 0, 0)), Sent::Queued);
	output.send(1, config.clone());
	assert_eq!(output.try_send(1, frame(2, 0, 0)), Sent::Queued);
	output.send(1, error.clone());
	output.finish(1);

	// Start the real writer only once both lanes have work.
	output.write(1, &socket);
	for expected in [
		hello,
		config,
		error,
		Event::Frame(frame(1, 0, 0)),
		Event::Frame(frame(2, 0, 0)),
	] {
		let (kind, body) = protocol::read(&mut peer).unwrap().unwrap();
		assert_eq!(Event::decode(kind, body).unwrap(), expected);
	}
	assert!(protocol::read(&mut peer).unwrap().is_none());
}

#[test]
fn control_overflow_shuts_down_the_socket_without_a_writer() {
	let (output, socket, mut peer) = connected();
	peer.set_nonblocking(true).unwrap();
	let error = Event::Error {
		id: 0,
		message: "failed".into(),
	};
	for _ in 0..CONTROL_DEPTH {
		output.send(1, error.clone());
	}
	assert_eq!(output.try_send(1, frame(1, 0, 0)), Sent::Queued);
	output.send(1, error);
	assert_eq!(output.try_send(1, frame(1, 0, 1)), Sent::Gone);
	// The writer still owns the fd, so only shutdown can give the peer EOF.
	assert_eq!(peer.read(&mut [0]).unwrap(), 0);

	let (new, _peer) = UnixStream::pair().unwrap();
	output.connect(2, Arc::new(new));
	output.finish(1);
	output.write(1, &socket);
	assert_eq!(output.try_send(2, frame(1, 0, 0)), Sent::Queued);
}

#[test]
fn video_budget_is_per_stream_and_rendition_with_a_connection_limit() {
	let (output, _socket, _peer) = connected();
	output.send(1, Event::Hello { version: VERSION });
	for id in 1..=FLEET_CAMERAS as u32 {
		output.send(
			1,
			Event::Status {
				reply: true,
				id,
				sd: true,
				hd: true,
				message: "admitted".into(),
			},
		);
		for rendition in 0..2 {
			output.send(
				1,
				Event::Config {
					id,
					rendition,
					init: Bytes::new(),
				},
			);
			assert_eq!(output.try_send(1, frame(id, rendition, 0)), Sent::Queued);
			assert_eq!(output.try_send(1, frame(id, rendition, 1)), Sent::Queued);
			assert_eq!(output.try_send(1, frame(id, rendition, 2)), Sent::Full);
		}
	}
	assert_eq!(output.try_send(1, frame(99, 0, 0)), Sent::Full);
}

#[test]
fn a_stream_error_can_release_a_camera_slot_with_a_full_video_queue() {
	let (output, _socket, _peer) = connected();
	for id in 1..=FRAME_DEPTH as u32 {
		assert_eq!(output.try_send(1, frame(id, 0, 0)), Sent::Queued);
	}
	assert_eq!(output.try_send(1, frame(1, 0, 1)), Sent::Full);
	let stream = Stream::spawn("truck1/front".into(), output.clone()).unwrap();
	let source = crate::source::tests::source(&stream);
	let slot = source.acquire().unwrap().unwrap();
	// The stream thread has to report this failure before it can return the
	// queued slot. No writer frees any space while Source::drop waits for it.
	stream.send(Work::Fail(SessionId { connection: 1, id: 1 }, "failed".into()));
	// SAFETY: no session or GPU reads the stand-in slot.
	unsafe { source.submit(slot.index, 1, 1) }.unwrap();
	drop(source);
	stream.shutdown();
	assert!(matches!(output.next(1), Some(Event::Error { id: 1, .. })));
}

#[test]
fn a_superseded_connection_changes_nothing() {
	let dir = tempfile::tempdir().unwrap();
	let bridge = crate::Bridge::listen(dir.path().join("bridge.sock")).unwrap();
	// Not the current connection: another worker replaced it (here, none
	// is current at all).
	let mut stale = Connection {
		shared: &bridge.shared,
		key: u64::MAX,
		streams: HashMap::new(),
		hello: true,
	};
	let err = stale
		.handle(Request::Open {
			id: 1,
			name: "truck1/front".into(),
			renditions: vec![protocol::Rendition {
				name: "sd".into(),
				width: 426,
				height: 240,
				bitrate: 800_000,
				framerate: 30,
			}],
		})
		.unwrap_err();
	assert!(err.to_string().contains("superseded"), "{err:#}");
	assert!(bridge.shared.streams.lock().is_empty());
}

/// Whatever a worker writes, the bridge answers with whole events, hangs up, and serves the
/// next worker. No camera is attached, so no session reaches an encoder.
#[test]
fn a_hostile_worker_cannot_wedge_the_bridge() {
	use proptest::prelude::*;

	let connect = |bridge: &crate::Bridge| {
		let mut peer = UnixStream::connect(bridge.path()).unwrap();
		peer.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
		peer.write_all(&Request::Hello { version: VERSION }.encode().unwrap())
			.unwrap();
		peer
	};
	let track = protocol::Rendition {
		name: "sd".into(),
		width: 64,
		height: 64,
		bitrate: 1,
		framerate: 1,
	};
	// Mostly well-formed requests, which get past validation and into the streams.
	let open = (0..4u32, crate::prop::name()).prop_map(move |(id, name)| {
		let renditions = vec![track.clone()];
		Request::Open { id, name, renditions }.encode().unwrap().to_vec()
	});
	let request = protocol::fuzz::request().prop_map(|request| request.encode().unwrap().to_vec());
	let garbage = prop::collection::vec(any::<u8>(), 0..32);
	let message = prop_oneof![4 => open, 4 => request, 1 => garbage];

	proptest::test_runner::TestRunner::new(crate::prop::config(128))
		.run(&prop::collection::vec(message, 1..8), |messages| {
			// A bridge of its own bounds the stream threads, which live as long as it does.
			let dir = tempfile::tempdir().unwrap();
			let bridge = crate::Bridge::listen(dir.path().join("bridge.sock")).unwrap();
			let mut peer = connect(&bridge);
			// The bridge may hang up on the first bad message.
			let _ = peer.write_all(&messages.concat());
			let _ = peer.shutdown(Shutdown::Write);
			let mut hello = false;
			loop {
				match protocol::read(&mut peer) {
					Ok(Some((kind, body))) => {
						let event = Event::decode(kind, body).unwrap();
						hello |= event == Event::Hello { version: VERSION };
					}
					Ok(None) => break,
					Err(err) if err.kind() == io::ErrorKind::ConnectionReset => break,
					Err(err) => return Err(TestCaseError::fail(format!("the bridge never hung up: {err}"))),
				}
			}
			prop_assert!(hello, "the bridge dropped a valid hello");

			let mut next = connect(&bridge);
			let (kind, body) = protocol::read(&mut next).unwrap().expect("a live bridge");
			prop_assert_eq!(Event::decode(kind, body).unwrap(), Event::Hello { version: VERSION });
			Ok(())
		})
		.unwrap();
}
