//! The regional economy, part 1 (SYS-08/SYS-09/SYS-10; G1 decisions 5, 7
//! and 9): households move in on their own while the region wants homes,
//! they bring a spread of savings and, often, their own cars, and villagers
//! looking for work find posts in the towns at the rate people really do.
//!
//! Off by default (no `regional` chunk): every earlier world, report and
//! save is unchanged. A new game village turns it on.
//!
//! **Housing demand.** England is short of homes, so a new home in a village
//! within reach of work is taken as soon as it is finished (sold before it
//! is built), as before. A home that falls empty is re-let after the usual
//! gap between tenants: 24 days in England (Goodlord rental index, November
//! 2025), which is 44 hours of game time at a villager year every 28 days.
//! Families and working people come only while work is within reach of the
//! home: a free job in the village, a road to the towns, or a bus stop.
//! Otherwise only retired people move in, and the panel says why. The
//! player's "no new households" (N) still closes the village.
//!
//! **Savings** (FCA Financial Lives 2024, investible assets): of working-age
//! households, 10% have nothing put by, 19% less than £1,000, 28% £1,000 to
//! £9,999 and 43% £10,000 or more; of retired ones, 14% less than £1,000,
//! 18% £1,000 to £9,999 and 68% £10,000 or more. £10,000 or more is drawn
//! up to £50,000.
//!
//! **Cars** (Defra, Statistical Digest of Rural England, connectivity,
//! February 2025: households in smaller rural settlements): 8% have no car,
//! 33% one, 59% two or more (two here). A household never has more cars
//! than drivers (adults, 17 and over), and a lone adult walking in with
//! young children brings none (nobody rides as a passenger yet). Each car
//! is driven in from the towns by its driver along the regional road; the
//! rest of the household walks in from the county boundary.
//!
//! **Jobs** (Bank of England, Gomes 2009, "Labour market flows: facts from
//! the United Kingdom": 27.8% of unemployed people find work each quarter).
//! The towns no longer cap villagers at one post per four homes. Someone
//! looking for work with a way to get there (a car, the savings for one, or
//! the bus) finds a post on a given day with a chance of 4.55%, which is
//! 27.8% over a villager quarter (7 game days). Those with no way there
//! keep looking, and say why.

use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, SimRng, Tick};

/// The usual gap between tenants (24 days in England), in game time at a
/// villager year every 28 game days.
pub const REGIONAL_VOID: Tick = 24 * TICKS_PER_DAY * 28 / 365;
/// The chance, in ten-thousandths, that someone looking for work with a
/// way to the towns finds a post there on a given day: 27.8% a quarter.
pub const JOB_FIND_PER_10K: u64 = 455;
/// Game days in a villager quarter.
pub const QUARTER_DAYS: u64 = 7;
/// Of newcomers who want work, how many in a thousand move with a job (in
/// the towns) already: all but the unemployed, 4.6% (ONS, July to
/// September 2026).
pub const ARRIVE_EMPLOYED_PER_1000: u64 = 954;

/// A unit of food (a person's day) at a supermarket in the towns: 10% over
/// the village shop's wholesale cost (£4.00), so below the village shop's
/// usual price, as a big supermarket is (game figure, provisional).
pub const TOWNS_PRICE_P: i64 = 440;
/// The stop at the supermarket on the way home.
pub const TOWNS_SHOP_TIME: Tick = 20 * 60;

/// Savings bands: (share in percent, lowest, highest) in pence, in turn.
pub const SAVINGS_WORKING: [(u64, i64, i64); 4] = [
    (10, 0, 0),
    (19, 100, 99_900),
    (28, 100_000, 999_900),
    (43, 1_000_000, 5_000_000),
];
pub const SAVINGS_RETIRED: [(u64, i64, i64); 3] = [
    (14, 0, 99_900),
    (18, 100_000, 999_900),
    (68, 1_000_000, 5_000_000),
];
/// Cars a household brings: (share in percent, cars).
pub const CARS: [(u64, usize); 3] = [(8, 0), (33, 1), (59, 2)];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegionalBook {
    /// Households that moved in while this was on.
    pub households: u32,
    /// Of them, retired households that came because work was out of reach
    /// (a working household would have come otherwise).
    pub retired_only: u32,
    pub cars: u32,
    pub savings_p: i64,
    /// Homes re-let after standing empty.
    pub relets: u32,
    /// Posts found in the towns, and days spent looking with a way there.
    pub posts: u32,
    pub looked_days: u32,
    /// Newcomers who moved with a job in the towns and took it up, and
    /// those who could not: a young child to mind, or no way to get there.
    pub jobs_brought: u32,
    pub jobs_lost_minding: u32,
    pub jobs_lost_no_way: u32,
}
persist_struct!(RegionalBook {
    households,
    retired_only,
    cars,
    savings_p,
    relets,
    posts,
    looked_days,
    jobs_brought,
    jobs_lost_minding,
    jobs_lost_no_way
});

/// Food bought in the towns (Section 25b). Saved after the rest of the
/// regional chunk and optional on load, so saves from part 1 still load.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TownsShopping {
    /// Stops at a supermarket in the towns on the way home from work, the
    /// units bought and what they cost.
    pub stops: u32,
    pub units: i64,
    pub spent_p: i64,
    /// The first shop households did on the way when moving in.
    pub moving_shops: u32,
    pub moving_units: i64,
    pub moving_p: i64,
}
persist_struct!(TownsShopping {
    stops,
    units,
    spent_p,
    moving_shops,
    moving_units,
    moving_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Regional {
    pub on: bool,
    /// Homes lived in at the last look, in ID order.
    pub lived: Vec<PlaceId>,
    /// Homes that have fallen empty, and when, in ID order.
    pub empty: Vec<(PlaceId, Tick)>,
    pub book: RegionalBook,
    /// Why nobody could come at the last look, or who could.
    pub note: Option<String>,
    /// Households moving in today (game day), who look for work from
    /// tomorrow.
    pub moving: Vec<(HouseholdId, u64)>,
    /// Newcomers who moved with a job in the towns, to start the day after
    /// they move in, in ID order.
    pub bringing: Vec<ResidentId>,
    /// Not in the `Regional` record itself: saved after it (see
    /// `save_chunk`).
    pub shopping: TownsShopping,
}

/// Field by field as part 1 saved it; `shopping` follows in the chunk.
impl ec_sim_core::codec::Persist for Regional {
    fn save(&self, e: &mut Enc) {
        e.tag("Regional");
        e.put(&self.on);
        e.put(&self.lived);
        e.put(&self.empty);
        e.put(&self.book);
        e.put(&self.note);
        e.put(&self.moving);
        e.put(&self.bringing);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.expect("Regional")?;
        Ok(Regional {
            on: d.get()?,
            lived: d.get()?,
            empty: d.get()?,
            book: d.get()?,
            note: d.get()?,
            moving: d.get()?,
            bringing: d.get()?,
            shopping: TownsShopping::default(),
        })
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.regional);
    e.nl();
    if w.regional.shopping != TownsShopping::default() {
        e.put(&w.regional.shopping);
        e.nl();
    }
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Regional, DecodeError> {
    let mut d = Dec::new(s);
    let mut r: Regional = d.get()?;
    if !d.at_end() {
        r.shopping = d.get()?;
    }
    Ok(r)
}

pub(crate) fn wanted(w: &World) -> bool {
    w.regional != Regional::default()
}

/// Draw from bands of (percent, low, high); percents add to 100.
fn band<T: Copy>(rng: &mut SimRng, bands: &[(u64, T, T)]) -> (T, T) {
    let mut roll = rng.below(100);
    for (pct, lo, hi) in bands {
        if roll < *pct {
            return (*lo, *hi);
        }
        roll -= pct;
    }
    let (_, lo, hi) = bands[bands.len() - 1];
    (lo, hi)
}

/// A household's savings on arrival, in whole pounds.
pub fn draw_savings(rng: &mut SimRng, retired: bool) -> i64 {
    let bands: &[(u64, i64, i64)] = if retired {
        &SAVINGS_RETIRED
    } else {
        &SAVINGS_WORKING
    };
    let (lo, hi) = band(rng, bands);
    let pounds = lo / 100 + rng.below(((hi - lo) / 100 + 1) as u64) as i64;
    pounds * 100
}

/// How many cars a household would like to bring.
pub fn draw_cars(rng: &mut SimRng) -> usize {
    let mut roll = rng.below(100);
    for (pct, n) in CARS {
        if roll < pct {
            return n;
        }
        roll -= pct;
    }
    2
}

/// Does this newcomer move with a job already?
pub fn arrives_employed(seed: u64, rid: ResidentId) -> bool {
    let mut rng = SimRng::stream(seed, "arrival_job", rid.0 as u64);
    rng.below(1000) < ARRIVE_EMPLOYED_PER_1000
}

/// Does someone looking for work with a way to the towns find a post today?
pub fn finds_post(seed: u64, rid: ResidentId, day: u64) -> bool {
    let mut rng = SimRng::stream(seed, "jobsearch", (day << 32) | rid.0 as u64);
    rng.below(10_000) < JOB_FIND_PER_10K
}

impl World {
    pub(crate) fn cmd_set_regional_economy(&mut self, on: bool) -> Result<String, String> {
        if on && !self.finance.enabled {
            return Err("the village keeps no accounts (its economy is off)".into());
        }
        if on && !self.transport.enabled {
            return Err("this map has no transport to the towns".into());
        }
        if on && self.gateway_place().is_none() {
            return Err("this map has no road to the wider region".into());
        }
        self.regional.on = on;
        if !on {
            return Ok("the regional economy is off: newcomers come only while the village welcomes them (N)".into());
        }
        self.regional.lived = self.lived_in_homes();
        let mut msg = "the regional economy is on: households move in on their own while the \
                       region wants homes, with their own savings and cars; work in the towns \
                       is found at the usual rate"
            .to_string();
        if !self.settlement.enabled {
            let max = match self.settlement.max_households {
                0 => u32::MAX,
                m => m,
            };
            let m = self.cmd_set_settlement(true, max)?;
            msg.push_str("; ");
            msg.push_str(&m);
        }
        Ok(msg)
    }

    /// Homes with somebody living in them now, in ID order.
    fn lived_in_homes(&self) -> Vec<PlaceId> {
        let mut v: Vec<PlaceId> = self
            .households
            .iter()
            .filter(|h| !h.members.is_empty())
            .map(|h| h.home)
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// At each settlement look: note the homes that have fallen empty since
    /// the last look (and those lived in again).
    pub(crate) fn regional_look(&mut self) {
        let now = self.lived_in_homes();
        let tick = self.tick;
        let today = tick / TICKS_PER_DAY;
        self.regional.moving.retain(|m| m.1 == today);
        let before = std::mem::take(&mut self.regional.lived);
        for h in before {
            if now.binary_search(&h).is_err() {
                if let Err(i) = self.regional.empty.binary_search_by_key(&h, |e| e.0) {
                    self.regional.empty.insert(i, (h, tick));
                }
            }
        }
        // Lived in again (by anyone): no longer between tenants.
        self.regional
            .empty
            .retain(|e| now.binary_search(&e.0).is_err());
        self.regional.lived = now;
    }

    /// The empty homes that may be let now, and how many are held back in
    /// their gap between tenants.
    pub(crate) fn regional_open(&self, vacant: Vec<PlaceId>) -> (Vec<PlaceId>, usize) {
        let tick = self.tick;
        let mut held = 0;
        let open = vacant
            .into_iter()
            .filter(
                |h| match self.regional.empty.binary_search_by_key(h, |e| e.0) {
                    Ok(i) if tick < self.regional.empty[i].1 + REGIONAL_VOID => {
                        held += 1;
                        false
                    }
                    _ => true,
                },
            )
            .collect();
        (open, held)
    }

    /// Is there work within reach of `home` for a working household? A free
    /// post in the village they can walk to, a road to the towns for a car,
    /// or a bus stop near.
    pub(crate) fn work_within_reach(&mut self, home: PlaceId) -> bool {
        let reach = self.walk_reach(self.place(home).node);
        let village = self.jobs.iter().any(|j| {
            j.holder.is_none()
                && !self.is_regional_job(j.id)
                && reach[self.place(j.place).node.index()]
                && self.hiring(j.id)
        });
        if village {
            return true;
        }
        if self.transit_near(home) {
            return true;
        }
        match self.gateway_place() {
            Some(gw) => self.drive_route(home, gw).is_ok(),
            None => false,
        }
    }

    /// Savings and cars for an arriving household (the `n`th arrival).
    /// Cars only where a car can reach the home.
    /// (The `n`th arrival draws from stream "arrival_means" `n`.)
    pub(crate) fn regional_means_from(
        &mut self,
        rng: &mut SimRng,
        home: PlaceId,
        ages: &[u32],
    ) -> (i64, usize) {
        let retired = ages
            .iter()
            .filter(|a| is_adult(**a))
            .all(|a| is_retired(*a));
        let savings = draw_savings(rng, retired);
        let want = draw_cars(rng);
        let adults = ages.iter().filter(|a| is_adult(**a)).count();
        let young = ages.iter().any(|a| needs_escort(*a));
        // Someone walks in with young children.
        let drivers = adults.saturating_sub(usize::from(young));
        let road = match self.gateway_place() {
            Some(gw) => self.drive_route(gw, home).is_ok(),
            None => false,
        };
        let cars = if road { want.min(drivers) } else { 0 };
        (savings, cars)
    }

    /// Did `h` move in today? (They look for work from tomorrow.)
    pub fn moving_day(&self, h: HouseholdId) -> bool {
        let today = self.tick / TICKS_PER_DAY;
        self.regional
            .moving
            .iter()
            .any(|m| m.0 == h && m.1 == today)
    }

    /// Has `rid` a way to work in the towns: a household car free for them,
    /// the savings to buy one, or the bus from a stop near home with a
    /// week's fares? (The road out is not checked here.)
    pub fn way_to_towns(&self, rid: ResidentId) -> bool {
        use crate::transport::{CAR_BUFFER_P, CAR_PRICE_P};
        let r = self.resident(rid);
        let cash = self.households[r.household.index()].cash_p;
        self.free_car_for(rid).is_some()
            || cash >= CAR_PRICE_P + CAR_BUFFER_P
            || self.transit_with_fares(r.home, cash)
    }

    /// With the regional economy on, an adult whose household has a car
    /// that is nobody else's commuter car (one it came with, or one left
    /// when its driver stopped working in the towns) drives it to the
    /// towns rather than taking the bus: the towns' GP, for example. Off,
    /// such a car stays at home as it always did.
    pub fn own_car_to_hand(&self, rid: ResidentId) -> bool {
        self.regional.on && is_adult(self.resident(rid).age) && self.free_car_for(rid).is_some()
    }

    /// Someone with a way to the towns looks for work there today.
    pub(crate) fn regional_search(&mut self, rid: ResidentId) -> bool {
        let day = self.tick / TICKS_PER_DAY;
        self.regional.book.looked_days += 1;
        let found = finds_post(self.seed, rid, day);
        if found {
            self.regional.book.posts += 1;
        } else {
            let note = "looking for work in the towns (applying; nothing yet)";
            let r = &mut self.residents[rid.index()];
            if r.last_note != note {
                r.last_note = note.into();
            }
        }
        found
    }

    /// The regional economy: someone setting off home from the towns by
    /// car, bus or train, with the household's shopping still to get (the
    /// village shop had none, or nobody went), stops at a supermarket there
    /// first. True if they bought anything (they leave `TOWNS_SHOP_TIME`
    /// later). T-19: commuters by bus, home after the village shop shut,
    /// had otherwise no way to buy food on a working day.
    pub(crate) fn towns_shop(&mut self, rid: ResidentId, here: PlaceId) -> bool {
        let h = self.resident(rid).household;
        let list = self.households[h.index()].shop_list;
        let by_car = self
            .transport
            .cars_of(h)
            .any(|v| v.state == VehicleState::Parked(here));
        if list <= 0 || !(by_car || self.rides_bus(rid)) {
            return false;
        }
        if !by_car {
            // Only if a bus or train still gets them home today afterwards
            // (from the towns a trip's start is when they are ready to go,
            // so its arrival says which service it is).
            let home = self.households[h.index()].home;
            let after = self.tick + TOWNS_SHOP_TIME;
            if self
                .transit_trip(here, home, after)
                .is_none_or(|x| x.1 / TICKS_PER_DAY != self.tick / TICKS_PER_DAY)
            {
                return false;
            }
        }
        let cash = self.households[h.index()].cash_p;
        let qty = list.min(cash / TOWNS_PRICE_P);
        if qty <= 0 {
            let note = "could not afford the shopping in the towns";
            let tick = self.tick;
            let r = &mut self.residents[rid.index()];
            if r.last_note != note {
                r.exception(tick, note);
                r.last_note = note.into();
            }
            return false;
        }
        let price = self.buy_in_towns(h, qty);
        let b = &mut self.regional.shopping;
        b.stops += 1;
        b.units += qty;
        b.spent_p += price;
        let note = format!(
            "shopping at a supermarket in the towns on the way home ({qty} for {})",
            self.pounds_of_day(price)
        );
        self.log(format!("{rid} {note}"));
        self.residents[rid.index()].last_note = note;
        true
    }

    /// `qty` units of food bought at a supermarket in the towns, into the
    /// household's pantry, paid from its cash through the ledger. The price.
    fn buy_in_towns(&mut self, h: HouseholdId, qty: i64) -> i64 {
        let price = qty * TOWNS_PRICE_P;
        let hh = &mut self.households[h.index()];
        hh.cash_p -= price;
        hh.pantry_units += qty;
        hh.shop_list = (hh.shop_list - qty).max(0);
        self.transfer(
            Ledger::Stock,
            Account::External,
            Account::Pantry(h),
            qty,
            "bought in the towns",
            None,
        );
        self.transfer(
            Ledger::Money,
            Account::Household(h),
            Account::External,
            price,
            "shopping in the towns",
            None,
        );
        if self.finance.enabled {
            self.budget_mut(h).week.food_p += price;
        }
        price
    }

    /// A household moving in did a first shop on the way from the towns:
    /// the three days' food a household keeps in (`daily`'s shopping
    /// list), less the day's provisions it brings anyway, as far as its
    /// savings go.
    pub(crate) fn moving_in_shop(&mut self, h: HouseholdId) {
        let hh = &self.households[h.index()];
        let want = 3 * hh.members.len() as i64 - hh.pantry_units;
        let qty = want.min(hh.cash_p / TOWNS_PRICE_P);
        if qty <= 0 {
            return;
        }
        let price = self.buy_in_towns(h, qty);
        let b = &mut self.regional.shopping;
        b.moving_shops += 1;
        b.moving_units += qty;
        b.moving_p += price;
    }

    /// Lines for the village panel.
    pub fn regional_lines(&self) -> Vec<String> {
        if !self.regional.on {
            return vec![];
        }
        let b = &self.regional.book;
        let mut out = vec![format!(
            "Newcomers from the region: {} household(s), {} car(s), {} in savings; {} home(s) re-let",
            b.households,
            b.cars,
            self.pounds_of_day(b.savings_p),
            b.relets
        )];
        let waiting = self.regional.empty.len();
        if waiting > 0 {
            let first = self.regional.empty.iter().map(|e| e.1).min().unwrap_or(0);
            let left = (first + REGIONAL_VOID).saturating_sub(self.tick);
            out.push(format!(
                "{waiting} empty home(s) between tenants; the next can be let in {} h {} min",
                left / 3600,
                left % 3600 / 60
            ));
        }
        if let Some(n) = &self.regional.note {
            out.push(n.clone());
        }
        let t = &self.regional.shopping;
        if t.moving_shops > 0 {
            out.push(format!(
                "First shop on the way in: {} household(s), {} units, {}",
                t.moving_shops,
                t.moving_units,
                self.pounds_of_day(t.moving_p)
            ));
        }
        if t.stops > 0 {
            out.push(format!(
                "Shopping in the towns on the way home from work: {} stop(s), {} units, {}",
                t.stops,
                t.units,
                self.pounds_of_day(t.spent_p)
            ));
        }
        let (mut applying, mut no_way, mut minding, mut moving) = (0, 0, 0, 0);
        for r in &self.residents {
            if r.state == ResState::Gone
                || !r.seeking_work
                || r.job.is_some()
                || !is_adult(r.age)
                || is_retired(r.age)
            {
                continue;
            }
            if self.moving_day(r.household) {
                moving += 1;
            } else if self.cannot_leave_children(r.id).is_some() {
                minding += 1;
            } else if self.way_to_towns(r.id) {
                applying += 1;
            } else {
                no_way += 1;
            }
        }
        let all = applying + no_way + minding + moving;
        if all > 0 {
            let mut parts = Vec::new();
            if applying > 0 {
                parts.push(format!(
                    "{applying} applying in the towns, where about 28% find a post a villager quarter"
                ));
            }
            if no_way > 0 {
                parts.push(format!(
                    "{no_way} with no car, not the savings for one and no bus"
                ));
            }
            if minding > 0 {
                parts.push(format!("{minding} minding children"));
            }
            if moving > 0 {
                parts.push(format!("{moving} moving in today, looking from tomorrow"));
            }
            out.push(format!("Looking for work: {all} ({})", parts.join("; ")));
        }
        out
    }
}
