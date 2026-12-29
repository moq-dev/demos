//! Offline smoke test for the Fleet worker's wire format.
#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
	use bytes::Bytes;
	use gpu_bridge::protocol::{self, Event, Frame, Rendition, Request};
	let open = Request::Open {
		id: 1,
		name: "smoke/front".into(),
		renditions: vec![Rendition {
			name: "sd".into(),
			width: 426,
			height: 240,
			bitrate: 800_000,
			framerate: 30,
		}],
	};
	let frame = Event::Frame(Frame {
		id: 1,
		rendition: 0,
		frame: 1,
		timestamp_us: 0,
		keyframe: true,
		payload: Bytes::from_static(b"annex-b"),
	});
	let (kind, body) = protocol::read(&mut &open.encode()?[..])?.unwrap();
	assert_eq!(Request::decode(kind, body)?, open);
	let (kind, body) = protocol::read(&mut &frame.encode()[..])?.unwrap();
	assert_eq!(Event::decode(kind, body)?, frame);
	println!("Fleet bridge protocol OK");
	Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), &'static str> {
	Err("smoke needs Linux")
}
