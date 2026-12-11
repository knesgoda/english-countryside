//! Authoritative, headless English Countryside simulation for the first
//! playable village slice. No rendering, windowing or engine dependency.

pub mod acceptance;
pub mod audit;
pub mod blank;
pub mod bodies;
pub mod bus;
pub mod construction;
pub mod contact;
pub mod content;
pub mod crossings;
pub mod daily;
pub mod diag;
pub mod dogs;
pub mod economy;
pub mod emergency;
pub mod fixture;
pub mod folk;
pub mod geo;
pub mod gp;
pub mod health;
pub mod life;
pub mod lights;
pub mod logistics;
pub mod model;
pub mod paired;
pub mod partition;
pub mod persist;
pub mod responders;
pub mod playtest;
pub mod settlement;
pub mod t04;
pub mod t05;
pub mod t07;
pub mod t11;
pub mod t22;
pub mod t28;
pub mod t30;
pub mod t31;
pub mod town;
pub mod traffic;
pub mod transport;
pub mod turns;
pub mod world;

pub use diag::{DeliveryState, Diagnosis};
pub use fixture::{build as build_fixture, FixtureRefs, ACCEPTANCE_SEED};
pub use world::{Command, MotionAuthority, World};
