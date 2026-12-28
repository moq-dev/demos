use std::sync::{Arc, Mutex};

use super::Button::*;
use super::*;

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
	fn set_buttons(&mut self, controller: u8, held: &BTreeSet<Button>) {
		let held = held.iter().copied().collect();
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

#[test]
fn overlapping_inputs_follow_their_viewers() {
	let (mut emu, log) = emulator(1);
	emu.set_buttons("two", 0, [B, A, Up].into());
	emu.set_buttons("one", 0, [Start, A].into());
	assert_eq!(
		emu.viewer_buttons(),
		BTreeMap::from([("one".into(), vec![A, Start]), ("two".into(), vec![Up, A, B])])
	);
	assert_eq!(emu.pressed_buttons().into_iter().collect::<Vec<_>>(), [Up, A, B, Start]);
	assert_eq!(log.lock().unwrap().held[&0], [Up, A, B, Start]);

	emu.set_buttons("two", 0, Default::default());
	assert_eq!(emu.viewer_buttons(), BTreeMap::from([("one".into(), vec![A, Start])]));
	assert_eq!(emu.pressed_buttons(), [A, Start].into());
	emu.viewer_left("one");
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());

	emu.set_buttons("one", 0, [Down].into());
	emu.reset().unwrap();
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());
}

#[test]
fn each_controller_is_its_own_union() {
	let (mut emu, log) = emulator(3);
	emu.set_buttons("one", 0, [Left, A].into());
	emu.set_buttons("two", 1, [Right].into());
	emu.set_buttons("three", 1, [Right, B].into());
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
	emu.set_buttons("two", 1, Default::default());
	assert_eq!(log.lock().unwrap().held[&1], [Right, B]);
	assert_eq!(emu.slots()[&1]["two"], []);
	assert!(!emu.viewer_buttons().contains_key("two"));

	// Switching controllers takes the held buttons along.
	emu.set_buttons("three", 2, [B].into());
	assert_eq!(
		log.lock().unwrap().held,
		BTreeMap::from([(0, vec![Left, A]), (1, vec![]), (2, vec![B])])
	);

	emu.viewer_left("three");
	assert!(log.lock().unwrap().held[&2].is_empty());
	assert!(emu.slots()[&2].is_empty());

	// A controller that isn't plugged in releases what the viewer held.
	emu.set_buttons("one", 3, [Up].into());
	assert!(log.lock().unwrap().held.values().all(Vec::is_empty));
	assert_eq!(emu.slots().len(), 3);
}

#[test]
fn a_shared_controller_resets_for_anyone() {
	let (mut emu, log) = emulator(1);
	let now = Instant::now();
	for viewer in ["one", "two", "three"] {
		emu.set_buttons(viewer, 0, [A].into());
	}
	assert!(emu.vote_reset("stranger".into(), now).unwrap());
	assert_eq!(log.lock().unwrap().resets, 1);
	assert_eq!(emu.reset_votes(), None);
}

#[test]
fn a_multiplayer_reset_takes_a_majority() {
	let (mut emu, log) = emulator(2);
	let now = Instant::now();
	let votes = |votes, needed| Some(ResetVotes { votes, needed });

	// Alone, there is nobody to ask, even before pressing any other button.
	assert!(emu.vote_reset("one".into(), now).unwrap());
	assert_eq!(emu.reset_votes(), None);

	emu.set_buttons("one", 0, [A].into());
	emu.set_buttons("two", 1, Default::default());
	// A stranger counts as a player, and asking repeatedly is still one vote.
	for _ in 0..3 {
		assert!(!emu.vote_reset("stranger".into(), now).unwrap());
	}
	assert_eq!(emu.reset_votes(), votes(1, 2));
	assert_eq!(log.lock().unwrap().resets, 1);
	assert_eq!(emu.viewer_buttons().len(), 1);

	assert!(emu.vote_reset("two".into(), now).unwrap());
	assert_eq!(log.lock().unwrap().resets, 2);
	assert_eq!(emu.reset_votes(), None);
	// Players keep their controllers, so the next vote counts them.
	assert!(emu.viewer_buttons().is_empty());
	assert!(emu.slots()[&0].contains_key("one"));
	assert!(!emu.vote_reset("one".into(), now).unwrap());

	// A vote expires.
	assert!(!emu.settle_votes(now.saturating_add(VOTE_WINDOW)).unwrap());
	assert_eq!(emu.reset_votes(), None);

	// A voter takes the vote along, and a player leaving can settle one.
	assert!(!emu.vote_reset("one".into(), now).unwrap());
	emu.viewer_left("one");
	assert!(!emu.settle_votes(now).unwrap());
	assert_eq!(emu.reset_votes(), None);
	assert_eq!(log.lock().unwrap().resets, 2);
	emu.set_buttons("one", 0, Default::default());
	assert!(!emu.vote_reset("one".into(), now).unwrap());
	emu.viewer_left("two");
	assert!(emu.settle_votes(now).unwrap());
	assert_eq!(log.lock().unwrap().resets, 3);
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
