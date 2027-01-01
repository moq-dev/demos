//! Property tests for the framing: values survive the wire, and hostile bytes only ever
//! produce an error or the one message they spell.

use proptest::prelude::*;

use super::*;
use crate::prop::{config, name};

fn rendition() -> impl Strategy<Value = Rendition> {
	(name(), any::<u32>(), any::<u32>(), any::<u64>(), any::<u32>()).prop_map(
		|(name, width, height, bitrate, framerate)| Rendition {
			name,
			width,
			height,
			bitrate,
			framerate,
		},
	)
}

pub(crate) fn request() -> impl Strategy<Value = Request> {
	// Few IDs, so sequences of requests refer to one another.
	let id = || prop_oneof![4 => 0..4u32, 1 => any::<u32>()];
	prop_oneof![
		prop_oneof![Just(VERSION), any::<u16>()].prop_map(|version| Request::Hello { version }),
		(id(), name(), prop::collection::vec(rendition(), 1..=MAX_RENDITIONS))
			.prop_map(|(id, name, renditions)| Request::Open { id, name, renditions }),
		(id(), any::<u8>()).prop_map(|(id, renditions)| Request::Demand { id, renditions }),
		(id(), any::<u8>()).prop_map(|(id, rendition)| Request::Keyframe { id, rendition }),
		Just(Request::Fleet),
		id().prop_map(|id| Request::Close { id }),
	]
}

fn event() -> impl Strategy<Value = Event> {
	let bytes = || prop::collection::vec(any::<u8>(), 0..64).prop_map(Bytes::from);
	prop_oneof![
		Just(Event::Available),
		(any::<u32>(), any::<u32>(), bytes()).prop_map(|(hd_max, sd_max, catalog)| Event::Limits {
			hd_max,
			sd_max,
			catalog
		}),
		any::<u16>().prop_map(|version| Event::Hello { version }),
		(any::<u32>(), any::<u8>(), bytes()).prop_map(|(id, rendition, init)| Event::Config { id, rendition, init }),
		(any::<(u32, u8, u64, u64, bool)>(), bytes()).prop_map(
			|((id, rendition, frame, timestamp_us, keyframe), payload)| Event::Frame(Frame {
				id,
				rendition,
				frame,
				timestamp_us,
				keyframe,
				payload,
			})
		),
		(any::<u32>(), name()).prop_map(|(id, message)| Event::Error { id, message }),
		(any::<(u32, bool, bool, bool)>(), name()).prop_map(|((id, reply, sd, hd), message)| Event::Status {
			id,
			reply,
			sd,
			hd,
			message
		}),
	]
}

/// A socket that returns at most `step` bytes a read, interrupted before each one.
struct Trickle<'a> {
	wire: &'a [u8],
	step: usize,
	interrupt: bool,
}

impl Read for Trickle<'_> {
	fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
		self.interrupt = !self.interrupt;
		if self.interrupt {
			return Err(io::ErrorKind::Interrupted.into());
		}
		let len = self.step.min(out.len());
		self.wire.read(&mut out[..len])
	}
}

/// Read `wire` to its end or first error. Each message either side accepts must be the only
/// spelling of its value, so nothing in it was ignored.
fn drain(mut wire: &[u8]) -> Result<(), TestCaseError> {
	loop {
		let start = wire;
		let Ok(Some((kind, body))) = read(&mut wire) else {
			return Ok(());
		};
		let message = &start[..start.len() - wire.len()];
		let request = Request::decode(kind, body.clone());
		let event = Event::decode(kind, body);
		prop_assert!(request.is_err() || event.is_err(), "kind {kind:#04x} is ambiguous");
		if let Ok(request) = request {
			prop_assert_eq!(&request.encode().unwrap()[..], message);
		}
		if let Ok(event) = event {
			prop_assert_eq!(&event.encode()[..], message);
		}
	}
}

/// Bytes behind a plausible header, so most cases get past the framing.
fn hostile() -> impl Strategy<Value = Vec<u8>> {
	let kind = prop_oneof![4 => HELLO..=CLOSE, 4 => EVENT_HELLO..=EVENT_STATUS_CHANGED, 1 => any::<u8>()];
	let body = prop::collection::vec(prop_oneof![2 => 0..4u8, 1 => any::<u8>()], 0..64);
	let length = prop_oneof![8 => Just(None), 1 => (0..80u32).prop_map(Some), 1 => (MAX_MESSAGE - 1..).prop_map(Some)];
	(length, kind, body).prop_map(|(length, kind, body)| {
		let length = length.unwrap_or(body.len() as u32 + 1);
		[&length.to_le_bytes()[..], &[kind], &body].concat()
	})
}

proptest! {
	#![proptest_config(config(512))]

	#[test]
	fn requests_survive_the_wire(requests in prop::collection::vec(request(), 1..6), step in 1..9usize) {
		let wire = requests.iter().flat_map(|request| request.encode().unwrap()).collect::<Vec<_>>();
		let mut reader = Trickle { wire: &wire, step, interrupt: false };
		for request in requests {
			let (kind, body) = read(&mut reader).unwrap().unwrap();
			prop_assert_eq!(Request::decode(kind, body).unwrap(), request);
		}
		prop_assert!(read(&mut reader).unwrap().is_none());
	}

	#[test]
	fn events_survive_the_wire(events in prop::collection::vec(event(), 1..6), step in 1..9usize) {
		let wire = events.iter().flat_map(Event::encode).collect::<Vec<_>>();
		let mut reader = Trickle { wire: &wire, step, interrupt: false };
		for event in events {
			let (kind, body) = read(&mut reader).unwrap().unwrap();
			prop_assert_eq!(Event::decode(kind, body).unwrap(), event);
		}
		prop_assert!(read(&mut reader).unwrap().is_none());
	}

	#[test]
	fn a_torn_message_is_an_error(request in request(), event in event(), cut in any::<prop::sample::Index>()) {
		for wire in [request.encode().unwrap(), event.encode()] {
			let cut = 1 + cut.index(wire.len() - 1);
			prop_assert!(read(&mut &wire[..cut]).is_err(), "{cut} of {} bytes", wire.len());
			// The same cut inside an intact frame.
			let body = wire.slice(5..5 + cut.min(wire.len() - 5) / 2);
			if body.len() < wire.len() - 5 {
				prop_assert!(Request::decode(wire[4], body.clone()).is_err());
				prop_assert!(Event::decode(wire[4], body).is_err());
			}
		}
	}

	#[test]
	fn hostile_bytes_never_panic_or_decode_loosely(messages in prop::collection::vec(hostile(), 1..4)) {
		drain(&messages.concat())?;
	}

	#[test]
	fn corrupted_messages_never_panic_or_decode_loosely(
		request in request(),
		event in event(),
		flips in prop::collection::vec((any::<prop::sample::Index>(), 1..=u8::MAX), 1..4),
	) {
		for wire in [request.encode().unwrap(), event.encode()] {
			let mut wire = wire.to_vec();
			for (at, flip) in &flips {
				let at = at.index(wire.len());
				wire[at] ^= flip;
			}
			drain(&wire)?;
		}
	}
}
