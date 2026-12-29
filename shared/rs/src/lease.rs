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

struct Holder<Id> {
	viewer: Viewer,
	command: LeaseCommand<Id>,
	heartbeat: Instant,
	changed: Instant,
	estopped: bool,
}

/// One agent's arbitration state. Call [`Self::expire`] on simulation ticks even
/// without input, and [`Self::release`] on explicit release. Pass follower departures to [`Self::left`].
pub struct ExclusiveLease<Id> {
	watchdog: Duration,
	idle: Duration,
	holder: Option<Holder<Id>>,
	// A held control must not immediately reclaim an idle lease on its next heartbeat.
	parked: Option<(Viewer, LeaseCommand<Id>)>,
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
			parked: None,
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
			self.parked = Some((holder.viewer, holder.command));
		} else if now.saturating_duration_since(holder.heartbeat) >= self.watchdog {
			self.holder = None;
		} else {
			return false;
		}
		true
	}

	/// Another publisher taking the path cannot use that takeover as a release.
	pub fn left(&mut self, viewer: &Viewer, reason: Departure) -> bool {
		reason == Departure::Disconnected && self.release(viewer)
	}

	/// Stale departures and releases by a different publisher have no effect.
	pub fn release(&mut self, viewer: &Viewer) -> bool {
		if self.parked.as_ref().is_some_and(|(old, _)| old == viewer) {
			self.parked = None;
		}
		if self.pilot() != Some(viewer) {
			return false;
		}
		self.holder = None;
		true
	}
}

impl<Id: PartialEq> ExclusiveLease<Id> {
	/// Accept a command or heartbeat only from the owner, claiming a free lease.
	/// Motion while stopped only refreshes the watchdog. Return true only for commands to apply.
	#[must_use]
	pub fn accept(&mut self, viewer: &Viewer, command: LeaseCommand<Id>, now: Instant) -> bool {
		self.expire(now);
		if let Some(holder) = &mut self.holder {
			if &holder.viewer != viewer {
				return false;
			}
			holder.heartbeat = now;
			if holder.estopped && matches!(command, LeaseCommand::Motion(_)) {
				return false;
			}
			if holder.command != command {
				holder.changed = now;
				holder.command = command;
			}
			match holder.command {
				LeaseCommand::Estop => holder.estopped = true,
				LeaseCommand::ResetEstop | LeaseCommand::Respawn => holder.estopped = false,
				LeaseCommand::Motion(_) => {}
			}
		} else {
			if self
				.parked
				.as_ref()
				.is_some_and(|(old, last)| old == viewer && last == &command)
			{
				return false;
			}
			self.parked = None;
			self.holder = Some(Holder {
				viewer: viewer.clone(),
				estopped: matches!(command, LeaseCommand::Estop),
				command,
				heartbeat: now,
				changed: now,
			});
		}
		true
	}
}
