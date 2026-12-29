use std::task::Poll;

use moq_net::track::Demand;

/// Parks a producer until at least one of its output tracks has demand.
pub struct DemandGate(Vec<Demand>);

impl DemandGate {
	pub fn new(tracks: impl IntoIterator<Item = Demand>) -> Self {
		Self(tracks.into_iter().collect())
	}

	/// Returns immediately while watched. The same gate can be reused across frames.
	pub async fn wait(&mut self) -> Result<(), moq_net::Error> {
		kio::wait(|waiter| {
			for demand in &mut self.0 {
				// Drain the initial false and any intervening changes to arm the waiter.
				while let Poll::Ready(wanted) = demand.poll_wanted_changed(waiter) {
					if wanted? {
						return Poll::Ready(Ok(()));
					}
				}
				// A reused handle may still be wanted without reporting a change.
				if demand.wanted() {
					return Poll::Ready(Ok(()));
				}
			}
			Poll::Pending
		})
		.await
	}
}
