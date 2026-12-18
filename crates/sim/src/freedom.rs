//! Construction freedom mode (GP-001, SYS-03, Section 75).
//!
//! In freedom mode a building may be placed against its neighbours more
//! loosely than usual: its walls may run up to
//! [`FREE_OVERLAP_MM`](crate::construction::FREE_OVERLAP_MM) into another
//! building's (the eaves, a porch or a bay window tucked under the next
//! roof, the crooked joins of an old street). That is the decorative
//! overlap the register names. What stays checked is everything
//! structural and every way in:
//!
//! - no further into a neighbour than that (beyond it the two would share
//!   rooms);
//! - no neighbour's door covered, and no door of its own opening into a
//!   neighbour;
//! - its doors still need a street, and nothing may stand on a road, path,
//!   brook, field, railway, flood defence, castle or someone's plot.
//!
//! Freedom is a property of the build, not a world setting: the command is
//! [`Command::PlaceBuildingFree`](crate::world::Command::PlaceBuildingFree),
//! so the journal says which buildings were placed freely, a replay builds
//! the same street, and undo, redo, nudging and turning work on it as on
//! any other build. Decorative snapping (the 1 m grid, facing the street)
//! lives in the game and is turned off there with the mode.
//!
//! Roads keep their snapping: a road end within 3 m of a road joins it,
//! because that is how the network connects, not decoration.

use crate::world::World;
use ec_sim_core::ids::BuildingId;

impl World {
    /// The buildings `b`'s walls run into, and by how much (mm), in
    /// building order: empty unless it, or a neighbour, was placed in
    /// freedom mode.
    pub fn overlaps_of(&self, b: BuildingId) -> Vec<(BuildingId, i64)> {
        let Some(me) = self.graph.footprints.iter().find(|f| f.building == b) else {
            return vec![];
        };
        let mut v: Vec<(BuildingId, i64)> = self
            .graph
            .footprints
            .iter()
            .filter(|f| f.building != b && f.overlaps(me))
            .map(|f| (f.building, f.overlap_depth_mm(me)))
            .collect();
        v.sort();
        v
    }

    /// The line a building's panel shows for its overlaps: "Walls run
    /// 0.5 m into Cottage 1 (freedom mode)", or None.
    pub fn overlaps_line(&self, b: BuildingId) -> Option<String> {
        let v = self.overlaps_of(b);
        if v.is_empty() {
            return None;
        }
        let parts: Vec<String> = v
            .iter()
            .map(|(o, d)| {
                format!(
                    "{:.1} m into {}",
                    *d as f64 / 1000.0,
                    self.buildings[o.index()].name
                )
            })
            .collect();
        Some(format!("Walls run {} (freedom mode)", parts.join(", ")))
    }
}

#[cfg(test)]
#[path = "freedom_tests.rs"]
mod freedom_tests;
