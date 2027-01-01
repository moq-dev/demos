use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use gpu_bridge::{Device, Hardware};
use moq_demos_common::cli;
use moq_fleet_worker::{video, worker};

#[derive(usage_rs::Cli, Clone)]
#[usage(unknown_flags = "error", args_override_self = false)]
#[usage(name = "moq-fleet-worker")]
#[usage(completion, settings)]
struct Config {
	/// The simulator's NDJSON socket. Defaults to fleet-sim/sim.sock in $XDG_RUNTIME_DIR or /tmp.
	#[usage(long, env = "FLEET_SIM_SOCKET")]
	sim_socket: Option<PathBuf>,
	/// The GPU bridge's socket. Defaults to fleet-sim/bridge.sock in $XDG_RUNTIME_DIR or /tmp.
	#[usage(long, env = "FLEET_BRIDGE_SOCKET")]
	bridge_socket: Option<PathBuf>,
	/// Binary scans. Defaults to sensor.sock beside the simulator socket.
	#[usage(long, env = "FLEET_SENSOR_SOCKET")]
	sensor_socket: Option<PathBuf>,
	/// The bridge's encoder: nvenc or vulkan.
	#[usage(long, env = "FLEET_ENCODER", default = "nvenc")]
	encoder: String,
	/// deviceUUID of the GPU the simulator renders on, from vulkaninfo.
	#[usage(long, env = "FLEET_DEVICE_UUID")]
	device_uuid: String,
	/// driverUUID of the same GPU, from vulkaninfo.
	#[usage(long, env = "FLEET_DRIVER_UUID")]
	driver_uuid: String,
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

fn uuid(text: &str) -> Result<[u8; 16]> {
	let mut uuid = [0; 16];
	hex::decode_to_slice(text.replace('-', ""), &mut uuid).with_context(|| format!("invalid UUID {text:?}"))?;
	Ok(uuid)
}

async fn run(config: Config) -> Result<()> {
	let url = config.client.target.url.clone().context("--connect is required")?;
	let hardware = match config.encoder.as_str() {
		"nvenc" => Hardware::NvidiaNvenc,
		"vulkan" => Hardware::AmdRadv,
		other => bail!("unknown --encoder {other:?}: expected nvenc or vulkan"),
	};
	let device = Device {
		device_uuid: uuid(&config.device_uuid)?,
		driver_uuid: uuid(&config.driver_uuid)?,
		render_node: None,
	};
	let catalog = video::probe(hardware, device).await?;

	let client = config.client.init(config.quic)?;
	let publish = moq_tokio::origin::spawn();
	let incoming = moq_tokio::origin::spawn();
	let viewers = incoming.consume();
	let connection = client
		.with_publisher(&publish)
		.with_subscriber(incoming)
		.connect(url)
		.await?;
	let sim_socket = socket(config.sim_socket, "sim.sock");
	let options = worker::Options {
		sensor_socket: config
			.sensor_socket
			.unwrap_or_else(|| sim_socket.with_file_name("sensor.sock")),
		sim_socket,
		bridge_socket: socket(config.bridge_socket, "bridge.sock"),
		catalog,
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
