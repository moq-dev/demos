//! Publishes the Fleet simulator's cameras and status over MoQ, and drives its agents.

#[cfg(target_os = "linux")]
mod cli;

#[cfg(target_os = "linux")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
	cli::main().await
}

#[cfg(not(target_os = "linux"))]
fn main() -> anyhow::Result<()> {
	anyhow::bail!("the GPU bridge, and so the fleet worker, needs Linux")
}
