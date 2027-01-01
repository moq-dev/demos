use super::*;

const SD: Size = Size {
	width: 426,
	height: 240,
};
const HD: Size = Size {
	width: 1280,
	height: 720,
};
const KEY: SessionId = SessionId { connection: 1, id: 1 };

fn rendition(name: &str, size: Size) -> Rendition {
	Rendition {
		name: name.into(),
		width: size.width,
		height: size.height,
		bitrate: 1_000_000,
		framerate: 30,
	}
}

/// A stream with the demo's shape: an sd and an hd camera, and the
/// worker's sd and hd renditions.
fn state() -> (State, Arc<AtomicBool>, Arc<AtomicBool>) {
	let mut state = State {
		permits: Permits::default(),
		session: Some(Session {
			hardware: Hardware::default(),
			admission: Admission::default(),
			key: KEY,
			renditions: vec![rendition("sd", SD), rendition("hd", HD)],
		}),
		requested: 0,
		demand: 0,
		demand_pending: false,
		resync: 0,
		sources: Vec::new(),
		device: None,
		failed: Arc::default(),
		target: None,
		generation: 0,
		latest: vec![None; 2],
	};
	let (sd, hd) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
	state.sources.push(Attached {
		id: 10,
		size: SD,
		wanted: sd.clone(),
	});
	state.sources.push(Attached {
		id: 20,
		size: HD,
		wanted: hd.clone(),
	});
	state.retarget();
	(state, sd, hd)
}

fn demand(state: &mut State, mask: u8) {
	state.resync |= mask & !state.demand;
	state.demand = mask;
	state.retarget();
}

fn planned(plan: &Plan) -> Vec<(usize, bool)> {
	plan.renditions
		.iter()
		.map(|planned| (planned.index, planned.keyframe))
		.collect()
}

#[test]
fn nothing_renders_without_demand() {
	let (mut state, sd, hd) = state();
	assert_eq!(state.target, None);
	assert!(!sd.load(Ordering::Acquire) && !hd.load(Ordering::Acquire));
	assert!(state.plan(10, state.generation, 1).is_none());
}

#[test]
fn renders_the_smallest_camera_covering_the_largest_demand() {
	let (mut state, sd, hd) = state();
	demand(&mut state, 0b01);
	assert_eq!(state.target, Some(10));
	assert!(sd.load(Ordering::Acquire) && !hd.load(Ordering::Acquire));

	// SD and HD together render once, from the HD camera.
	demand(&mut state, 0b11);
	assert_eq!(state.target, Some(20));
	assert!(!sd.load(Ordering::Acquire) && hd.load(Ordering::Acquire));
	let plan = state.plan(20, state.generation, 1).unwrap();
	assert_eq!(planned(&plan), vec![(0, true), (1, true)]);
}

#[test]
fn resuming_and_switching_force_idrs_once() {
	let (mut state, ..) = state();
	demand(&mut state, 0b01);
	let generation = state.generation;
	assert_eq!(planned(&state.plan(10, generation, 1).unwrap()), vec![(0, true)]);
	assert_eq!(planned(&state.plan(10, generation, 2).unwrap()), vec![(0, false)]);

	// Parking and resuming the same camera still starts at an IDR.
	demand(&mut state, 0);
	demand(&mut state, 0b01);
	assert_eq!(planned(&state.plan(10, state.generation, 3).unwrap()), vec![(0, true)]);

	// An explicit keyframe request.
	state.resync |= 0b01;
	assert_eq!(planned(&state.plan(10, state.generation, 4).unwrap()), vec![(0, true)]);
}

#[test]
fn pictures_from_before_a_switch_are_not_encoded() {
	let (mut state, ..) = state();
	demand(&mut state, 0b01);
	let before = state.generation;
	demand(&mut state, 0b11);
	// The SD camera's queued picture, and even an HD picture stamped before
	// the switch, are stale.
	assert!(state.plan(10, before, 1).is_none());
	assert!(state.plan(20, before, 1).is_none());
	assert!(state.plan(20, state.generation, 1).is_some());
}

#[test]
fn a_rendition_never_encodes_an_instant_twice() {
	let (mut state, ..) = state();
	demand(&mut state, 0b01);
	// The SD camera captured tick 5 and it was encoded.
	assert_eq!(planned(&state.plan(10, state.generation, 5).unwrap()), vec![(0, true)]);
	// HD demand arrives mid-tick; the HD camera's picture of the same tick
	// feeds only HD, and SD's IDR waits for the next tick.
	demand(&mut state, 0b11);
	let generation = state.generation;
	assert_eq!(planned(&state.plan(20, generation, 5).unwrap()), vec![(1, true)]);
	assert_eq!(
		planned(&state.plan(20, generation, 6).unwrap()),
		vec![(0, true), (1, false)]
	);
	// Nor does time run backwards.
	assert_eq!(planned(&state.plan(20, generation, 4).unwrap()), vec![]);
}

#[test]
fn losing_the_camera_falls_back_to_one_that_still_covers() {
	let (mut state, sd, hd) = state();
	demand(&mut state, 0b01);
	assert_eq!(state.target, Some(10));
	let generation = state.generation;
	state.sources.retain(|source| source.id != 10);
	state.retarget();
	// The HD camera covers SD too.
	assert_eq!(state.target, Some(20));
	assert!(hd.load(Ordering::Acquire));
	assert!(state.generation > generation);
	let _ = sd;

	// Nothing covers HD once its camera is gone.
	demand(&mut state, 0b10);
	state.sources.clear();
	state.retarget();
	assert_eq!(state.target, None);
}

#[test]
fn closing_the_session_parks_the_cameras() {
	let (mut state, sd, _) = state();
	demand(&mut state, 0b01);
	assert!(sd.load(Ordering::Acquire));
	state.session = None;
	state.demand = 0;
	state.retarget();
	assert!(!sd.load(Ordering::Acquire));
}

#[test]
fn a_lost_packet_drops_its_rendition_until_the_next_idr() {
	let (socket, _peer) = std::os::unix::net::UnixStream::pair().unwrap();
	let output = Output::default();
	output.connect(KEY.connection, Arc::new(socket));
	let send = |gate: &mut Gate, number: u64, keyframe: bool| {
		assert!(gate.admit(0, keyframe));
		let sent = output.try_send(
			KEY.connection,
			protocol::Frame {
				id: KEY.id,
				rendition: 0,
				frame: number,
				timestamp_us: number,
				keyframe,
				payload: Bytes::new(),
			},
		);
		gate.sent(0, keyframe, &sent)
	};
	let mut gate = Gate::default();
	assert!(!send(&mut gate, 0, true));
	assert!(!send(&mut gate, 1, false));
	// The third frame overflows this rendition and requests an IDR.
	assert!(send(&mut gate, 2, false));
	assert!(!gate.admit(0, false));
	assert!(gate.admit(1, false));
	// A dropped IDR requests another. Only a queued one heals the chain.
	assert!(send(&mut gate, 3, true));
	assert!(matches!(output.next(KEY.connection), Some(Event::Frame(frame)) if frame.frame == 0));
	assert!(!gate.admit(0, false));
	assert!(!send(&mut gate, 4, true));
	assert!(gate.admit(0, false));
	// A departed worker neither breaks nor heals anything.
	assert!(!gate.sent(1, false, &Sent::Gone));
	assert!(gate.admit(1, false));
}

fn stream() -> (Channel, mpsc::Receiver<Work>) {
	let (work, rx) = mpsc::channel();
	let stream = Channel {
		name: "truck".into(),
		state: Mutex::new(state().0),
		work,
		output: Arc::default(),
	};
	(stream, rx)
}

#[test]
fn a_failed_producer_rejects_open_without_a_probe() {
	let (stream, rx) = stream();
	let session = stream.state.lock().session.take().unwrap();
	stream.fail_producer(10, "copy failed");
	stream.open(session);
	assert!(matches!(rx.try_recv(), Ok(Work::Fail(KEY, message)) if message.contains("copy failed")));
	assert!(rx.try_recv().is_err());
}

#[test]
fn last_detach_releases_encoders_but_preserves_the_configured_session() {
	let (stream, rx) = stream();
	let device = Device {
		device_uuid: [1; 16],
		driver_uuid: [0; 16],
		render_node: None,
	};
	stream.state.lock().device = Some(device);
	stream.demand(KEY, 3).unwrap();
	assert!(matches!(rx.try_recv(), Ok(Work::Demand)));
	assert_eq!(
		stream.state.lock().take_demand().map(|(key, demand, _)| (key, demand)),
		Some((KEY, 3))
	);
	stream.plan(20, stream.generation(), 1).unwrap();

	stream.detach(10);
	assert!(rx.try_recv().is_err());
	stream.detach(20);
	assert!(matches!(rx.try_recv(), Ok(Work::Demand)));
	let (key, mask, _) = stream.state.lock().take_demand().unwrap();
	assert_eq!((key, mask), (KEY, 0));
	let mut encoders = [Some(()), Some(())];
	reconcile(&mut encoders, mask, |_| unreachable!()).unwrap();
	assert_eq!(encoders, [None, None]);

	// Demand changes while detached must not reopen encoders either.
	stream.demand(KEY, 2).unwrap();
	assert!(rx.try_recv().is_err(), "still no encodable demand");
	stream.attach(30, device, HD, Arc::default()).unwrap();
	assert!(matches!(rx.try_recv(), Ok(Work::Demand)));
	assert!(rx.try_recv().is_err(), "reattach must not send another Open or Config");
	let plan = stream.plan(30, stream.generation(), 2).unwrap();
	assert_eq!((plan.session, plan.demand), (KEY, 2));
	assert_eq!(planned(&plan), vec![(1, true)]);
}

#[test]
fn demand_wakes_the_encoder_thread_without_a_frame() {
	let (stream, rx) = stream();
	let live = Arc::new(());
	let mut encoders = [None, None];
	let mut opens = 0;
	for (mask, expected) in [(0, 0), (1, 1), (3, 2), (1, 2), (0, 2), (1, 3), (0, 3)] {
		stream.demand(KEY, mask).unwrap();
		if expected > 0 {
			assert!(matches!(rx.try_recv(), Ok(Work::Demand)));
		}
		let (key, demand, _) = stream.state.lock().take_demand().unwrap();
		assert_eq!((key, demand), (KEY, mask));
		reconcile(&mut encoders, demand, |_| {
			opens += 1;
			Ok(live.clone())
		})
		.unwrap();
		assert_eq!(opens, expected);
		assert_eq!(Arc::strong_count(&live) - 1, mask.count_ones() as usize);
	}
}

#[test]
fn renewed_demand_reclaims_a_drained_slot_after_reconnect() {
	let (stream, _) = stream();
	let admission = Admission::new(crate::Capacity::Limited(crate::EncoderCapacity { hd: 0, sd: 1 }));
	let mut session = stream.state.lock().session.clone().unwrap();
	session.admission = admission.clone();
	stream.open(session.clone());
	assert!(matches!(
		stream.demand(KEY, 2).unwrap(),
		Some(Event::Status {
			sd: true,
			hd: false,
			..
		})
	));
	assert_eq!(stream.state.lock().target, Some(10));
	assert_eq!(
		admission
			.update(2, &session.renditions, &mut Permits::default(), 3, 255, true)
			.0,
		0
	);
	// Hold a snapshot just like an encoder thread already processing a
	// frame. Even a replacement connection must wait for that GPU session.
	let plan = stream.plan(10, stream.generation(), 1).unwrap();
	stream.end(KEY);
	session.key.connection += 1;
	stream.open(session.clone());
	assert!(matches!(
		stream.demand(session.key, 1).unwrap(),
		Some(Event::Status {
			sd: false,
			hd: false,
			..
		})
	));
	assert_eq!(stream.state.lock().target, None);
	drop(plan);
	assert!(matches!(
		stream.demand(session.key, 1).unwrap(),
		Some(Event::Status {
			sd: true,
			hd: false,
			..
		})
	));
	assert_eq!(stream.state.lock().target, Some(10));
}

#[test]
fn renewed_hd_demand_upgrades_after_the_previous_camera_drains() {
	let (first, _) = stream();
	let (second, _) = stream();
	let mut session = first.state.lock().session.clone().unwrap();
	session.admission = Admission::new(crate::Capacity::Limited(crate::EncoderCapacity { hd: 1, sd: 1 }));
	first.open(session.clone());
	session.key.id += 1;
	second.open(session.clone());
	first.demand(KEY, 2).unwrap();
	let in_flight = first.plan(20, first.generation(), 1).unwrap();
	first.demand(KEY, 0).unwrap();
	assert!(matches!(
		second.demand(session.key, 2).unwrap(),
		Some(Event::Status {
			sd: true,
			hd: false,
			..
		})
	));
	assert_eq!(second.state.lock().target, Some(10));
	drop(in_flight);
	assert!(matches!(
		second.demand(session.key, 2).unwrap(),
		Some(Event::Status {
			sd: false,
			hd: true,
			..
		})
	));
	assert_eq!(second.state.lock().target, Some(20));
}

#[test]
fn no_capacity_setting_preserves_v1_but_explicit_zero_refuses() {
	let tracks = state().0.session.unwrap().renditions;
	assert_eq!(
		Admission::default().update(1, &tracks, &mut Permits::default(), 3, 255, true),
		(3, None)
	);
	let zero = Admission::new(crate::Capacity::Limited(crate::EncoderCapacity { hd: 0, sd: 0 }));
	assert!(matches!(
		zero.update(1, &tracks, &mut Permits::default(), 3, 255, true),
		(
			0,
			Some(Event::Status {
				sd: false,
				hd: false,
				..
			})
		)
	));
}

#[test]
fn config_contains_both_parameter_sets_and_no_picture() {
	let picture = Bytes::from_static(&[0, 0, 1, 0x67, 1, 0, 0, 1, 0x68, 2, 0, 0, 1, 0x65, 3]);
	let init = parameter_sets(&picture).unwrap();
	assert_eq!(nals(&init).unwrap(), [&[0x67, 1][..], &[0x68, 2][..]]);
	assert!(parameter_sets(&picture.slice(..5)).is_err());
	assert!(parameter_sets(&picture.slice(5..)).is_err());
}

#[test]
fn last_detach_returns_capacity_and_reattach_rechecks_demand() {
	let (stream, _work) = stream();
	let mut session = stream.state.lock().session.clone().unwrap();
	let admission = Admission::new(crate::Capacity::Limited(crate::EncoderCapacity { hd: 1, sd: 1 }));
	session.admission = admission.clone();
	let tracks = session.renditions.clone();
	stream.open(session);
	let device = Device {
		device_uuid: [1; 16],
		driver_uuid: [2; 16],
		render_node: None,
	};
	stream.state.lock().device = Some(device);
	stream.demand(KEY, 3).unwrap();
	stream.detach(10);
	assert_eq!(admission.update(2, &tracks, &mut Permits::default(), 3, 255, true).0, 0);
	stream.detach(20);
	stream.demand(KEY, 2).unwrap();
	let mut other = Permits::default();
	assert_eq!(admission.update(2, &tracks, &mut other, 2, 255, true).0, 2);
	let device = Device {
		device_uuid: [1; 16],
		driver_uuid: [2; 16],
		render_node: None,
	};
	stream.attach(30, device, HD, Arc::default()).unwrap();
	let mut state = stream.state.lock();
	assert!(matches!(
		stream.refresh(&mut state, false),
		Some(Event::Status {
			reply: false,
			hd: false,
			sd: true,
			..
		})
	));
	assert_eq!(state.demand, 1);
	drop(state);
	drop(other);
	stream.demand(KEY, 2).unwrap();
	assert_eq!(stream.state.lock().demand, 2);
}

/// Drive the production admission and encoder reconciliation independently.
/// A draining encoder can outlive its source, but must retain its permit
/// until reconciliation, and no new encoder may open without coverage.
#[test]
fn admission_matches_attached_cameras_and_draining_encoders() {
	use proptest::prelude::*;

	let steps = prop::collection::vec((0..2usize, 0..12u8, 0..4u8), 1..160);
	proptest::test_runner::TestRunner::new(crate::prop::config(512))
		.run(&steps, |steps| {
			let device = Device {
				device_uuid: [1; 16],
				driver_uuid: [2; 16],
				render_node: None,
			};
			let admission = Admission::new(crate::Capacity::Limited(crate::EncoderCapacity { sd: 1, hd: 1 }));
			let streams = [stream(), stream()];
			let mut cameras = [0u8; 2];
			let mut sessions = [None; 2];
			let mut requested = [0u8; 2];
			let mut connection = 1;
			let mut live = [[None; 2]; 2];
			let mut held = [Permits::default(), Permits::default()];
			for (channel, _) in &streams {
				let mut state = channel.state.lock();
				state.session = None;
				state.sources.clear();
			}
			for (i, op, arg) in steps {
				let (channel, _) = &streams[i];
				let bit = 1 << (arg & 1);
				match op {
					0 | 1 => {
						// Open or replace the worker while old encoders drain.
						connection += 1;
						let key = SessionId {
							connection,
							id: i as u32 + 1,
						};
						if let Some(old) = sessions[i] {
							channel.close(old);
						}
						channel.open(Session {
							key,
							admission: admission.clone(),
							hardware: Hardware::default(),
							renditions: crate::fleet_profiles().into(),
						});
						sessions[i] = Some(key);
						requested[i] = 0;
					}
					2..=4 => {
						if let Some(key) = sessions[i] {
							requested[i] = arg;
							let reply = channel.demand(key, arg).unwrap();
							prop_assert!(
								matches!(reply, Some(Event::Status { reply: true, .. })),
								"missing reply"
							);
						}
					}
					5 => {
						if let Some(key) = sessions[i].take() {
							channel.close(key);
							requested[i] = 0;
						}
					}
					6 | 7 if cameras[i] & bit == 0 => {
						channel
							.attach(bit.into(), device, if bit == 1 { SD } else { HD }, Arc::default())
							.unwrap();
						cameras[i] |= bit;
					}
					8 => {
						channel.detach(bit.into());
						cameras[i] &= !bit;
					}
					9 if cameras[i] & bit != 0 => {
						channel.fail_producer(bit.into(), "lost");
						cameras[i] &= !bit;
						if let Some(key) = sessions[i].take() {
							channel.end(key);
							requested[i] = 0;
						}
					}
					10 => {
						channel.refresh(&mut channel.state.lock(), false);
					}
					_ => {
						let (mask, permits) = channel.state.lock().encoder_demand();
						reconcile(&mut live[i], mask, |index| {
							assert!(cameras[i] & 2 != 0 || (index == 0 && cameras[i] == 1));
							Ok(())
						})
						.unwrap();
						held[i] = permits;
					}
				}
				let mut busy = 0;
				for (j, (channel, _)) in streams.iter().enumerate() {
					let state = channel.state.lock();
					let covered = if cameras[j] & 2 != 0 { 3 } else { cameras[j] };
					prop_assert_eq!(state.requested, requested[j]);
					prop_assert_eq!(state.demand & !covered, 0);
					prop_assert_eq!(state.target.is_some(), state.demand != 0);
					if state.demand & 2 != 0 {
						prop_assert_eq!(state.target, Some(2));
					}
					let running = u8::from(live[j][0].is_some()) | (u8::from(live[j][1].is_some()) << 1);
					let reserved = state.demand | running;
					prop_assert_eq!(busy & reserved, 0, "permit double spent");
					busy |= reserved;
				}
				// Spend every remaining permit from an independent third session.
				let free = admission
					.update(3, &crate::fleet_profiles(), &mut Permits::default(), 3, 3, true)
					.0;
				prop_assert_eq!(free, 3 & !busy);
			}
			Ok(())
		})
		.unwrap();
}
