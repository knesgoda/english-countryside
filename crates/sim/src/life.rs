//! Villagers' lifecycle (SYS-08): a nightly round at 02:00 that ages people
//! on their birthdays, brings babies, makes couples, sees young adults leave
//! home, and records deaths. A villager year passes every 28 game days
//! (founder decision, 2026-12-11); daily routines keep the ordinary clock.
//!
//! Everything happens to real people where they are. Nobody appears inside a
//! house except a baby born at home with a parent there; everyone who moves
//! walks to their new home; everyone who leaves the village walks out by the
//! regional road. Someone who dies or moves away keeps their record, marked
//! gone, with an archive entry saying when and why. Money and food follow
//! the ledger: savings go with the people who move, an estate passes to the
//! family, and only an estate with no family leaves the village.

use crate::fixture::GIVEN;
use crate::model::*;
use crate::settlement::{family_surname, seed_traits, ARRIVAL_CASH_P};
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{SimRng, Tick};
pub use ec_sim_folk::life::*;

/// When the nightly round runs: everyone is at home, and it is well before
/// households plan their day (04:00 to 05:00).
pub const LIFE_TOD: Tick = 2 * TICKS_PER_HOUR;
/// The second half of the round (couples, homes, carers) follows this
/// many seconds after the first (birthdays, deaths, births).
pub const LIFE_HOMES_DELAY: Tick = 30;
/// Days from learning a baby is on the way to the birth: three quarters of
/// a villager year.
pub const DUE_DAYS: u64 = 21;
/// A couple may start a family while the younger partner is in this range.
pub const PARENT_AGES: std::ops::RangeInclusive<u32> = 18..=44;
/// Single adults of these ages may meet someone.
pub const COURTING_AGES: std::ops::RangeInclusive<u32> = 18..=60;
/// Working adults of these ages living with a parent may want their own home.
pub const LEAVING_HOME_AGES: std::ops::RangeInclusive<u32> = 19..=40;
/// Largest age gap for a new couple.
pub const MAX_AGE_GAP: u32 = 10;
/// Young adults with no work in the village, living with a parent, may
/// move away to find it.
pub const WORK_AWAY_AGES: std::ops::RangeInclusive<u32> = 19..=30;
/// Chance per villager year, percent.
pub const COUPLE_PCT: u64 = 12;
pub const LEAVE_HOME_PCT: u64 = 25;
pub const WORK_AWAY_PCT: u64 = 30;

/// Chance per villager year that a couple has a baby, by children so far.
pub fn birth_pct(children: usize) -> u64 {
    match children {
        0 => 10,
        1 => 12,
        2 => 6,
        _ => 1,
    }
}

fn day_start(day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY
}

/// A draw that comes true `pct` percent of the time over a villager year,
/// spread evenly over its days.
fn yearly(seed: u64, label: &str, index: u64, pct: u64) -> bool {
    yearly_draw(seed, label, index) < pct
}

/// The draw behind `yearly`: true when it is below the yearly percent.
fn yearly_draw(seed: u64, label: &str, index: u64) -> u64 {
    SimRng::stream(seed, label, index).below(100 * YEAR_DAYS)
}

/// Order in which relatives inherit, by what they were to the person who
/// died (lower first).
fn heir_rank(rel_to_deceased: Rel) -> u8 {
    match rel_to_deceased {
        Rel::Partner => 0,
        Rel::Child => 1,
        Rel::Ward => 2,
        Rel::Grandchild => 3,
        Rel::Parent => 4,
        Rel::Sibling => 5,
        Rel::Guardian => 6,
        Rel::Grandparent => 7,
    }
}

/// Who takes in a child, by what they are to the child (lower first).
fn guardian_rank(rel_to_child: Rel) -> u8 {
    match rel_to_child {
        Rel::Parent => 0,
        Rel::Guardian => 1,
        Rel::Grandparent => 2,
        Rel::Sibling => 3,
        _ => 9,
    }
}

impl World {
    /// Turn the villagers' lifecycle on for a new world.
    pub(crate) fn start_lifecycle(&mut self) {
        self.life.enabled = true;
        self.schedule(day_start(1) + LIFE_TOD, Event::LifeDay { day: 1 });
    }

    // ------------------------------------------------------------ queries

    pub fn is_gone(&self, r: ResidentId) -> bool {
        self.resident(r).state == ResState::Gone
    }

    /// People living in the village now (not died or moved away).
    pub fn population(&self) -> usize {
        self.residents
            .iter()
            .filter(|r| r.state != ResState::Gone)
            .count()
    }

    /// Households with anyone still in them.
    pub fn live_households(&self) -> usize {
        self.households
            .iter()
            .filter(|h| !h.members.is_empty())
            .count()
    }

    /// Household members who are not on their way out of the village.
    /// Not counting anyone in hospital (SYS-27).
    pub(crate) fn present_members(&self, h: HouseholdId) -> Vec<ResidentId> {
        let m = &self.households[h.index()].members;
        if self.life.leaving.is_empty()
            && self.emergency.cases.is_empty()
            && self.medical.calls.is_empty()
        {
            return m.clone();
        }
        m.iter()
            .copied()
            .filter(|x| {
                !self.life.is_leaving(*x)
                    && !matches!(
                        self.resident(*x).state,
                        ResState::Care { .. } | ResState::Patient { .. }
                    )
            })
            .collect()
    }

    fn partner_of(&self, r: ResidentId) -> Option<ResidentId> {
        self.resident(r)
            .kin
            .iter()
            .find(|k| k.rel == Rel::Partner && !self.is_gone(k.who))
            .map(|k| k.who)
    }

    /// Children of `r` still living (anywhere).
    fn children_of(&self, r: ResidentId) -> Vec<ResidentId> {
        self.resident(r)
            .kin
            .iter()
            .filter(|k| k.rel == Rel::Parent && !self.is_gone(k.who))
            .map(|k| k.who)
            .collect()
    }

    /// `r` and the children under 17 they bring up in their household.
    fn unit_of(&self, r: ResidentId) -> Vec<ResidentId> {
        let me = self.resident(r);
        let mut v = vec![r];
        for k in &me.kin {
            if !matches!(k.rel, Rel::Parent | Rel::Guardian) {
                continue;
            }
            let c = self.resident(k.who);
            if c.state != ResState::Gone
                && c.household == me.household
                && !is_adult(c.age)
                && !self.life.is_leaving(c.id)
            {
                v.push(c.id);
            }
        }
        v
    }

    /// Can these people leave their household without leaving children there
    /// with no adult?
    fn can_leave(&self, unit: &[ResidentId]) -> bool {
        let h = self.resident(unit[0]).household;
        let rest: Vec<ResidentId> = self
            .present_members(h)
            .into_iter()
            .filter(|m| !unit.contains(m))
            .collect();
        rest.is_empty() || rest.iter().any(|m| is_adult(self.resident(*m).age))
    }

    pub(crate) fn surname_of(&self, h: HouseholdId) -> String {
        family_surname(&self.households[h.index()].name)
    }

    // ------------------------------------------------------------ the night

    pub(crate) fn on_life_day(&mut self, day: u64) {
        self.schedule(
            day_start(day + 1) + LIFE_TOD,
            Event::LifeDay { day: day + 1 },
        );
        // Court dates, the bailiffs and temporary accommodation (Section
        // 48), before anyone looks for a home tonight.
        self.housing_night(day);
        if !self.life.enabled {
            return;
        }
        self.life.year_mut(year_of(day));
        // Children whose relative has reached them are looked after now.
        let bereaved = std::mem::take(&mut self.life.bereaved);
        self.life.bereaved = bereaved
            .into_iter()
            .filter(|(_, g)| matches!(self.resident(*g).state, ResState::Walking(_)))
            .collect();
        self.birthdays(day);
        self.deaths(day);
        self.births(day);
        // The rest of the night's round half a minute later, so no single
        // tick carries all of it in a large town.
        self.schedule(
            day_start(day) + LIFE_TOD + LIFE_HOMES_DELAY,
            Event::LifeHomes { day },
        );
    }

    /// Second half of the night's round: new couples, leaving home, homes
    /// for those waiting, and who stays home with a baby.
    pub(crate) fn on_life_homes(&mut self, day: u64) {
        if !self.life.enabled {
            return;
        }
        self.life.year_mut(year_of(day));
        self.new_couples(day);
        self.leaving_home(day);
        self.housing_waits(day);
        self.carers(day);
    }

    // ------------------------------------------------------------ ageing

    fn birthdays(&mut self, day: u64) {
        let doy = day_of_year(day) as u8;
        let today: Vec<usize> = self
            .life
            .birthdays_upto(self.seed, self.residents.len())
            .iter()
            .enumerate()
            .filter(|(_, d)| **d == doy)
            .map(|(i, _)| i)
            .collect();
        for i in today {
            let rid = ResidentId(i as u32);
            if self.residents[i].state == ResState::Gone || self.life.born_on(rid) == Some(day) {
                continue;
            }
            self.residents[i].age += 1;
            let age = self.residents[i].age;
            self.on_new_age(rid, age);
        }
    }

    /// What changes on a birthday: leaving school at 17, retiring at 67.
    /// Nursery and school places follow from the age at the next dawn.
    fn on_new_age(&mut self, rid: ResidentId, age: u32) {
        let year = year_of(self.tick / TICKS_PER_DAY + 1);
        if age == 17 {
            let r = &mut self.residents[rid.index()];
            if r.school.take().is_some() {
                self.school_roll = None;
            }
            let r = &mut self.residents[rid.index()];
            if !self.life.is_leaving(rid) {
                r.seeking_work = true;
            }
            r.last_note = "turned 17: finished school and looking for work".into();
            let tick = self.tick;
            r.exception(tick, "turned 17: finished school");
            self.life.year_mut(year).came_of_age += 1;
        }
        if age == 67 {
            let was = self.give_up_job(rid);
            let r = &mut self.residents[rid.index()];
            r.seeking_work = false;
            r.last_note = match was {
                Some((title, at)) => format!("retired from {title} at {at}"),
                None => "turned 67: retired".into(),
            };
            let (tick, note) = (self.tick, r.last_note.clone());
            r.exception(tick, note);
            self.life.year_mut(year).retirements += 1;
        }
    }

    /// Leave a job (retiring, a baby, moving away, dying). The post reopens.
    /// Returns the job title and workplace name.
    pub(crate) fn give_up_job(&mut self, rid: ResidentId) -> Option<(String, String)> {
        let j = self.residents[rid.index()].job.take()?;
        if self.jobs[j.index()].holder == Some(rid) {
            self.jobs[j.index()].holder = None;
        }
        // Their car is no longer anyone's commute.
        if let Some(car) = self.commuter_car(rid) {
            self.transport.vehicles[car.index()].commuter = None;
        }
        if let Ok(i) = self.finance.on_shift.binary_search_by_key(&rid, |e| e.0) {
            self.finance.on_shift.remove(i);
        }
        let job = &self.jobs[j.index()];
        Some((job.title.clone(), self.place(job.place).name.clone()))
    }

    // ------------------------------------------------------------ deaths

    fn deaths(&mut self, day: u64) {
        let mut dying = Vec::new();
        for (i, r) in self.residents.iter().enumerate() {
            // People die at home in the night. Anyone gone, or out of the
            // house at this hour (rare), has no draw tonight.
            if r.state != ResState::At(r.home) || self.life.is_leaving(r.id) {
                continue;
            }
            let ppm = mortality_ppm(r.age);
            let mut rng = SimRng::stream(self.seed, "death", (day << 32) | i as u64);
            if rng.below(1_000_000 * YEAR_DAYS) < ppm {
                dying.push(r.id);
            }
        }
        for rid in dying {
            let cause = if self.resident(rid).age >= 75 {
                "old age"
            } else {
                "a short illness"
            };
            self.pass_away(rid, cause);
        }
    }

    /// `rid` dies where they are (not on the move). Their job reopens, their
    /// family is told, a household left with no one passes its savings to
    /// the family, and children left with no adult are taken in by a
    /// relative. False if they are walking or out with a cart.
    pub fn pass_away(&mut self, rid: ResidentId, cause: &str) -> bool {
        if !matches!(self.resident(rid).state, ResState::At(_)) {
            return false;
        }
        self.pass_away_now(rid, cause);
        true
    }

    /// `rid` dies now, wherever they are (their trip, if any, already
    /// called off): everything `pass_away` does.
    pub(crate) fn pass_away_now(&mut self, rid: ResidentId, cause: &str) {
        let tick = self.tick;
        let year = year_of(tick / TICKS_PER_DAY + 1);
        let h = self.resident(rid).household;
        self.give_up_job(rid);
        if self.residents[rid.index()].school.take().is_some() {
            self.school_roll = None;
        }
        let (name, age) = {
            let r = &mut self.residents[rid.index()];
            r.seeking_work = false;
            r.state = ResState::Gone;
            r.plan.clear();
            r.plan_idx = 0;
            r.plan_gen += 1;
            r.itinerary.clear();
            r.last_note = format!("died ({cause})");
            (r.name.clone(), r.age)
        };
        self.part_touch(rid);
        self.dogs_person_gone(rid);
        self.households[h.index()].members.retain(|m| *m != rid);
        self.forget(rid);
        let home = self.resident(rid).home;
        self.life.archive.push(Archived {
            who: rid,
            name: name.clone(),
            age,
            household: h,
            at: tick,
            how: Departure::Died,
            reason: cause.to_string(),
        });
        self.life.year_mut(year).deaths += 1;
        // The family hears; the closest feel it most.
        let kin = self.resident(rid).kin.clone();
        for k in kin {
            if self.is_gone(k.who) {
                continue;
            }
            let close = matches!(k.rel, Rel::Partner | Rel::Parent | Rel::Child);
            let o = &mut self.residents[k.who.index()];
            // A sudden death is told as it happened ("was killed in a road
            // collision on ..."); old age and illness as "died".
            let how = if cause.starts_with("killed") {
                format!("was {cause}")
            } else {
                "died".to_string()
            };
            o.exception(tick, format!("{name}, their {}, {how}", k.rel.label()));
            o.wellbeing = (o.wellbeing - if close { 150 } else { 80 }).max(0);
        }
        self.log(format!("{rid} {name} died aged {age} ({cause})"));
        // The funeral is paid from the estate before it passes on.
        self.arrange_funeral(rid, h, home);
        self.after_departure(h);
    }

    /// Drop someone who has died or left from the lists that name them.
    fn forget(&mut self, rid: ResidentId) {
        self.life.leaving.retain(|x| *x != rid);
        self.life
            .waiting
            .retain(|w| w.who != rid && w.with != Some(rid));
        // A baby on the way keeps both parents in its family; it is lost
        // only when no parent is left in the village.
        let residents = &self.residents;
        self.life.expecting.retain(|e| {
            e.parents
                .iter()
                .any(|p| residents[p.index()].state != ResState::Gone)
        });
        self.life.bereaved.retain(|(c, g)| *c != rid && *g != rid);
    }

    /// A household someone has just left for good: wind it up if it is
    /// empty, or find the children an adult if none is left.
    fn after_departure(&mut self, h: HouseholdId) {
        // A stay for children while their family are in hospital ends, or
        // is handed on, when one of the family dies (Section 100).
        if self.carers.stays.iter().any(|s| s.ended.is_none()) {
            self.carers_review(h);
        }
        let members = self.present_members(h);
        if self.households[h.index()].members.is_empty() {
            self.settle_estate(h);
        } else if !members.is_empty() && !members.iter().any(|m| is_adult(self.resident(*m).age)) {
            self.care_for_children(h);
        }
    }

    /// Relatives' households in the order they inherit from household `h`'s
    /// departed members: the closest class of relative, split equally.
    fn heirs_of(&self, h: HouseholdId) -> Vec<HouseholdId> {
        let mut found: Vec<(u8, HouseholdId)> = Vec::new();
        for a in self.life.archive.iter().filter(|a| a.household == h) {
            for k in &self.resident(a.who).kin {
                let o = self.resident(k.who);
                if o.state == ResState::Gone
                    || o.household == h
                    || self.households[o.household.index()].members.is_empty()
                {
                    continue;
                }
                found.push((heir_rank(k.rel.inverse()), o.household));
            }
        }
        let Some(best) = found.iter().map(|f| f.0).min() else {
            return vec![];
        };
        let mut v: Vec<HouseholdId> = found
            .into_iter()
            .filter(|f| f.0 == best)
            .map(|f| f.1)
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// An empty household's money and food pass on: debts to the parish
    /// first, then to the family, or to the Crown when there is none.
    /// Also run at payday for wages that reach a household after it emptied.
    pub(crate) fn settle_estate(&mut self, h: HouseholdId) {
        if !self.households[h.index()].members.is_empty() {
            return;
        }
        // A home the household owned is sold first (Section 39).
        self.tenure_release(h);
        let hh = Account::Household(h);
        let owed = self.budget(h).arrears_p;
        if owed > 0 {
            self.pay_arrears(h, hh, owed, "rent arrears (estate)");
            // Whatever the estate cannot cover is written off.
            self.write_off_arrears(h);
        }
        // A car goes to the first heir, or is sold when there is no family.
        if self.transport.cars_of(h).next().is_some() {
            match self.heirs_of(h).first() {
                Some(&to) => self.pass_cars(h, to, None),
                None => self.sell_cars(h),
            }
        }
        let cash = self.households[h.index()].cash_p;
        let pantry = self.households[h.index()].pantry_units;
        if cash == 0 && pantry == 0 {
            return;
        }
        let heirs = self.heirs_of(h);
        if heirs.is_empty() {
            self.move_money(
                hh,
                Account::External,
                cash,
                "estate to the Crown (no family)",
                None,
            );
            self.move_food(h, None, pantry, "cleared from an empty home");
            return;
        }
        let share = cash / heirs.len() as i64;
        for (i, to) in heirs.iter().enumerate() {
            let amount = if i == 0 {
                cash - share * (heirs.len() as i64 - 1)
            } else {
                share
            };
            self.move_money(hh, Account::Household(*to), amount, "inheritance", None);
        }
        self.move_food(h, Some(heirs[0]), pantry, "provisions passed to family");
    }

    /// Food from one household's pantry to another's (or out of the village).
    fn move_food(&mut self, from: HouseholdId, to: Option<HouseholdId>, units: i64, why: &str) {
        let units = units.min(self.households[from.index()].pantry_units);
        if units <= 0 {
            return;
        }
        self.households[from.index()].pantry_units -= units;
        let dest = match to {
            Some(t) => {
                self.households[t.index()].pantry_units += units;
                Account::Pantry(t)
            }
            None => Account::External,
        };
        self.transfer(Ledger::Stock, Account::Pantry(from), dest, units, why, None);
    }

    /// All of a household's money and food to another household, when the
    /// last people in it move there. Rent arrears are paid first.
    pub(crate) fn wind_up_into(&mut self, from: HouseholdId, to: HouseholdId, why: &str) {
        // A home it owned is sold, and the money goes with its people.
        self.tenure_release(from);
        let owed = self.budget(from).arrears_p;
        if owed > 0 {
            self.pay_arrears(from, Account::Household(from), owed, "rent arrears");
            // What it could not pay goes with its people, still owed to the
            // same councils.
            self.carry_arrears(from, to);
        }
        let cash = self.households[from.index()].cash_p;
        self.move_money(
            Account::Household(from),
            Account::Household(to),
            cash,
            why,
            None,
        );
        let pantry = self.households[from.index()].pantry_units;
        self.move_food(from, Some(to), pantry, why);
        self.pass_cars(from, to, None);
    }

    /// A fair share of a household's savings and food for `n` people moving out.
    fn share_out(&mut self, from: HouseholdId, to: Account, n: usize, why: &str) {
        let size = self.households[from.index()].members.len().max(1) as i64;
        let n = (n as i64).min(size);
        let cash = self.households[from.index()].cash_p * n / size;
        self.move_money(Account::Household(from), to, cash, why, None);
        let food = self.households[from.index()].pantry_units * n / size;
        let to_h = match to {
            Account::Household(t) => Some(t),
            _ => None,
        };
        self.move_food(from, to_h, food, why);
    }

    // ------------------------------------------------------------ orphans

    /// Children left with no adult. A relative in the village with room
    /// walks over now and takes them home; otherwise a relative comes from
    /// the region to live with them.
    pub(crate) fn care_for_children(&mut self, h: HouseholdId) {
        let kids = self.present_members(h);
        if let Some((kh, g)) = self.relative_with_room(h, &kids) {
            self.take_in(h, kh, g, &kids);
            return;
        }
        self.relative_arrives(h, &kids);
    }

    /// The relative in the villages with room and reach who can take in
    /// the children `kids` of `h` now, closest first: (their household,
    /// the grown-up who walks over).
    pub(crate) fn relative_with_room(
        &self,
        h: HouseholdId,
        kids: &[ResidentId],
    ) -> Option<(HouseholdId, ResidentId)> {
        let home = self.households[h.index()].home;
        let reach = self.walk_reach(self.place(home).node);
        let mut cands: Vec<(u8, HouseholdId, ResidentId)> = Vec::new();
        for k in kids {
            for link in &self.resident(*k).kin {
                let o = self.resident(link.who);
                let rank = guardian_rank(link.rel.inverse());
                if rank == 9 || o.state == ResState::Gone || o.household == h {
                    continue;
                }
                let kh = o.household;
                let khh = &self.households[kh.index()];
                if khh.members.len() + kids.len() > self.dwelling_capacity(khh.home) as usize
                    || !reach[self.place(khh.home).node.index()]
                {
                    continue;
                }
                // An adult there now who can walk over without leaving a
                // young child alone (the children themselves may be with
                // them already: a crew brings a child to family).
                let mut adults: Vec<ResidentId> = self
                    .present_members(kh)
                    .into_iter()
                    .filter(|a| {
                        let ar = self.resident(*a);
                        is_adult(ar.age)
                            && matches!(ar.state, ResState::At(p) if self.left_alone_if_leaves(*a, p, kids).is_none())
                    })
                    .collect();
                adults.sort();
                if let Some(g) = adults.first() {
                    cands.push((rank, kh, *g));
                }
            }
        }
        cands.sort();
        cands.first().map(|&(_, kh, g)| (kh, g))
    }

    /// `guardian` of household `kh` takes in the children of `h`: they join
    /// `kh` now, and the guardian walks over and brings them home.
    fn take_in(
        &mut self,
        h: HouseholdId,
        kh: HouseholdId,
        guardian: ResidentId,
        kids: &[ResidentId],
    ) {
        let old_home = self.households[h.index()].home;
        let new_home = self.households[kh.index()].home;
        // Where the children are now (all together), to be fetched from.
        let at = kids
            .first()
            .and_then(|k| match self.resident(*k).state {
                ResState::At(p)
                    if !self.is_region(p)
                        && kids
                            .iter()
                            .all(|x| self.resident(*x).state == ResState::At(p)) =>
                {
                    Some(p)
                }
                _ => None,
            })
            .unwrap_or(old_home);
        // Children staying while their family are in hospital (Section
        // 100) move on with the stay: their family fetch them from here.
        for st in self
            .carers
            .stays
            .iter_mut()
            .filter(|s| s.ended.is_none() && !s.foster && s.with == h)
        {
            if st.kids.iter().any(|k| kids.contains(k)) {
                st.with = kh;
                st.carer = guardian;
            }
        }
        for k in kids {
            self.households[h.index()].members.retain(|m| m != k);
            self.households[kh.index()].members.push(*k);
            let r = &mut self.residents[k.index()];
            r.household = kh;
            r.home = new_home;
            if self.resident(*k).kin_of(guardian).is_none() {
                self.add_kin(guardian, *k, Rel::Guardian);
            }
            self.life.bereaved.push((*k, guardian));
        }
        // The children's inheritance goes with them.
        self.wind_up_into(h, kh, "children's inheritance");
        let carry = kids.to_vec();
        let now = self.tick;
        let plan = vec![
            Activity {
                depart_at: now,
                dest: at,
                purpose: Purpose::Collect,
                carry: vec![],
            },
            Activity {
                depart_at: now,
                dest: new_home,
                purpose: Purpose::Home,
                carry,
            },
        ];
        let names: Vec<String> = kids
            .iter()
            .map(|k| self.resident(*k).name.clone())
            .collect();
        if at == new_home && self.resident(guardian).state == ResState::At(new_home) {
            // With them already (a crew brought them to family).
            self.residents[guardian.index()].last_note = format!(
                "looking after {}: they live with them now",
                names.join(" and ")
            );
            self.schedule(now, Event::Replan { household: kh });
        } else {
            self.set_plan(guardian, plan);
            self.residents[guardian.index()].last_note =
                format!("going to fetch {} to live with them", names.join(" and "));
        }
        let gname = self.resident(guardian).name.clone();
        for k in kids {
            self.residents[k.index()].last_note = format!("{gname} is coming to take them home");
        }
        self.log(format!("{kh} takes in the children of {h}"));
    }

    /// Replace someone's plan with these legs, starting now.
    pub(crate) fn set_plan(&mut self, rid: ResidentId, plan: Vec<Activity>) {
        let r = &mut self.residents[rid.index()];
        r.plan = plan;
        r.plan_idx = 0;
        r.plan_gen += 1;
        let stamp = r.plan_gen;
        let t = r.plan.first().map(|a| a.depart_at).unwrap_or(self.tick);
        self.schedule(
            t,
            Event::Depart {
                resident: rid,
                stamp,
                idx: 0,
            },
        );
    }

    /// No relative in the village can take the children: an aunt or uncle
    /// comes from the region to live with them, walking from the main road.
    fn relative_arrives(&mut self, h: HouseholdId, kids: &[ResidentId]) {
        let Some(gw) = self.gateway_place() else {
            return;
        };
        // The gateway contract (T-25): over a shut county road the relative
        // comes when it opens.
        if self.relative_waits(h) {
            return;
        }
        let home = self.households[h.index()].home;
        let Ok(route) = self.walk_route(self.place(gw).node, self.place(home).node) else {
            let tick = self.tick;
            for k in kids {
                self.residents[k.index()].exception(tick, "no relative could reach them");
            }
            return;
        };
        let rid = ResidentId(self.residents.len() as u32);
        let mut rng = SimRng::stream(self.seed, "relative", rid.0 as u64);
        let given = GIVEN[rng.below(GIVEN.len() as u64) as usize];
        let age = 28 + rng.below(25) as u32;
        let surname = self.surname_of(h);
        let dur = ((route.length_mm + crate::folk::WALK_MM_PER_TICK - 1)
            / crate::folk::WALK_MM_PER_TICK) as Tick;
        let arrive = self.tick + dur;
        let mut r = Resident::new(
            rid,
            format!("{given} {surname}"),
            age,
            h,
            home,
            ResState::Walking(Trip {
                from: gw,
                to: home,
                route,
                depart: self.tick,
                arrive,
                purpose: Purpose::Home,
            }),
        );
        r.trip_seq = 1;
        r.plan_day = self.tick / TICKS_PER_DAY + 1;
        r.traits = seed_traits(self.seed, rid);
        r.seeking_work = true;
        r.last_note = format!(
            "coming from the region to look after the children at {}",
            self.place(home).name
        );
        self.residents.push(r);
        self.gateway_relative_in();
        self.part_touch(rid);
        self.households[h.index()].members.push(rid);
        self.schedule(
            arrive,
            Event::Arrive {
                resident: rid,
                seq: 1,
            },
        );
        self.walk_changed(rid, Some(rid));
        // Brother or sister of the parents who died; guardian of the children.
        let parents: Vec<ResidentId> = kids
            .iter()
            .flat_map(|k| self.resident(*k).kin.clone())
            .filter(|k| k.rel == Rel::Child && self.is_gone(k.who))
            .map(|k| k.who)
            .collect();
        for p in parents {
            self.add_kin(rid, p, Rel::Sibling);
        }
        for k in kids {
            self.add_kin(rid, *k, Rel::Guardian);
            self.life.bereaved.push((*k, rid));
        }
        self.transfer(
            Ledger::Money,
            Account::External,
            Account::Household(h),
            ARRIVAL_CASH_P,
            "relative arrived with savings",
            None,
        );
        self.households[h.index()].cash_p += ARRIVAL_CASH_P;
        self.log(format!(
            "{rid} comes from the region to look after the children of {h}"
        ));
    }

    // ------------------------------------------------------------ births

    fn births(&mut self, day: u64) {
        // Babies due tonight.
        let due: Vec<usize> = (0..self.life.expecting.len())
            .filter(|i| self.life.expecting[*i].due_day <= day)
            .collect();
        let mut done = Vec::new();
        for i in due {
            let mut e = self.life.expecting[i].clone();
            // Born where a parent lives now. With no parent left in the
            // village (both died, or the last one moved away), no birth.
            let alive: Vec<ResidentId> = e
                .parents
                .iter()
                .copied()
                .filter(|p| !self.is_gone(*p))
                .collect();
            let Some(&first) = alive.first() else {
                done.push(i);
                continue;
            };
            if !alive
                .iter()
                .any(|p| self.resident(*p).household == e.household)
            {
                e.household = self.resident(first).household;
                self.life.expecting[i].household = e.household;
            }
            let home = self.households[e.household.index()].home;
            let parents: Vec<ResidentId> = alive
                .into_iter()
                .filter(|p| self.resident(*p).household == e.household)
                .collect();
            // Born at home with a parent there; otherwise tomorrow night.
            if !parents
                .iter()
                .any(|p| self.resident(*p).state == ResState::At(home))
            {
                self.life.expecting[i].due_day = day + 1;
                continue;
            }
            self.be_born(e.household, &e.parents, day);
            done.push(i);
        }
        for i in done.into_iter().rev() {
            self.life.expecting.remove(i);
        }
        // Couples who learn a baby is on the way.
        let mut expecting: Vec<HouseholdId> =
            self.life.expecting.iter().map(|e| e.household).collect();
        expecting.sort_unstable();
        for hi in 0..self.households.len() {
            let h = HouseholdId(hi as u32);
            if self.households[hi].members.len() < 2 || expecting.binary_search(&h).is_ok() {
                continue;
            }
            // The year's draw first: most nights it rules a couple out
            // before anything else is looked at (same draw as `yearly`).
            let draw = yearly_draw(self.seed, "birth", (day << 32) | hi as u64);
            if draw >= (0..=3).map(birth_pct).max().unwrap_or(0) {
                continue;
            }
            let Some((a, b)) = self.couple_in(h) else {
                continue;
            };
            let (aa, ba) = (self.resident(a).age, self.resident(b).age);
            if !PARENT_AGES.contains(&aa.min(ba)) || aa.max(ba) > 50 {
                continue;
            }
            let cap = self.dwelling_capacity(self.households[hi].home) as usize;
            if self.households[hi].members.len() >= cap {
                continue;
            }
            let mut kids = self.children_of(a);
            kids.extend(self.children_of(b));
            kids.sort();
            kids.dedup();
            if draw >= birth_pct(kids.len()) {
                continue;
            }
            self.begin_expecting(h);
        }
    }

    /// The first couple living together in a household, if any.
    fn couple_in(&self, h: HouseholdId) -> Option<(ResidentId, ResidentId)> {
        for &m in &self.households[h.index()].members {
            if self.life.is_leaving(m) {
                continue;
            }
            if let Some(p) = self.partner_of(m) {
                if self.resident(p).household == h && !self.life.is_leaving(p) {
                    return Some((m.min(p), m.max(p)));
                }
            }
        }
        None
    }

    /// A couple in `h` learn they are expecting; the baby is due in
    /// `DUE_DAYS`. Returns false if there is no couple or one is on the way.
    pub fn begin_expecting(&mut self, h: HouseholdId) -> bool {
        let Some((a, b)) = self.couple_in(h) else {
            return false;
        };
        if self.life.expecting.iter().any(|e| e.household == h) {
            return false;
        }
        let day = self.tick / TICKS_PER_DAY + 1;
        let due_day = day + DUE_DAYS;
        self.life.expecting.push(Expecting {
            household: h,
            parents: vec![a, b],
            due_day,
        });
        let note = format!(
            "expecting a baby, due {}",
            birthday_label(day_of_year(due_day))
        );
        self.residents[a.index()].last_note = note.clone();
        self.residents[b.index()].last_note = note;
        true
    }

    /// A baby is born at home, with family links to parents (including one
    /// who died before the birth), brothers and sisters, and grandparents.
    fn be_born(&mut self, h: HouseholdId, parents: &[ResidentId], day: u64) -> ResidentId {
        let home = self.households[h.index()].home;
        let rid = ResidentId(self.residents.len() as u32);
        let mut rng = SimRng::stream(self.seed, "baby", rid.0 as u64);
        let given = GIVEN[rng.below(GIVEN.len() as u64) as usize];
        let surname = self.surname_of(h);
        let mut r = Resident::new(
            rid,
            format!("{given} {surname}"),
            0,
            h,
            home,
            ResState::At(home),
        );
        r.traits = seed_traits(self.seed, rid);
        r.plan_day = day;
        r.last_note = format!("born at {}", self.place(home).name);
        self.residents.push(r);
        self.part_touch(rid);
        self.households[h.index()].members.push(rid);
        self.life.born.push((rid, day));
        let mut siblings = Vec::new();
        let mut grand = Vec::new();
        for p in parents {
            siblings.extend(self.children_of(*p));
            grand.extend(
                self.resident(*p)
                    .kin
                    .iter()
                    .filter(|k| k.rel == Rel::Child && !self.is_gone(k.who))
                    .map(|k| k.who),
            );
        }
        for p in parents {
            self.add_kin(*p, rid, Rel::Parent);
        }
        siblings.sort();
        siblings.dedup();
        for s in siblings {
            self.add_kin(s, rid, Rel::Sibling);
        }
        grand.sort();
        grand.dedup();
        for g in grand {
            self.add_kin(g, rid, Rel::Grandparent);
        }
        self.life.year_mut(year_of(day)).births += 1;
        for p in parents {
            if !self.is_gone(*p) {
                self.residents[p.index()].last_note = format!("welcomed baby {given}");
            }
        }
        self.log(format!(
            "{rid} {given} {surname} born at {}",
            self.place(home).name
        ));
        rid
    }

    // ------------------------------------------------------------ couples

    fn new_couples(&mut self, day: u64) {
        let singles: Vec<ResidentId> = self
            .residents
            .iter()
            .filter(|r| {
                COURTING_AGES.contains(&r.age)
                    && r.state == ResState::At(r.home)
                    && !self.life.is_leaving(r.id)
                    // A foster carer is here for the children (Section 100).
                    && !self.is_foster_leaving(r.id)
            })
            .map(|r| r.id)
            .filter(|r| self.partner_of(*r).is_none())
            .collect();
        if singles.len() < 2 {
            return;
        }
        // Singles by age, each list in id order, so a match is found by
        // looking outwards from the same age instead of through everyone.
        let mut by_age: Vec<Vec<ResidentId>> = vec![Vec::new(); *COURTING_AGES.end() as usize + 1];
        for &s in &singles {
            by_age[self.resident(s).age as usize].push(s);
        }
        let mut taken: Vec<ResidentId> = Vec::new();
        for &a in &singles {
            if taken.contains(&a)
                || !yearly(self.seed, "couple", (day << 32) | a.0 as u64, COUPLE_PCT)
            {
                continue;
            }
            let ar = self.resident(a);
            let reach = self.walk_reach(self.place(ar.home).node);
            let suits = |b: ResidentId| {
                b != a
                    && !taken.contains(&b)
                    && ar.kin_of(b).is_none()
                    && reach[self.place(self.resident(b).home).node.index()]
            };
            // The closest in age, then the lowest id.
            let mut pick = None;
            for gap in 0..=MAX_AGE_GAP {
                let ages = [ar.age.checked_sub(gap), (gap > 0).then_some(ar.age + gap)];
                pick = ages
                    .into_iter()
                    .flatten()
                    .filter_map(|age| by_age.get(age as usize))
                    .filter_map(|list| list.iter().copied().find(|b| suits(*b)))
                    .min();
                if pick.is_some() {
                    break;
                }
            }
            if let Some(b) = pick {
                taken.push(a);
                taken.push(b);
                self.form_couple(a, b);
            }
        }
    }

    /// `a` and `b` become a couple and look for a home together. Returns a
    /// line saying where they live.
    pub fn form_couple(&mut self, a: ResidentId, b: ResidentId) -> String {
        self.add_kin(a, b, Rel::Partner);
        // Hoping for a home of their own: now they look for one together.
        self.life
            .waiting
            .retain(|w| !(w.with.is_none() && (w.who == a || w.who == b)));
        let day = self.tick / TICKS_PER_DAY + 1;
        self.life.year_mut(year_of(day)).couples += 1;
        let (an, bn) = (self.resident(a).name.clone(), self.resident(b).name.clone());
        self.residents[a.index()].last_note = format!("now a couple with {bn}");
        self.residents[b.index()].last_note = format!("now a couple with {an}");
        if self.settle_couple(a, b) {
            let home = self.resident(a).home;
            format!("{an} and {bn} live together at {}", self.place(home).name)
        } else {
            self.life.waiting.push(Waiting {
                who: a,
                with: Some(b),
                since_day: day,
            });
            format!("{an} and {bn} live apart until a home is free")
        }
    }

    /// Find a couple a home together: one partner moves in with the other if
    /// that one lives on their own (with their children) and there is room;
    /// otherwise both move to an empty home with room. False if neither works.
    fn settle_couple(&mut self, a: ResidentId, b: ResidentId) -> bool {
        self.settle_couple_among(a, b, &mut None)
    }

    /// As `settle_couple`, looking for an empty home through `vacant` (see
    /// `home_of_their_own_among`).
    fn settle_couple_among(
        &mut self,
        a: ResidentId,
        b: ResidentId,
        vacant: &mut Option<Vec<PlaceId>>,
    ) -> bool {
        let (ha, hb) = (self.resident(a).household, self.resident(b).household);
        if ha == hb {
            return true;
        }
        let (ua, ub) = (self.unit_of(a), self.unit_of(b));
        let alone_a = self.present_members(ha).len() == ua.len();
        let alone_b = self.present_members(hb).len() == ub.len();
        let room = |w: &World, h: HouseholdId, extra: usize| {
            let hh = &w.households[h.index()];
            hh.members.len() + extra <= w.dwelling_capacity(hh.home) as usize
        };
        let reach = self.walk_reach(self.place(self.resident(a).home).node);
        let mut into: Vec<(u32, HouseholdId, Vec<ResidentId>)> = Vec::new();
        if alone_b && self.can_leave(&ua) && room(self, hb, ua.len()) {
            let cap = self.dwelling_capacity(self.households[hb.index()].home);
            into.push((cap, hb, ua.clone()));
        }
        if alone_a && self.can_leave(&ub) && room(self, ha, ub.len()) {
            let cap = self.dwelling_capacity(self.households[ha.index()].home);
            into.push((cap, ha, ub.clone()));
        }
        // The roomier home, then the lower household id.
        into.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1));
        if let Some((_, host, unit)) = into.into_iter().next() {
            self.move_unit(&unit, host);
            return true;
        }
        if !self.can_leave(&ua) || !self.can_leave(&ub) {
            return false;
        }
        let need = ua.len() + ub.len();
        let rb = self.walk_reach(self.place(self.resident(b).home).node);
        // Under tenure (Section 39), a home they can take together.
        let means = self.tenure.on.then(|| {
            let both: Vec<ResidentId> = ua.iter().chain(ub.iter()).copied().collect();
            let mut m = self.means_of(&both, self.unit_cash(&ua) + self.unit_cash(&ub));
            // Each partner's household moving out whole sells the home it owns.
            m.equity_p = self.released_p(&ua) + self.released_p(&ub);
            m
        });
        let home = vacant
            .get_or_insert_with(|| self.vacant_homes())
            .iter()
            .copied()
            .find(|p| {
                let n = self.place(*p).node.index();
                reach[n]
                    && rb[n]
                    && self.dwelling_capacity(*p) as usize >= need
                    && means.is_none_or(|m| self.tenure_offer(*p, &m).is_some())
            });
        let Some(home) = home else {
            return false;
        };
        let offer = means.and_then(|m| self.tenure_offer(home, &m).map(|o| (o, m)));
        let surname = self.surname_of(ha);
        let nh = self.new_household(home, &surname);
        self.move_unit(&ua, nh);
        self.move_unit(&ub, nh);
        if let Some((o, m)) = offer {
            self.tenure_take(nh, home, o, m, false);
        }
        true
    }

    /// A new household in an empty home. It plans its first day at its
    /// usual dawn slot (or now, if that has passed).
    pub(crate) fn new_household(&mut self, home: PlaceId, surname: &str) -> HouseholdId {
        let hid = HouseholdId(self.households.len() as u32);
        self.households.push(Household {
            id: hid,
            name: format!("The {surname} household"),
            home,
            members: vec![],
            cash_p: 0,
            pantry_units: 0,
            planned_day: 0,
            shop_list: 0,
            replans: 0,
        });
        let day = self.tick / TICKS_PER_DAY + 1;
        self.schedule(
            crate::daily::plan_slot(hid, day),
            Event::PlanHousehold {
                household: hid,
                day,
            },
        );
        self.life.year_mut(year_of(day)).new_households += 1;
        hid
    }

    /// Move a person and the children they bring up into household `to`.
    /// They walk there together; their savings come with them (all of them
    /// if nobody is left behind, otherwise a fair share).
    fn move_unit(&mut self, unit: &[ResidentId], to: HouseholdId) {
        self.move_unit_as(unit, to, "moved in together");
    }

    /// As `move_unit`; `why` says why, if the whole household goes.
    pub(crate) fn move_unit_as(&mut self, unit: &[ResidentId], to: HouseholdId, why: &str) {
        let from = self.resident(unit[0]).household;
        let left_behind = self.households[from.index()].members.len() > unit.len();
        if left_behind {
            self.share_out(
                from,
                Account::Household(to),
                unit.len(),
                "moved out with a share of the savings",
            );
            // Someone who drives to work takes their car.
            self.pass_cars(from, to, Some(unit));
        }
        let old_home = self.resident(unit[0]).home;
        let new_home = self.households[to.index()].home;
        for m in unit {
            self.households[from.index()].members.retain(|x| x != m);
            self.households[to.index()].members.push(*m);
            let r = &mut self.residents[m.index()];
            r.household = to;
            r.home = new_home;
        }
        // A baby on the way moves with a parent who leaves no other parent
        // behind (a widowed parent setting up home again).
        let residents = &self.residents;
        for e in &mut self.life.expecting {
            if e.household == from
                && e.parents.iter().any(|p| unit.contains(p))
                && !e.parents.iter().any(|p| {
                    let r = &residents[p.index()];
                    r.state != ResState::Gone && r.household == from
                })
            {
                e.household = to;
            }
        }
        if !left_behind {
            self.wind_up_into(from, to, why);
        }
        let lead = unit[0];
        let carry = unit[1..].to_vec();
        let place = self.place(new_home).name.clone();
        let names = carry
            .iter()
            .map(|k| self.resident(*k).name.clone())
            .collect::<Vec<_>>();
        let lname = self.resident(lead).name.clone();
        for k in &carry {
            self.residents[k.index()].last_note = format!("moving to {place} with {lname}");
        }
        if old_home != new_home {
            let now = self.tick;
            self.set_plan(
                lead,
                vec![Activity {
                    depart_at: now,
                    dest: new_home,
                    purpose: Purpose::Home,
                    carry,
                }],
            );
        }
        self.residents[lead.index()].last_note = if names.is_empty() {
            format!("moving in to {place}")
        } else {
            format!("moving in to {place} with {}", names.join(" and "))
        };
        let tick = self.tick;
        self.residents[lead.index()].exception(tick, format!("moved to {place}"));
    }

    // ------------------------------------------------------------ leaving home

    fn leaving_home(&mut self, day: u64) {
        let mut waiting: Vec<ResidentId> = self
            .life
            .waiting
            .iter()
            .flat_map(|w| [Some(w.who), w.with])
            .flatten()
            .collect();
        waiting.sort_unstable();
        let mut want: Vec<ResidentId> = Vec::new();
        let mut for_work: Vec<ResidentId> = Vec::new();
        for r in &self.residents {
            if self.is_foster_leaving(r.id) {
                continue;
            }
            let with_parent = || {
                r.kin.iter().any(|k| {
                    k.rel == Rel::Child && {
                        let p = self.resident(k.who);
                        p.state != ResState::Gone && p.household == r.household
                    }
                })
            };
            // No work here: some go to find it in the towns.
            if WORK_AWAY_AGES.contains(&r.age)
                && r.job.is_none()
                && r.seeking_work
                && r.state == ResState::At(r.home)
                && !self.life.is_leaving(r.id)
                && self.partner_of(r.id).is_none()
                && self.unit_of(r.id).len() == 1
                && with_parent()
                && yearly(
                    self.seed,
                    "workaway",
                    (day << 32) | r.id.0 as u64,
                    WORK_AWAY_PCT,
                )
            {
                for_work.push(r.id);
                continue;
            }
            if !LEAVING_HOME_AGES.contains(&r.age)
                || r.job.is_none()
                || r.state != ResState::At(r.home)
                || self.life.is_leaving(r.id)
                || waiting.binary_search(&r.id).is_ok()
            {
                continue;
            }
            if !with_parent() || self.partner_of(r.id).is_some() || self.unit_of(r.id).len() > 1 {
                continue;
            }
            if yearly(
                self.seed,
                "leave",
                (day << 32) | r.id.0 as u64,
                LEAVE_HOME_PCT,
            ) {
                want.push(r.id);
            }
        }
        for rid in for_work {
            self.life.waiting.retain(|w| w.who != rid);
            self.begin_leaving(rid, "no work in the village");
        }
        for rid in want {
            self.want_own_home(rid);
        }
    }

    /// `rid` wants a home of their own: they move into an empty home within
    /// reach, or wait for one (and move away after a year). True if moved.
    pub fn want_own_home(&mut self, rid: ResidentId) -> bool {
        if self.home_of_their_own(rid) {
            return true;
        }
        if !self.life.waiting.iter().any(|w| w.who == rid) {
            let day = self.tick / TICKS_PER_DAY + 1;
            self.residents[rid.index()].last_note =
                "would like a home of their own; none is free".into();
            self.life.waiting.push(Waiting {
                who: rid,
                with: None,
                since_day: day,
            });
        }
        false
    }

    /// Move `rid` into an empty home within walking reach. False if none.
    fn home_of_their_own(&mut self, rid: ResidentId) -> bool {
        self.home_of_their_own_among(rid, &mut None)
    }

    /// As `home_of_their_own`, looking through `vacant` (the empty homes,
    /// worked out on first use and kept while nobody has moved).
    fn home_of_their_own_among(
        &mut self,
        rid: ResidentId,
        vacant: &mut Option<Vec<PlaceId>>,
    ) -> bool {
        let unit = self.unit_of(rid);
        if !self.can_leave(&unit) {
            return false;
        }
        let reach = self.walk_reach(self.place(self.resident(rid).home).node);
        // Under tenure (Section 39), only a home they can buy, rent or (in
        // housing need) have from the council.
        let means = self.tenure.on.then(|| {
            let mut m = self.means_of(&unit, self.unit_cash(&unit));
            // A household moving out whole sells the home it owns.
            m.equity_p = self.released_p(&unit);
            m
        });
        let Some(home) = vacant
            .get_or_insert_with(|| self.vacant_homes())
            .iter()
            .copied()
            .find(|p| {
                reach[self.place(*p).node.index()]
                    && self.dwelling_capacity(*p) as usize >= unit.len()
                    && means.is_none_or(|m| self.tenure_offer(*p, &m).is_some())
            })
        else {
            return false;
        };
        let offer = means.and_then(|m| self.tenure_offer(home, &m).map(|o| (o, m)));
        let surname = self.surname_of(self.resident(rid).household);
        let nh = self.new_household(home, &surname);
        self.move_unit(&unit, nh);
        if let Some((o, m)) = offer {
            self.tenure_take(nh, home, o, m, false);
        }
        true
    }

    /// People waiting for a home try again each night. A couple living
    /// apart gives up after a year and keeps two homes; a young adult who
    /// has waited a year moves away from the village.
    fn housing_waits(&mut self, day: u64) {
        let list = std::mem::take(&mut self.life.waiting);
        let mut keep = Vec::new();
        // The empty homes, worked out once and again only after a move.
        let mut vacant = None;
        for w in list {
            if self.is_gone(w.who) || w.with.is_some_and(|p| self.is_gone(p)) {
                continue;
            }
            let housed = match w.with {
                Some(p) => self.settle_couple_among(w.who, p, &mut vacant),
                None => self.home_of_their_own_among(w.who, &mut vacant),
            };
            if housed {
                vacant = None;
                continue;
            }
            if day >= w.since_day + YEAR_DAYS {
                match w.with {
                    Some(p) => {
                        let note = "keeping their own homes: none was free for both";
                        self.residents[w.who.index()].last_note = note.into();
                        self.residents[p.index()].last_note = note.into();
                    }
                    None => {
                        self.begin_leaving(w.who, "no home free in the village for a year");
                    }
                }
                continue;
            }
            keep.push(w);
        }
        // Anyone who joined the list during this pass stays on it too.
        keep.append(&mut self.life.waiting);
        self.life.waiting = keep;
    }

    /// `rid` leaves the village for good: they give up their job and walk out
    /// by the regional road. They stay in their household until they reach it.
    pub fn begin_leaving(&mut self, rid: ResidentId, reason: &str) -> bool {
        let Some(gw) = self.gateway_place() else {
            return false;
        };
        let r = self.resident(rid);
        let ResState::At(here) = r.state else {
            return false;
        };
        if self.life.is_leaving(rid)
            || self.left_alone_if_leaves(rid, here, &[]).is_some()
            || self
                .walk_route(self.place(here).node, self.place(gw).node)
                .is_err()
        {
            return false;
        }
        // The gateway contract (T-25): over a shut county road they wait at
        // home and set off when it opens.
        if self.leaving_waits(rid, reason) {
            return false;
        }
        self.give_up_job(rid);
        let r = &mut self.residents[rid.index()];
        r.seeking_work = false;
        if r.school.take().is_some() {
            self.school_roll = None;
        }
        self.life.leaving.push(rid);
        self.life.waiting.retain(|w| w.who != rid);
        let now = self.tick;
        self.set_plan(
            rid,
            vec![Activity {
                depart_at: now,
                dest: gw,
                purpose: Purpose::Leaving,
                carry: vec![],
            }],
        );
        let tick = self.tick;
        let r = &mut self.residents[rid.index()];
        r.last_note = format!("leaving the village: {reason}");
        r.exception(tick, format!("leaving the village: {reason}"));
        self.log(format!("{rid} leaving the village: {reason}"));
        true
    }

    /// The whole of household `h` leaves the village together, an adult
    /// leading and the rest with them (Section 48: a household with
    /// nowhere to live). Everyone must be at home and the way out open.
    pub(crate) fn household_moves_away(&mut self, h: HouseholdId, reason: &str) -> bool {
        let Some(gw) = self.gateway_place() else {
            return false;
        };
        let home = self.households[h.index()].home;
        let mut members = self.households[h.index()].members.clone();
        if members.is_empty()
            || self.road_shut()
            || members
                .iter()
                .any(|m| self.resident(*m).state != ResState::At(home) || self.life.is_leaving(*m))
            || self
                .walk_route(self.place(home).node, self.place(gw).node)
                .is_err()
        {
            return false;
        }
        members.sort_by_key(|m| (!is_adult(self.resident(*m).age), *m));
        if !is_adult(self.resident(members[0]).age) {
            return false;
        }
        let tick = self.tick;
        for m in &members {
            self.give_up_job(*m);
            let r = &mut self.residents[m.index()];
            r.seeking_work = false;
            let had_school = r.school.take().is_some();
            r.last_note = format!("leaving the village: {reason}");
            r.exception(tick, format!("leaving the village: {reason}"));
            if had_school {
                self.school_roll = None;
            }
            self.life.leaving.push(*m);
            self.life
                .waiting
                .retain(|w| w.who != *m && w.with != Some(*m));
        }
        let lead = members[0];
        self.set_plan(
            lead,
            vec![Activity {
                depart_at: tick,
                dest: gw,
                purpose: Purpose::Leaving,
                carry: members[1..].to_vec(),
            }],
        );
        let name = self.households[h.index()].name.clone();
        self.log(format!("{name} leaving the village: {reason}"));
        true
    }

    /// End of a walk out of the village. At the regional road they are gone,
    /// with their share of the household's savings. Turned back on the way
    /// (a road removed), they simply stay.
    pub(crate) fn finish_leaving(&mut self, rid: ResidentId, at: PlaceId) {
        if !self.life.is_leaving(rid) {
            return;
        }
        // At a shut boundary they wait there for it to open (T-25).
        if self.place(at).kind == PlaceKind::Gateway && self.boundary_holds(rid) {
            return;
        }
        if self.place(at).kind != PlaceKind::Gateway && self.is_foster_leaving(rid) {
            // A foster carer turned back tries again in an hour (they are
            // not one of the household).
            let tick = self.tick;
            if let Some(gw) = self.gateway_place() {
                self.set_plan(
                    rid,
                    vec![Activity {
                        depart_at: tick + TICKS_PER_HOUR,
                        dest: gw,
                        purpose: Purpose::Leaving,
                        carry: vec![],
                    }],
                );
            }
            return;
        }
        self.life.leaving.retain(|x| *x != rid);
        if self.place(at).kind != PlaceKind::Gateway {
            // Turned back (the way out was cut): they stay, go home if they
            // are not there, and join the household's plans from tomorrow.
            let tick = self.tick;
            let home = self.resident(rid).home;
            let note = "turned back on the way out of the village";
            let r = &mut self.residents[rid.index()];
            r.last_note = note.into();
            r.exception(tick, note.to_string());
            if at != home {
                self.set_plan(
                    rid,
                    vec![Activity {
                        depart_at: tick,
                        dest: home,
                        purpose: Purpose::Home,
                        carry: vec![],
                    }],
                );
            }
            return;
        }
        let tick = self.tick;
        let h = self.resident(rid).household;
        // The last of a household to go sells a home it owned first.
        if self.households[h.index()].members == [rid] {
            self.tenure_release(h);
        }
        let foster = self.is_foster_leaving(rid);
        if !foster {
            self.share_out(h, Account::External, 1, "moved away with savings");
        }
        self.gateway_left();
        self.households[h.index()].members.retain(|m| *m != rid);
        let reason = self
            .resident(rid)
            .exceptions
            .iter()
            .rev()
            .find_map(|e| {
                e.1.strip_prefix("leaving the village: ")
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "moved away".into());
        let (name, age) = {
            let r = &mut self.residents[rid.index()];
            r.state = ResState::Gone;
            r.plan.clear();
            r.plan_idx = 0;
            r.plan_gen += 1;
            r.itinerary.clear();
            r.last_note = format!("moved away ({reason})");
            (r.name.clone(), r.age)
        };
        self.part_touch(rid);
        self.dogs_person_gone(rid);
        self.forget(rid);
        self.life.archive.push(Archived {
            who: rid,
            name: name.clone(),
            age,
            household: h,
            at: tick,
            how: Departure::MovedAway,
            reason,
        });
        if !foster {
            self.life
                .year_mut(year_of(tick / TICKS_PER_DAY + 1))
                .moved_away += 1;
        }
        self.log(format!("{rid} {name} moved away"));
        self.after_departure(h);
    }

    // ------------------------------------------------------------ carers

    /// A baby keeps one parent at home: if every adult in a household with a
    /// baby works or wants work, the lowest paid gives up work to look after
    /// them. Once no baby is left, adults at home look for work again.
    fn carers(&mut self, _day: u64) {
        for hi in 0..self.households.len() {
            let h = HouseholdId(hi as u32);
            // Most households have no baby and no one staying home: check
            // that without building lists.
            let quiet = self.households[hi].members.iter().all(|m| {
                let r = self.resident(*m);
                !needs_constant_care(r.age)
                    && !(is_adult(r.age)
                        && r.job.is_none()
                        && !r.seeking_work
                        && !is_retired(r.age))
            });
            if quiet {
                continue;
            }
            let mem = self.present_members(h);
            if mem.is_empty() {
                continue;
            }
            let baby = mem
                .iter()
                .copied()
                .find(|m| needs_constant_care(self.resident(*m).age));
            let adults: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| is_adult(self.resident(*m).age))
                .collect();
            match baby {
                Some(b) => {
                    let home_already = adults.iter().any(|a| {
                        let r = self.resident(*a);
                        is_retired(r.age) || (r.job.is_none() && !r.seeking_work)
                    });
                    if home_already || adults.is_empty() {
                        continue;
                    }
                    let bname = self.resident(b).name.clone();
                    // A jobless adult stops looking; otherwise the lowest
                    // weekly wage gives up work.
                    if let Some(a) = adults
                        .iter()
                        .copied()
                        .find(|a| self.resident(*a).job.is_none())
                    {
                        let r = &mut self.residents[a.index()];
                        r.seeking_work = false;
                        r.last_note = format!("staying home to look after {bname}");
                        continue;
                    }
                    let a = adults
                        .iter()
                        .copied()
                        .min_by_key(|a| {
                            (
                                self.resident(*a)
                                    .job
                                    .map(|j| self.weekly_wage_p(j))
                                    .unwrap_or(0),
                                *a,
                            )
                        })
                        .expect("adults");
                    let was = self.give_up_job(a);
                    let tick = self.tick;
                    let r = &mut self.residents[a.index()];
                    r.seeking_work = false;
                    let note = match was {
                        Some((title, _)) => {
                            format!("gave up work as {title} to look after {bname}")
                        }
                        None => format!("staying home to look after {bname}"),
                    };
                    r.exception(tick, note.clone());
                    r.last_note = note;
                }
                None => {
                    for a in adults {
                        let r = &mut self.residents[a.index()];
                        if r.job.is_none() && !r.seeking_work && !is_retired(r.age) {
                            r.seeking_work = true;
                            r.last_note = "back to looking for work".into();
                        }
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ reports

    /// The villager calendar and this year's events, for the village panel.
    pub fn life_lines(&self) -> Vec<String> {
        let day = self.tick / TICKS_PER_DAY + 1;
        let mut out = vec![format!(
            "{} (day {} of {YEAR_DAYS})",
            self.date_label(day),
            day_of_year(day) + 1
        )];
        out.push(format!(
            "{} people in {} households",
            self.population(),
            self.live_households()
        ));
        let book = |y: &YearBook| {
            let parts: Vec<String> = [
                (y.births, "born"),
                (y.deaths, "died"),
                (y.couples, "new couple(s)"),
                (y.new_households, "new home(s) set up"),
                (y.moved_away, "moved away"),
                (y.came_of_age, "left school"),
                (y.retirements, "retired"),
            ]
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| format!("{n} {what}"))
            .collect();
            if parts.is_empty() {
                "quiet".to_string()
            } else {
                parts.join(", ")
            }
        };
        let year = year_of(day);
        if let Some(y) = self.life.years.iter().rev().find(|y| y.year == year) {
            out.push(format!("This year: {}", book(y)));
        }
        if let Some(y) = self.life.years.iter().rev().find(|y| y.year + 1 == year) {
            out.push(format!("Last year: {}", book(y)));
        }
        for e in self.life.expecting.iter().take(3) {
            out.push(format!(
                "{} expecting a baby (due {})",
                self.households[e.household.index()].name,
                birthday_label(day_of_year(e.due_day))
            ));
        }
        if !self.life.waiting.is_empty() {
            let longest = self
                .life
                .waiting
                .iter()
                .map(|w| day.saturating_sub(w.since_day))
                .max()
                .unwrap_or(0);
            out.push(format!(
                "Waiting for a home: {} (longest {longest} days); build homes to keep them",
                self.life.waiting.len()
            ));
        }
        for a in self.life.archive.iter().rev().take(3) {
            out.push(self.archive_line(a));
        }
        out
    }

    fn archive_line(&self, a: &Archived) -> String {
        let day = a.at / TICKS_PER_DAY + 1;
        let when = format!(
            "{}, {}",
            birthday_label(day_of_year(day)),
            self.year_label(a.at)
        );
        match a.how {
            Departure::Died => format!("{} died aged {} ({}), {when}", a.name, a.age, a.reason),
            Departure::MovedAway => {
                format!(
                    "{} moved away aged {} ({}), {when}",
                    a.name, a.age, a.reason
                )
            }
        }
    }

    /// Birthday, birth, family events and (for those gone) how they left,
    /// for the person inspector.
    pub fn life_story(&self, rid: ResidentId) -> Vec<String> {
        let mut out = Vec::new();
        if !self.life.enabled {
            return out;
        }
        if let Some(a) = self.life.archived(rid) {
            out.push(self.archive_line(a));
            return out;
        }
        let r = self.resident(rid);
        let bday = self.life.birthday(self.seed, rid);
        let mut line = format!("Birthday: {} (turns {})", birthday_label(bday), r.age + 1);
        if let Some(d) = self.life.born_on(rid) {
            line.push_str(&format!("; born in the village, {}", self.date_label(d)));
        }
        out.push(line);
        if let Some(e) = self
            .life
            .expecting
            .iter()
            .find(|e| e.parents.contains(&rid))
        {
            out.push(format!(
                "Expecting a baby, due {}",
                birthday_label(day_of_year(e.due_day))
            ));
        }
        let day = self.tick / TICKS_PER_DAY + 1;
        if let Some(w) = self
            .life
            .waiting
            .iter()
            .find(|w| w.who == rid || w.with == Some(rid))
        {
            out.push(match w.with {
                Some(_) => format!(
                    "Living apart from their partner until a home is free ({} days)",
                    day.saturating_sub(w.since_day)
                ),
                None => format!(
                    "Hoping for a home of their own ({} days; moves away after {YEAR_DAYS})",
                    day.saturating_sub(w.since_day)
                ),
            });
        }
        if self.life.is_leaving(rid) {
            out.push("Leaving the village".into());
        }
        out
    }
}
