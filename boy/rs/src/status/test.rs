use super::*;
use serde_json::json;

fn status() -> Status {
	Status {
		buttons: vec![],
		inputs: BTreeMap::new(),
		controllers: 0,
		slots: BTreeMap::new(),
		reset: None,
		latency: BTreeMap::new(),
		echoes: BTreeMap::new(),
		stats: StatsReport {
			video_secs: 0,
			audio_secs: 0,
			emulation_secs: 0,
			wall_secs: 0,
		},
		location: None,
	}
}

fn publisher() -> StatusPublisher {
	let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
	StatusPublisher::new(&mut broadcast, moq_net::Identity::random()).unwrap()
}

fn latest(publisher: &StatusPublisher) -> moq_json::Timed<serde_json::Value> {
	let mut consumer = moq_json::snapshot::Consumer::new(publisher.track.consume(), Default::default());
	let std::task::Poll::Ready(Ok(Some(value))) = consumer.poll_latest(&kio::Waiter::noop()) else {
		panic!("expected a readable status snapshot");
	};
	value
}

#[test]
fn same_tick_updates_roll_over_and_keep_the_latest_value() {
	let mut publisher = publisher();
	let mut status = status();
	// The opening snapshot counts toward the 256-frame limit.
	for value in 0..256 {
		status.stats.wall_secs = value;
		publisher.publish_at(&status, 100);
		assert_eq!(publisher.last_tick, Some(100 + value));
	}
	assert_eq!(publisher.track.largest().unwrap().group, 100);
	status.stats.wall_secs = 256;
	publisher.publish_at(&status, 100);
	assert_eq!(publisher.track.largest().unwrap().group, 356);
	let value = latest(&publisher);
	assert_eq!(value.at, moq_net::Timestamp::from_millis(356).unwrap());
	assert_eq!(value.value, serde_json::to_value(status).unwrap());
}

#[test]
fn unchanged_and_rejected_updates_do_not_advance_the_tick_floor() {
	let mut publisher = publisher();
	let mut status = status();
	publisher.publish_at(&status, 100);
	publisher.publish_at(&status, 200);
	assert_eq!(publisher.last_tick, Some(100));
	status.controllers = 2;
	publisher.publish_at(&status, u64::MAX);
	assert_eq!(publisher.last_tick, Some(100));
	publisher.publish_at(&status, 100);
	assert_eq!(publisher.last_tick, Some(101));
}

#[test]
fn refresh_and_update_use_distinct_ticks() {
	let mut publisher = publisher();
	let mut status = status();
	// Make each delta nearly as large as the snapshot, then join above the 8:1 threshold.
	for value in 0..=10 {
		status.location = Some(value.to_string().repeat(1024));
		publisher.publish_at(&status, 100);
	}
	assert_eq!(publisher.track.largest().unwrap().group, 100);
	let _joiner = publisher.track.subscribe(None);
	status.location = Some("after-refresh".into());
	publisher.publish_at(&status, 100);

	assert_eq!(publisher.track.largest().unwrap().group, 111);
	let value = latest(&publisher);
	assert_eq!(value.at, moq_net::Timestamp::from_millis(112).unwrap());
	assert_eq!(value.value, serde_json::to_value(status).unwrap());
}

#[test]
fn a_new_publisher_starts_with_an_independent_floor() {
	let mut first = publisher();
	let mut status = status();
	first.publish_at(&status, 100);
	status.controllers = 2;
	first.publish_at(&status, 100);
	assert_eq!(first.last_tick, Some(101));

	let mut second = publisher();
	assert_eq!(second.last_tick, None);
	second.publish_at(&status, 100);
	assert_eq!(second.track.largest().unwrap().group, 100);
}

#[test]
fn inputs_serialize_as_an_object_even_after_release() {
	let mut status = Status {
		buttons: vec![Button::Up, Button::A],
		inputs: BTreeMap::from([("one".into(), vec![Button::Up, Button::A])]),
		controllers: 2,
		slots: BTreeMap::from([
			(0, BTreeMap::from([("one".into(), vec![Button::Up, Button::A])])),
			(1, BTreeMap::new()),
		]),
		latency: BTreeMap::from([("one".into(), vec![])]),
		..status()
	};
	let held = serde_json::to_value(&status).unwrap();
	assert_eq!(held["inputs"], json!({"one": ["up", "a"]}));
	assert_eq!(held["buttons"], json!(["up", "a"]));
	assert_eq!(held["controllers"], json!(2));
	assert_eq!(held["slots"], json!({"0": {"one": ["up", "a"]}, "1": {}}));
	assert_eq!(held.get("reset"), None);

	status.buttons.clear();
	status.inputs.clear();
	status.reset = Some(ResetVotes { votes: 1, needed: 2 });
	let released = serde_json::to_value(&status).unwrap();
	assert_eq!(released["inputs"], json!({}));
	assert_eq!(released["reset"], json!({"votes": 1, "needed": 2}));
	assert_eq!(released["latency"], json!({"one": []}));
}

#[test]
fn published_status_matches_the_web_consumer_fixture() {
	let wire: serde_json::Value = serde_json::from_str(include_str!("../../../wire.json")).unwrap();
	let mut status = status();
	status.buttons = vec![Button::Up, Button::A];
	status.inputs.insert("alice".into(), status.buttons.clone());
	status.controllers = 2;
	status.slots.insert(0, BTreeMap::from([("bob".into(), vec![])]));
	status.slots.insert(1, status.inputs.clone());
	status.reset = Some(ResetVotes { votes: 1, needed: 2 });
	let encode = Duration::from_millis(2);
	let elapsed = Duration::from_millis(100);
	let rendered = TimestampEntry {
		label: "rendered",
		ts: Duration::from_millis(60),
	};
	status
		.latency
		.insert("alice".into(), LatencyEntry::breakdown(encode, elapsed, vec![rendered]));
	status
		.latency
		.insert("bob".into(), LatencyEntry::breakdown(encode, elapsed, vec![]));
	status.location = Some("local".into());
	status.stats = StatsReport {
		video_secs: 1,
		audio_secs: 2,
		emulation_secs: 3,
		wall_secs: 4,
	};
	let mut publisher = publisher();
	publisher.publish_at(&status, 1);
	assert_eq!(latest(&publisher).value, wire["status"]);
}
