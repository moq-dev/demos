use std::collections::HashMap;
use std::time::Duration;

use demos_lease::{self as core, LeaseCommand as Command, MotionUpdate};
use kio::clock::Instant;

use crate::{Departure, Viewer};

/// Identify motion by its sanitized values alone. Sequence and echo timestamps change
/// on every heartbeat and must never count as activity.
#[derive(Debug, PartialEq)]
pub enum LeaseCommand<Id> {
	Motion(Id),
	Estop,
	ResetEstop,
	Respawn,
}

/// What [`ExclusiveLease::accept`] did. The fields are independent: a command can end a lapsed
/// lease, claim the free one, both or neither.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptResult {
	/// The previous lease had lapsed and was handed back, clearing its stop. Release the agent
	/// before applying the command, exactly as when [`ExclusiveLease::expire`] returns true.
	pub expired: bool,
	/// The command took effect and should be forwarded to the agent.
	pub applied: bool,
}

// Pass exact u128 nanoseconds matching boy_core; Duration::MAX.as_nanos() fits in u128.
fn time(duration: Duration) -> u128 {
	duration.as_nanos()
}

/// One agent's arbitration state. Call [`Self::expire`] on simulation ticks even
/// without input, and [`Self::release`] on explicit release. Pass follower departures to [`Self::left`].
pub struct ExclusiveLease<Id> {
	lease: core::ExclusiveLease,
	// The core sees only equality. Keep the actual values here so Id needs
	// neither Clone nor Hash and publishers sharing a path remain distinct.
	pilot: Option<Viewer>,
	motion: Option<Id>,
	parked: HashMap<Viewer, (core::Parked, Option<Id>)>,
}

impl<Id> Default for ExclusiveLease<Id> {
	fn default() -> Self {
		Self::new(Duration::from_secs(1), Duration::from_secs(30))
	}
}

impl<Id> ExclusiveLease<Id> {
	pub fn new(watchdog: Duration, idle: Duration) -> Self {
		Self {
			lease: core::new(time(watchdog), time(idle)),
			pilot: None,
			motion: None,
			parked: HashMap::new(),
		}
	}

	pub fn pilot(&self) -> Option<&Viewer> {
		debug_assert_eq!(core::pilot(self.lease), self.pilot.is_some());
		self.pilot.as_ref()
	}

	pub fn estopped(&self) -> bool {
		core::estopped(self.lease)
	}

	fn handback(&mut self, expiry: core::Expiry) {
		if expiry.expired {
			let motion = self.motion.take();
			if let (Some(viewer), Some(park)) = (self.pilot.take(), expiry.park) {
				self.parked.insert(viewer, (park, motion));
			}
		}
	}

	/// Returns true on handback. Dropping the holder clears its emergency stop.
	pub fn expire(&mut self, now: Instant) -> bool {
		let expiry = core::expire(&mut self.lease, time(now - Instant::ZERO));
		self.handback(expiry);
		expiry.expired
	}

	/// Another publisher taking the path cannot use that takeover as a release.
	pub fn left(&mut self, viewer: &Viewer, reason: Departure) -> bool {
		self.parked.remove(viewer);
		let owner = self.pilot() == Some(viewer);
		let ended = core::left(&mut self.lease, owner, reason == Departure::Replaced);
		if ended {
			self.pilot = None;
			self.motion = None;
		}
		ended
	}

	/// Stale departures and releases by a different publisher have no effect.
	pub fn release(&mut self, viewer: &Viewer) -> bool {
		self.left(viewer, Departure::Disconnected)
	}
}

impl<Id: PartialEq> ExclusiveLease<Id> {
	/// Accept a command or heartbeat only from the owner, claiming a free lease. This expires
	/// a lapsed lease first, so handle [`AcceptResult::expired`] even if the command is refused.
	///
	/// Motion while stopped is a heartbeat but not activity: it keeps the watchdog fed, is
	/// never applied, and leaves the idle deadline alone.
	pub fn accept(&mut self, viewer: &Viewer, command: LeaseCommand<Id>, now: Instant) -> AcceptResult {
		let owner = self.pilot() == Some(viewer);
		let (parked, previous) = if owner {
			(None, self.motion.as_ref())
		} else {
			self.parked
				.get(viewer)
				.map_or((None, None), |(p, id)| (Some(*p), id.as_ref()))
		};
		let (command, motion) = match command {
			LeaseCommand::Motion(id) => (Command::Motion, Some(id)),
			LeaseCommand::Estop => (Command::Estop, None),
			LeaseCommand::ResetEstop => (Command::ResetEstop, None),
			LeaseCommand::Respawn => (Command::Respawn, None),
		};
		let result = core::accept(
			&mut self.lease,
			owner,
			parked,
			command,
			previous == motion.as_ref(),
			time(now - Instant::ZERO),
		);
		if result.expiry.expired && owner && result.applied {
			// The expiring pilot immediately reclaimed with a fresh command; skip parking only to unpark.
			self.motion = None;
			debug_assert!(!self.parked.contains_key(viewer));
		} else {
			self.handback(result.expiry);
			if result.applied && self.pilot.is_none() {
				self.parked.remove(viewer);
				self.pilot = Some(viewer.clone());
			}
		}
		match result.motion {
			MotionUpdate::Keep => {}
			MotionUpdate::Store => self.motion = motion,
			MotionUpdate::Clear => self.motion = None,
		}
		AcceptResult {
			expired: result.expiry.expired,
			applied: result.applied,
		}
	}
}
