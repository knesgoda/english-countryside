//! Authoritative, headless English Countryside simulation for the first
//! playable village slice. No rendering, windowing or engine dependency.

pub mod acceptance;
pub mod diag;
pub mod fixture;
pub mod folk;
pub mod geo;
pub mod logistics;
pub mod model;
pub mod persist;
pub mod world;

pub use diag::{DeliveryState, Diagnosis};
pub use fixture::{build as build_fixture, FixtureRefs, ACCEPTANCE_SEED};
pub use world::{Command, MotionAuthority, World};
