//! Demand wake/park state. A source is rendered only while a worker requests it.

use parking_lot::{Condvar, Mutex};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Default)]
pub struct Demand {
	inner: Arc<Inner>,
}
#[derive(Default)]
struct Inner {
	wanted: AtomicBool,
	changed: Mutex<u64>,
	wake: Condvar,
}
impl Demand {
	pub fn new() -> Self {
		Self::default()
	}
	pub fn wanted(&self) -> bool {
		self.inner.wanted.load(Ordering::Acquire)
	}
	pub fn set(&self, wanted: bool) {
		let old = self.inner.wanted.swap(wanted, Ordering::AcqRel);
		if old != wanted {
			*self.inner.changed.lock() += 1;
			self.inner.wake.notify_all();
		}
	}
	pub fn wait(&self, timeout: std::time::Duration) -> bool {
		let mut generation = self.inner.changed.lock();
		if self.wanted() {
			return true;
		}
		self.inner.wake.wait_for(&mut generation, timeout);
		self.wanted()
	}
	pub fn park(&self) {
		self.set(false)
	}
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn starts_parked_and_wakes() {
		let d = Demand::new();
		assert!(!d.wanted());
		d.set(true);
		assert!(d.wait(std::time::Duration::ZERO));
		d.park();
		assert!(!d.wanted());
	}
}
