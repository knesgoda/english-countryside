//! Buildings, units and access points. Access is modelled per entrance so a
//! service approach can close without closing the shop front or the home.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum};

// ---------------------------------------------------------------- buildings

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitUse {
    Dwelling,
    Retail,
    Workplace,
    /// A shelter people wait in (a bus stop).
    Shelter,
}
persist_unit_enum!(UnitUse { Dwelling = 0, Retail = 1, Workplace = 2, Shelter = 3 });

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
    /// Connection to the wider region: arrivals, departures and outside trade.
    Gateway,
    /// A craft or office workplace.
    Workshop,
    /// Workplaces in the towns beyond the map, reached by the regional road.
    Region,
    /// Where the county bus calls.
    BusStop,
    /// A doctors' surgery (SYS-11): GP appointments.
    Surgery,
    /// A farm's field, entered by its gate (SYS-12).
    Field,
    /// An on-call fire station with one fire engine (SYS-11 fire).
    FireStation,
    /// A railway station's platform, where trains call (SYS-10 rail).
    Station,
    /// An underground station's platform, below its street entrance
    /// (T-22 G2 transit).
    MetroStation,
    /// A tram stop beside a street the trams run along (T-22 G2 transit).
    TramStop,
    /// A castle reopened to visitors (T-10): a museum, heritage attraction,
    /// community venue or open ruin, entered by its way in.
    Landmark,
    /// What was there before its building was demolished (GP-094,
    /// Section 76): kept so ids never move, but nobody goes there.
    Gone,
}
persist_unit_enum!(PlaceKind { Home = 0, Shop = 1, Depot = 2, Pub = 3, PostOffice = 4, School = 5, Farm = 6, Church = 7, Gateway = 8, Workshop = 9, Region = 10, BusStop = 11, Surgery = 12, Field = 13, FireStation = 14, Station = 15, MetroStation = 16, TramStop = 17, Landmark = 18, Gone = 19 });

impl PlaceKind {
    /// How many kinds there are (for tables indexed by kind).
    pub const COUNT: usize = PlaceKind::Gone as usize + 1;
}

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
