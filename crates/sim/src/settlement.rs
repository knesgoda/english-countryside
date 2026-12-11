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
/// Two adults arriving together this many years apart are parent and
/// grown-up child rather than a couple.
pub const GENERATION_GAP: u32 = 18;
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

/// One arriving person: given name, age, wants work, named job, sociability.
type Arrival = (String, u32, bool, Option<String>, Option<u32>);

impl World {
    pub fn gateway_place(&self) -> Option<PlaceId> {
        self.places
            .iter()
            .find(|p| p.kind == PlaceKind::Gateway)
            .map(|p| p.id)
    }

    /// Dwellings nobody lives in, in ID order. A household whose people
    /// have all died or moved on no longer holds its home.
    pub fn vacant_homes(&self) -> Vec<PlaceId> {
        let mut taken = vec![false; self.places.len()];
        for h in &self.households {
            if !h.members.is_empty() {
                taken[h.home.index()] = true;
            }
        }
        self.places
            .iter()
            .filter(|p| {
                p.kind == PlaceKind::Home
                    && !taken[p.id.index()]
                    && self.units[p.unit.index()].usage == UnitUse::Dwelling
                    && !self.home_under_repair(p.id)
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
        let households = self.live_households();
        if households as u32 >= self.settlement.max_households {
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
        let reach = self.walk_reach(gnode);
        let open: Vec<PlaceId> = vacant
            .iter()
            .copied()
            .filter(|h| reach[self.place(*h).node.index()])
            .collect();
        if open.is_empty() {
            self.settlement.last_block = Some(format!(
                "{} empty home(s), but none can be reached on foot from the main road",
                vacant.len()
            ));
            return;
        }
        self.settlement.last_block = None;
        // More empty homes draw more people: 1 + 1 per 20 reachable vacancies.
        let room = (self.settlement.max_households as usize).saturating_sub(households);
        let batch = (1 + open.len() / 20).min(room);
        for home in open.into_iter().take(batch) {
            match self.walk_route(gnode, self.place(home).node) {
                Ok(route) => self.move_in(gw, home, route),
                Err(_) => break,
            }
        }
    }

    fn move_in(&mut self, gw: PlaceId, home: PlaceId, route: ec_sim_core::Route) {
        let n = self.settlement.arrivals as u64;
        let mut rng = SimRng::stream(self.seed, "arrival", n);
        let cap = self.dwelling_capacity(home).max(1) as usize;
        let given = |rng: &mut SimRng| GIVEN[rng.below(GIVEN.len() as u64) as usize].to_string();
        let roll = rng.below(100);
        // (given name, age, wants work)
        let mut people: Vec<(String, u32, bool)> = Vec::new();
        let mut grand_of: Option<HouseholdId> = None;
        match roll {
            0..=14 => people.push((given(&mut rng), 22 + rng.below(39) as u32, true)),
            15..=34 => {
                let a = 25 + rng.below(16) as u32;
                people.push((given(&mut rng), a, true));
                people.push((
                    given(&mut rng),
                    (a + rng.below(9) as u32).saturating_sub(4).max(18),
                    true,
                ));
            }
            35..=69 => {
                let a = 27 + rng.below(18) as u32;
                people.push((given(&mut rng), a, true));
                people.push((
                    given(&mut rng),
                    (a + rng.below(9) as u32).saturating_sub(4).max(20),
                    true,
                ));
                let kids = 1 + rng.below(3) as usize;
                for _ in 0..kids {
                    let max_age = (a - 18).min(16) as u64;
                    people.push((given(&mut rng), rng.below(max_age + 1) as u32, false));
                }
            }
            70..=79 => {
                let a = 25 + rng.below(21) as u32;
                people.push((given(&mut rng), a, true));
                for _ in 0..1 + rng.below(2) {
                    people.push((given(&mut rng), 3 + rng.below(13) as u32, false));
                }
            }
            _ => {
                let a = 67 + rng.below(18) as u32;
                people.push((given(&mut rng), a, false));
                if rng.chance(55) {
                    people.push((
                        given(&mut rng),
                        (a + rng.below(7) as u32).saturating_sub(3).max(67),
                        false,
                    ));
                }
                // Grandparents moving near a young family already here.
                if rng.chance(50) {
                    grand_of = self
                        .households
                        .iter()
                        .filter(|h| {
                            // A young family whose parents have no parents
                            // in the village yet. (A child's own link to its
                            // parent in the household does not count.)
                            h.members
                                .iter()
                                .any(|m| needs_escort(self.resident(*m).age))
                                && !h.members.iter().any(|m| {
                                    self.resident(*m).kin.iter().any(|k| {
                                        k.rel == Rel::Child
                                            && self.resident(k.who).household != h.id
                                    })
                                })
                        })
                        .map(|h| h.id)
                        .next();
                }
            }
        }
        people.truncate(cap);
        // A baby keeps one parent at home.
        if people.iter().any(|p| needs_constant_care(p.1)) {
            if let Some(p) = people.iter_mut().filter(|p| is_adult(p.1)).nth(1) {
                p.2 = false;
            }
        }
        let surname = match grand_of {
            Some(h) => family_surname(&self.households[h.index()].name),
            None => SURNAMES[rng.below(SURNAMES.len() as u64) as usize].to_string(),
        };
        let specs: Vec<Arrival> = people
            .into_iter()
            .map(|(g, a, w)| (g, a, w, None, None))
            .collect();
        let hid = self.arrive(gw, home, route, &surname, specs);
        if let Some(fam) = grand_of {
            let parent = self.households[fam.index()]
                .members
                .iter()
                .copied()
                .find(|m| is_adult(self.resident(*m).age));
            if let Some(p) = parent {
                let kin = KinSpec {
                    member: 0,
                    of: p,
                    rel: Rel::Parent,
                };
                self.link_kin(hid, kin);
            }
        }
        self.settlement.arrivals += 1;
    }

    /// A household walks in from the region: residents exist from the gateway
    /// onwards, never inside the house.
    fn arrive(
        &mut self,
        gw: PlaceId,
        home: PlaceId,
        route: ec_sim_core::Route,
        surname: &str,
        people: Vec<Arrival>,
    ) -> HouseholdId {
        let hid = HouseholdId(self.households.len() as u32);
        let dur = ((route.length_mm + WALK_MM_PER_TICK - 1) / WALK_MM_PER_TICK) as Tick;
        let arrive = self.tick + dur;
        let mut members = Vec::new();
        for (given, age, wants_work, job_title, sociable) in &people {
            let rid = ResidentId(self.residents.len() as u32);
            let mut r = Resident::new(
                rid,
                format!("{given} {surname}"),
                *age,
                hid,
                home,
                ResState::Walking(Trip {
                    from: gw,
                    to: home,
                    route: route.clone(),
                    depart: self.tick,
                    arrive,
                    purpose: Purpose::Home,
                }),
            );
            r.trip_seq = 1;
            r.last_note = format!("moving in to {}", self.place(home).name);
            r.traits = seed_traits(self.seed, rid);
            if let Some(s) = sociable {
                r.traits.sociable = (*s).min(9);
            }
            r.seeking_work = *wants_work && is_adult(*age) && !is_retired(*age);
            if let Some(title) = job_title {
                if let Some(j) = self
                    .jobs
                    .iter()
                    .position(|j| j.holder.is_none() && &j.title == title)
                {
                    self.jobs[j].holder = Some(rid);
                    r.job = Some(JobId(j as u32));
                    r.seeking_work = false;
                }
            }
            self.residents.push(r);
            self.part_touch(rid);
            self.schedule(
                arrive,
                Event::Arrive {
                    resident: rid,
                    seq: 1,
                },
            );
            members.push(rid);
        }
        // They walk in together.
        for m in &members {
            self.walk_changed(*m, Some(members[0]));
        }
        // Family links inside the household: the first two adults are
        // partners (or parent and grown-up child, when a generation apart);
        // the parents are parents of the children; children are siblings.
        let adults: Vec<ResidentId> = members
            .iter()
            .copied()
            .filter(|m| is_adult(self.resident(*m).age))
            .collect();
        let mut kids: Vec<ResidentId> = members
            .iter()
            .copied()
            .filter(|m| !is_adult(self.resident(*m).age))
            .collect();
        let mut parents: Vec<ResidentId> = adults.iter().copied().take(2).collect();
        if let [a, b] = parents[..] {
            let (ra, rb) = (self.resident(a).age, self.resident(b).age);
            if ra.abs_diff(rb) >= GENERATION_GAP {
                let (old, young) = if ra > rb { (a, b) } else { (b, a) };
                self.add_kin(old, young, Rel::Parent);
                parents = vec![old];
                kids.insert(0, young);
            } else {
                self.add_kin(a, b, Rel::Partner);
            }
        }
        for a in &parents {
            for k in &kids {
                self.add_kin(*a, *k, Rel::Parent);
            }
        }
        for (i, a) in kids.iter().enumerate() {
            for b in kids.iter().skip(i + 1) {
                self.add_kin(*a, *b, Rel::Sibling);
            }
        }
        let size = members.len() as i64;
        self.households.push(Household {
            id: hid,
            name: format!("The {surname} household"),
            home,
            members,
            cash_p: ARRIVAL_CASH_P,
            pantry_units: size,
            planned_day: 0,
            shop_list: 0,
            replans: 0,
        });
        self.maybe_dog(hid);
        self.transfer(
            Ledger::Money,
            Account::External,
            Account::Household(hid),
            ARRIVAL_CASH_P,
            "household arrived with savings",
            None,
        );
        self.transfer(
            Ledger::Stock,
            Account::External,
            Account::Pantry(hid),
            size,
            "household brought provisions",
            None,
        );
        // Their own dawn planning from tomorrow on.
        let day = self.tick / ec_sim_core::TICKS_PER_DAY + 1;
        let t = crate::daily::plan_slot(hid, day + 1);
        self.schedule(
            t,
            Event::PlanHousehold {
                household: hid,
                day: day + 1,
            },
        );
        let home_name = self.place(home).name.clone();
        self.log(format!(
            "{hid} ({size}) arrived from the region, moving in to {home_name}"
        ));
        hid
    }

    /// Record a family link both ways.
    pub(crate) fn add_kin(&mut self, a: ResidentId, b: ResidentId, rel: Rel) {
        if a == b || self.resident(a).kin_of(b).is_some() {
            return;
        }
        self.residents[a.index()].kin.push(Kin { who: b, rel });
        self.residents[b.index()].kin.push(Kin {
            who: a,
            rel: rel.inverse(),
        });
    }

    /// Link a newly arrived household to family already here.
    fn link_kin(&mut self, hid: HouseholdId, k: KinSpec) {
        let members = self.households[hid.index()].members.clone();
        let Some(&m) = members.get(k.member as usize) else {
            return;
        };
        let mut who = vec![m];
        if let Some(p) = self
            .resident(m)
            .kin
            .iter()
            .find(|x| x.rel == Rel::Partner)
            .map(|x| x.who)
        {
            who.push(p);
        }
        let grandkids: Vec<ResidentId> = self
            .resident(k.of)
            .kin
            .iter()
            .filter(|x| x.rel == Rel::Parent)
            .map(|x| x.who)
            .collect();
        for w in who {
            self.add_kin(w, k.of, k.rel);
            if k.rel == Rel::Parent {
                for g in &grandkids {
                    self.add_kin(w, *g, Rel::Grandparent);
                }
            }
        }
    }

    pub(crate) fn cmd_invite_household(
        &mut self,
        home: PlaceId,
        surname: &str,
        members: &[MemberSpec],
        kin: Option<KinSpec>,
    ) -> Result<String, String> {
        let gw = self
            .gateway_place()
            .ok_or("this map has no road to the wider region")?;
        if members.is_empty() {
            return Err("a household needs at least one person".into());
        }
        if surname.trim().is_empty() {
            return Err("a household needs a surname".into());
        }
        if self.places.get(home.index()).is_none() {
            return Err(format!("{home} is not a place"));
        }
        if !self.vacant_homes().contains(&home) {
            return Err(format!("{} is not an empty home", self.place(home).name));
        }
        let cap = self.dwelling_capacity(home) as usize;
        if members.len() > cap {
            return Err(format!(
                "{} has room for {cap}, not {}",
                self.place(home).name,
                members.len()
            ));
        }
        if members.iter().any(|m| m.age > 110) {
            return Err("ages must be 110 or under".into());
        }
        if members.iter().any(|m| !is_adult(m.age)) && !members.iter().any(|m| is_adult(m.age)) {
            return Err("children need an adult in the household".into());
        }
        for m in members {
            if let Some(t) = &m.job {
                let asked = members.iter().filter(|o| o.job.as_ref() == Some(t)).count();
                let open = self
                    .jobs
                    .iter()
                    .filter(|j| j.holder.is_none() && &j.title == t)
                    .count();
                if open == 0 {
                    return Err(format!("no vacant job called {t}"));
                }
                if asked > open {
                    return Err(format!("only {open} vacant {t} job(s) for {asked} people"));
                }
            }
        }
        if let Some(k) = kin {
            if k.member as usize >= members.len() || self.residents.get(k.of.index()).is_none() {
                return Err("the family link names someone who is not there".into());
            }
        }
        let gnode = self.place(gw).node;
        let route = self
            .graph
            .route(gnode, self.place(home).node, Mode::Walk)
            .map_err(|_| {
                format!(
                    "{} cannot be reached on foot from the main road",
                    self.place(home).name
                )
            })?;
        let specs = members
            .iter()
            .map(|m| (m.given.clone(), m.age, true, m.job.clone(), m.sociable))
            .collect();
        let hid = self.arrive(gw, home, route, surname, specs);
        if let Some(k) = kin {
            self.link_kin(hid, k);
        }
        Ok(format!(
            "the {surname} household ({}) is on its way from the region to {}",
            members.len(),
            self.place(home).name
        ))
    }
}

/// "The Ashby household" -> "Ashby".
pub(crate) fn family_surname(name: &str) -> String {
    name.trim_start_matches("The ")
        .trim_end_matches(" household")
        .to_string()
}

/// Personality for a resident, from its own stream (no effect on other draws).
pub fn seed_traits(seed: u64, rid: ResidentId) -> Traits {
    let mut rng = SimRng::stream(seed, "traits", rid.0 as u64);
    Traits {
        sociable: rng.below(10) as u32,
        thrifty: rng.below(10) as u32,
        homebody: rng.below(10) as u32,
    }
}

/// One person in an invited household.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberSpec {
    pub given: String,
    pub age: u32,
    /// Take the first vacant job with this title on arrival.
    pub job: Option<String>,
    /// Personality override (0-9).
    pub sociable: Option<u32>,
}
persist_struct!(MemberSpec {
    given,
    age,
    job,
    sociable
});

/// "Member `member` of the new household is `rel` of resident `of`."
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KinSpec {
    pub member: u32,
    pub of: ResidentId,
    pub rel: Rel,
}
persist_struct!(KinSpec { member, of, rel });
