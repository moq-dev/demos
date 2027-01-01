//! Bridges the Fleet simulator and GPU bridge sockets onto a MoQ relay.
//!
//! [`worker::run`] owns every decision in one loop: demand, admission, leases and status.
//! The other modules hold the pieces it drives, none of which read a clock or a socket
//! behind its back.
//!
//! Linux only, like the bridge.
#![cfg(target_os = "linux")]

pub mod admission;
pub mod bridge;
pub mod lidar;
mod sensors;
pub mod sim;
pub mod status;
pub mod teleop;
pub mod video;
pub mod worker;

/// A fixed seed keeps `just ci` repeatable. PROPTEST_CASES and PROPTEST_RNG_SEED widen it.
#[cfg(test)]
fn proptest_config() -> proptest::prelude::ProptestConfig {
	use proptest::{prelude::ProptestConfig, test_runner::RngSeed};
	ProptestConfig {
		failure_persistence: None,
		rng_seed: match ProptestConfig::default().rng_seed {
			RngSeed::Random => RngSeed::Fixed(1),
			chosen => chosen,
		},
		..ProptestConfig::default()
	}
}
