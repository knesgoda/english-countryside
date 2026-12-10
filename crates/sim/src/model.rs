//! Entity records. Every record is keyed by a stable typed ID allocated by the
//! simulation; nothing here references scene nodes, meshes or clip names.

use crate::geo::Route;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

// ---------------------------------------------------------------- buildings

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitUse {
    Dwelling,
    Retail,
    Workplace,
}
persist_unit_enum!(UnitUse { Dwelling = 0, Retail = 1, Workplace = 2 });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessKind {
    /// Customers and the public.
    Public,
    /// Front door of a dwelling, including a home above a shop.
    Residential,
    /// Goods-in: the only place deliveries can be received.
    Service,
}
persist_unit_enum!(AccessKind { Public = 0, Residential = 1, Service = 2 });

impl AccessKind {
    pub fn label(self) -> &'static str {
        match self {
            AccessKind::Public => "public entrance",
            AccessKind::Residential => "residential entrance",
            AccessKind::Service => "service approach",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub id: BuildingId,
    pub name: String,
    pub units: Vec<UnitId>,
    pub accesses: Vec<AccessId>,
}
persist_struct!(Building {
    id,
    name,
    units,
    accesses
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: UnitId,
    pub building: BuildingId,
    pub floor: u32,
    pub usage: UnitUse,
    pub label: String,
}
persist_struct!(Unit {
    id,
    building,
    floor,
    usage,
    label
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessPoint {
    pub id: AccessId,
    pub building: BuildingId,
    pub unit: UnitId,
    pub kind: AccessKind,
    pub node: NodeId,
    pub label: String,
}
persist_struct!(AccessPoint {
    id,
    building,
    unit,
    kind,
    node,
    label
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    Home,
    Shop,
    Depot,
    Pub,
    PostOffice,
    School,
    Farm,
    Church,
}
persist_unit_enum!(PlaceKind { Home = 0, Shop = 1, Depot = 2, Pub = 3, PostOffice = 4, School = 5, Farm = 6, Church = 7 });

/// A destination residents can travel to: one unit entered through one access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: PlaceId,
    pub name: String,
    pub kind: PlaceKind,
    pub building: BuildingId,
    pub unit: UnitId,
    pub access: AccessId,
    pub node: NodeId,
}
persist_struct!(Place {
    id,
    name,
    kind,
    building,
    unit,
    access,
    node
});

// ---------------------------------------------------------------- economy

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shop {
    pub id: ShopId,
    pub name: String,
    pub place: PlaceId,
    pub unit: UnitId,
    pub service_access: AccessId,
    pub shelf_units: i64,
    pub till_p: i64,
    pub price_p: i64,
    pub opens: Tick,
    pub closes: Tick,
    pub sales_units: u64,
    pub unmet_visits: u64,
    pub last_unmet: Option<(u64, String)>,
}
persist_struct!(Shop {
    id,
    name,
    place,
    unit,
    service_access,
    shelf_units,
    till_p,
    price_p,
    opens,
    closes,
    sales_units,
    unmet_visits,
    last_unmet
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Account {
    External,
    Household(HouseholdId),
    ShopTill(ShopId),
    DepotStock,
    Payload(PayloadId),
    Shelf(ShopId),
    Pantry(HouseholdId),
}

impl Persist for Account {
    fn save(&self, e: &mut Enc) {
        match self {
            Account::External => e.tag("ext"),
            Account::Household(h) => {
                e.tag("hh");
                e.put(h)
            }
            Account::ShopTill(s) => {
                e.tag("till");
                e.put(s)
            }
            Account::DepotStock => e.tag("depot"),
            Account::Payload(p) => {
                e.tag("pay");
                e.put(p)
            }
            Account::Shelf(s) => {
                e.tag("shelf");
                e.put(s)
            }
            Account::Pantry(h) => {
                e.tag("pantry");
                e.put(h)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "ext" => Account::External,
            "hh" => Account::Household(d.get()?),
            "till" => Account::ShopTill(d.get()?),
            "depot" => Account::DepotStock,
            "pay" => Account::Payload(d.get()?),
            "shelf" => Account::Shelf(d.get()?),
            "pantry" => Account::Pantry(d.get()?),
            t => return Err(DecodeError(format!("bad account `{t}`"))),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ledger {
    /// Integer pence.
    Money,
    /// Whole goods units.
    Stock,
}
persist_unit_enum!(Ledger { Money = 0, Stock = 1 });

/// Double-entry transfer. Every change to money or stock is one of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
    pub tick: Tick,
    pub ledger: Ledger,
    pub from: Account,
    pub to: Account,
    pub amount: i64,
    pub reason: String,
    /// Persistent reference (e.g. a shipment) used for idempotence checks.
    pub reference: Option<ShipmentId>,
}
persist_struct!(LedgerEntry {
    tick,
    ledger,
    from,
    to,
    amount,
    reason,
    reference
});

// ---------------------------------------------------------------- folk

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    pub id: HouseholdId,
    pub name: String,
    pub home: PlaceId,
    pub members: Vec<ResidentId>,
    pub cash_p: i64,
    pub pantry_units: i64,
}
persist_struct!(Household {
    id,
    name,
    home,
    members,
    cash_p,
    pantry_units
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: JobId,
    pub place: PlaceId,
    pub title: String,
    pub holder: Option<ResidentId>,
    pub start_tod: Tick,
    pub end_tod: Tick,
}
persist_struct!(Job {
    id,
    place,
    title,
    holder,
    start_tod,
    end_tod
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Home,
    Work,
    Shopping,
    School,
    Leisure,
}
persist_unit_enum!(Purpose { Home = 0, Work = 1, Shopping = 2, School = 3, Leisure = 4 });

impl Purpose {
    pub fn label(self) -> &'static str {
        match self {
            Purpose::Home => "going home",
            Purpose::Work => "going to work",
            Purpose::Shopping => "going shopping",
            Purpose::School => "going to school",
            Purpose::Leisure => "going out",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    /// Earliest departure tick.
    pub depart_at: Tick,
    pub dest: PlaceId,
    pub purpose: Purpose,
}
persist_struct!(Activity {
    depart_at,
    dest,
    purpose
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub from: PlaceId,
    pub to: PlaceId,
    pub route: Route,
    pub depart: Tick,
    pub arrive: Tick,
    pub purpose: Purpose,
}
persist_struct!(Trip {
    from,
    to,
    route,
    depart,
    arrive,
    purpose
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResState {
    At(PlaceId),
    Walking(Trip),
    /// Working with a cart; position follows the cart. `from` is where they left.
    WithCart {
        cart: CartId,
        from: PlaceId,
    },
}

impl Persist for ResState {
    fn save(&self, e: &mut Enc) {
        match self {
            ResState::At(p) => {
                e.tag("at");
                e.put(p)
            }
            ResState::Walking(t) => {
                e.tag("walk");
                e.put(t)
            }
            ResState::WithCart { cart, from } => {
                e.tag("cart");
                e.put(cart);
                e.put(from)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "at" => ResState::At(d.get()?),
            "walk" => ResState::Walking(d.get()?),
            "cart" => ResState::WithCart {
                cart: d.get()?,
                from: d.get()?,
            },
            t => return Err(DecodeError(format!("bad resident state `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub id: ResidentId,
    pub name: String,
    pub age: u32,
    pub household: HouseholdId,
    pub home: PlaceId,
    pub job: Option<JobId>,
    pub state: ResState,
    pub plan: Vec<Activity>,
    pub plan_day: u64,
    pub plan_idx: u32,
    /// Incremented on every departure so stale arrival events are ignored.
    pub trip_seq: u64,
    pub last_note: String,
}
persist_struct!(Resident {
    id,
    name,
    age,
    household,
    home,
    job,
    state,
    plan,
    plan_day,
    plan_idx,
    trip_seq,
    last_note
});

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
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipment {
    pub id: ShipmentId,
    pub shop: ShopId,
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
