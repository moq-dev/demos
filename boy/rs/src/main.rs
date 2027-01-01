//! MoQ Boy: a crowd-controlled Game Boy Color and NES emulator that streams over MoQ.
//!
//! The async frame loop parks between viewers, keeping the console alive.
//! Only H.264 encoding runs on a dedicated thread.

use anyhow::{Context, Result};
use bytes::Bytes;
use kio::clock::Instant;
use playback::{Playback, Track};
use std::path::PathBuf;

#[cfg(all(feature = "jemalloc", unix))]
#[global_allocator]
static ALLOC: moq_tokio::jemalloc::Allocator = moq_tokio::jemalloc::Allocator;

mod audio;
mod emulator;
mod input;
mod playback;
mod stats;
mod status;
mod video;

#[derive(usage_rs::Cli, Clone)]
#[usage(unknown_flags = "error", args_override_self = false)]
#[usage(name = "moq-boy")]
#[usage(completion, settings, unknown_env(prefix = "MOQ_"))]
pub struct Config {
	/// Path to the ROM file: a Game Boy game, or an NES one if it ends in .nes.
	#[usage(long, value_hint = usage_rs::ValueHint::FilePath, extensions("gb", "gbc", "nes"))]
	pub rom: PathBuf,

	/// Controllers viewers can pick between, 1 to 4. Defaults to 2 for an NES game; a Game Boy has 1.
	#[usage(long)]
	pub controllers: Option<u8>,

	/// Session name (used in broadcast path). Defaults to ROM filename.
	#[usage(long)]
	pub name: Option<String>,

	/// Base path prefix. Used to derive --prefix-game and --prefix-viewer defaults.
	#[usage(long, default = "boy")]
	pub prefix: String,

	/// Path prefix for game broadcasts ("{prefix-game}/{name}"). Defaults to "{prefix}/game".
	#[usage(long)]
	pub prefix_game: Option<String>,

	/// Path prefix for viewer broadcasts ("{prefix-viewer}/{name}/{viewer}"). Defaults to "{prefix}/viewer".
	#[usage(long)]
	pub prefix_viewer: Option<String>,

	/// Location label shown in viewer stats (e.g. "Dallas, TX").
	#[usage(long)]
	pub location: Option<String>,

	/// The MoQ client configuration.
	#[usage(flatten)]
	pub client: moq_tokio::connect::Peer,

	/// QUIC transport tuning (`--quic-*`).
	#[usage(flatten)]
	pub quic: moq_tokio::quic::Config,

	/// The log configuration.
	#[usage(flatten)]
	pub log: moq_tokio::Log,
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

	/// Refuse a config parsed from released spellings, naming what replaced each.
	///
	/// Checked before anything reads the config: those spellings land on hidden
	/// fields that nothing honors, so continuing would dial with settings the
	/// command line never asked for.
	fn check_deprecated(&self) -> Result<()> {
		let mut deprecated = self.client.deprecated();
		deprecated.extend(self.quic.deprecated());
		anyhow::ensure!(deprecated.is_empty(), "{deprecated}");
		Ok(())
	}

	/// The game broadcast `name` publishes, and the prefix its viewers publish under.
	///
	/// Each piece is parsed on its own and joined, so an empty (root) prefix adds no segment.
	fn paths(&self, name: &str) -> Result<(moq_net::Path, moq_net::Path)> {
		let name = moq_net::Path::new(name).context("invalid --name")?;
		let prefix = moq_net::Path::new(&self.prefix).context("invalid --prefix")?;
		let game = match &self.prefix_game {
			Some(game) => moq_net::Path::new(game).context("invalid --prefix-game")?,
			None => prefix.join(&moq_net::Path::from_static("game"))?,
		};
		let viewer = match &self.prefix_viewer {
			Some(viewer) => moq_net::Path::new(viewer).context("invalid --prefix-viewer")?,
			None => prefix.join(&moq_net::Path::from_static("viewer"))?,
		};
		Ok((game.join(&name)?, viewer.join(&name)?))
	}
}

/// Refuse a name viewers can't find: the element discovers games one segment below the prefix.
fn check_name(name: &str) -> Result<()> {
	anyhow::ensure!(
		!name.is_empty() && !name.contains(['/', '\\']),
		"invalid --name {name:?}: a name is one path segment"
	);
	Ok(())
}

async fn run(config: &Config) -> Result<()> {
	let rom_path = config.rom.clone();

	// Default name to ROM filename without extension.
	let name = config.name.clone().unwrap_or_else(|| {
		rom_path
			.file_stem()
			.and_then(|s| s.to_str())
			.unwrap_or("unknown")
			.to_string()
	});

	tracing::info!(rom = %rom_path.display(), %name, "starting emulator");
	check_name(&name)?;
	let emu = emulator::Emulator::new(&rom_path, config.controllers)?;

	let inputs = input::Inputs::default();
	let url = config.client.target.url.clone().context("--connect is required")?;
	let client = config.client.clone().init(config.quic.clone())?;

	// Publish origin: the game session broadcast.
	let publish_origin = moq_tokio::origin::spawn();
	let (broadcast_path, viewer_path) = config.paths(&name)?;

	// Announce the game session's route on the publish origin; it owns the broadcast.
	let route = publish_origin
		.route(&broadcast_path, moq_net::origin::RouteOptions::default())
		.context("failed to announce broadcast")?;
	tracing::info!(broadcast = %broadcast_path, identity = %route.identity(), "announced");

	// Consume origin, kept apart so nothing received is published back: each viewer publishes
	// a broadcast at "{viewer_path}/{viewer}".
	let consume_origin = moq_tokio::origin::spawn();
	let viewers = consume_origin
		.consume()
		.scope(&viewer_path, &moq_net::Prefixes::all())
		.context("invalid viewer prefix")?;

	// Set up catalog and encoders before connecting, so a viewer that discovers the route
	// finds its tracks.
	let catalog = moq_mux::catalog::Producer::new(&mut route.broadcast().clone(), moq_mux::catalog::Config::default())?;
	let video_encoder = video::VideoEncoder::spawn(route.broadcast().clone(), catalog.clone(), emu.core()).await;

	let audio_encoder = audio::AudioEncoder::new(
		route.broadcast().clone(),
		catalog.clone(),
		emu.core().audio_sample_rate(),
	)?;

	let status_publisher = status::StatusPublisher::new(&mut route.broadcast().clone(), route.identity().clone())?;

	tracing::info!(url = %moq_tokio::RedactedUrl::new(&url), %name, broadcast = %broadcast_path, viewers = %viewer_path, "connecting to relay");

	let reconnect = client
		.with_publisher(&publish_origin)
		.with_subscriber(consume_origin)
		.connect(url)
		.await
		.context("failed to connect")?;

	// Dropping the frame future cancels even a parked game and closes
	// the video thread's input channel.
	let result = tokio::select! {
		res = run_emulator(emu, video_encoder, audio_encoder, status_publisher, &inputs, config.location.clone()) => res.context("emulator error"),
		res = reconnect.closed() => res.map_err(Into::into),
		res = inputs.follow(&viewers) => res,
	};
	route.broadcast().close();
	result
}

async fn run_emulator(
	mut emu: emulator::Emulator,
	mut video_encoder: video::VideoEncoder,
	mut audio_encoder: audio::AudioEncoder,
	mut status_publisher: status::StatusPublisher,
	inputs: &input::Inputs,
	location: Option<String>,
) -> Result<()> {
	let start = Instant::now();
	let playback = Playback::new(
		video_encoder.demand.clone(),
		audio_encoder.demand(),
		emu.core().frame_duration(),
	);
	let mut game_stats = stats::Stats::new();

	while let Some(mut frames) = playback.resume().await {
		game_stats.reset_tick();
		let mut status = status::Status::new(&emu, game_stats.report(), location.clone());
		let (mut video, mut audio) = (Track::Idle, Track::Idle);
		inputs.resume();

		loop {
			frames.tick().await;
			playback.update(&mut video, &mut audio);
			let playing = video.active() || audio.active();
			if !playing {
				inputs.park();
				emu.park();
				status.update_buttons(&emu);
				status.latency.clear();
				status.reset = None;
				status_publisher.publish(&status);
			}
			// Publish the marker before parking, so a joiner waits for fresh
			// media. Each rendition can also stop while the other keeps going.
			video_encoder.transition(video).await;
			match audio {
				Track::Stop => {
					if let Err(e) = audio_encoder.discontinuity() {
						// A failed audio track must not stop a still-wanted video track.
						tracing::warn!(error = %e, "audio discontinuity failed");
					}
				}
				Track::Start => audio_encoder.reanchor(),
				_ => {}
			}
			if !playing {
				break;
			}

			let now = Instant::now();
			let elapsed = now.saturating_duration_since(start);
			if emu.apply(
				inputs.take(),
				now,
				elapsed,
				video_encoder.encode_duration(),
				&mut status,
			)? {
				tracing::info!("reset emulator (viewer request)");
				game_stats = stats::Stats::new();
			}

			game_stats.tick(video.active(), audio.active());
			if let Err(err) = emu.tick() {
				tracing::error!(err = %format!("{err:#}"), "resetting after a crash");
				emu.reset()?;
				status.update_buttons(&emu);
				status.reset = None;
				game_stats = stats::Stats::new();
			}
			status.stats = game_stats.report();
			status_publisher.publish(&status);

			if video.active() {
				let rgba = Bytes::from(emu.framebuffer());
				let ts = hang::container::Timestamp::from_micros(elapsed.as_micros() as u64)
					.context("timestamp overflow")?;
				video_encoder.try_frame(rgba, ts);
			}
			// Always drain the console's samples, even on video-only frames.
			let samples = emu.audio_samples();
			if audio.active()
				&& !samples.is_empty()
				&& let Err(e) = audio_encoder.push_samples(&samples, elapsed)
			{
				tracing::warn!(error = %e, "audio encode error");
			}
		}
	}
	Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
	let config = Config::parse_args();
	config.log.init()?;
	config.check_deprecated()?;

	#[cfg(all(feature = "jemalloc", unix))]
	let jemalloc = moq_tokio::jemalloc::run();
	#[cfg(not(all(feature = "jemalloc", unix)))]
	let jemalloc = std::future::pending::<anyhow::Result<()>>();

	tokio::select! {
		res = run(&config) => res,
		Err(err) = jemalloc => Err(err).context("jemalloc profiler failed"),
		res = tokio::signal::ctrl_c() => res.context("failed to listen for ctrl-c"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// `--connect` is the only way to reach the relay: it must parse without
	/// a connect flag of our own alongside it, and the URL must land where `run`
	/// reads it. A second required flag would leave `--connect` inert.
	///
	/// The argv is a copy of `demo/boy/justfile`, not a read of it, so this pins the
	/// binary's flag surface rather than the two staying in sync.
	/// `--connect` is the only spelling that reaches the dial, and the URL has to
	/// land where `run` reads it. A second required flag would leave it inert.
	#[test]
	fn matches_demo_invocation() {
		let config = Config::parse_from(&[
			std::ffi::OsStr::new("--connect"),
			std::ffi::OsStr::new("http://localhost:4443"),
			std::ffi::OsStr::new("--rom"),
			std::ffi::OsStr::new("rom/big2small.gb"),
			std::ffi::OsStr::new("--location"),
			std::ffi::OsStr::new("localhost"),
		])
		.expect("demo/boy/justfile invocation should parse");
		config.check_deprecated().expect("the demo uses current spellings");

		let connect = config
			.client
			.target
			.url
			.expect("the connect URL should reach the dial config");
		assert_eq!(connect.scheme(), "http");
		assert_eq!(connect.host_str(), Some("localhost"));
		assert_eq!(connect.port(), Some(4443));
	}

	/// An empty prefix is the root, so it adds no segment to the paths built under it.
	#[test]
	fn empty_prefixes_are_the_root() {
		let parse = |args: &[&str]| {
			let mut argv = vec!["--rom", "rom/big2small.gb"];
			argv.extend_from_slice(args);
			Config::parse_from(&argv.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>()).unwrap()
		};
		let paths = |config: Config| {
			let (game, viewer) = config.paths("tetris").unwrap();
			(game.to_string(), viewer.to_string())
		};

		assert_eq!(
			paths(parse(&[])),
			("boy/game/tetris".into(), "boy/viewer/tetris".into())
		);
		assert_eq!(
			paths(parse(&["--prefix", ""])),
			("game/tetris".into(), "viewer/tetris".into())
		);
		assert_eq!(
			paths(parse(&["--prefix-game", "", "--prefix-viewer", ""])),
			("tetris".into(), "tetris".into())
		);
		assert!(parse(&["--prefix", "/boy"]).paths("tetris").is_err());
	}

	/// The element discovers a game one segment below the prefix, so a name is one segment.
	#[test]
	fn names_are_one_segment() {
		check_name("tetris").unwrap();
		for name in ["", "a/b", "a\\b"] {
			check_name(name).expect_err(name);
		}
	}

	/// The spelling the demo used to pass. It still parses, so the process can name
	/// `--connect` rather than leave the parser reporting an unexpected argument, but it
	/// configures nothing and must stop the run.
	#[test]
	fn the_released_connect_spelling_is_refused() {
		let config = Config::parse_from(&[
			std::ffi::OsStr::new("--client-connect"),
			std::ffi::OsStr::new("http://localhost:4443"),
			std::ffi::OsStr::new("--rom"),
			std::ffi::OsStr::new("rom/big2small.gb"),
		])
		.expect("the released spelling still parses");
		assert_eq!(config.client.target.url, None);

		let err = config.check_deprecated().expect_err("must refuse").to_string();
		assert!(
			err.contains("--client-connect / MOQ_CLIENT_CONNECT -> --connect / MOQ_CONNECT"),
			"{err}"
		);
	}
}
