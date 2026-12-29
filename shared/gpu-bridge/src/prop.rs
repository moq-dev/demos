//! Shared settings for this crate's property tests.

use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};

/// A fixed seed and `cases` runs, so CI is deterministic. Stress with `PROPTEST_CASES` and `PROPTEST_RNG_SEED`.
pub(crate) fn config(cases: u32) -> Config {
	let mut config = Config {
		failure_persistence: None,
		..Config::default()
	};
	if std::env::var_os("PROPTEST_CASES").is_none() {
		// Miri is hundreds of times slower.
		config.cases = if cfg!(miri) { cases.min(4) } else { cases };
	}
	if config.rng_seed == RngSeed::Random {
		config.rng_seed = RngSeed::Fixed(1);
	}
	config
}

/// A short name of any characters, including NUL.
pub(crate) fn name() -> impl Strategy<Value = String> {
	prop::collection::vec(prop_oneof![4 => any::<char>(), 1 => Just('\0'), 4 => Just('a')], 0..8)
		.prop_map(String::from_iter)
}
