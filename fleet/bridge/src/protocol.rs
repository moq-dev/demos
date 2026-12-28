//! Bounded Unix-socket protocol shared by `fleet/bridge` and `fleet/worker`.
//!
//! The socket carries control and compressed Annex-B H.264 access units only.
//! Raw pixels never cross this boundary. Each message is `u32 length | u8 kind |
//! body`, with little-endian integers, UTF-8 strings prefixed by `u16`, and
//! blobs prefixed by `u32`.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::io::{self, Read, Write};

pub const VERSION: u16 = 1;
pub const MAX_MESSAGE: u32 = 16 << 20;
pub const MAX_RENDITIONS: usize = 2;
const HELLO: u8 = 1;
const OPEN: u8 = 2;
const DEMAND: u8 = 3;
const KEYFRAME: u8 = 4;
const CLOSE: u8 = 5;
const EVENT_HELLO: u8 = 0x81;
const EVENT_CONFIG: u8 = 0x82;
const EVENT_FRAME: u8 = 0x83;
const EVENT_ERROR: u8 = 0x84;
const EVENT_STATUS: u8 = 0x85;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendition {
	pub name: String,
	pub width: u32,
	pub height: u32,
	pub bitrate: u64,
	pub framerate: u32,
}

impl Rendition {
	pub fn sd() -> Self {
		Self {
			name: "sd".into(),
			width: 426,
			height: 240,
			bitrate: 800_000,
			framerate: 30,
		}
	}
	pub fn hd() -> Self {
		Self {
			name: "hd".into(),
			width: 1280,
			height: 720,
			bitrate: 3_500_000,
			framerate: 30,
		}
	}
	fn validate(&self) -> io::Result<()> {
		if self.width == 0 || self.height == 0 || !self.width.is_multiple_of(2) || !self.height.is_multiple_of(2) {
			return Err(invalid(format!(
				"rendition {} must have non-zero even dimensions",
				self.name
			)));
		}
		if self.name != "sd" && self.name != "hd" {
			return Err(invalid(format!("unknown rendition {}", self.name)));
		}
		Ok(())
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
	Hello {
		version: u16,
	},
	Open {
		id: u32,
		name: String,
		renditions: Vec<Rendition>,
	},
	Demand {
		id: u32,
		renditions: u8,
	},
	Keyframe {
		id: u32,
		rendition: u8,
	},
	Close {
		id: u32,
	},
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
	pub id: u32,
	pub rendition: u8,
	pub frame: u64,
	pub timestamp_us: u64,
	pub keyframe: bool,
	pub payload: Bytes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	Hello {
		version: u16,
	},
	Config {
		id: u32,
		rendition: u8,
		init: Bytes,
	},
	Frame(Frame),
	Error {
		id: u32,
		message: String,
	},
	Status {
		id: u32,
		sd: bool,
		hd: bool,
		message: String,
	},
}

impl Request {
	pub fn encode(&self) -> Bytes {
		let mut out = Message::new();
		match self {
			Self::Hello { version } => {
				out.kind(HELLO);
				out.buf.put_u16_le(*version);
			}
			Self::Open { id, name, renditions } => {
				out.kind(OPEN);
				out.buf.put_u32_le(*id);
				out.string(name);
				out.buf.put_u8(renditions.len() as u8);
				for r in renditions {
					out.string(&r.name);
					out.buf.put_u32_le(r.width);
					out.buf.put_u32_le(r.height);
					out.buf.put_u64_le(r.bitrate);
					out.buf.put_u32_le(r.framerate);
				}
			}
			Self::Demand { id, renditions } => {
				out.kind(DEMAND);
				out.buf.put_u32_le(*id);
				out.buf.put_u8(*renditions);
			}
			Self::Keyframe { id, rendition } => {
				out.kind(KEYFRAME);
				out.buf.put_u32_le(*id);
				out.buf.put_u8(*rendition);
			}
			Self::Close { id } => {
				out.kind(CLOSE);
				out.buf.put_u32_le(*id);
			}
		}
		out.finish()
	}
	pub fn decode(kind: u8, mut body: Bytes) -> io::Result<Self> {
		let request = match kind {
			HELLO => Self::Hello {
				version: u16_le(&mut body)?,
			},
			OPEN => {
				let id = u32_le(&mut body)?;
				let name = string(&mut body)?;
				let count = u8_(&mut body)? as usize;
				if count == 0 || count > MAX_RENDITIONS {
					return Err(invalid(format!("stream {name:?} has {count} renditions")));
				}
				let mut renditions = Vec::with_capacity(count);
				for _ in 0..count {
					let r = Rendition {
						name: string(&mut body)?,
						width: u32_le(&mut body)?,
						height: u32_le(&mut body)?,
						bitrate: u64_le(&mut body)?,
						framerate: u32_le(&mut body)?,
					};
					r.validate()?;
					renditions.push(r);
				}
				Self::Open { id, name, renditions }
			}
			DEMAND => Self::Demand {
				id: u32_le(&mut body)?,
				renditions: u8_(&mut body)?,
			},
			KEYFRAME => Self::Keyframe {
				id: u32_le(&mut body)?,
				rendition: u8_(&mut body)?,
			},
			CLOSE => Self::Close { id: u32_le(&mut body)? },
			other => return Err(invalid(format!("unknown request kind {other:#04x}"))),
		};
		end(&body)?;
		Ok(request)
	}
}

impl Event {
	pub fn encode(&self) -> Bytes {
		let mut out = Message::new();
		match self {
			Self::Hello { version } => {
				out.kind(EVENT_HELLO);
				out.buf.put_u16_le(*version);
			}
			Self::Config { id, rendition, init } => {
				out.kind(EVENT_CONFIG);
				out.buf.put_u32_le(*id);
				out.buf.put_u8(*rendition);
				out.blob(init);
			}
			Self::Frame(f) => {
				out.kind(EVENT_FRAME);
				out.buf.put_u32_le(f.id);
				out.buf.put_u8(f.rendition);
				out.buf.put_u64_le(f.frame);
				out.buf.put_u64_le(f.timestamp_us);
				out.buf.put_u8(u8::from(f.keyframe));
				out.blob(&f.payload);
			}
			Self::Error { id, message } => {
				out.kind(EVENT_ERROR);
				out.buf.put_u32_le(*id);
				out.string(message);
			}
			Self::Status { id, sd, hd, message } => {
				out.kind(EVENT_STATUS);
				out.buf.put_u32_le(*id);
				out.buf.put_u8(u8::from(*sd));
				out.buf.put_u8(u8::from(*hd));
				out.string(message);
			}
		}
		out.finish()
	}
	pub fn decode(kind: u8, mut body: Bytes) -> io::Result<Self> {
		let event = match kind {
			EVENT_HELLO => Self::Hello {
				version: u16_le(&mut body)?,
			},
			EVENT_CONFIG => Self::Config {
				id: u32_le(&mut body)?,
				rendition: u8_(&mut body)?,
				init: blob(&mut body)?,
			},
			EVENT_FRAME => Self::Frame(Frame {
				id: u32_le(&mut body)?,
				rendition: u8_(&mut body)?,
				frame: u64_le(&mut body)?,
				timestamp_us: u64_le(&mut body)?,
				keyframe: match u8_(&mut body)? {
					0 => false,
					1 => true,
					n => return Err(invalid(format!("keyframe flag {n}"))),
				},
				payload: blob(&mut body)?,
			}),
			EVENT_ERROR => Self::Error {
				id: u32_le(&mut body)?,
				message: string(&mut body)?,
			},
			EVENT_STATUS => Self::Status {
				id: u32_le(&mut body)?,
				sd: flag(&mut body)?,
				hd: flag(&mut body)?,
				message: string(&mut body)?,
			},
			other => return Err(invalid(format!("unknown event kind {other:#04x}"))),
		};
		end(&body)?;
		Ok(event)
	}
}

pub fn read(reader: &mut impl Read) -> io::Result<Option<(u8, Bytes)>> {
	let mut header = [0; 4];
	let mut filled = 0;
	while filled < 4 {
		match reader.read(&mut header[filled..]) {
			Ok(0) if filled == 0 => return Ok(None),
			Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "torn message header")),
			Ok(n) => filled += n,
			Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
			Err(e) => return Err(e),
		}
	}
	let len = u32::from_le_bytes(header);
	if !(1..=MAX_MESSAGE).contains(&len) {
		return Err(invalid(format!("message length {len}")));
	}
	let mut message = vec![0; len as usize];
	reader.read_exact(&mut message)?;
	let mut message = Bytes::from(message);
	Ok(Some((message.get_u8(), message)))
}

pub fn write(writer: &mut impl Write, message: &Bytes) -> io::Result<()> {
	writer.write_all(message)?;
	writer.flush()?;
	Ok(())
}
struct Message {
	buf: BytesMut,
}
impl Message {
	fn new() -> Self {
		let mut buf = BytesMut::new();
		buf.put_u32_le(0);
		Self { buf }
	}
	fn kind(&mut self, kind: u8) {
		self.buf.put_u8(kind)
	}
	fn string(&mut self, value: &str) {
		self.buf
			.put_u16_le(u16::try_from(value.len()).expect("protocol string exceeds 64 KiB"));
		self.buf.put_slice(value.as_bytes())
	}
	fn blob(&mut self, value: &[u8]) {
		self.buf
			.put_u32_le(u32::try_from(value.len()).expect("protocol blob exceeds 4 GiB"));
		self.buf.put_slice(value)
	}
	fn finish(mut self) -> Bytes {
		let len = (self.buf.len() - 4) as u32;
		self.buf[..4].copy_from_slice(&len.to_le_bytes());
		self.buf.freeze()
	}
}
fn invalid(message: impl Into<String>) -> io::Error {
	io::Error::new(io::ErrorKind::InvalidData, message.into())
}
fn need(body: &Bytes, len: usize) -> io::Result<()> {
	if body.remaining() < len {
		Err(invalid(format!(
			"truncated message: need {len}, have {}",
			body.remaining()
		)))
	} else {
		Ok(())
	}
}
fn u8_(body: &mut Bytes) -> io::Result<u8> {
	need(body, 1)?;
	Ok(body.get_u8())
}
fn flag(body: &mut Bytes) -> io::Result<bool> {
	match u8_(body)? {
		0 => Ok(false),
		1 => Ok(true),
		n => Err(invalid(format!("boolean flag {n}"))),
	}
}
fn u16_le(body: &mut Bytes) -> io::Result<u16> {
	need(body, 2)?;
	Ok(body.get_u16_le())
}
fn u32_le(body: &mut Bytes) -> io::Result<u32> {
	need(body, 4)?;
	Ok(body.get_u32_le())
}
fn u64_le(body: &mut Bytes) -> io::Result<u64> {
	need(body, 8)?;
	Ok(body.get_u64_le())
}
fn string(body: &mut Bytes) -> io::Result<String> {
	let len = u16_le(body)? as usize;
	need(body, len)?;
	String::from_utf8(body.split_to(len).to_vec()).map_err(|e| invalid(format!("UTF-8 string: {e}")))
}
fn blob(body: &mut Bytes) -> io::Result<Bytes> {
	let len = u32_le(body)? as usize;
	need(body, len)?;
	Ok(body.split_to(len))
}
fn end(body: &Bytes) -> io::Result<()> {
	if body.has_remaining() {
		Err(invalid(format!("{} trailing bytes", body.remaining())))
	} else {
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn vectors_round_trip() {
		let requests = [
			Request::Hello { version: VERSION },
			Request::Open {
				id: 7,
				name: "agent/front".into(),
				renditions: vec![Rendition::sd(), Rendition::hd()],
			},
			Request::Demand { id: 7, renditions: 3 },
			Request::Keyframe { id: 7, rendition: 1 },
			Request::Close { id: 7 },
		];
		for request in requests {
			let wire = request.encode();
			let (kind, body) = read(&mut &wire[..]).unwrap().unwrap();
			assert_eq!(Request::decode(kind, body).unwrap(), request);
		}
		let events = [
			Event::Hello { version: VERSION },
			Event::Config {
				id: 7,
				rendition: 0,
				init: Bytes::from_static(b"sps"),
			},
			Event::Frame(Frame {
				id: 7,
				rendition: 1,
				frame: 2,
				timestamp_us: 3,
				keyframe: true,
				payload: Bytes::from_static(b"annex-b"),
			}),
			Event::Status {
				id: 7,
				sd: true,
				hd: false,
				message: "downgraded".into(),
			},
		];
		for event in events {
			let wire = event.encode();
			let (kind, body) = read(&mut &wire[..]).unwrap().unwrap();
			assert_eq!(Event::decode(kind, body).unwrap(), event);
		}
	}
	#[test]
	fn rejects_torn_and_oversized() {
		assert!(read(&mut &b"\x06\0\0"[..]).is_err());
		assert!(read(&mut &0u32.to_le_bytes()[..]).is_err());
	}
}
