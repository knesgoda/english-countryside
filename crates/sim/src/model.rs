//! Entity records, re-exported from the domain crates. Every record is keyed by
//! a stable typed ID allocated by the simulation; nothing here references scene
//! nodes, meshes or clip names.

pub use ec_sim_economy::ledger::*;
pub use ec_sim_folk::people::*;
pub use ec_sim_geography::built::*;
pub use ec_sim_geography::repair::*;
pub use ec_sim_logistics::bus::*;
pub use ec_sim_logistics::contact::*;
pub use ec_sim_logistics::delivery::*;
pub use ec_sim_logistics::traffic::*;
pub use ec_sim_logistics::transport::*;
pub use ec_sim_logistics::walkers::*;
