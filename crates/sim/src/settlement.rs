//! Households arriving from the region (SYS-08 starting point). New people
//! appear only at the regional gateway and walk to their new home on a real
//! routed trip. Nobody is spawned inside a house.

use crate::fixture::{GIVEN, SURNAMES};
use crate::folk::WALK_MM_PER_TICK;
use crate::geo::Mode;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, SimRng, Tick, TICKS_PER_MINUTE};

/// Cash a new household brings with it, in pence.
pub const ARRIVAL_CASH_P: i64 = 50_000;
/// How often the region sends a household when there is room.
pub const SETTLE_INTERVAL: Tick = 20 * TICKS_PER_MINUTE;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settlement {
    /// Whether households may move in from the region.
    pub enabled: bool,
    /// Upper limit on households (player setting).
    pub max_households: u32,
    /// True once the periodic settlement check is scheduled.
    pub ticking: bool,
    pub arrivals: u32,
    /// Plain-language reason the last check could not move anyone in.
    pub last_block: Option<String>,
}
persist_struct!(Settlement {
    enabled,
    max_households,
    ticking,
    arrivals,
    last_block
});

impl World {
    pub fn gateway_place(&self) -> Option<PlaceId> {
        self.places
            .iter()
            .find(|p| p.kind == PlaceKind::Gateway)
            .map(|p| p.id)
    }

    /// Dwellings nobody lives in, in ID order.
    pub fn vacant_homes(&self) -> Vec<PlaceId> {
        self.places
            .iter()
            .filter(|p| {
                p.kind == PlaceKind::Home
                    && self.units[p.unit.index()].usage == UnitUse::Dwelling
                    && !self.households.iter().any(|h| h.home == p.id)
            })
            .map(|p| p.id)
            .collect()
    }

    pub(crate) fn cmd_set_settlement(&mut self, enabled: bool, max: u32) -> Result<String, String> {
        if enabled && self.gateway_place().is_none() {
            return Err("this map has no road to the wider region".into());
        }
        self.settlement.enabled = enabled;
        self.settlement.max_households = max;
        if enabled && !self.settlement.ticking {
            self.settlement.ticking = true;
            let t = self.tick;
            self.schedule(t, Event::SettlementTick);
        }
        Ok(if enabled {
            format!("newcomers welcome, up to {max} households")
        } else {
            "no new households for now".into()
        })
    }

    pub(crate) fn on_settlement_tick(&mut self) {
        let next = self.tick + SETTLE_INTERVAL;
        self.schedule(next, Event::SettlementTick);
        if !self.settlement.enabled {
            return;
        }
        if self.households.len() as u32 >= self.settlement.max_households {
            self.settlement.last_block = Some("the village has reached its household limit".into());
            return;
        }
        let Some(gw) = self.gateway_place() else {
            return;
        };
        let gnode = self.place(gw).node;
        let vacant = self.vacant_homes();
        if vacant.is_empty() {
            self.settlement.last_block = Some("no empty homes".into());
            return;
        }
        let Some(home) = vacant
            .iter()
            .copied()
            .find(|h| self.graph.reachable(gnode, self.place(*h).node, Mode::Walk))
        else {
            self.settlement.last_block = Some(format!(
                "{} empty home(s), but none can be reached on foot from the main road",
                vacant.len()
            ));
            return;
        };
        let route = match self.graph.route(gnode, self.place(home).node, Mode::Walk) {
            Ok(r) => r,
            Err(_) => return,
        };
        self.settlement.last_block = None;
        self.move_in(gw, home, route);
    }

    fn move_in(&mut self, gw: PlaceId, home: PlaceId, route: ec_sim_core::Route) {
        let n = self.settlement.arrivals as u64;
        let mut rng = SimRng::stream(self.seed, "arrival", n);
        let cap = self.dwelling_capacity(home).max(1) as u64;
        let size = 1 + rng.below(cap) as usize;
        let hid = HouseholdId(self.households.len() as u32);
        let surname = SURNAMES[rng.below(SURNAMES.len() as u64) as usize];
        let dur = ((route.length_mm + WALK_MM_PER_TICK - 1) / WALK_MM_PER_TICK) as Tick;
        let arrive = self.tick + dur;
        let mut members = Vec::new();
        let first_age = 20 + rng.below(50) as u32;
        for i in 0..size {
            let age = match i {
                0 => first_age,
                1 => (first_age as i64 + rng.below(9) as i64 - 4).max(18) as u32,
                _ if first_age < 50 => rng.below(17) as u32,
                _ => 18 + rng.below(60) as u32,
            };
            let rid = ResidentId(self.residents.len() as u32);
            let given = GIVEN[rng.below(GIVEN.len() as u64) as usize];
            let job = if (17..=66).contains(&age) {
                let j = self.jobs.iter().position(|j| j.holder.is_none());
                if let Some(j) = j {
                    self.jobs[j].holder = Some(rid);
                }
                j.map(|j| JobId(j as u32))
            } else {
                None
            };
            self.residents.push(Resident {
                id: rid,
                name: format!("{given} {surname}"),
                age,
                household: hid,
                home,
                job,
                state: ResState::Walking(Trip {
                    from: gw,
                    to: home,
                    route: route.clone(),
                    depart: self.tick,
                    arrive,
                    purpose: Purpose::Home,
                }),
                plan: vec![],
                plan_day: 0,
                plan_idx: 0,
                trip_seq: 1,
                last_note: format!("moving in to {}", self.place(home).name),
            });
            self.schedule(
                arrive,
                Event::Arrive {
                    resident: rid,
                    seq: 1,
                },
            );
            members.push(rid);
        }
        self.households.push(Household {
            id: hid,
            name: format!("The {surname} household"),
            home,
            members,
            cash_p: ARRIVAL_CASH_P,
            pantry_units: 0,
        });
        self.transfer(
            Ledger::Money,
            Account::External,
            Account::Household(hid),
            ARRIVAL_CASH_P,
            "household arrived with savings",
            None,
        );
        self.settlement.arrivals += 1;
        let home_name = self.place(home).name.clone();
        self.log(format!(
            "{hid} ({size}) arrived from the region, moving in to {home_name}"
        ));
    }
}
