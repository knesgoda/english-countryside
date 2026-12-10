//! Scheduled network repairs that close an edge for a time window.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairState {
    Scheduled,
    Active,
    Finished,
}
persist_unit_enum!(RepairState { Scheduled = 0, Active = 1, Finished = 2 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair {
    pub id: RepairId,
    pub label: String,
    pub edge: EdgeId,
    pub start: Tick,
    pub end: Tick,
    pub state: RepairState,
}
persist_struct!(Repair {
    id,
    label,
    edge,
    start,
    end,
    state
});
