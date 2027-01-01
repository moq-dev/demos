//! The GPU bridge's socket, carrying demand one way and compressed video the other.

use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use bytes::{Buf, Bytes};
use gpu_bridge::protocol::{Event, MAX_MESSAGE, Request, VERSION};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

/// Every camera can open and be demanded at once.
const REQUESTS: usize = 256;

/// One connection. Dropping it closes the socket, which stops every stream it opened.
pub struct Bridge {
	pub hd_max: u32,
	pub sd_max: u32,
	pub catalog: crate::video::Catalog,
	events: mpsc::Receiver<Result<Event>>,
	requests: mpsc::Sender<Request>,
	_tasks: JoinSet<()>,
}

impl Bridge {
	pub async fn connect(path: &Path) -> Result<Self> {
		let socket = UnixStream::connect(path)
			.await
			.with_context(|| format!("connect to the GPU bridge at {}", path.display()))?;
		let (reader, mut writer) = socket.into_split();
		let mut reader = BufReader::new(reader);
		writer.write_all(&Request::Hello { version: VERSION }.encode()?).await?;
		match read(&mut reader).await? {
			Event::Hello { version: VERSION } => {}
			event => bail!("expected bridge hello {VERSION}, got {event:?}"),
		}
		writer.write_all(&Request::Fleet.encode()?).await?;
		let (hd_max, sd_max, catalog) = match read(&mut reader).await? {
			Event::Limits {
				hd_max,
				sd_max,
				catalog,
			} => (hd_max, sd_max, catalog),
			Event::Error { message, .. } => bail!("GPU bridge startup: {message}"),
			_ => bail!("expected Fleet limits and catalog"),
		};
		let catalog: crate::video::Catalog = serde_json::from_slice(&catalog).context("decode Fleet catalog")?;
		for config in &catalog {
			ensure!(
				config.broadcast.is_none() && matches!(config.codec, hang::catalog::VideoCodec::H264(_)),
				"expected local H.264 rendition"
			);
		}
		let (events_tx, events) = mpsc::channel(64);
		let (requests, mut requests_rx) = mpsc::channel::<Request>(REQUESTS);
		let mut tasks = JoinSet::new();
		tasks.spawn(async move {
			loop {
				let event = read(&mut reader).await;
				let failed = event.is_err();
				if events_tx.send(event).await.is_err() || failed {
					break;
				}
			}
		});
		tasks.spawn(async move {
			while let Some(request) = requests_rx.recv().await {
				let message = request.encode().expect("stream names are validated paths");
				// The reader reports why the socket ended.
				if writer.write_all(&message).await.is_err() {
					break;
				}
			}
		});
		Ok(Self {
			hd_max,
			sd_max,
			catalog,
			events,
			requests,
			_tasks: tasks,
		})
	}

	pub async fn next(&mut self) -> Result<Event> {
		self.events.recv().await.context("the GPU bridge reader stopped")?
	}

	/// Never waits, so a stuck bridge cannot stall control.
	pub fn send(&self, request: Request) -> Result<()> {
		self.requests
			.try_send(request)
			.context("the GPU bridge stopped reading requests")
	}
}

async fn read(reader: &mut (impl AsyncRead + Unpin)) -> Result<Event> {
	let length = reader.read_u32_le().await.context("the GPU bridge disconnected")?;
	ensure!((1..=MAX_MESSAGE).contains(&length), "bridge message length {length}");
	let mut message = vec![0; length as usize];
	reader
		.read_exact(&mut message)
		.await
		.context("read from the GPU bridge")?;
	let mut message = Bytes::from(message);
	let kind = message.get_u8();
	Event::decode(kind, message).context("decode a bridge event")
}
