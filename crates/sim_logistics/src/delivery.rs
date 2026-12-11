//! Payload ownership, carts, shipments and delivery phases.

use ec_sim_core::ids::*;
use ec_sim_core::Route;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

// ---------------------------------------------------------------- logistics

/// The single authoritative owner of a payload. Visuals follow this and only this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    DepotBench(PlaceId),
    Hands(ResidentId),
    Cart(CartId),
    ReceivingPlatform(ShopId),
}

impl Persist for Support {
    fn save(&self, e: &mut Enc) {
        match self {
            Support::DepotBench(p) => {
                e.tag("bench");
                e.put(p)
            }
            Support::Hands(r) => {
                e.tag("hands");
                e.put(r)
            }
            Support::Cart(c) => {
                e.tag("cart");
                e.put(c)
            }
            Support::ReceivingPlatform(s) => {
                e.tag("platform");
                e.put(s)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "bench" => Support::DepotBench(d.get()?),
            "hands" => Support::Hands(d.get()?),
            "cart" => Support::Cart(d.get()?),
            "platform" => Support::ReceivingPlatform(d.get()?),
            t => return Err(DecodeError(format!("bad support `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payload {
    pub id: PayloadId,
    pub label: String,
    pub units: i64,
    pub support: Support,
    pub contents_committed: bool,
}
persist_struct!(Payload {
    id,
    label,
    units,
    support,
    contents_committed
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartLeg {
    pub route: Route,
    /// Index of the edge currently being traversed.
    pub idx: u32,
    pub edge_start: Tick,
    pub edge_end: Tick,
}
persist_struct!(CartLeg {
    route,
    idx,
    edge_start,
    edge_end
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cart {
    pub id: CartId,
    pub name: String,
    pub depot: PlaceId,
    pub node: NodeId,
    pub leg: Option<CartLeg>,
    pub operator: Option<ResidentId>,
    pub shipment: Option<ShipmentId>,
    pub seq: u64,
}
persist_struct!(Cart {
    id,
    name,
    depot,
    node,
    leg,
    operator,
    shipment,
    seq
});

/// Delivery phases. The motion steps mirror the art seam behaviours; each one
/// completes only through `World::complete_motion_step`, whatever its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Scheduled,
    Approach,
    Grip,
    SourceLeavesSupport,
    ReceivesOntoCart,
    Travel,
    WaitingForAccess,
    Stop,
    CrateRisesFromCart,
    SupportedAtDestination,
    HandsRelease,
    /// Cancelled at the destination after a recovery; crate is back on the cart.
    HoldingAtDestination,
    Returning,
    Done,
    /// The empty cart is on its way from its yard to collect the crate where
    /// it waits (a regional consignment at the county road).
    Fetching,
}
persist_unit_enum!(Phase {
    Scheduled = 0,
    Approach = 1,
    Grip = 2,
    SourceLeavesSupport = 3,
    ReceivesOntoCart = 4,
    Travel = 5,
    WaitingForAccess = 6,
    Stop = 7,
    CrateRisesFromCart = 8,
    SupportedAtDestination = 9,
    HandsRelease = 10,
    HoldingAtDestination = 11,
    Returning = 12,
    Done = 13,
    Fetching = 14,
});

impl Phase {
    pub fn is_motion_step(self) -> bool {
        matches!(
            self,
            Phase::Approach
                | Phase::Grip
                | Phase::SourceLeavesSupport
                | Phase::ReceivesOntoCart
                | Phase::Stop
                | Phase::CrateRisesFromCart
                | Phase::SupportedAtDestination
                | Phase::HandsRelease
        )
    }
    /// Deterministic stand-in duration in ticks (seconds) for each motion step.
    pub fn stand_in_ticks(self) -> Tick {
        match self {
            Phase::Approach => 20,
            Phase::Grip => 3,
            Phase::SourceLeavesSupport => 3,
            Phase::ReceivesOntoCart => 4,
            Phase::Stop => 3,
            Phase::CrateRisesFromCart => 4,
            Phase::SupportedAtDestination => 3,
            Phase::HandsRelease => 2,
            _ => 0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Phase::Scheduled => "scheduled",
            Phase::Approach => "approach",
            Phase::Grip => "grip",
            Phase::SourceLeavesSupport => "source leaves support",
            Phase::ReceivesOntoCart => "receives onto cart",
            Phase::Travel => "travel",
            Phase::WaitingForAccess => "waiting for working access",
            Phase::Stop => "stop",
            Phase::CrateRisesFromCart => "crate rises from cart",
            Phase::SupportedAtDestination => "crate supported at destination",
            Phase::HandsRelease => "hands release",
            Phase::HoldingAtDestination => "holding at destination",
            Phase::Returning => "returning",
            Phase::Done => "done",
            Phase::Fetching => "fetching from the regional road",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipment {
    pub id: ShipmentId,
    pub shop: ShopId,
    /// Where the crate waits to be collected. Usually the cart's own depot;
    /// for regional consignments, the county road.
    pub depot: PlaceId,
    pub payload: PayloadId,
    pub cart: CartId,
    pub carter: Option<ResidentId>,
    pub dispatch_at: Tick,
    pub phase: Phase,
    pub attempt: u32,
    /// Held by the player after a cancel; only `RetryDelivery` releases it.
    pub on_hold: bool,
    pub committed_at: Option<Tick>,
    /// Plain-language cause when the shipment cannot progress.
    pub blocked: Option<String>,
    pub history: Vec<(u64, String)>,
}
persist_struct!(Shipment {
    id,
    shop,
    depot,
    payload,
    cart,
    carter,
    dispatch_at,
    phase,
    attempt,
    on_hold,
    committed_at,
    blocked,
    history
});
