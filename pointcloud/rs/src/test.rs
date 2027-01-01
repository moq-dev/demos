use super::*;

fn parse(args: &[&str]) -> Config {
	Config::parse_from(&args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>()).expect("should parse")
}

/// The flags the `justfile` passes, and the defaults the browser viewer assumes.
#[test]
fn matches_the_recipe() {
	let config = parse(&["--connect", "http://localhost:4443"]);
	cli::check_deprecated(&config.client, &config.quic).expect("the recipe uses current spellings");
	let url = config
		.client
		.target
		.url
		.expect("the connect URL should reach the dial config");
	assert_eq!((url.host_str(), url.port()), (Some("localhost"), Some(4443)));
	assert_eq!(config.broadcast, "pointcloud/warehouse");
	assert_eq!(config.hz.get(), 10);
}

/// Every tile at once, coarse, is what the front page shows a visitor on Wi-Fi.
#[test]
fn the_default_overview_stays_under_ten_megabits() {
	let config = parse(&[]);
	let frame = wire::HEADER_LEN + config.coarse_points.get() as usize * wire::RECORD_LEN;
	let bits = grid::TILES * frame * 8 * usize::from(config.hz.get());
	assert!(bits < 10_000_000, "{bits} bits per second");
}

#[test]
fn a_zero_rate_or_budget_is_refused() {
	for flag in ["--hz", "--coarse-points", "--fine-points"] {
		assert!(
			Config::parse_from(&[flag, "0"].map(std::ffi::OsStr::new)).is_err(),
			"{flag}"
		);
	}
}
