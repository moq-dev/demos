use std::collections::HashMap;
use std::time::Duration;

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

/// What an idle viewer was still sending, none of which may reclaim the lease.
struct Parked<Id> {
	command: LeaseCommand<Id>,
	/// The newest motion ignored during an emergency stop.
	ignored: Option<Id>,
}

impl<Id: PartialEq> Parked<Id> {
	fn contains(&self, command: &LeaseCommand<Id>) -> bool {
		&self.command == command || matches!(command, LeaseCommand::Motion(id) if self.ignored.as_ref() == Some(id))
	}
}

struct Holder<Id> {
	viewer: Viewer,
	sending: Parked<Id>,
	heartbeat: Instant,
	changed: Instant,
	estopped: bool,
	replaced: bool,
}

/// One agent's arbitration state. Call [`Self::expire`] on simulation ticks even
/// without input, and [`Self::release`] on explicit release. Pass follower departures to [`Self::left`].
pub struct ExclusiveLease<Id> {
	watchdog: Duration,
	idle: Duration,
	holder: Option<Holder<Id>>,
	// At most one entry per still-followed viewer. A different pilot taking and
	// releasing the lease must not let unattended heartbeats reclaim it.
	parked: HashMap<Viewer, Parked<Id>>,
}

impl<Id> Default for ExclusiveLease<Id> {
	fn default() -> Self {
		Self::new(Duration::from_secs(1), Duration::from_secs(30))
	}
}

impl<Id> ExclusiveLease<Id> {
	pub fn new(watchdog: Duration, idle: Duration) -> Self {
		Self {
			watchdog,
			idle,
			holder: None,
			parked: HashMap::new(),
		}
	}

	pub fn pilot(&self) -> Option<&Viewer> {
		self.holder.as_ref().map(|h| &h.viewer)
	}

	pub fn estopped(&self) -> bool {
		self.holder.as_ref().is_some_and(|h| h.estopped)
	}

	/// Returns true on handback. Dropping the holder clears its emergency stop.
	pub fn expire(&mut self, now: Instant) -> bool {
		let Some(holder) = &self.holder else { return false };
		if now.saturating_duration_since(holder.changed) >= self.idle {
			let holder = self.holder.take().unwrap();
			if !holder.replaced {
				self.parked.insert(holder.viewer, holder.sending);
			}
		} else if now.saturating_duration_since(holder.heartbeat) >= self.watchdog {
			self.holder = None;
		} else {
			return false;
		}
		true
	}

	/// Another publisher taking the path cannot use that takeover as a release.
	pub fn left(&mut self, viewer: &Viewer, reason: Departure) -> bool {
		if reason == Departure::Disconnected {
			return self.release(viewer);
		}
		self.parked.remove(viewer);
		if let Some(holder) = &mut self.holder
			&& &holder.viewer == viewer
		{
			holder.replaced = true;
		}
		false
	}

	/// Stale departures and releases by a different publisher have no effect.
	pub fn release(&mut self, viewer: &Viewer) -> bool {
		self.parked.remove(viewer);
		if self.pilot() != Some(viewer) {
			return false;
		}
		self.holder = None;
		true
	}
}

impl<Id: PartialEq> ExclusiveLease<Id> {
	/// Accept a command or heartbeat only from the owner, claiming a free lease. This expires
	/// a lapsed lease first, so handle [`AcceptResult::expired`] even if the command is refused.
	///
	/// Motion while stopped is a heartbeat but not activity: it keeps the watchdog fed, is
	/// never applied, and leaves the idle deadline alone.
	pub fn accept(&mut self, viewer: &Viewer, command: LeaseCommand<Id>, now: Instant) -> AcceptResult {
		let expired = self.expire(now);
		let applied = self.apply(viewer, command, now);
		AcceptResult { expired, applied }
	}

	fn apply(&mut self, viewer: &Viewer, command: LeaseCommand<Id>, now: Instant) -> bool {
		if let Some(holder) = &mut self.holder {
			if &holder.viewer != viewer {
				return false;
			}
			holder.heartbeat = now;
			holder.replaced = false;
			let command = match command {
				LeaseCommand::Motion(id) if holder.estopped => {
					holder.sending.ignored = Some(id);
					return false;
				}
				command => command,
			};
			holder.estopped = matches!(command, LeaseCommand::Estop);
			if !holder.estopped {
				holder.sending.ignored = None;
			}
			if holder.sending.command != command {
				holder.changed = now;
				holder.sending.command = command;
			}
		} else {
			if self.parked.get(viewer).is_some_and(|parked| parked.contains(&command)) {
				return false;
			}
			self.parked.remove(viewer);
			self.holder = Some(Holder {
				viewer: viewer.clone(),
				replaced: false,
				estopped: matches!(command, LeaseCommand::Estop),
				sending: Parked { command, ignored: None },
				heartbeat: now,
				changed: now,
			});
		}
		true
	}
}
