//! A routed path through the network graph: plain data shared by domains.

use crate::codec::{Dec, DecodeError, Enc, Persist};
use crate::ids::{EdgeId, NodeId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub nodes: Vec<NodeId>,
    pub edges: Vec<EdgeId>,
    pub length_mm: i64,
}

impl Persist for Route {
    fn save(&self, e: &mut Enc) {
        e.vec(&self.nodes);
        e.vec(&self.edges);
        e.i64(self.length_mm);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(Route {
            nodes: d.vec()?,
            edges: d.vec()?,
            length_mm: d.i64()?,
        })
    }
}
