//! Demolition and selective clearing (GP-094, SYS-03, Section 76).
//!
//! The world never had a way to take a building down: buildings, their
//! units, doors and places are kept by id, and every system finds them by
//! id. So a demolished building keeps its id and its record, and what made
//! it a building goes:
//!
//! - its footprint leaves the graph (so it is not drawn, and the ground is
//!   free to build on);
//! - its door paths and stairs are taken up, and its door nodes are marked
//!   [`GONE_NODE`] so no road snaps onto them;
//! - its places become [`PlaceKind::Gone`]: no household moves in, nobody
//!   goes there, no service counts it;
//! - its placement record goes, a zoned plot it stood on is free again,
//!   a council home it held leaves the council's stock, and its building
//!   record notes the day it came down (and keeps no upkeep after).
//!
//! For now only **empty homes** can be demolished: nobody living there,
//! nobody in it or on the way there, no works under way, not protected
//! (GP-007). Shops, workplaces and public buildings need their businesses
//! and services wound down first, and are refused with the reason.
//!
//! **Selective clearing** (`ClearArea`) takes a box and a filter: buildings,
//! roads, or both. Everything in the box that the filter names and that may
//! go, goes, in one step (one undo); what may not is left and said why.
//! A road goes only if no standing building's door, or anywhere people can
//! reach from the region, is cut off by it (once the buildings in the box
//! are gone). Trees, props and utilities are not things a player places
//! yet (props arrive with GP-003 and GP-004; utilities run under the
//! streets and go with them), so the filter has nothing of theirs to pick.
//!
//! Price (Management): £80 a square metre of floor, from Checkatrade's
//! demolition guide (September 2026): a small house of 80 to 120 m² £7,500
//! on average, a large one of 200 to 250 m² £20,000. In Creative the
//! subsidy pays, as for all works. In Management the council may take down only what it
//! keeps (its own homes); a home someone owns is theirs.

use crate::condition::Keeper;
use crate::geo::{EdgeKind, Footprint};
use crate::model::*;
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_folk::people::ResState;

/// The label a demolished building's door nodes are given.
pub const GONE_NODE: &str = "demolished";
/// Clearing filters, combined as bits.
pub const PICK_BUILDINGS: u32 = 1;
pub const PICK_ROADS: u32 = 2;
/// Props (Section 80).
pub const PICK_PROPS: u32 = 4;
/// Demolition, pence a square metre of floor (2026).
pub const DEMOLISH_P_PER_M2: i64 = 8_000;

/// Premises that may come down: homes; shops, pubs and workshops, their
/// business wound down as they go (Section 94); carriers' yards, post
/// offices and churches (Section 95); schools and surgeries, their pupils
/// and patients sent elsewhere (Section 96); fire stations, their crew stood
/// down (Section 97); railway stations and bus stops, once nobody is
/// waiting there or on the way and no train or bus is due (Section 98).
/// Metro stations and tram stops likewise, their line shortened or closed
/// (Section 99). Farmyards, landmarks and the rest not yet.
/// What an owner keeps of their savings when repaying a closing
/// business's overdraft (a game choice: a month or so to live on).
pub const OWNER_KEEPS_P: i64 = 150_000;

pub fn may_come_down(k: PlaceKind) -> bool {
    matches!(
        k,
        PlaceKind::Home
            | PlaceKind::Shop
            | PlaceKind::Pub
            | PlaceKind::Workshop
            | PlaceKind::Depot
            | PlaceKind::PostOffice
            | PlaceKind::Church
            | PlaceKind::School
            | PlaceKind::Surgery
            | PlaceKind::FireStation
            | PlaceKind::Station
            | PlaceKind::BusStop
            | PlaceKind::MetroStation
            | PlaceKind::TramStop
            | PlaceKind::Farm
            | PlaceKind::Field
    )
}

/// A delivery still coming to its shop: not done, not on the way home
/// with an empty cart, and not held at the depot (a held one never sets
/// off unless retried, so it does not keep a closing shop standing).
fn delivery_coming(x: &crate::model::Shipment) -> bool {
    use crate::model::Phase;
    match x.phase {
        Phase::Done | Phase::Returning => false,
        Phase::Scheduled => !x.on_hold,
        _ => true,
    }
}

/// The ledger reason for what a closing business had in hand.
pub const CLOSING_MONEY: &str = "closing: the business's money";
/// The ledger reason for a closing shop's stock.
pub const CLOSING_STOCK: &str = "closing: stock sold off";

/// A building taken down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Demolished {
    pub building: BuildingId,
    pub at: Tick,
}
persist_struct!(Demolished { building, at });

/// Every building demolished, in building order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Demolition {
    pub gone: Vec<Demolished>,
}
persist_struct!(Demolition { gone });

pub(crate) fn wanted(w: &World) -> bool {
    !w.demolition.gone.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.demolition);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Demolition, DecodeError> {
    let d: Demolition = Dec::new(s).get()?;
    if d.gone.windows(2).any(|p| p[0].building >= p[1].building) {
        return Err(DecodeError("demolished buildings out of order".into()));
    }
    Ok(d)
}

/// What a filter picks, in words: "buildings and roads".
pub fn pick_label(pick: u32) -> String {
    let v: Vec<&str> = [
        (PICK_BUILDINGS, "buildings"),
        (PICK_ROADS, "roads"),
        (PICK_PROPS, "props"),
    ]
    .iter()
    .filter(|(b, _)| pick & b != 0)
    .map(|(_, n)| *n)
    .collect();
    match v.len() {
        0 => "nothing".into(),
        1 => v[0].into(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

/// What clearing a box would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClearPreview {
    pub buildings: Vec<BuildingId>,
    pub roads: Vec<RoadId>,
    /// Props (by number) taken away (Section 80).
    pub props: Vec<u32>,
    /// What the filter picked but stays, and why.
    pub kept: Vec<(String, String)>,
    /// The price (Management), pence.
    pub cost_p: i64,
}

impl ClearPreview {
    /// One line for the tool: "would demolish 2 buildings and remove 1
    /// road; 1 left: Cottage 3 (2 people live there)".
    pub fn line(&self, w: &World) -> String {
        let mut done = Vec::new();
        if !self.buildings.is_empty() {
            done.push(format!(
                "demolish {} building{}",
                self.buildings.len(),
                if self.buildings.len() == 1 { "" } else { "s" }
            ));
        }
        if !self.roads.is_empty() {
            done.push(format!(
                "remove {} road{}",
                self.roads.len(),
                if self.roads.len() == 1 { "" } else { "s" }
            ));
        }
        if !self.props.is_empty() {
            done.push(format!(
                "take away {} prop{}",
                self.props.len(),
                if self.props.len() == 1 { "" } else { "s" }
            ));
        }
        let mut s = if done.is_empty() {
            "nothing to clear".to_string()
        } else {
            format!("would {}", done.join(" and "))
        };
        if self.cost_p > 0 {
            s.push_str(&format!(", {}", w.pounds_of_day(self.cost_p)));
        }
        // Businesses that close as their premises come down (Section 94).
        let closing: Vec<String> = self
            .buildings
            .iter()
            .flat_map(|b| w.places.iter().filter(move |p| p.building == *b))
            .filter(|p| p.kind != PlaceKind::Home && w.business_at(p.id).is_some())
            .map(|p| format!("{} closes", p.name))
            .collect();
        if !closing.is_empty() {
            s.push_str(&format!(
                "; {} (staff laid off, stock sold off)",
                closing.join(", ")
            ));
        }
        if !self.kept.is_empty() {
            let why: Vec<String> = self
                .kept
                .iter()
                .map(|(n, r)| format!("{n} ({r})"))
                .collect();
            s.push_str(&format!("; {} left: {}", self.kept.len(), why.join("; ")));
        }
        s
    }
}

fn in_box(p: PosMm, lo: PosMm, hi: PosMm) -> bool {
    p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y
}

fn corners(a: PosMm, b: PosMm) -> (PosMm, PosMm) {
    (
        PosMm::new(a.x.min(b.x), a.y.min(b.y), 0),
        PosMm::new(a.x.max(b.x), a.y.max(b.y), 0),
    )
}

impl World {
    /// Was `b` demolished?
    pub fn demolished(&self, b: BuildingId) -> bool {
        self.demolition
            .gone
            .binary_search_by_key(&b, |d| d.building)
            .is_ok()
    }

    /// When `b` was demolished, if it was.
    pub fn demolished_at(&self, b: BuildingId) -> Option<Tick> {
        self.demolition
            .gone
            .iter()
            .find(|d| d.building == b)
            .map(|d| d.at)
    }

    pub(crate) fn places_of(&self, b: BuildingId) -> Vec<PlaceId> {
        self.places
            .iter()
            .filter(|p| p.building == b)
            .map(|p| p.id)
            .collect()
    }

    /// Its floor area, m² (footprint by storeys).
    fn building_floor_m2(&self, b: BuildingId) -> i64 {
        let Some(f) = self.graph.footprints.iter().find(|f| f.building == b) else {
            return 0;
        };
        let storeys = self
            .building_defs
            .get(b.index())
            .and_then(|d| self.find_def(d))
            .map_or(1, |d| crate::works::storeys(&d) as i64);
        let annexes: i64 = self
            .modules
            .list
            .iter()
            .filter(|m| m.building == b)
            .map(|m| (m.footprint().area_mm2() / 1_000_000) as i64)
            .sum();
        (f.area_mm2() / 1_000_000) as i64 * storeys + annexes
    }

    /// What demolishing `b` costs (Management), pence.
    pub fn demolish_p(&self, b: BuildingId) -> i64 {
        self.building_floor_m2(b) * DEMOLISH_P_PER_M2
    }

    /// Why `b` may not be demolished now, or None if it may.
    pub fn demolish_refusal(&self, b: BuildingId) -> Option<String> {
        let Some(bld) = self.buildings.get(b.index()) else {
            return Some(format!("there is no building {b}"));
        };
        let name = &bld.name;
        if self.demolished(b) {
            return Some(format!("{name} is already demolished"));
        }
        let places = self.places_of(b);
        if places
            .iter()
            .any(|p| matches!(self.place(*p).kind, PlaceKind::Gateway | PlaceKind::Region))
        {
            return Some("the road to the wider region stays".to_string());
        }
        if self.protected(b) {
            return Some(format!(
                "{name} is protected: lift its protection first (Shift+End)"
            ));
        }
        // A road the player joined to one of its doors would be broken
        // (review): that road goes first.
        for a in &bld.accesses {
            let n = self.accesses[a.index()].node;
            if let Some(r) = self.graph.adjacency[n.index()].iter().find_map(|e| {
                let e = self.graph.edge(*e);
                if e.removed {
                    None
                } else {
                    e.road
                }
            }) {
                return Some(format!(
                    "{} joins its door: remove that road first",
                    self.roads[r.index()].name
                ));
            }
        }
        if self.project_on(b).is_some_and(|p| p.active()) {
            return Some(format!("works are under way at {name}"));
        }
        if places.is_empty() || places.iter().any(|p| !may_come_down(self.place(*p).kind)) {
            return Some(format!(
                "{name} is a public building: for now only homes, shops, pubs, workshops, carriers' yards, post offices, churches, schools, surgeries, fire stations, stations, stops and farmyards can be demolished"
            ));
        }
        if let Some(why) = self.business_refusal(&places, name) {
            return Some(why);
        }
        let living: usize = self
            .households
            .iter()
            .filter(|h| places.contains(&h.home))
            .map(|h| h.members.len())
            .sum();
        if living > 0 {
            return Some(format!(
                "{living} {} at {name}",
                if living == 1 {
                    "person lives"
                } else {
                    "people live"
                }
            ));
        }
        if self
            .tenure
            .holdings
            .iter()
            .any(|h| places.contains(&h.home))
        {
            return Some(format!("{name} is still held by a household"));
        }
        if places
            .iter()
            .any(|p| self.home_under_repair(*p) || self.redevelop_holds(*p))
        {
            return Some(format!("works are under way at {name}"));
        }
        let there = self.residents.iter().any(|r| match &r.state {
            ResState::At(p) => places.contains(p),
            ResState::Walking(t) | ResState::Driving(t) => {
                places.contains(&t.to) || places.contains(&t.from)
            }
            ResState::Riding { to, .. } => places.contains(to),
            _ => false,
        });
        if there {
            return Some(format!("someone is at {name} or on the way there"));
        }
        if self.works.mode == WorksMode::Management {
            let keeper = self.keeper_of(b);
            if keeper != Keeper::Parish {
                return Some(format!(
                    "{} {} {name}: in Management only they could pull it down",
                    self.keeper_label(keeper),
                    match keeper {
                        Keeper::Business(_) => "keeps",
                        _ => "keep",
                    }
                ));
            }
        }
        None
    }

    /// The first vacancy called `title` where the premises still stand.
    pub fn open_job_titled(&self, title: &str) -> Option<usize> {
        self.jobs.iter().position(|j| {
            j.holder.is_none() && j.title == title && self.place(j.place).kind != PlaceKind::Gone
        })
    }

    /// Why the business at `places` cannot be wound down now (Section 94).
    fn business_refusal(&self, places: &[PlaceId], name: &str) -> Option<String> {
        let today = ec_sim_core::time::day_of(self.tick);
        for p in places {
            let kind = self.place(*p).kind;
            if kind == PlaceKind::Home {
                continue;
            }
            if self.shut_for_repairs(*p) {
                return Some(format!(
                    "{name} is shut for flood repairs: wait until they are done"
                ));
            }
            // A carrier's yard: its handcart must be home with nothing to
            // fetch (Section 95).
            if let Some(cart) = self.business_at(*p).and_then(|b| self.business(b).cart) {
                if self
                    .shipments
                    .iter()
                    .any(|x| x.cart == cart && delivery_coming(x))
                {
                    return Some(format!(
                        "{name}'s handcart has a delivery on: let it finish"
                    ));
                }
                if self
                    .finance
                    .orders
                    .iter()
                    .any(|o| o.cart == Some(cart) && o.reserved())
                {
                    return Some(format!(
                        "crates are ordered for {name}'s handcart to fetch: wait until they are in"
                    ));
                }
            }
            // A school: not while more places there wait on a vote.
            if kind == PlaceKind::School
                && self
                    .shared
                    .expansions
                    .iter()
                    .any(|x| x.school == *p && x.outcome == crate::shared::Outcome::Waiting)
            {
                return Some(format!(
                    "a proposal for more places at {name} waits on the councils' vote: decline it first"
                ));
            }
            // A railway station or bus stop: not while it is in use
            // (Section 98).
            if matches!(
                kind,
                PlaceKind::Station
                    | PlaceKind::BusStop
                    | PlaceKind::MetroStation
                    | PlaceKind::TramStop
            ) {
                if let Some(why) = self
                    .line_stop_busy(*p, name)
                    .or_else(|| self.stop_in_use(*p, name))
                {
                    return Some(why);
                }
            }
            // A farmyard: not while its hands or shepherd are out, its
            // harvest is under way, its grain waits for the lorry or its
            // flock cannot be sold (Section 101).
            if kind == PlaceKind::Farm {
                if let Some(why) = self.farm_busy(*p, name) {
                    return Some(why);
                }
            }
            // A fire station: not while its engine is out (Section 97).
            if kind == PlaceKind::FireStation {
                if let Some(why) = self.fire_station_busy(*p, name) {
                    return Some(why);
                }
            }
            // A church: not with graves in its churchyard, nor a funeral
            // arranged there.
            if kind == PlaceKind::Church {
                let graves = self.graves_in(*p);
                if graves > 0 {
                    return Some(format!(
                        "{name} has {graves} {} in its churchyard: a churchyard is not cleared",
                        if graves == 1 { "grave" } else { "graves" }
                    ));
                }
                if self.funerals.open.iter().any(|f| {
                    f.place == *p && matches!(f.state, crate::funerals::FuneralState::Arranged)
                }) {
                    return Some(format!("a funeral is arranged at {name}"));
                }
            }
            if let Some(si) = self.shops.iter().position(|s| s.place == *p) {
                let sid = self.shops[si].id;
                if self
                    .shipments
                    .iter()
                    .any(|x| x.shop == sid && delivery_coming(x))
                {
                    return Some(format!("a delivery is on its way to {name}: let it arrive"));
                }
                let stall = self.community.days.iter().any(|o| {
                    o.stalls.iter().any(|st| {
                        st.shop == Some(sid)
                            && matches!(
                                st.phase,
                                crate::calendar::StallPhase::Booked
                                    | crate::calendar::StallPhase::Coming
                                    | crate::calendar::StallPhase::Trading
                                    | crate::calendar::StallPhase::Packed
                            )
                    })
                });
                if stall {
                    return Some(format!(
                        "{name} has a stall booked at a market: wait until the day is over"
                    ));
                }
            }
            if let Some(l) = self.community.list.iter().find(|l| {
                l.stopped.is_none()
                    && (l.weekly || l.first_day >= today)
                    && (l.venue == *p || l.wet_venue == Some(*p))
            }) {
                return Some(format!(
                    "{} is held at {name}: take it off the calendar first",
                    l.name
                ));
            }
        }
        None
    }

    /// Why the railway station or bus stop at `p` cannot come down now
    /// (Section 98): a train or bus still due to call, or anyone waiting
    /// there, on the way there or aboard to get off there.
    fn stop_in_use(&self, p: PlaceId, name: &str) -> Option<String> {
        if self.bus.runs.iter().any(|r| {
            r.calls
                .iter()
                .any(|c| c.stop == p && c.departed.is_none() && c.cancelled.is_empty())
        }) {
            return Some(format!(
                "a bus is due to call at {name}: wait until it has been"
            ));
        }
        if self.rail.runs.iter().any(|r| {
            r.phase != crate::rail::TrainPhase::Done
                && r.ran()
                && r.calls
                    .iter()
                    .any(|c| c.station == p && c.departed.is_none())
        }) {
            return Some(format!(
                "a train is due to call at {name}: wait until it has been"
            ));
        }
        // Those working in the towns with no car who reach a bus or train
        // only here would have no way to work (they keep their jobs only
        // while one stands).
        let stranded = self
            .residents
            .iter()
            .filter(|r| {
                r.state != ResState::Gone
                    && r.job.is_some_and(|j| self.is_regional_job(j))
                    && self.commuter_car(r.id).is_none()
            })
            .filter(|r| {
                let reach = self.walk_reach_built(self.place(r.home).node);
                // Not this one, nor one already down in the same clear
                // (the timetables are worked out again only after it).
                let near = |q: PlaceId| {
                    q != p
                        && self.place(q).kind != PlaceKind::Gone
                        && (q == r.home || reach[self.place(q).node.index()])
                };
                !((self.bus.enabled && self.bus_times().stops.iter().any(|s| near(s.0)))
                    || (self.rail.running && self.rail_times().stations.iter().any(|s| near(s.0))))
            })
            .filter(|r| self.transit_near_built(r.home))
            .count();
        if stranded > 0 {
            return Some(format!(
                "{stranded} {} in the towns with no car and no other bus or train within walking distance: {name} is their way to work",
                if stranded == 1 { "person works" } else { "people work" }
            ));
        }
        // Waiting elsewhere (another stop, the towns) for one to here.
        let queued = self.bus.waiting.iter().filter(|x| x.to == p).count()
            + self.rail.waiting.iter().filter(|x| x.to == p).count()
            + self
                .lines
                .waiting
                .iter()
                .filter(|x| x.to == p && x.at != p)
                .count();
        let using = queued
            + self
                .residents
                .iter()
                .filter(|r| match &r.state {
                    ResState::At(q) => *q == p,
                    ResState::Walking(t) | ResState::Driving(t) => t.to == p,
                    ResState::Riding { to, .. }
                    | ResState::Train { to, .. }
                    | ResState::Line { to, .. } => *to == p,
                    _ => false,
                })
                .count();
        if using > 0 {
            return Some(format!(
                "{using} {} waiting at {name} or on the way there: wait until it is quiet",
                if using == 1 {
                    "person is"
                } else {
                    "people are"
                }
            ));
        }
        None
    }

    /// Hours public staff at `p` worked since payday, paid now while the
    /// place is still a school or surgery: the grant from the county or
    /// the NHS to the council, and the wages from the council.
    fn public_hours_now(&mut self, p: PlaceId, grant: &str) {
        let due: Vec<(usize, ResidentId, JobId, u64)> = self
            .finance
            .accruals
            .iter()
            .enumerate()
            .filter(|(_, a)| self.jobs[a.job.index()].place == p)
            .map(|(i, a)| (i, a.resident, a.job, a.ticks))
            .collect();
        let council = self.council_of_place(p);
        for (_, r, j, ticks) in &due {
            let rate = crate::content::wage_rate_p(&self.jobs[j.index()].title);
            let want = *ticks as i64 * rate / ec_sim_core::TICKS_PER_HOUR as i64;
            if want <= 0 {
                continue;
            }
            let got = self.move_money(Account::External, council, want, grant, None);
            self.book_mut(council).grant_p += got;
            let h = self.resident(*r).household;
            let paid = self.move_money(council, Account::Household(h), want, "wages", None);
            self.budget_mut(h).week.wages_p += paid;
            self.book_mut(council).school_wages_p += paid;
        }
        for (i, ..) in due.iter().rev() {
            self.finance.accruals.remove(*i);
        }
    }

    /// A school's or surgery's service ends with it (Section 96): places
    /// shared with another council end, children waiting for a place there
    /// wait no more (they are offered another school, or none, as any child
    /// is), and appointments booked there are called off and booked again
    /// elsewhere. What happened, for the message.
    fn services_end(&mut self, p: PlaceId, name: &str) -> Vec<String> {
        let mut said = Vec::new();
        match self.place(p).kind {
            PlaceKind::School => {
                self.public_hours_now(p, "county education grant");
                let ended: Vec<crate::shared::Agreement> = self
                    .shared
                    .agreements
                    .iter()
                    .filter(|a| a.school == p)
                    .cloned()
                    .collect();
                self.shared.agreements.retain(|a| a.school != p);
                // What the partner still owed is settled as far as it can be;
                // the rest is written off, and said.
                for a in &ended {
                    if a.owed_p <= 0 {
                        continue;
                    }
                    let paid = self.move_money(
                        a.partner,
                        a.host,
                        a.owed_p,
                        &format!("places owed at {name}, settled as it closed"),
                        None,
                    );
                    said.push(format!(
                        "{} owed for shared places settled{}",
                        self.money_of_day(paid),
                        if paid < a.owed_p {
                            format!(", {} written off", self.money_of_day(a.owed_p - paid))
                        } else {
                            String::new()
                        }
                    ));
                }
                self.shared.waiting.retain(|(s, _)| *s != p);
                self.shared.extra_seats.retain(|(s, _)| *s != p);
                for a in &ended {
                    said.push(format!(
                        "{} places shared with {} ended",
                        a.seats,
                        self.council_label(a.partner)
                    ));
                }
                // Its pupils look again at the household's next upkeep.
                let mut pupils = 0;
                for r in self.residents.iter_mut().filter(|r| r.school == Some(p)) {
                    r.school = None;
                    pupils += 1;
                }
                self.school_roll = None;
                if pupils > 0 {
                    said.push(format!(
                        "{pupils} {} go to another school, or none",
                        if pupils == 1 { "pupil" } else { "pupils" }
                    ));
                }
            }
            PlaceKind::Surgery => {
                self.public_hours_now(p, "NHS practice funding");
                let n = self.surgery_calls_off(p, &format!("{name} came down"));
                if n > 0 {
                    said.push(format!(
                        "{n} {} called off and booked again elsewhere",
                        if n == 1 {
                            "appointment"
                        } else {
                            "appointments"
                        }
                    ));
                }
            }
            PlaceKind::FireStation => {
                said.extend(self.fire_station_closes(p, name));
            }
            PlaceKind::Farm => {
                said.extend(self.farm_closes(p, name));
            }
            // Trains or buses stop calling there (the timetable is worked
            // out again from the stations and stops left); everyone who
            // might have used it plans the rest of the day again.
            PlaceKind::Station => {
                let left = self
                    .rail_times()
                    .stations
                    .iter()
                    .filter(|s| s.0 != p && self.place(s.0).kind != PlaceKind::Gone)
                    .count();
                let served = self.rail_times().stations.iter().any(|s| s.0 == p);
                if served {
                    said.push(if left == 0 {
                        format!("no train calls now that {name} is gone")
                    } else {
                        format!("trains no longer call at {name}")
                    });
                }
                self.replan_travellers();
            }
            PlaceKind::MetroStation | PlaceKind::TramStop => {
                said.extend(self.line_stop_closes(p, name));
            }
            PlaceKind::BusStop => {
                let times = self.bus_times();
                let served = times.offset(p).is_some();
                let left = times
                    .stops
                    .iter()
                    .filter(|s| s.0 != p && self.place(s.0).kind != PlaceKind::Gone)
                    .count();
                if served {
                    said.push(if left == 0 {
                        format!("no bus calls now that {name} is gone")
                    } else {
                        format!("buses no longer call at {name}")
                    });
                }
                self.replan_travellers();
            }
            _ => {}
        }
        said
    }

    /// Every household with someone who might go by bus or train plans
    /// the rest of its day again (a stop or station came down).
    fn replan_travellers(&mut self) {
        let mut hs: Vec<HouseholdId> = self
            .residents
            .iter()
            .filter(|r| r.state != ResState::Gone && self.rides_bus(r.id))
            .map(|r| r.household)
            .collect();
        hs.sort();
        hs.dedup();
        let t = self.tick;
        for h in hs {
            self.schedule(t, crate::world::Event::Replan { household: h });
        }
    }

    /// Winds down the businesses at `b` (Section 94): wages worked are
    /// paid, orders with the wholesaler called off, the stock on the shelf
    /// sold off, what is left in hand goes to the owner (or the council if
    /// it has none), and everyone working there is out of work. What
    /// happened, for the message.
    fn wind_down(&mut self, b: BuildingId) -> Vec<String> {
        let mut said = Vec::new();
        for p in self.places_of(b) {
            if self.place(p).kind == PlaceKind::Home {
                continue;
            }
            let place_name = self.place(p).name.clone();
            said.extend(self.services_end(p, &place_name));
            let jobs: Vec<JobId> = self
                .jobs
                .iter()
                .filter(|j| j.place == p)
                .map(|j| j.id)
                .collect();
            if let Some(biz) = self.business_at(p) {
                let owner = self.owner_of(biz);
                let acct = self.business_account(biz);
                // Wages for time worked, now rather than on payday.
                let due: Vec<(usize, ResidentId, JobId, u64)> = self
                    .finance
                    .accruals
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| jobs.contains(&a.job))
                    .map(|(i, a)| (i, a.resident, a.job, a.ticks))
                    .collect();
                // Work done for the region since payday is sold now, as
                // payday would (joinery, haulage).
                let rate = match self.business(biz).kind {
                    ec_sim_economy::finance::BusinessKind::Workshop => {
                        crate::economy::JOINERY_P_PER_HOUR
                    }
                    ec_sim_economy::finance::BusinessKind::Carrier => {
                        crate::economy::HAULAGE_P_PER_HOUR
                    }
                    _ => 0,
                };
                let worked: u64 = due.iter().map(|d| d.3).sum();
                let sold = worked as i64 * rate / ec_sim_core::TICKS_PER_HOUR as i64;
                if sold > 0 {
                    let reason = match self.business(biz).kind {
                        ec_sim_economy::finance::BusinessKind::Workshop => {
                            "joinery sold to the region"
                        }
                        _ => "regional haulage",
                    };
                    let paid = self.move_money(Account::External, acct, sold, reason, None);
                    self.finance.businesses[biz.index()].week.takings_p += paid;
                }
                let mut short = 0;
                for (_, r, j, ticks) in due.iter() {
                    if self.is_proprietor_job(*j) {
                        continue;
                    }
                    let rate = crate::content::wage_rate_p(&self.jobs[j.index()].title);
                    let want = *ticks as i64 * rate / ec_sim_core::TICKS_PER_HOUR as i64;
                    let h = self.resident(*r).household;
                    let paid = self.move_money(acct, Account::Household(h), want, "wages", None);
                    self.budget_mut(h).week.wages_p += paid;
                    let wk = &mut self.finance.businesses[biz.index()].week;
                    wk.wages_p += paid;
                    wk.wages_short_p += want - paid;
                    if paid < want {
                        short += want - paid;
                        let note = format!(
                            "paid {} of {} wages: {place_name} closed short of money",
                            self.money_of_day(paid),
                            self.money_of_day(want)
                        );
                        let t = self.tick;
                        let res = &mut self.residents[r.index()];
                        res.exception(t, note.clone());
                        res.last_note = note;
                    }
                }
                if short > 0 {
                    said.push(format!("{} of wages short", self.money_of_day(short)));
                }
                for (i, ..) in due.iter().rev() {
                    self.finance.accruals.remove(*i);
                }
                if let Some(sid) = self.business(biz).shop {
                    let mut called_off = 0;
                    for o in self.finance.orders.iter_mut() {
                        if o.shop == sid && o.reserved() {
                            o.cancelled = true;
                            called_off += 1;
                        }
                    }
                    let units = self.shops[sid.index()].shelf_units;
                    if units > 0 {
                        self.shops[sid.index()].shelf_units = 0;
                        self.transfer(
                            crate::model::Ledger::Stock,
                            Account::Shelf(sid),
                            Account::External,
                            units,
                            CLOSING_STOCK,
                            None,
                        );
                    }
                    if units > 0 || called_off > 0 {
                        said.push(format!(
                            "{units} units of stock sold off{}",
                            if called_off > 0 {
                                format!(", {called_off} orders called off")
                            } else {
                                String::new()
                            }
                        ));
                    }
                }
                // An overdraft (a farm's, between harvests) is repaid by
                // the owner from their savings, keeping back
                // [`OWNER_KEEPS_P`] to live on; the bank writes off the
                // rest (Section 101).
                if let Account::Business(x) = acct {
                    let owing = -self.business(x).cash_p;
                    if owing > 0 {
                        let from_owner = match owner {
                            Some(h) => self.move_money(
                                Account::Household(h),
                                acct,
                                owing.min(
                                    (self.households[h.index()].cash_p - OWNER_KEEPS_P).max(0),
                                ),
                                "overdraft repaid as the business closed",
                                None,
                            ),
                            None => 0,
                        };
                        let rest = owing - from_owner;
                        if rest > 0 {
                            self.move_money(
                                Account::External,
                                acct,
                                rest,
                                "overdraft written off by the bank",
                                None,
                            );
                        }
                        said.push(format!(
                            "an overdraft of {} {}",
                            self.money_of_day(owing),
                            if rest == 0 {
                                "repaid by the owner".to_string()
                            } else if from_owner > 0 {
                                format!(
                                    "repaid by the owner as far as they could, {} written off",
                                    self.money_of_day(rest)
                                )
                            } else {
                                "written off by the bank".to_string()
                            }
                        ));
                    }
                }
                let left = self.balance(acct).min(match acct {
                    Account::Business(x) => self.business(x).cash_p,
                    _ => i64::MAX,
                });
                let to = match owner {
                    Some(h) => Account::Household(h),
                    None => self.council_of_place(p),
                };
                let paid = self.move_money(acct, to, left, CLOSING_MONEY, None);
                if paid > 0 {
                    said.push(format!(
                        "{} in hand to {}",
                        self.money_of_day(paid),
                        match owner {
                            Some(h) => self.households[h.index()].name.clone(),
                            None => self.council_label(to),
                        }
                    ));
                }
            }
            let mut out = 0;
            for j in jobs {
                let Some(r) = self.jobs[j.index()].holder.take() else {
                    continue;
                };
                if let Ok(i) = self.finance.on_shift.binary_search_by_key(&r, |e| e.0) {
                    self.finance.on_shift.remove(i);
                }
                let t = self.tick;
                let res = &mut self.residents[r.index()];
                res.job = None;
                res.seeking_work = true;
                let note = format!("out of work: {place_name} closed and came down");
                res.exception(t, note.clone());
                if !res.last_note.contains("closed short of money") {
                    res.last_note = note;
                }
                out += 1;
            }
            if out > 0 {
                said.push(format!(
                    "{out} {} out of work",
                    if out == 1 { "person" } else { "people" }
                ));
            }
        }
        said
    }

    /// Takes `b` down (checked by the caller). What winding down its
    /// business did, if it had one.
    fn knock_down(&mut self, b: BuildingId) -> Vec<String> {
        let name = self.buildings[b.index()].name.clone();
        let said = self.wind_down(b);
        // Anyone still meaning to go there today re-plans the day without
        // it (as when flood water shuts a place).
        let gone = self.places_of(b);
        let mut hs: Vec<HouseholdId> = self
            .residents
            .iter()
            .filter(|r| {
                r.plan
                    .iter()
                    .skip(r.plan_idx as usize)
                    .any(|a| gone.contains(&a.dest))
            })
            .map(|r| r.household)
            .collect();
        hs.sort();
        hs.dedup();
        let t = self.tick;
        for h in hs {
            self.schedule(t, crate::world::Event::Replan { household: h });
        }
        // Its doors, and the landings above them.
        let mut nodes: Vec<NodeId> = self.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| self.accesses[a.index()].node)
            .collect();
        let mut i = 0;
        while i < nodes.len() {
            let n = nodes[i];
            for e in self.graph.adjacency[n.index()].clone() {
                let edge = self.graph.edge(e);
                if edge.removed || edge.kind != EdgeKind::Stair {
                    continue;
                }
                let o = if edge.a == n { edge.b } else { edge.a };
                if !nodes.contains(&o) {
                    nodes.push(o);
                }
            }
            i += 1;
        }
        for n in &nodes {
            for e in self.graph.adjacency[n.index()].clone() {
                let k = self.graph.edge(e).kind;
                if matches!(k, EdgeKind::Footpath | EdgeKind::Yard | EdgeKind::Stair) {
                    self.graph.edges[e.index()].removed = true;
                }
            }
            self.graph.nodes[n.index()].label = GONE_NODE.to_string();
        }
        self.graph.footprints.retain(|f| f.building != b);
        // Its modules (annexes) come down with it (Section 96).
        self.modules.list.retain(|m| m.building != b);
        for p in self.places_of(b) {
            self.places[p.index()].kind = PlaceKind::Gone;
            if let Ok(i) = self.tenure.council.binary_search(&p) {
                self.tenure.council.remove(i);
            }
            self.tenure.unsold.retain(|(h, _)| *h != p);
        }
        self.placement.placed.retain(|x| x.building != b);
        for z in self.zoning.zones.iter_mut() {
            for plot in z.plots.iter_mut() {
                if plot.building == Some(b) {
                    plot.building = None;
                }
            }
        }
        self.condition_note(b, "demolished".to_string());
        let at = self.tick;
        let i = self.demolition.gone.partition_point(|d| d.building < b);
        self.demolition
            .gone
            .insert(i, Demolished { building: b, at });
        let _ = name;
        said
    }

    /// `Demolish`.
    pub(crate) fn cmd_demolish(&mut self, b: BuildingId) -> Result<String, String> {
        if let Some(why) = self.demolish_refusal(b) {
            return Err(why);
        }
        let name = self.buildings[b.index()].name.clone();
        let said = self.knock_down(b);
        self.network_changed();
        Ok(if said.is_empty() {
            format!("demolished {name}")
        } else {
            format!("demolished {name}; closing: {}", said.join(", "))
        })
    }

    /// What clearing the box `a`-`b` of `pick` would do.
    pub fn preview_clear(&self, a: PosMm, b: PosMm, pick: u32) -> ClearPreview {
        let (lo, hi) = corners(a, b);
        let mut out = ClearPreview::default();
        if pick & PICK_BUILDINGS != 0 {
            let mut inside: Vec<&Footprint> = self
                .graph
                .footprints
                .iter()
                .filter(|f| f.corners().iter().all(|c| in_box(*c, lo, hi)))
                .collect();
            inside.sort_by_key(|f| f.building);
            // In Management one council pays for a clear: what stands in
            // another council's villages is left (review).
            let mut payer = None;
            for f in inside {
                let refusal = self.demolish_refusal(f.building).or_else(|| {
                    if self.works.mode != WorksMode::Management {
                        return None;
                    }
                    let c = self.council_of_building(f.building);
                    match payer {
                        None => {
                            payer = Some(c);
                            None
                        }
                        Some(p) if p == c => None,
                        Some(_) => {
                            Some("in another council's village: clear it on its own".to_string())
                        }
                    }
                });
                match refusal {
                    None => {
                        out.buildings.push(f.building);
                        out.cost_p += self.demolish_p(f.building);
                    }
                    Some(why) => {
                        // Only the region's road end is skipped quietly.
                        if !self.places_of(f.building).iter().any(|p| {
                            matches!(self.place(*p).kind, PlaceKind::Gateway | PlaceKind::Region)
                        }) {
                            out.kept
                                .push((self.buildings[f.building.index()].name.clone(), why));
                        }
                    }
                }
            }
        }
        if pick & PICK_ROADS != 0 {
            // Roads are judged on a copy with the buildings already gone,
            // each after the ones before it; copied only once a road in the
            // box needs judging (review: the preview runs as the cursor
            // moves).
            let mut copy: Option<World> = None;
            let ids: Vec<RoadId> = self
                .roads
                .iter()
                .filter(|r| !r.removed)
                .map(|r| r.id)
                .collect();
            for r in ids {
                let edges = self.road_edges(r);
                if edges.is_empty()
                    || !edges.iter().all(|e| {
                        let e = self.graph.edge(*e);
                        in_box(self.graph.node(e.a).pos, lo, hi)
                            && in_box(self.graph.node(e.b).pos, lo, hi)
                    })
                {
                    continue;
                }
                let name = self.roads[r.index()].name.clone();
                let w = copy.get_or_insert_with(|| {
                    let mut w = self.clone();
                    for b in &out.buildings {
                        w.knock_down(*b);
                    }
                    w.network_changed();
                    w
                });
                // Doors that open onto it, of what still stands.
                let on_it: std::collections::BTreeSet<NodeId> = edges
                    .iter()
                    .flat_map(|e| {
                        let e = self.graph.edge(*e);
                        [e.a, e.b]
                    })
                    .collect();
                let doors = w
                    .places
                    .iter()
                    .filter(|p| {
                        !matches!(
                            p.kind,
                            PlaceKind::Gone | PlaceKind::Gateway | PlaceKind::Region
                        )
                    })
                    .filter(|p| {
                        let n = w.accesses[p.access.index()].node;
                        w.graph.adjacency[n.index()].iter().any(|e| {
                            let e = w.graph.edge(*e);
                            !e.removed
                                && matches!(e.kind, EdgeKind::Footpath | EdgeKind::Yard)
                                && (on_it.contains(&e.a) || on_it.contains(&e.b))
                        })
                    })
                    .count();
                if doors > 0 {
                    out.kept.push((
                        name,
                        format!(
                            "{doors} door{} open onto it",
                            if doors == 1 { "" } else { "s" }
                        ),
                    ));
                    continue;
                }
                match w.preview_remove_road(r) {
                    Err(e) => out.kept.push((name, e)),
                    Ok(rep) if !rep.cut_off.is_empty() || !rep.deliveries_cut.is_empty() => {
                        let n = rep.cut_off.len() + rep.deliveries_cut.len();
                        out.kept.push((
                            name,
                            format!("{n} door{} would be cut off", if n == 1 { "" } else { "s" }),
                        ));
                    }
                    Ok(_) => {
                        for e in w.road_edges(r) {
                            w.graph.edges[e.index()].removed = true;
                        }
                        w.roads[r.index()].removed = true;
                        out.roads.push(r);
                    }
                }
            }
        }
        if pick & PICK_PROPS != 0 {
            for (i, _, f) in self.props_standing() {
                if f.corners().iter().all(|c| in_box(*c, lo, hi)) {
                    out.props.push(i);
                }
            }
            // Paid as taking each away by hand (review).
            if self.works.mode == WorksMode::Management {
                out.cost_p += self.props_removal_p(&out.props);
            }
        }
        out
    }

    /// `ClearArea`.
    pub(crate) fn cmd_clear_area(
        &mut self,
        a: PosMm,
        b: PosMm,
        pick: u32,
    ) -> Result<String, String> {
        if pick & (PICK_BUILDINGS | PICK_ROADS | PICK_PROPS) == 0 {
            return Err("pick buildings, roads or props to clear".into());
        }
        let pv = self.preview_clear(a, b, pick);
        if pv.buildings.is_empty() && pv.roads.is_empty() && pv.props.is_empty() {
            return Err(match pv.kept.is_empty() {
                true => format!("no {} wholly inside the area", pick_label(pick)),
                false => format!("nothing can be cleared: {}", pv.line(self)),
            });
        }
        let line = pv.line(self).replacen("would ", "", 1);
        let said = self.apply_clear(&pv, pick)?;
        let mut m = format!("cleared {}: {line}", pick_label(pick));
        for x in said {
            m.push_str("; ");
            m.push_str(&x);
        }
        Ok(m)
    }

    /// Carries out a clearing preview whole, or changes nothing (review):
    /// the work is done on a copy, kept only if every part of it went.
    pub(crate) fn apply_clear(
        &mut self,
        pv: &ClearPreview,
        pick: u32,
    ) -> Result<Vec<String>, String> {
        let _ = pick;
        let mut c = self.clone();
        let mut said = Vec::new();
        for bld in &pv.buildings {
            if let Some(why) = c.demolish_refusal(*bld) {
                return Err(why);
            }
            let name = c.buildings[bld.index()].name.clone();
            let s = c.knock_down(*bld);
            if !s.is_empty() {
                said.push(format!("{name} closed: {}", s.join(", ")));
            }
        }
        if !pv.buildings.is_empty() {
            c.network_changed();
        }
        for r in &pv.roads {
            if c.roads.get(r.index()).is_none() {
                return Err(format!("there is no road {r}"));
            }
            c.cmd_remove_road(*r)?;
        }
        for p in &pv.props {
            c.cmd_remove_prop(*p)?;
        }
        *self = c;
        Ok(said)
    }

    /// The works quote for demolishing (SYS-16).
    pub(crate) fn demolition_quote(&self, c: &Command) -> Option<Quote> {
        let (what, p, at) = match c {
            Command::Demolish { building } => {
                if self.demolish_refusal(*building).is_some() {
                    return None;
                }
                (
                    format!("{} demolished", self.buildings[building.index()].name),
                    self.demolish_p(*building),
                    self.council_of_building(*building),
                )
            }
            Command::ClearArea { a, b, pick } => {
                let pv = self.preview_clear(*a, *b, *pick);
                let payer = match (pv.buildings.first(), pv.props.first()) {
                    (Some(b), _) => self.council_of_building(*b),
                    // Props only: the council where the first one stands.
                    (None, Some(p)) => self.council_at(self.props.list[*p as usize].at),
                    (None, None) => return None,
                };
                let mut what = Vec::new();
                if !pv.buildings.is_empty() {
                    what.push(format!("{} buildings demolished", pv.buildings.len()));
                }
                if !pv.props.is_empty() {
                    what.push(format!("{} props taken away", pv.props.len()));
                }
                (what.join(" and "), pv.cost_p, payer)
            }
            _ => return None,
        };
        if p == 0 {
            return None;
        }
        Some(Quote {
            what,
            p,
            lights: None,
            crossings: vec![],
            payer: at,
            grant: None,
        })
    }

    /// Every demolished building is gone from the map and its places with
    /// it.
    pub(crate) fn demolition_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for d in &self.demolition.gone {
            let b = d.building;
            if b.index() >= self.buildings.len() {
                v.push(format!("demolished {b} does not exist"));
                continue;
            }
            if self.graph.footprints.iter().any(|f| f.building == b) {
                v.push(format!("demolished {b} still has a footprint"));
            }
            if self
                .places
                .iter()
                .any(|p| p.building == b && p.kind != PlaceKind::Gone)
            {
                v.push(format!("demolished {b} still has a place in use"));
            }
            if self
                .households
                .iter()
                .any(|h| !h.members.is_empty() && self.place(h.home).building == b)
            {
                v.push(format!("someone lives in demolished {b}"));
            }
        }
        for p in &self.places {
            if p.kind == PlaceKind::Gone && !self.demolished(p.building) {
                v.push(format!("{} is gone but its building stands", p.id));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "demolition_tests.rs"]
mod demolition_tests;
