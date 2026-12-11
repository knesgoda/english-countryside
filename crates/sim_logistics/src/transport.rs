//! Private vehicles and work in the wider region (SYS-10, part 1). Plain
//! records; the rules live in the `sim` facade.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Persist};

/// Where a car is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleState {
    /// Parked at a place: outside the owner's home, or in the region.
    Parked(PlaceId),
    /// Being driven by this resident.
    Driven(ResidentId),
    /// Sold or scrapped when its household ended with no family to pass it
    /// to. The record stays; IDs are never reused.
    Gone,
    /// Held because of a collision case (SYS-27 COL-04): stopped at the
    /// scene, on the recovery truck, or seized in the police compound. The
    /// case's police record says which. Nobody can drive it.
    Held(CaseId),
}

impl Persist for VehicleState {
    fn save(&self, e: &mut Enc) {
        match self {
            VehicleState::Parked(p) => {
                e.tag("parked");
                e.put(p)
            }
            VehicleState::Driven(r) => {
                e.tag("driven");
                e.put(r)
            }
            VehicleState::Gone => e.tag("gone"),
            VehicleState::Held(c) => {
                e.tag("held");
                e.put(c)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "parked" => VehicleState::Parked(d.get()?),
            "driven" => VehicleState::Driven(d.get()?),
            "gone" => VehicleState::Gone,
            "held" => VehicleState::Held(d.get()?),
            t => return Err(DecodeError(format!("bad vehicle state `{t}`"))),
        })
    }
}

/// A household's car.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vehicle {
    pub id: VehicleId,
    pub owner: HouseholdId,
    pub state: VehicleState,
    /// The household member who drives it to work, if any. One commuter per
    /// car; anyone in the household may drive it otherwise.
    pub commuter: Option<ResidentId>,
    /// Kilometres driven, whole metres.
    pub driven_m: i64,
    /// When it was bought, and why.
    pub bought_at: u64,
    pub note: String,
}
persist_struct!(Vehicle {
    id,
    owner,
    state,
    commuter,
    driven_m,
    bought_at,
    note
});

/// What a household spent on its cars (fuel, tax and insurance), this week
/// and last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarBook {
    pub household: HouseholdId,
    pub week_p: i64,
    pub last_week_p: i64,
}
persist_struct!(CarBook {
    household,
    week_p,
    last_week_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Transport {
    pub enabled: bool,
    /// The place standing for workplaces beyond the map, once anyone works
    /// there.
    pub region: Option<PlaceId>,
    pub vehicles: Vec<Vehicle>,
    /// Jobs in the region, in the order they were first offered. A post
    /// stays when its holder leaves and is offered again.
    pub posts: Vec<JobId>,
    /// Car spending by household, sorted by household.
    pub books: Vec<CarBook>,
    /// Drives that could not set off (no car, the road closed or gone), and
    /// waits in the towns for the road home to reopen, since the start.
    pub failed_drives: u64,
}
persist_struct!(Transport {
    enabled,
    region,
    vehicles,
    posts,
    books,
    failed_drives
});

impl Transport {
    pub fn vehicle(&self, v: VehicleId) -> &Vehicle {
        &self.vehicles[v.index()]
    }
    /// The car `r` is driving now.
    pub fn driven_by(&self, r: ResidentId) -> Option<VehicleId> {
        self.vehicles
            .iter()
            .find(|v| v.state == VehicleState::Driven(r))
            .map(|v| v.id)
    }
    /// Add to a household's car spending this week.
    pub fn spend(&mut self, h: HouseholdId, p: i64) {
        match self.books.binary_search_by_key(&h, |b| b.household) {
            Ok(i) => self.books[i].week_p += p,
            Err(i) => self.books.insert(
                i,
                CarBook {
                    household: h,
                    week_p: p,
                    last_week_p: 0,
                },
            ),
        }
    }
    /// A household's car spending last week.
    pub fn last_week_p(&self, h: HouseholdId) -> i64 {
        self.books
            .binary_search_by_key(&h, |b| b.household)
            .map(|i| self.books[i].last_week_p)
            .unwrap_or(0)
    }
    /// Payday: this week's spending becomes last week's.
    pub fn roll_week(&mut self) {
        for b in &mut self.books {
            b.last_week_p = std::mem::take(&mut b.week_p);
        }
    }
    /// Cars a household owns (not sold).
    pub fn cars_of(&self, h: HouseholdId) -> impl Iterator<Item = &Vehicle> {
        self.vehicles
            .iter()
            .filter(move |v| v.owner == h && v.state != VehicleState::Gone)
    }
}
