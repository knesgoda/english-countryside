//! Villages and their councils (SYS-01 organic conurbation, part 1; G2
//! "two settlements").
//!
//! **Founding.** `FoundVillage` founds a second (or later) settlement at a
//! point on the map: not a separate map, only a name and a centre on the
//! same land, roads and network. The first time it is used, the village
//! already there becomes village 1 (`VIL0`), with everything already built
//! in it. A village's id and founding day never change (SYS-01: "an
//! immutable founding identity").
//!
//! **Belonging.** Each building and road belongs to the village whose
//! centre was nearest when it was built, and keeps it: a village growing
//! towards another never takes the other's buildings, residents, history or
//! money ("joining built-up areas never automatically transfers balances,
//! ownership or residents"). Households belong to the village of their
//! home. Trips, jobs, shops and services pay no attention to the line
//! between them.
//!
//! **Councils** (optional local administration). A new village may have
//! its own parish council, with its own account and books
//! (`Account::Council`); otherwise the first village's parish council looks
//! after it. A council takes the rent and council tax of the homes in its
//! villages and the business rates of their businesses; it pays the wages
//! of its school and surgery staff (and takes their grants), the upkeep of
//! its roads, the public works built in its villages, the repairs of its
//! homes and the gritting of its roads.
//!
//! Limits (part 1): no shared services or agreements between councils
//! (T-08), no merging or splitting of councils, no metropolitan name, and
//! newcomers still arrive at the one regional gateway.

use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::finance::ParishBook;
use ec_sim_economy::ledger::Account;

/// The first village.
pub const FIRST: VillageId = VillageId(0);
/// Villages may not be founded closer together than this (centres), mm.
pub const MIN_APART_MM: i64 = 150_000;

/// A settlement: a name and a centre, founded on a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Village {
    pub id: VillageId,
    pub name: String,
    pub founded: Tick,
    pub centre: PosMm,
    /// Its own parish council (a number from 1), or none: the first
    /// village's council looks after it.
    pub council: Option<u32>,
}
persist_struct!(Village {
    id,
    name,
    founded,
    centre,
    council
});

/// A second (or later) parish council: its account and its books.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Council {
    pub name: String,
    pub village: VillageId,
    pub cash_p: i64,
    pub week: ParishBook,
    pub last_week: ParishBook,
}
persist_struct!(Council {
    name,
    village,
    cash_p,
    week,
    last_week
});

/// The villages of the map. Empty: one village, as before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub villages: Vec<Village>,
    /// Councils 1, 2, ... (council 0 is the first village's parish).
    pub councils: Vec<Council>,
    /// Each building's village, by building id, as it was built.
    pub building_of: Vec<VillageId>,
    /// Each road's village, by road id, as it was built.
    pub road_of: Vec<VillageId>,
    /// Rent and council tax a household owes to a council other than its
    /// own village's (carried in when it took in another household): sorted
    /// (household, (council number, pence)). Council number 0 is the first
    /// village's. The rest of its arrears are owed to its own village's.
    pub owed: Vec<(HouseholdId, (u32, i64))>,
}
persist_struct!(Region {
    villages,
    councils,
    building_of,
    road_of,
    owed
});

fn council_no(a: Account) -> u32 {
    match a {
        Account::Council(n) => n as u32,
        _ => 0,
    }
}

fn council_acc(n: u32) -> Account {
    if n == 0 {
        Account::Parish
    } else {
        Account::Council(n as u16)
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.region);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Region, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.region != Region::default()
}

pub(crate) fn nearest(villages: &[Village], p: PosMm) -> VillageId {
    villages
        .iter()
        .min_by_key(|v| (flat_dist(v.centre, p), v.id))
        .map_or(FIRST, |v| v.id)
}

fn flat_dist(a: PosMm, b: PosMm) -> i64 {
    let (dx, dy) = ((a.x - b.x) as i128, (a.y - b.y) as i128);
    ((dx * dx + dy * dy) as f64).sqrt() as i64
}

impl World {
    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_found_village(
        &mut self,
        name: &str,
        centre: PosMm,
        own_council: bool,
    ) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("a village needs a name".into());
        }
        if self
            .region
            .villages
            .iter()
            .any(|v| v.name.eq_ignore_ascii_case(name))
        {
            return Err(format!("there is already a village called {name}"));
        }
        let first_centre = self.built_centre();
        let too_near = self
            .region
            .villages
            .iter()
            .map(|v| (v.name.as_str(), v.centre))
            .chain(
                self.region
                    .villages
                    .is_empty()
                    .then_some(("the village", first_centre)),
            )
            .find(|(_, c)| flat_dist(*c, centre) < MIN_APART_MM);
        if let Some((n, c)) = too_near {
            return Err(format!(
                "{name} would be {} m from the centre of {n}: found a village at least {} m away",
                flat_dist(c, centre) / 1000,
                MIN_APART_MM / 1000
            ));
        }
        if self.region.villages.is_empty() {
            // The village already here becomes the first, with everything
            // built so far.
            self.region.villages.push(Village {
                id: FIRST,
                name: "the first village".into(),
                founded: 0,
                centre: first_centre,
                council: None,
            });
            self.region.building_of = vec![FIRST; self.buildings.len()];
            self.region.road_of = vec![FIRST; self.roads.len()];
        }
        let id = VillageId(self.region.villages.len() as u32);
        let council = if own_council {
            self.region.councils.push(Council {
                name: format!("{name} Parish Council"),
                village: id,
                cash_p: 0,
                week: ParishBook::default(),
                last_week: ParishBook::default(),
            });
            Some(self.region.councils.len() as u32)
        } else {
            None
        };
        self.region.villages.push(Village {
            id,
            name: name.to_string(),
            founded: self.tick,
            centre,
            council,
        });
        let mut by = if own_council {
            "with its own parish council".to_string()
        } else {
            format!("looked after by {}", self.council_name(FIRST))
        };
        if let Some(n) = council {
            if let Some(got) = self.council_start_up_grant(n as u16) {
                by.push_str(&format!(
                    " (county start-up grant {})",
                    self.pounds_of_day(got)
                ));
            }
        }
        Ok(format!(
            "{name} is founded, {by}: new buildings and roads nearer its centre than any other village's belong to it"
        ))
    }

    pub(crate) fn cmd_rename_village(
        &mut self,
        village: VillageId,
        name: &str,
    ) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("a village needs a name".into());
        }
        let Some(v) = self.region.villages.get(village.index()) else {
            return Err(format!("there is no village {village}"));
        };
        if self
            .region
            .villages
            .iter()
            .any(|x| x.id != village && x.name.eq_ignore_ascii_case(name))
        {
            return Err(format!("there is already a village called {name}"));
        }
        let old = v.name.clone();
        self.region.villages[village.index()].name = name.to_string();
        // A council keeps its own name.
        Ok(format!("{old} is now called {name}"))
    }

    /// A new council in Management gets the county's start-up grant for
    /// public works, as the first parish did (the same sum), once. None if
    /// the first parish had none or the council has had its own.
    pub(crate) fn council_start_up_grant(&mut self, n: u16) -> Option<i64> {
        const WHY: &str = "county start-up grant for public works";
        if self.works.mode != crate::works::WorksMode::Management || !self.works.granted {
            return None;
        }
        let acc = Account::Council(n);
        if self.ledger.iter().any(|e| e.to == acc && e.reason == WHY) {
            return None;
        }
        let sum = self
            .ledger
            .iter()
            .find(|e| e.to == Account::Parish && e.reason == WHY)?
            .amount;
        let got = self.move_money(Account::External, acc, sum, WHY, None);
        self.works.week.grant_p += got;
        self.works.total.grant_p += got;
        Some(got)
    }

    /// Where the buildings stand: the middle of their footprints (the
    /// origin on an empty map).
    fn built_centre(&self) -> PosMm {
        let fps = &self.graph.footprints;
        if fps.is_empty() {
            return PosMm::new(0, 0, 0);
        }
        let n = fps.len() as i64;
        let (x, y) = fps.iter().fold((0i64, 0i64), |(x, y), f| {
            (x + (f.min.x + f.max.x) / 2, y + (f.min.y + f.max.y) / 2)
        });
        PosMm::new(x / n, y / n, 0)
    }

    /// Give new buildings and roads their village (after every command).
    pub(crate) fn region_catch_up(&mut self) {
        if self.region.villages.is_empty() {
            return;
        }
        while self.region.building_of.len() < self.buildings.len() {
            let b = BuildingId(self.region.building_of.len() as u32);
            let v = nearest(&self.region.villages, self.building_pos(b));
            self.region.building_of.push(v);
        }
        while self.region.road_of.len() < self.roads.len() {
            let r = &self.roads[self.region.road_of.len()];
            let mid = PosMm::new((r.a.x + r.b.x) / 2, (r.a.y + r.b.y) / 2, 0);
            let v = nearest(&self.region.villages, mid);
            self.region.road_of.push(v);
        }
    }

    fn building_pos(&self, b: BuildingId) -> PosMm {
        if let Some(f) = self.graph.footprints.iter().find(|f| f.building == b) {
            return PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0);
        }
        self.places
            .iter()
            .find(|p| p.building == b)
            .map_or(PosMm::new(0, 0, 0), |p| self.graph.node(p.node).pos)
    }

    // ------------------------------------------------------------ lookups

    pub fn village_of_building(&self, b: BuildingId) -> VillageId {
        if self.region.villages.is_empty() {
            return FIRST;
        }
        match self.region.building_of.get(b.index()) {
            Some(v) => *v,
            None => nearest(&self.region.villages, self.building_pos(b)),
        }
    }

    pub fn village_of_place(&self, p: PlaceId) -> VillageId {
        self.village_of_building(self.place(p).building)
    }

    pub fn village_of_road(&self, r: RoadId) -> VillageId {
        if self.region.villages.is_empty() {
            return FIRST;
        }
        self.region.road_of.get(r.index()).copied().unwrap_or(FIRST)
    }

    pub fn village_of_household(&self, h: HouseholdId) -> VillageId {
        self.village_of_place(self.households[h.index()].home)
    }

    pub fn village_name(&self, v: VillageId) -> String {
        self.region
            .villages
            .get(v.index())
            .map_or("the village".into(), |x| x.name.clone())
    }

    /// The council that looks after a village: its account.
    pub fn council_of(&self, v: VillageId) -> Account {
        match self.region.villages.get(v.index()).and_then(|x| x.council) {
            Some(n) => Account::Council(n as u16),
            None => Account::Parish,
        }
    }

    pub fn council_of_place(&self, p: PlaceId) -> Account {
        self.council_of(self.village_of_place(p))
    }

    pub fn council_of_household(&self, h: HouseholdId) -> Account {
        self.council_of(self.village_of_household(h))
    }

    pub fn council_of_road(&self, r: RoadId) -> Account {
        self.council_of(self.village_of_road(r))
    }

    pub fn council_of_building(&self, b: BuildingId) -> Account {
        self.council_of(self.village_of_building(b))
    }

    /// "Brookside Parish Council", or "the parish council".
    pub fn council_name(&self, v: VillageId) -> String {
        match self.council_of(v) {
            Account::Council(n) => self.region.councils[n as usize - 1].name.clone(),
            _ => match self.region.villages.first() {
                Some(f) if f.name != "the first village" => format!("{} Parish Council", f.name),
                _ => "the parish council".into(),
            },
        }
    }

    /// Who a council is in messages: "the parish" while there is one
    /// village, otherwise the council's name.
    pub fn council_label(&self, a: Account) -> String {
        if self.region.villages.is_empty() {
            return "the parish".into();
        }
        match a {
            Account::Council(n) => self.region.councils[n as usize - 1].name.clone(),
            _ => self.council_name(FIRST),
        }
    }

    /// The council of the village nearest a point (where something is to
    /// be built).
    pub fn council_at(&self, p: PosMm) -> Account {
        if self.region.villages.is_empty() {
            return Account::Parish;
        }
        self.council_of(nearest(&self.region.villages, p))
    }

    /// Every council's account: the first parish, then the rest.
    pub fn council_accounts(&self) -> Vec<Account> {
        std::iter::once(Account::Parish)
            .chain((1..=self.region.councils.len()).map(|n| Account::Council(n as u16)))
            .collect()
    }

    /// A council's books for this week.
    pub(crate) fn book_mut(&mut self, a: Account) -> &mut ParishBook {
        match a {
            Account::Council(n) => &mut self.region.councils[n as usize - 1].week,
            _ => &mut self.finance.parish.week,
        }
    }

    pub fn book_of(&self, a: Account) -> (&ParishBook, &ParishBook) {
        match a {
            Account::Council(n) => {
                let c = &self.region.councils[n as usize - 1];
                (&c.week, &c.last_week)
            }
            _ => (&self.finance.parish.week, &self.finance.parish.last_week),
        }
    }

    pub(crate) fn council_cash_mut(&mut self, n: u16) -> &mut i64 {
        &mut self.region.councils[n as usize - 1].cash_p
    }

    pub fn council_cash(&self, n: u16) -> i64 {
        self.region
            .councils
            .get((n as usize).wrapping_sub(1))
            .map_or(0, |c| c.cash_p)
    }

    /// Roll each extra council's books at the end of the week.
    pub(crate) fn roll_council_books(&mut self) {
        for c in &mut self.region.councils {
            c.last_week = std::mem::take(&mut c.week);
        }
    }

    // ------------------------------------------------------------ arrears

    /// Who a household's arrears are owed to: its own village's council
    /// first, then any others in council order.
    pub fn arrears_owed(&self, h: HouseholdId) -> Vec<(Account, i64)> {
        let home = self.council_of_household(h);
        let total = self.budget(h).arrears_p;
        let others: Vec<(Account, i64)> = self
            .region
            .owed
            .iter()
            .filter(|(hh, _)| *hh == h)
            .map(|(_, (n, p))| (council_acc(*n), *p))
            .collect();
        let elsewhere: i64 = others.iter().map(|(_, p)| p).sum();
        std::iter::once((home, total - elsewhere))
            .chain(others)
            .collect()
    }

    /// Note `p` more (or, negative, less) owed by `h` to `council`. Only a
    /// council other than its own village's is noted; the caller changes
    /// the household's total.
    pub(crate) fn arrears_note(&mut self, h: HouseholdId, council: Account, p: i64) {
        if p == 0 || self.region.villages.is_empty() || council == self.council_of_household(h) {
            return;
        }
        let key = (h, council_no(council));
        let owed = &mut self.region.owed;
        match owed.binary_search_by_key(&key, |(hh, (n, _))| (*hh, *n)) {
            Ok(i) => {
                owed[i].1 .1 += p;
                if owed[i].1 .1 == 0 {
                    owed.remove(i);
                }
            }
            Err(i) => owed.insert(i, (h, (key.1, p))),
        }
    }

    /// Pay back up to `max` of a household's arrears from `from` (its own
    /// account, or its estate), to each council it owes in turn, booked as
    /// that council's rent. Returns what was paid.
    pub(crate) fn pay_arrears(
        &mut self,
        h: HouseholdId,
        from: Account,
        max: i64,
        why: &str,
    ) -> i64 {
        let mut left = max;
        let mut paid_all = 0;
        for (council, owed) in self.arrears_owed(h) {
            let paid = self.move_money(from, council, owed.min(left), why, None);
            self.book_mut(council).rent_p += paid;
            self.budget_mut(h).arrears_p -= paid;
            self.arrears_note(h, council, -paid);
            left -= paid;
            paid_all += paid;
        }
        paid_all
    }

    /// Move all of `from`'s unpaid arrears to `to`, still owed to the same
    /// councils.
    pub(crate) fn carry_arrears(&mut self, from: HouseholdId, to: HouseholdId) {
        for (council, owed) in self.arrears_owed(from) {
            if owed == 0 {
                continue;
            }
            self.budget_mut(to).arrears_p += owed;
            self.arrears_note(to, council, owed);
        }
        self.write_off_arrears(from);
    }

    /// Nothing more is owed by `h` (an estate that could not pay).
    pub(crate) fn write_off_arrears(&mut self, h: HouseholdId) {
        self.budget_mut(h).arrears_p = 0;
        self.region.owed.retain(|(hh, _)| *hh != h);
    }

    /// "In Netherby, looked after by Netherby Parish Council", for a
    /// building's panel once there is more than one village.
    pub fn building_village_line(&self, b: BuildingId) -> Option<String> {
        if self.region.villages.is_empty() {
            return None;
        }
        let v = self.village_of_building(b);
        Some(format!(
            "In {}, looked after by {}",
            self.village_name(v),
            self.council_name(v)
        ))
    }

    // ------------------------------------------------------------ panels

    /// The villages, each with its people, homes and council, for the
    /// village panel. Totals add up to the whole map's.
    pub fn region_lines(&self) -> Vec<String> {
        if self.region.villages.is_empty() {
            return vec![];
        }
        let mut v = Vec::new();
        for vil in &self.region.villages {
            let homes = self
                .places
                .iter()
                .filter(|p| {
                    p.kind == crate::model::PlaceKind::Home && self.village_of_place(p.id) == vil.id
                })
                .count();
            let people: usize = self
                .households
                .iter()
                .filter(|h| !h.members.is_empty())
                .filter(|h| self.village_of_place(h.home) == vil.id)
                .map(|h| h.members.len())
                .sum();
            let acc = self.council_of(vil.id);
            v.push(format!(
                "{}: {people} people in {homes} homes; {} ({})",
                vil.name,
                self.council_name(vil.id),
                self.pounds_of_day(self.balance(acc))
            ));
        }
        // Each council's last week, when there is more than one.
        for (i, c) in self.region.councils.iter().enumerate() {
            if self.finance.paydays == 0 {
                break;
            }
            let (_, w) = self.book_of(Account::Council(i as u16 + 1));
            v.push(format!(
                "{} last week: in {} (rent {}, council tax {}, rates {}, grants {}); out {} (wages {}, road upkeep {})",
                c.name,
                self.pounds_of_day(w.rent_p + w.council_tax_p + w.rates_p + w.grant_p),
                self.pounds_of_day(w.rent_p),
                self.pounds_of_day(w.council_tax_p),
                self.pounds_of_day(w.rates_p),
                self.pounds_of_day(w.grant_p),
                self.pounds_of_day(w.school_wages_p + w.upkeep_p),
                self.pounds_of_day(w.school_wages_p),
                self.pounds_of_day(w.upkeep_p)
            ));
        }
        v
    }

    pub fn region_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.region.villages.is_empty() {
            if !self.region.councils.is_empty() || !self.region.owed.is_empty() {
                v.push("councils or debts to them with no villages".into());
            }
            return v;
        }
        for (i, x) in self.region.villages.iter().enumerate() {
            if x.id.index() != i {
                v.push(format!("village {} out of order", x.id));
            }
            if let Some(n) = x.council {
                match self.region.councils.get(n as usize - 1) {
                    Some(c) if c.village == x.id => {}
                    _ => v.push(format!("{} has a council that is not its own", x.name)),
                }
            }
        }
        if self.region.building_of.len() > self.buildings.len()
            || self.region.road_of.len() > self.roads.len()
        {
            v.push("more village records than buildings or roads".into());
        }
        // Debts to other councils: in order, owed to a council that is not
        // the household's own, and no more than all it owes.
        for w in self.region.owed.windows(2) {
            if (w[0].0, w[0].1 .0) >= (w[1].0, w[1].1 .0) {
                v.push("debts to other councils out of order".into());
            }
        }
        for (h, (n, p)) in &self.region.owed {
            let c = council_acc(*n);
            if *p <= 0
                || c == self.council_of_household(*h)
                || (*n as usize) > self.region.councils.len()
            {
                v.push(format!("{h} has a debt of {p}p noted to {c:?}"));
            }
        }
        let mut last = None;
        for (h, _) in &self.region.owed {
            if last == Some(*h) {
                continue;
            }
            last = Some(*h);
            let elsewhere: i64 = self
                .region
                .owed
                .iter()
                .filter(|(x, _)| x == h)
                .map(|(_, (_, p))| p)
                .sum();
            if elsewhere > self.budget(*h).arrears_p {
                v.push(format!("{h} owes other councils more than its arrears"));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "region_tests.rs"]
mod tests;
