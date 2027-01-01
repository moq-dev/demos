use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use boy_core::{Buttons, Command, Queue};

use super::Button::*;
use super::*;

const VOTE_WINDOW: Duration = Duration::from_secs(30);

/// What a [`FakeCore`] was told, shared with the test.
#[derive(Default)]
struct Log {
	held: BTreeMap<u8, Vec<Button>>,
	resets: usize,
}

/// A console that only records its input.
struct FakeCore {
	controllers: u8,
	log: Arc<Mutex<Log>>,
}

impl Core for FakeCore {
	fn width(&self) -> u32 {
		16
	}
	fn height(&self) -> u32 {
		16
	}
	fn frame_duration(&self) -> Duration {
		Duration::from_millis(16)
	}
	fn audio_sample_rate(&self) -> u32 {
		48_000
	}
	fn controllers(&self) -> u8 {
		self.controllers
	}
	fn reset(&mut self) -> Result<()> {
		self.log.lock().unwrap().resets += 1;
		Ok(())
	}
	fn tick(&mut self) -> Result<()> {
		Ok(())
	}
	fn framebuffer(&mut self) -> Vec<u8> {
		Vec::new()
	}
	fn audio_samples(&mut self) -> Vec<i16> {
		Vec::new()
	}
	fn set_buttons(&mut self, controller: u8, held: Held) {
		let held = held.buttons();
		self.log.lock().unwrap().held.insert(controller, held);
	}
}

fn emulator(controllers: u8) -> (Emulator, Arc<Mutex<Log>>) {
	let log = Arc::new(Mutex::new(Log::default()));
	let core = FakeCore {
		controllers,
		log: log.clone(),
	};
	(Emulator::with_core(Box::new(core)), log)
}

impl Emulator {
	pub(crate) fn for_test(controllers: u8) -> Self {
		emulator(controllers).0
	}

	fn snapshot(&self) -> Status {
		Status::new(self, crate::stats::Stats::new().report(), None)
	}

	fn pressed_buttons(&self) -> BTreeSet<Button> {
		self.snapshot().buttons.into_iter().collect()
	}

	fn viewer_buttons(&self) -> BTreeMap<String, Vec<Button>> {
		self.snapshot().inputs
	}

	fn slots(&self) -> BTreeMap<u8, BTreeMap<String, Vec<Button>>> {
		self.snapshot().slots
	}
}

fn buttons(controller: u8, held: impl IntoIterator<Item = Button>) -> Command {
	Command::Buttons(Buttons {
		controller,
		mask: held.into_iter().collect::<Held>().0,
		timestamps: boy_core::stages(vec![]),
		echo: Some(boy_core::Echo { seq: 1, sent_ms: 17 }),
	})
}

fn left() -> Command {
	Command::Left
}

fn vote() -> Command {
	Command::Reset
}

fn frame<const N: usize>(emu: &mut Emulator, now: Instant, status: &mut Status, changes: [(&str, Command); N]) -> bool {
	let mut queue = Queue::new();
	queue.resume();
	for (id, command) in changes {
		queue.record(id.into(), command);
	}
	emu.apply(queue.take(), now, Duration::ZERO, Duration::ZERO, status)
		.unwrap()
}

fn send(emu: &mut Emulator, id: &str, change: Command) {
	let mut status = Status::new(emu, crate::stats::Stats::new().report(), None);
	frame(emu, Instant::now(), &mut status, [(id, change)]);
}

#[test]
fn overlapping_inputs_follow_their_viewers() {
	let (mut emu, log) = emulator(1);
	send(&mut emu, "two", buttons(0, [B, A, Up]));
	send(&mut emu, "one", buttons(0, [Start, A]));
	assert_eq!(
		emu.viewer_buttons(),
		BTreeMap::from([("one".into(), vec![A, Start]), ("two".into(), vec![Up, A, B])])
	);
	assert_eq!(emu.pressed_buttons().into_iter().collect::<Vec<_>>(), [Up, A, B, Start]);
	assert_eq!(log.lock().unwrap().held[&0], [Up, A, B, Start]);

	send(&mut emu, "two", buttons(0, []));
	assert_eq!(emu.viewer_buttons(), BTreeMap::from([("one".into(), vec![A, Start])]));
	assert_eq!(emu.pressed_buttons(), [A, Start].into());
	send(&mut emu, "one", left());
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());

	send(&mut emu, "one", buttons(0, [Down]));
	emu.reset().unwrap();
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());
}

#[test]
fn each_controller_is_its_own_union() {
	let (mut emu, log) = emulator(3);
	send(&mut emu, "one", buttons(0, [Left, A]));
	send(&mut emu, "two", buttons(1, [Right]));
	send(&mut emu, "three", buttons(1, [Right, B]));
	assert_eq!(
		log.lock().unwrap().held,
		BTreeMap::from([(0, vec![Left, A]), (1, vec![Right, B]), (2, vec![])])
	);
	assert_eq!(
		emu.slots(),
		BTreeMap::from([
			(0, BTreeMap::from([("one".into(), vec![Left, A])])),
			(
				1,
				BTreeMap::from([("three".into(), vec![Right, B]), ("two".into(), vec![Right])])
			),
			(2, BTreeMap::new()),
		])
	);
	// Viewers that predate controllers read these, which span all of them.
	assert_eq!(emu.pressed_buttons(), [Left, Right, A, B].into());
	assert_eq!(emu.viewer_buttons()["three"], [Right, B]);

	// One of two holders letting go changes nothing, and stays listed as an idle player.
	send(&mut emu, "two", buttons(1, []));
	assert_eq!(log.lock().unwrap().held[&1], [Right, B]);
	assert_eq!(emu.slots()[&1]["two"], []);
	assert!(!emu.viewer_buttons().contains_key("two"));

	// Switching controllers takes the held buttons along.
	send(&mut emu, "three", buttons(2, [B]));
	assert_eq!(
		log.lock().unwrap().held,
		BTreeMap::from([(0, vec![Left, A]), (1, vec![]), (2, vec![B])])
	);

	send(&mut emu, "three", left());
	assert!(log.lock().unwrap().held[&2].is_empty());
	assert!(emu.slots()[&2].is_empty());

	// A controller that isn't plugged in releases what the viewer held.
	send(&mut emu, "one", buttons(3, [Up]));
	assert!(log.lock().unwrap().held.values().all(Vec::is_empty));
	assert_eq!(emu.slots().len(), 3);
}

#[test]
fn invalid_controllers_and_departures_evict_latency_and_votes() {
	let (mut emu, _) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	frame(
		&mut emu,
		now,
		&mut status,
		[("a", buttons(0, [A])), ("b", buttons(1, [])), ("c", buttons(255, []))],
	);
	let wire: serde_json::Value = serde_json::from_str(include_str!("../../../wire.json")).unwrap();
	assert_eq!(serde_json::to_value(&status).unwrap()["echoes"]["a"], wire["echo"]);
	assert_eq!(status.latency.keys().collect::<Vec<_>>(), ["a", "b"]);
	assert!(!frame(&mut emu, now, &mut status, [("a", vote())]));
	assert!(status.reset.is_some());
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("a", buttons(2, [])), ("b", left())]
	));
	assert!(status.latency.is_empty());
	assert!(status.echoes.is_empty());
	assert!(status.buttons.is_empty());
	assert!(status.reset.is_none());
}

#[test]
fn cooldown_survives_identity_churn_departures_and_parking() {
	for controllers in [1, 2] {
		let (mut emu, log) = emulator(controllers);
		let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
		let now = Instant::now();
		if controllers == 1 {
			frame(&mut emu, now, &mut status, [("player", buttons(0, [A]))]);
		}
		assert!(frame(&mut emu, now, &mut status, [("first", vote())]));
		emu.park();
		for i in 1..1000 {
			let id = i.to_string();
			assert!(!frame(
				&mut emu,
				now.saturating_add(Duration::from_millis(i)),
				&mut status,
				[(&id, vote())]
			));
			assert!(status.reset.is_none());
		}
		let later = now.saturating_add(VOTE_WINDOW);
		assert!(!frame(&mut emu, later, &mut status, []));
		assert!(frame(&mut emu, later, &mut status, [("second", vote())]));
		assert_eq!(log.lock().unwrap().resets, 2);
	}
}

#[test]
fn reset_can_be_the_first_command_and_repeats_do_not_extend_the_window() {
	let (mut emu, log) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("idle", vote()), ("one", buttons(0, [A])), ("two", buttons(1, []))]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 1, needed: 3 }));
	assert!(!frame(
		&mut emu,
		now.saturating_add(Duration::from_secs(29)),
		&mut status,
		[("idle", vote())]
	));
	let later = now.saturating_add(VOTE_WINDOW);
	assert!(!frame(&mut emu, later, &mut status, []));
	assert_eq!(status.reset, None);
	assert!(!frame(
		&mut emu,
		later,
		&mut status,
		[("one", vote()), ("idle", vote())]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 2, needed: 3 }));
	assert!(frame(&mut emu, later, &mut status, [("two", vote())]));
	assert_eq!(status.reset, None);
	assert!(status.buttons.is_empty());
	assert!(status.slots[&0].contains_key("one"));
	assert_eq!(log.lock().unwrap().resets, 1);
}

#[test]
fn a_departure_can_settle_a_vote_but_a_park_discards_it() {
	let (mut emu, _) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	for park in [true, false] {
		frame(
			&mut emu,
			now,
			&mut status,
			[("one", buttons(0, [A])), ("two", buttons(1, []))],
		);
		assert!(!frame(&mut emu, now, &mut status, [("one", vote())]));
		if park {
			emu.park();
			assert!(emu.pressed_buttons().is_empty());
		}
		assert_eq!(frame(&mut emu, now, &mut status, [("two", left())]), !park);
	}
}

#[test]
fn the_extension_picks_the_console() {
	let dir = std::env::temp_dir().join(format!("moq-boy-{}", std::process::id()));
	std::fs::create_dir_all(&dir).unwrap();
	let write = |name: &str, rom: &[u8]| {
		let path = dir.join(name);
		std::fs::write(&path, rom).unwrap();
		path
	};

	let blank = vec![0; 32 * 1024];
	for name in ["game.gb", "game.GBC", "game"] {
		let path = write(name, &blank);
		let emu = Emulator::new(&path, None).unwrap();
		assert_eq!((emu.core().width(), emu.core().controllers()), (160, 1));
		assert!(Emulator::new(&path, Some(1)).is_ok());
		assert!(Emulator::new(&path, Some(2)).is_err());
	}

	let mut nes = b"NES\x1a\x01\x01".to_vec();
	nes.resize(16 + 24 * 1024, 0);
	let emu = Emulator::new(&write("game.NES", &nes), None).unwrap();
	assert_eq!((emu.core().width(), emu.core().controllers()), (256, 2));

	std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_button_mask_round_trips_in_wire_order() {
	for mask in 0..=u8::MAX {
		let buttons: Vec<_> = [Up, Down, Left, Right, A, B, Start, Select]
			.into_iter()
			.enumerate()
			.filter_map(|(i, b)| (mask & (1 << i) != 0).then_some(b))
			.collect();
		assert_eq!(Held(mask).buttons(), buttons);
		assert_eq!(buttons.iter().chain(&buttons).copied().collect::<Held>().0, mask);
	}
}

#[test]
fn takeover_invalid_controller_and_vote_settle_against_the_whole_frame() {
	let (mut emu, log) = emulator(4);
	let mut status = emu.snapshot();
	let now = Instant::now();
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("a", vote()), ("z", buttons(3, [A])), ("a", buttons(2, [B])),]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 1, needed: 2 }));
	// Replacement drops the old vote. The last button state wins even if invalid.
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[
			("a", left()),
			("a", buttons(1, [Up])),
			("z", vote()),
			("z", buttons(0, [Right])),
			("z", buttons(4, [B])),
		]
	));
	assert_eq!(status.reset, None);
	assert_eq!(status.buttons, [Up]);
	assert_eq!(status.latency.keys().collect::<Vec<_>>(), ["a"]);
	assert_eq!(status.echoes.keys().collect::<Vec<_>>(), ["a"]);
	assert_eq!(log.lock().unwrap().held[&1], [Up]);
	assert!(frame(&mut emu, now, &mut status, [("a", vote())]));
	emu.park();
	status.update_buttons(&emu);
	assert!(status.latency.is_empty() && status.echoes.is_empty());
	assert!(status.slots.values().all(BTreeMap::is_empty));
	let before = now.saturating_add(VOTE_WINDOW - Duration::from_nanos(1));
	assert!(!frame(&mut emu, before, &mut status, [("b", vote())]));
	assert!(frame(
		&mut emu,
		now.saturating_add(VOTE_WINDOW),
		&mut status,
		[("b", vote())]
	));
}
