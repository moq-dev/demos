//! A bounded producer ring independent of Vulkan. The GPU adapter supplies the
//! actual timeline values, while this state machine prevents a slot from being
//! touched before the encoder returned it.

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
	Published { ready: u64, complete: Option<u64> },
	Skipped { ready: u64 },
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
				State::Skipped { ready } => Previous::Skipped { ready },
				State::Published {
					ready: _,
					complete: Some(complete),
				} if completed.get(index).copied().unwrap_or(0) >= complete => Previous::Encoded { complete },
				_ => continue,
			};
			self.next_ready += 1;
			let ready = self.next_ready;
			*state = State::Skipped { ready };
			return Some(Acquired { index, previous, ready });
		}
		None
	}
	pub fn submit(&mut self, acquired: Acquired, complete: Option<u64>) -> Result<(), &'static str> {
		match self.slots.get_mut(acquired.index) {
			Some(State::Skipped { ready }) if *ready == acquired.ready => {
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
		match self.slots.get(acquired.index) {
			Some(State::Skipped { ready }) if *ready == acquired.ready => Ok(()),
			_ => Err("slot was not acquired"),
		}
	}
	pub fn complete(&mut self, index: usize, value: u64) -> Result<(), &'static str> {
		match self.slots.get_mut(index) {
			Some(State::Published { complete, .. }) => {
				*complete = Some(value);
				Ok(())
			}
			_ => Err("slot is not published"),
		}
	}
	pub fn reset(&mut self) {
		self.slots.fill(State::Fresh);
	}
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn ring_waits_for_completion() {
		let mut r = SlotRing::new(1).unwrap();
		let a = r.acquire(&[0]).unwrap();
		r.submit(a, Some(9)).unwrap();
		assert!(r.acquire(&[0]).is_none());
		assert_eq!(r.acquire(&[9]).unwrap().previous, Previous::Encoded { complete: 9 });
	}
	#[test]
	fn skipped_slot_returns_after_own_signal() {
		let mut r = SlotRing::new(1).unwrap();
		let a = r.acquire(&[0]).unwrap();
		r.skip(a).unwrap();
		assert_eq!(r.acquire(&[0]).unwrap().previous, Previous::Skipped { ready: a.ready });
	}
}
