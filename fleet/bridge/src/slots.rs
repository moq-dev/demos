//! Bounded producer ring for the published Vulkan timeline contract.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Previous {
	Fresh,
	Encoded { complete: u64 },
	Skipped { ready: u64 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Acquired {
	pub index: usize,
	pub previous: Previous,
	pub ready: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
	Fresh,
	Acquired { ready: u64, previous: Previous },
	AvailableSkipped { ready: u64 },
	Published { ready: u64, complete: u64 },
}
#[derive(Debug)]
pub struct SlotRing {
	slots: Vec<State>,
	next_ready: u64,
}
impl SlotRing {
	pub fn new(count: usize) -> Result<Self, &'static str> {
		if count == 0 {
			return Err("slot ring must contain at least one slot");
		}
		Ok(Self {
			slots: vec![State::Fresh; count],
			next_ready: 0,
		})
	}
	pub fn len(&self) -> usize {
		self.slots.len()
	}
	pub fn is_empty(&self) -> bool {
		self.slots.is_empty()
	}
	pub fn acquire(&mut self, completed: &[u64]) -> Option<Acquired> {
		for (index, state) in self.slots.iter_mut().enumerate() {
			let previous = match *state {
				State::Fresh => Previous::Fresh,
				State::AvailableSkipped { ready } => Previous::Skipped { ready },
				State::Published { complete, .. } if completed.get(index).copied().unwrap_or(0) >= complete => {
					self.next_ready = self.next_ready.max(complete);
					Previous::Encoded { complete }
				}
				_ => continue,
			};
			self.next_ready += 1;
			let ready = self.next_ready;
			*state = State::Acquired { ready, previous };
			return Some(Acquired { index, previous, ready });
		}
		None
	}
	pub fn submit(&mut self, acquired: Acquired, complete: u64) -> Result<(), &'static str> {
		if complete <= acquired.ready {
			return Err("completion timeline must exceed ready");
		}
		match self.slots.get_mut(acquired.index) {
			Some(State::Acquired { ready, .. }) if *ready == acquired.ready => {
				*self.slots.get_mut(acquired.index).unwrap() = State::Published {
					ready: acquired.ready,
					complete,
				};
				Ok(())
			}
			_ => Err("slot was not acquired"),
		}
	}
	pub fn skip(&mut self, acquired: Acquired) -> Result<(), &'static str> {
		match self.slots.get_mut(acquired.index) {
			Some(State::Acquired { ready, .. }) if *ready == acquired.ready => {
				*self.slots.get_mut(acquired.index).unwrap() = State::AvailableSkipped { ready: acquired.ready };
				Ok(())
			}
			_ => Err("slot was not acquired"),
		}
	}
	pub fn reset(&mut self) -> Result<(), &'static str> {
		if self
			.slots
			.iter()
			.any(|slot| !matches!(slot, State::Fresh | State::AvailableSkipped { .. }))
		{
			return Err("cannot reset slots still owned by a producer or encoder");
		}
		self.slots.fill(State::Fresh);
		Ok(())
	}
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn ring_reserves_and_keeps_monotonic_timeline() {
		let mut r = SlotRing::new(1).unwrap();
		let a = r.acquire(&[0]).unwrap();
		assert!(r.acquire(&[0]).is_none());
		r.submit(a, 2).unwrap();
		assert!(r.acquire(&[0]).is_none());
		let b = r.acquire(&[2]).unwrap();
		assert_eq!(b.ready, 3);
		assert_eq!(b.previous, Previous::Encoded { complete: 2 });
	}
	#[test]
	fn skipped_slot_returns_after_own_signal() {
		let mut r = SlotRing::new(1).unwrap();
		let a = r.acquire(&[0]).unwrap();
		r.skip(a).unwrap();
		assert_eq!(r.acquire(&[0]).unwrap().previous, Previous::Skipped { ready: a.ready });
	}
	#[test]
	fn reset_does_not_recycle_published_slot() {
		let mut r = SlotRing::new(1).unwrap();
		let a = r.acquire(&[0]).unwrap();
		r.submit(a, 2).unwrap();
		assert!(r.reset().is_err());
	}
}
