//! Offline protocol smoke harness.
//!
//! A live decode run is intentionally an operator command because it needs a
//! local `moq-relay` and `moq`/`@moq/watch`. This binary verifies the exact
//! bridge wire path and prints the command used for the live leg.
use bytes::Bytes;
use fleet_bridge::protocol::{self, Event, Frame, Request};
fn main() {
	let open = Request::Open {
		id: 1,
		name: "smoke/front".into(),
		renditions: vec![protocol::Rendition::sd(), protocol::Rendition::hd()],
	};
	let frame = Event::Frame(Frame {
		id: 1,
		rendition: 0,
		frame: 1,
		timestamp_us: 0,
		keyframe: true,
		payload: Bytes::from_static(b"annex-b"),
	});
	for wire in [open.encode(), frame.encode()] {
		let (kind, body) = protocol::read(&mut &wire[..]).expect("wire").expect("message");
		assert!(kind != 0 && !body.is_empty());
	}
	println!(
		"fleet bridge protocol OK. Start moq-relay, publish this socket as fleet/smoke/front, and decode with moq watch."
	);
}
