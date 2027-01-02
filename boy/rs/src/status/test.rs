use super::*;
use serde_json::json;
use std::time::Duration;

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
		player_slots: BTreeMap::new(),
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
fn idle_poll_refresh_answers_joiners_without_serializing_and_preserves_tick_floor() {
	let mut publisher = publisher();
	let mut status = status();
	for value in 0..=10 {
		status.location = Some(value.to_string().repeat(1024));
		publisher.publish_at(&status, 100);
	}
	assert_eq!(publisher.track.largest().unwrap().group, 100);
	let _joiner = publisher.track.subscribe(None);

	// Idle frames poll refresh without re-serializing status.
	publisher.poll_refresh();
	assert_eq!(publisher.track.largest().unwrap().group, 111);

	// The next dirty update advances strictly past the refresh group.
	status.location = Some("after-idle-refresh".into());
	publisher.publish_at(&status, 100);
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
	let rendered = boy_core::stages(vec![("rendered".into(), 60.0)]);
	status.latency.insert(
		"alice".into(),
		LatencyEntry::breakdown(encode.as_nanos(), elapsed.as_nanos(), rendered),
	);
	status.latency.insert(
		"bob".into(),
		LatencyEntry::breakdown(encode.as_nanos(), elapsed.as_nanos(), boy_core::stages(vec![])),
	);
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

#[test]
fn translation_preserves_both_tick_floors_and_overflow() {
	let floors = [None, Some(0), Some(19), Some(u64::MAX - 1), Some(u64::MAX)];
	for last in floors {
		for group in floors {
			for raw in [0, 19, 20, u64::MAX] {
				let expected = match last.max(group) {
					None => Some(raw),
					Some(p) => p.checked_add(1).map(|next| next.max(raw)),
				};
				assert_eq!(boy_core::tick(last, group, raw), expected);
			}
		}
	}
}

#[test]
fn latency_preserves_duration_rounding_and_invalid_first_occurrences() {
	for ms in [
		f64::NEG_INFINITY,
		-1.0,
		-0.0,
		0.000_000_5,
		0.000_001,
		0.999_999_5,
		1.000_001,
		60.01,
		1e20,
		f64::MAX,
		f64::INFINITY,
		f64::NAN,
	] {
		let stamps = boy_core::stages(vec![
			("rendered".into(), 500.0),
			("decoded".into(), ms),
			("decoded".into(), 1.0),
			("received".into(), 70.0),
		]);
		let decoded = Duration::try_from_secs_f64(ms / 1000.0).ok();
		assert_eq!(stamps.decoded, decoded.map(|d| d.as_nanos()), "{ms:?}");
		let elapsed = Duration::from_millis(100);
		let mut expected = vec![("encode", u32::MAX), ("received", 30)];
		let mut oldest = Duration::from_millis(70);
		if let Some(ts) = decoded {
			oldest = oldest.min(ts);
			expected.push(("decoded", elapsed.saturating_sub(ts).as_millis() as u32));
		}
		expected.push(("rendered", 0));
		expected.push(("input", (elapsed - oldest).as_millis() as u32));
		let entries = LatencyEntry::breakdown(Duration::MAX.as_nanos(), elapsed.as_nanos(), stamps);
		let actual: Vec<_> = entries.iter().map(|e| (e.label, e.ms)).collect();
		assert_eq!(actual, expected);
	}
}
