//! Road objects: what the player drew. The graph edges that carry movement
//! point back to their road, so a road keeps its identity and name when other
//! roads split it at junctions.

use crate::graph::EdgeKind;
use ec_sim_core::ids::RoadId;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Persist, PosMm};

impl Persist for EdgeKind {
    fn save(&self, e: &mut Enc) {
        e.u32(self.code())
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        EdgeKind::from_code(d.u32()?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Road {
    pub id: RoadId,
    pub kind: EdgeKind,
    pub name: String,
    pub a: PosMm,
    pub b: PosMm,
    /// Control point of a quadratic curve; None for a straight road.
    pub bend: Option<PosMm>,
    /// Raised on a bridge between ground-level ends.
    pub raised: bool,
    pub removed: bool,
}
persist_struct!(Road {
    id,
    kind,
    name,
    a,
    b,
    bend,
    raised,
    removed
});
