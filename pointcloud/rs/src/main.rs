//! A live 3D point cloud of a warehouse and the road beside it, streamed over MoQ.
//!
//! The viewer renders it, so the producer publishes geometry rather than video: a grid of tiles,
//! each at two levels of detail on tracks of their own. `pointcloud/README.md` documents the
//! contract, which a real LiDAR can speak instead.
//!
//! - [`scene`] samples the scene at a moment in time.
//! - [`grid`] divides it into tiles and describes them in the manifest.
//! - [`wire`] packs a tile's points into a frame.
//! - [`stream`] publishes the tiles someone watches, and sleeps while nobody does.

use std::num::{NonZeroU16, NonZeroU32};

use anyhow::{Context, Result};

mod grid;
mod scene;
mod stream;
mod wire;

#[derive(usage_rs::Cli, Clone)]
#[usage(unknown_flags = "error", args_override_self = false)]
#[usage(name = "moq-pointcloud")]
#[usage(completion, settings, unknown_env(prefix = "MOQ_"))]
struct Config {
	/// Path of the point cloud's broadcast.
	#[usage(long, default = "pointcloud/warehouse")]
	broadcast: String,

	/// Frames published per second on each watched track.
	#[usage(long, default = "10")]
	hz: NonZeroU16,

	/// Points in each frame of a coarse tile.
	#[usage(long, default = "768")]
	coarse_points: NonZeroU32,

	/// Points in each frame of a fine tile.
	#[usage(long, default = "4096")]
	fine_points: NonZeroU32,

	/// The MoQ client configuration.
	#[usage(flatten)]
	client: moq_tokio::connect::Peer,

	/// QUIC transport tuning (`--quic-*`).
	#[usage(flatten)]
	quic: moq_tokio::quic::Config,

	/// The log configuration.
	#[usage(flatten)]
	log: moq_tokio::Log,
}

impl Config {
	/// Parse the process arguments, rendering failures through [`moq_tokio::cli::answer`]
	/// so a rejected `--connect` URL is never echoed.
	fn parse_args() -> Self {
		let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
		let argv: Vec<&std::ffi::OsStr> = args.iter().skip(1).map(std::ffi::OsString::as_os_str).collect();
		if let Some(reply) = Self::completion_request(args.get(1..).unwrap_or_default()) {
			print!("{reply}");
			std::process::exit(0);
		}
		Self::parse_from(&argv)
			.unwrap_or_else(|err| moq_tokio::cli::answer(Self::spec(), Self::command(), &argv, err).exit())
	}

	/// Refuse a config parsed from released spellings, naming what replaced each: they land on
	/// hidden fields that nothing honors.
	fn check_deprecated(&self) -> Result<()> {
		let mut deprecated = self.client.deprecated();
		deprecated.extend(self.quic.deprecated());
		anyhow::ensure!(deprecated.is_empty(), "{deprecated}");
		Ok(())
	}
}

async fn run(config: Config) -> Result<()> {
	let url = config.client.target.url.clone().context("--connect is required")?;
	let broadcast = moq_net::Path::new(&config.broadcast).context("invalid --broadcast")?;
	let client = config.client.init(config.quic)?;

	// Hidden until its tracks exist, so a viewer that discovers the scene can render it.
	let origin = moq_tokio::origin::spawn();
	let route = origin
		.route(&broadcast, moq_net::origin::RouteOptions::hidden())
		.context("failed to create the broadcast")?;
	let options = stream::Options {
		hz: config.hz,
		coarse_points: config.coarse_points,
		fine_points: config.fine_points,
	};
	let stream = stream::Stream::new(&mut route.broadcast().clone(), options)?;
	route.announce().context("failed to announce the broadcast")?;

	tracing::info!(url = %moq_tokio::RedactedUrl::new(&url), %broadcast, "connecting to relay");
	let connection = client
		.with_publisher(&origin)
		.connect(url)
		.await
		.context("failed to connect")?;

	// Keep the result out of the `select!` arms, so the broadcast is always closed on shutdown.
	let result = tokio::select! {
		res = stream.run() => res,
		res = connection.closed() => res.map_err(Into::into),
	};
	route.broadcast().close();
	result
}

#[tokio::main]
async fn main() -> Result<()> {
	let config = Config::parse_args();
	config.log.init()?;
	config.check_deprecated()?;

	tokio::select! {
		res = run(config) => res,
		res = tokio::signal::ctrl_c() => res.context("failed to listen for ctrl-c"),
	}
}

#[cfg(test)]
mod test;
