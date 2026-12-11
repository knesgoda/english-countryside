//! Art seam: maps simulation delivery phases to named behaviours that authored
//! animation may later drive. Behaviour names here are descriptive, not
//! canonical production IDs, schema or API.
//!
//! Rule: an authored art event may confirm a step only after it is mapped in
//! `ArtEventMap`. Until every step is mapped the world runs with
//! `MotionAuthority::StandIn`, which applies the identical transition after a
//! fixed deterministic duration. Neither path writes stock: only the simulation
//! commits, on confirmed supported placement at the destination.

use ec_sim::model::Phase;
use ec_sim::MotionAuthority;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Behaviour {
    Approach,
    WaitOrCancel,
    Grip,
    SourceLeavesSupport,
    ReceivesOntoCart,
    Travel,
    Stop,
    CrateRisesFromCart,
    CrateSupportedAtDestination,
    HandsRelease,
}

pub const ALL_BEHAVIOURS: [Behaviour; 10] = [
    Behaviour::Approach,
    Behaviour::WaitOrCancel,
    Behaviour::Grip,
    Behaviour::SourceLeavesSupport,
    Behaviour::ReceivesOntoCart,
    Behaviour::Travel,
    Behaviour::Stop,
    Behaviour::CrateRisesFromCart,
    Behaviour::CrateSupportedAtDestination,
    Behaviour::HandsRelease,
];

pub fn behaviour_for(phase: Phase) -> Option<Behaviour> {
    Some(match phase {
        Phase::Approach => Behaviour::Approach,
        Phase::WaitingForAccess | Phase::HoldingAtDestination => Behaviour::WaitOrCancel,
        Phase::Grip => Behaviour::Grip,
        Phase::SourceLeavesSupport => Behaviour::SourceLeavesSupport,
        Phase::ReceivesOntoCart => Behaviour::ReceivesOntoCart,
        Phase::Travel | Phase::Returning | Phase::Fetching => Behaviour::Travel,
        Phase::Stop => Behaviour::Stop,
        Phase::CrateRisesFromCart => Behaviour::CrateRisesFromCart,
        Phase::SupportedAtDestination => Behaviour::CrateSupportedAtDestination,
        Phase::HandsRelease => Behaviour::HandsRelease,
        Phase::Scheduled | Phase::Done => return None,
    })
}

/// Which behaviours have a reviewed authored clip mapped. Values are free-form
/// references to review evidence, never used as identity.
#[derive(Clone, Debug, Default)]
pub struct ArtEventMap {
    pub mapped: Vec<(Behaviour, String)>,
}

impl ArtEventMap {
    /// Current state: no authored motion is mapped for this fixture.
    pub fn none() -> Self {
        Self::default()
    }
    pub fn is_mapped(&self, b: Behaviour) -> bool {
        self.mapped.iter().any(|(m, _)| *m == b)
    }
    /// External authority only when every confirmable step is mapped.
    pub fn authority(&self) -> MotionAuthority {
        let needed = [
            Behaviour::Approach,
            Behaviour::Grip,
            Behaviour::SourceLeavesSupport,
            Behaviour::ReceivesOntoCart,
            Behaviour::Stop,
            Behaviour::CrateRisesFromCart,
            Behaviour::CrateSupportedAtDestination,
            Behaviour::HandsRelease,
        ];
        if needed.iter().all(|b| self.is_mapped(*b)) {
            MotionAuthority::External
        } else {
            MotionAuthority::StandIn
        }
    }
}

/// Frozen review constants for authored clip fixtures ONLY, in metres, each
/// relative to its own original review origin. They are not village units,
/// not placement policy and not used by the simulation or the placeholder.
pub mod review_constants {
    pub const FARM_BENCH_TOP_M: f64 = 0.480;
    pub const CART_BED_M: f64 = 0.6435;
    pub const RECEIVING_PLATFORM_M: f64 = 0.740;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unmapped_art_uses_stand_in() {
        assert_eq!(ArtEventMap::none().authority(), MotionAuthority::StandIn);
        let all = ArtEventMap {
            mapped: ALL_BEHAVIOURS
                .iter()
                .map(|b| (*b, "review".to_string()))
                .collect(),
        };
        assert_eq!(all.authority(), MotionAuthority::External);
    }
}
