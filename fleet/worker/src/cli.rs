use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use moq_demos_common::cli;
use moq_fleet_worker::worker;

#[derive(usage_rs::Cli, Clone)]
#[usage(unknown_flags = "error", args_override_self = false)]
#[usage(name = "moq-fleet-worker")]
#[usage(completion, settings, unknown_env(prefix = "MOQ_"))]
struct Config {
	/// The simulator's NDJSON socket. Defaults to fleet-sim/sim.sock in $XDG_RUNTIME_DIR or /tmp.
	#[usage(long, env = "FLEET_SIM_SOCKET")]
	sim_socket: Option<PathBuf>,
	/// The GPU bridge's socket. Defaults to fleet-sim/bridge.sock in $XDG_RUNTIME_DIR or /tmp.
	#[usage(long, env = "FLEET_BRIDGE_SOCKET")]
	bridge_socket: Option<PathBuf>,
	/// Comma-separated cameras on every agent, each a bridge stream named {agent}/{camera}.
	#[usage(long, default = "front")]
	cameras: String,
	#[usage(flatten)]
	client: moq_tokio::connect::Peer,
	#[usage(flatten)]
	quic: moq_tokio::quic::Config,
	#[usage(flatten)]
	log: moq_tokio::Log,
}

fn socket(path: Option<PathBuf>, name: &str) -> PathBuf {
	path.unwrap_or_else(|| {
		let runtime = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into());
		PathBuf::from(runtime).join("fleet-sim").join(name)
	})
}

async fn run(config: Config) -> Result<()> {
	let url = config.client.target.url.clone().context("--connect is required")?;
	let client = config.client.init(config.quic)?;
	let publish = moq_tokio::origin::spawn();
	let incoming = moq_tokio::origin::spawn();
	let viewers = incoming.consume();
	let connection = client
		.with_publisher(&publish)
		.with_subscriber(incoming)
		.connect(url)
		.await?;
	let options = worker::Options {
		sim_socket: socket(config.sim_socket, "sim.sock"),
		bridge_socket: socket(config.bridge_socket, "bridge.sock"),
		cameras: config.cameras.split(',').map(str::to_owned).collect(),
		watchdog: Duration::from_secs(1),
		idle: Duration::from_secs(30),
	};
	tokio::select! {
		result = worker::run(options, &publish, &viewers) => result,
		result = connection.closed() => { result?; bail!("relay disconnected") },
	}
}

pub async fn main() -> Result<()> {
	let config = cli::parse(
		Config::spec(),
		Config::command(),
		Config::completion_request,
		Config::parse_from,
	);
	config.log.init()?;
	cli::check_deprecated(&config.client, &config.quic)?;
	tokio::select! {
		result = run(config) => result,
		result = tokio::signal::ctrl_c() => result.context("failed to listen for ctrl-c"),
	}
}
