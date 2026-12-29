//! Demo-specific conventions for watching and controlling a live producer.

mod demand;
mod lease;
mod viewer;

pub use demand::DemandGate;
pub use lease::{ExclusiveLease, LeaseCommand};
pub use viewer::{Departure, Viewer, ViewerFollower, ViewerHandler};
