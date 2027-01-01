//! Demo-specific conventions for watching and controlling a live producer.

pub mod cli;
mod demand;
mod lease;
mod viewer;

pub use demand::DemandGate;
pub use lease::{AcceptResult, ExclusiveLease, LeaseCommand};
pub use viewer::{Departure, Viewer, ViewerFollower, ViewerHandler};
