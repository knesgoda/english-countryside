//! SYS-11 part 1: GP surgeries on the common service model.
//!
//! request -> eligibility, capacity, staff and time -> appointment -> travel
//! -> handled -> resolved, missed or dropped, always with the reason.
//!
//! People need to see a GP now and then (a chance each day by age, on the
//! real clock like the rest of the daily round). Each person belongs to the
//! surgery nearest their home within half an hour on foot, or else to the
//! practice in the towns if they can get there (a car, or the bus). At a
//! village surgery the receptionist works through the requests at 08:05 on
//! weekdays and books each into the first ten-minute slot, from tomorrow,
//! that fits the patient's day: after work or school, between school runs,
//! or a day off work if nothing fits within a week. The appointment goes
//! into the household's plan for that day; at the slot the patient must be
//! in the surgery and so must the GP. The practice in the towns is beyond
//! the map: its patients travel there and back for real, and are seen if
//! they are there at their time.

use crate::daily::{weekday, weekday_name, SCHOOL_END};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::codec::{Dec, DecodeError, Enc, Persist};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{SimRng, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// One appointment.
pub const CONSULT: Tick = 10 * MIN;
/// The receptionist's morning list, on weekdays.
pub const LIST_AT: Tick = 8 * HOUR + 5 * MIN;
/// GP sessions: morning and afternoon, as times of day (start, end).
pub const SESSIONS: [(Tick, Tick); 2] = [(8 * HOUR + 30 * MIN, 12 * HOUR), (14 * HOUR, 18 * HOUR)];
/// Appointments are offered this many days ahead at most.
pub const BOOK_DAYS: u64 = 14;
/// Working patients wait this many days for a slot after work before they
/// take a day off for one.
pub const AFTER_WORK_DAYS: u64 = 7;
/// A surgery serves homes within this walk.
pub const CATCHMENT: Tick = 30 * MIN;
/// Patients arrive this long before their slot.
pub const ARRIVE_EARLY: Tick = 5 * MIN;
/// Without children to fetch, a free day's appointment falls between these.
pub const DAYTIME: (Tick, Tick) = (9 * HOUR + 30 * MIN, 14 * HOUR + 30 * MIN);
/// At the practice in the towns: waiting room and consultation together.
pub const TOWNS_VISIT: Tick = 40 * MIN;
/// A request is given up after this many missed appointments.
pub const MAX_TRIES: u32 = 3;
/// Finished requests kept for the panels and reports.
pub const LOG_KEEP: usize = 2048;

/// GP consultations a year by age, in tenths (provisional: roughly the
/// English averages, more for the very young and the old).
pub fn visits_a_year_x10(age: u32) -> u64 {
    match age {
        0..=4 => 60,
        5..=15 => 25,
        16..=44 => 35,
        45..=64 => 50,
        65..=79 => 70,
        _ => 90,
    }
}

/// Where a request is handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Practice {
    /// A surgery in the village.
    Surgery(PlaceId),
    /// The practice in the towns, beyond the map.
    Towns,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReqState {
    /// Not booked yet.
    Waiting,
    /// An appointment at `at` (a surgery, or the towns), starting at `slot`.
    Booked {
        at: PlaceId,
        slot: Tick,
        /// The patient takes the day off work for it.
        day_off: bool,
    },
    /// Seen by a GP.
    Seen { at: PlaceId, tick: Tick },
    /// Given up, with the reason.
    Dropped { tick: Tick },
}

impl Persist for ReqState {
    fn save(&self, e: &mut Enc) {
        match self {
            ReqState::Waiting => e.tag("wait"),
            ReqState::Booked { at, slot, day_off } => {
                e.tag("booked");
                e.put(at);
                e.u64(*slot);
                e.bool(*day_off)
            }
            ReqState::Seen { at, tick } => {
                e.tag("seen");
                e.put(at);
                e.u64(*tick)
            }
            ReqState::Dropped { tick } => {
                e.tag("dropped");
                e.u64(*tick)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "wait" => ReqState::Waiting,
            "booked" => ReqState::Booked {
                at: d.get()?,
                slot: d.u64()?,
                day_off: d.bool()?,
            },
            "seen" => ReqState::Seen {
                at: d.get()?,
                tick: d.u64()?,
            },
            "dropped" => ReqState::Dropped { tick: d.u64()? },
            t => return Err(DecodeError(format!("bad request state `{t}`"))),
        })
    }
}

/// Someone needing to see a GP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: u32,
    pub who: ResidentId,
    pub raised: Tick,
    pub state: ReqState,
    /// Missed appointments so far.
    pub tries: u32,
    /// What is happening and why, for people ("waiting: no GP at Surgery").
    pub why: String,
    /// What happened, oldest first: (tick, what).
    pub history: Vec<(Tick, String)>,
}
ec_sim_core::persist_struct!(Request {
    id,
    who,
    raised,
    state,
    tries,
    why,
    history
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HealthStats {
    pub raised: u64,
    pub seen_village: u64,
    pub seen_towns: u64,
    pub missed: u64,
    pub dropped: u64,
    /// Ticks from request to being seen, summed over everyone seen.
    pub wait_ticks: u64,
}
ec_sim_core::persist_struct!(HealthStats {
    raised,
    seen_village,
    seen_towns,
    missed,
    dropped,
    wait_ticks
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Health {
    pub enabled: bool,
    pub next_id: u32,
    /// Open requests (waiting or booked), oldest first.
    pub open: Vec<Request>,
    /// Finished requests (seen or dropped), oldest first; the last
    /// `LOG_KEEP`.
    pub done: Vec<Request>,
    pub stats: HealthStats,
}
ec_sim_core::persist_struct!(Health {
    enabled,
    next_id,
    open,
    done,
    stats
});

fn day_of(t: Tick) -> u64 {
    t / TICKS_PER_DAY + 1
}

fn day_start(day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY
}

/// "Tue 10:20 (Day 9)"
pub fn fmt_slot(t: Tick) -> String {
    let d = day_of(t);
    format!("{} {} (Day {d})", weekday_name(d), fmt_clock(t))
}

/// The ten-minute slots of a surgery day, as times of day.
pub fn slots() -> impl Iterator<Item = Tick> {
    SESSIONS.iter().flat_map(|(a, b)| {
        (0..)
            .map(move |i| a + i * CONSULT)
            .take_while(move |t| t + CONSULT <= *b)
    })
}

impl World {
    // ------------------------------------------------------------ who goes where

    /// The surgery `r` belongs to, or the towns, or why neither.
    pub fn practice_of(&self, r: ResidentId) -> Result<Practice, String> {
        let res = self.resident(r);
        let home = res.home;
        let reach = self.walk_reach(self.place(home).node);
        let idx = self.kind_index();
        // A GP registers with another practice, never their own.
        let near: Vec<(Tick, PlaceId)> = idx[PlaceKind::Surgery as usize]
            .iter()
            .copied()
            .filter(|p| reach[self.place(*p).node.index()])
            .filter(|p| self.gp_at(*p) != Some(r))
            .map(|p| (self.walk_est(home, p), p))
            .filter(|(t, _)| *t <= CATCHMENT)
            .collect();
        // A surgery shut by a flood (SYS-13) sees nobody until it is repaired.
        if let Some((_, p)) = near.iter().filter(|(_, p)| !self.shut_now(*p)).min() {
            return Ok(Practice::Surgery(*p));
        }
        let shut = near.iter().min().and_then(|(_, p)| self.shut_reason(*p));
        if !is_adult(res.age) {
            return Err(match shut {
                Some(why) => format!(
                    "{why} (children are not taken to the towns' practice yet)"
                ),
                None => "no surgery within half an hour's walk (children are not taken to the towns' practice yet)"
                    .into(),
            });
        }
        if self.towns_reachable(r) {
            return Ok(Practice::Towns);
        }
        Err(
            "no surgery within half an hour's walk, and no way to the towns (no car, no bus)"
                .into(),
        )
    }

    /// Can `r` get to the towns and back: work there, a car, or the bus?
    pub(crate) fn towns_reachable(&self, r: ResidentId) -> bool {
        let res = self.resident(r);
        let works_there = res.job.is_some_and(|j| self.is_regional_job(j));
        works_there
            || self.commuter_car(r).is_some()
            || self.own_car_to_hand(r)
            || self.transit_near(res.home)
    }

    /// The towns' practice: the region place.
    fn towns_place(&self) -> Option<PlaceId> {
        self.kind_index()[PlaceKind::Region as usize]
            .first()
            .copied()
    }

    /// The GP at a surgery, if the post is filled.
    pub fn gp_at(&self, surgery: PlaceId) -> Option<ResidentId> {
        self.jobs
            .iter()
            .find(|j| j.place == surgery && j.title == "GP")
            .and_then(|j| j.holder)
    }

    /// The receptionist at a surgery, if the post is filled.
    pub fn receptionist_at(&self, surgery: PlaceId) -> Option<ResidentId> {
        self.jobs
            .iter()
            .find(|j| j.place == surgery && j.title == "Receptionist")
            .and_then(|j| j.holder)
    }

    /// The hours the GP keeps at `surgery`, as times of day: their post's
    /// hours, narrowed to the routine their plan shows today (a GP who
    /// drops a child at school arrives later; one who collects leaves
    /// earlier). The receptionist books inside these.
    pub fn gp_hours(&self, surgery: PlaceId) -> Option<(Tick, Tick)> {
        let gp = self.gp_at(surgery)?;
        let j = &self.jobs[self.resident(gp).job?.index()];
        let r = self.resident(gp);
        let (mut from, mut to) = (j.start_tod, j.end_tod);
        if r.plan_day == day_of(self.tick) {
            if let Some(i) = r
                .plan
                .iter()
                .position(|a| a.dest == surgery && a.purpose == Purpose::Work)
            {
                let prev = if i == 0 { r.home } else { r.plan[i - 1].dest };
                let arrive = r.plan[i].depart_at % TICKS_PER_DAY + self.walk_est(prev, surgery);
                from = from.max(arrive);
                if let Some(next) = r.plan.get(i + 1) {
                    to = to.min(next.depart_at % TICKS_PER_DAY);
                }
            }
        }
        Some((from, to))
    }

    /// `who`'s shift at `place` on `day`, as times of day, if they work
    /// there that day: surgery staff are seen between patients.
    pub(crate) fn shift_at(
        &self,
        who: ResidentId,
        place: PlaceId,
        day: u64,
    ) -> Option<(Tick, Tick)> {
        let j = self.resident(who).job.map(|j| &self.jobs[j.index()])?;
        (j.holder == Some(who) && j.place == place && j.works_on(weekday(day)))
            .then_some((j.start_tod, j.end_tod))
    }

    fn is_at(&self, r: ResidentId, p: PlaceId) -> bool {
        self.resident(r).state == ResState::At(p)
    }

    // ------------------------------------------------------------ the day's round

    /// `SetHealthcare`.
    pub(crate) fn cmd_set_healthcare(&mut self, on: bool) -> Result<String, String> {
        if self.health.enabled == on {
            return Ok(if on {
                "People already see a GP".into()
            } else {
                "GP visits are already off".into()
            });
        }
        self.health.enabled = on;
        if on {
            // The first morning list: today's if it is still to come.
            let day = day_of(self.tick);
            let first = if self.tick < day_start(day) + LIST_AT {
                day
            } else {
                day + 1
            };
            self.schedule(day_start(first) + LIST_AT, Event::GpList { day: first });
            return Ok("People now see a GP when they need to".into());
        }
        let t = self.tick;
        for mut q in std::mem::take(&mut self.health.open) {
            q.state = ReqState::Dropped { tick: t };
            q.why = "GP visits were turned off".into();
            self.health.stats.dropped += 1;
            self.health_done(q);
        }
        Ok("GP visits turned off".into())
    }

    /// The morning lists, every day at 08:05 (surgeries are open on
    /// weekdays): each surgery's receptionist books what they can.
    pub(crate) fn on_gp_list(&mut self, day: u64) {
        if !self.health.enabled {
            return;
        }
        self.schedule(day_start(day + 1) + LIST_AT, Event::GpList { day: day + 1 });
        if weekday(day) >= 5 {
            return;
        }
        let surgeries = self.kind_index()[PlaceKind::Surgery as usize].clone();
        for s in surgeries {
            // Shut for flood repairs (SYS-13): no surgery today.
            if self.shut_now(s) {
                continue;
            }
            self.surgery_list(s, day);
        }
    }

    /// A household's morning planning: anyone who needs to see a GP today
    /// asks; requests for the towns' practice are booked straight away.
    pub(crate) fn health_upkeep(&mut self, h: HouseholdId, day: u64) {
        if !self.health.enabled {
            return;
        }
        let members = self.households[h.index()].members.clone();
        for m in members {
            let res = self.resident(m);
            if res.state == ResState::Gone || self.health.open.iter().any(|q| q.who == m) {
                continue;
            }
            let p = visits_a_year_x10(res.age) * 100_000 / 365;
            let mut rng = SimRng::stream(self.seed, "gp", ((m.0 as u64) << 20) | day);
            if rng.below(1_000_000) >= p {
                continue;
            }
            let id = self.health.next_id;
            self.health.next_id += 1;
            self.health.stats.raised += 1;
            let t = self.tick;
            self.health.open.push(Request {
                id,
                who: m,
                raised: t,
                state: ReqState::Waiting,
                tries: 0,
                why: "needs to see a GP".into(),
                history: vec![(t, "needs to see a GP".into())],
            });
        }
        // The towns' practice books by phone at once; anyone who can reach
        // neither is told why (and gives up after the booking window).
        let mine: Vec<u32> = self
            .health
            .open
            .iter()
            .filter(|q| q.state == ReqState::Waiting && self.resident(q.who).household == h)
            .map(|q| q.id)
            .collect();
        for id in mine {
            let who = self.request(id).who;
            match self.practice_of(who) {
                Ok(Practice::Towns) => self.book_towns(id, day),
                Ok(Practice::Surgery(s)) => {
                    // A new request waits for the morning list; one already
                    // turned away keeps the reason the surgery gave.
                    let name = self.place(s).name.clone();
                    if !self.request(id).why.contains(&name) {
                        self.request_note(id, format!("waiting for {name} to book an appointment"));
                    }
                }
                Err(why) => self.request_note(id, format!("waiting: {why}")),
            }
            self.give_up_if_stale(id);
        }
    }

    fn request(&self, id: u32) -> &Request {
        self.health
            .open
            .iter()
            .find(|q| q.id == id)
            .expect("open request")
    }

    fn request_mut(&mut self, id: u32) -> &mut Request {
        self.health
            .open
            .iter_mut()
            .find(|q| q.id == id)
            .expect("open request")
    }

    /// Set the request's current reason; history only records changes.
    fn request_note(&mut self, id: u32, why: String) {
        let t = self.tick;
        let q = self.request_mut(id);
        if q.why != why {
            q.history.push((t, why.clone()));
            q.why = why;
        }
    }

    fn give_up_if_stale(&mut self, id: u32) {
        let q = self.request(id);
        if q.state == ReqState::Waiting && self.tick >= q.raised + BOOK_DAYS * TICKS_PER_DAY {
            let why = format!("gave up after {BOOK_DAYS} days ({})", q.why);
            self.drop_request(id, why);
        }
    }

    fn drop_request(&mut self, id: u32, why: String) {
        let t = self.tick;
        let i = self
            .health
            .open
            .iter()
            .position(|q| q.id == id)
            .expect("open request");
        let mut q = self.health.open.remove(i);
        q.state = ReqState::Dropped { tick: t };
        q.history.push((t, why.clone()));
        q.why = why;
        self.health.stats.dropped += 1;
        let who = q.who;
        let note = q.why.clone();
        self.health_done(q);
        self.residents[who.index()].exception(t, format!("did not see a GP: {note}"));
    }

    fn health_done(&mut self, q: Request) {
        self.health.done.push(q);
        if self.health.done.len() > LOG_KEEP {
            let extra = self.health.done.len() - LOG_KEEP;
            self.health.done.drain(..extra);
        }
    }

    /// The receptionist's morning list at `surgery`.
    fn surgery_list(&mut self, surgery: PlaceId, day: u64) {
        let name = self.place(surgery).name.clone();
        let ids: Vec<u32> = self
            .health
            .open
            .iter()
            .filter(|q| q.state == ReqState::Waiting)
            .map(|q| q.id)
            .collect();
        let mine: Vec<u32> = ids
            .into_iter()
            .filter(|id| self.practice_of(self.request(*id).who) == Ok(Practice::Surgery(surgery)))
            .collect();
        if mine.is_empty() {
            return;
        }
        let stop = if self.gp_at(surgery).is_none() {
            Some(format!("waiting: no GP at {name} (the post is vacant)"))
        } else {
            match self.receptionist_at(surgery) {
                None => Some(format!(
                    "waiting: nobody answers the phone at {name} (no receptionist)"
                )),
                Some(rc) if !self.is_at(rc, surgery) => Some(format!(
                    "waiting: the receptionist was not in at {name} this morning"
                )),
                _ => None,
            }
        };
        for id in mine {
            match &stop {
                Some(why) => self.request_note(id, why.clone()),
                None => self.book_surgery(id, surgery, day),
            }
            if self.health.open.iter().any(|q| q.id == id) {
                self.give_up_if_stale(id);
            }
        }
    }

    /// Slots at `surgery` already taken.
    /// Full: every room booked (the GP's and each consulting room,
    /// Section 83).
    pub(crate) fn taken(&self, surgery: PlaceId, slot: Tick) -> bool {
        self.health
            .open
            .iter()
            .filter(|q| {
                matches!(q.state, ReqState::Booked { at, slot: s, .. } if at == surgery && s == slot)
            })
            .count()
            >= self.surgery_rooms(surgery)
    }

    /// Book the first slot from tomorrow that fits the patient's day.
    fn book_surgery(&mut self, id: u32, surgery: PlaceId, today: u64) {
        let who = self.request(id).who;
        let gp_days = self
            .jobs
            .iter()
            .find(|j| j.place == surgery && j.title == "GP")
            .map(|j| j.days)
            .unwrap_or(0);
        let (gp_from, gp_to) = self.gp_hours(surgery).unwrap_or(SESSIONS[0]);
        // Days the GP is off for their own appointment.
        let gp = self.gp_at(surgery);
        let gp_off: Vec<u64> = self
            .health
            .open
            .iter()
            .filter(|q| Some(q.who) == gp)
            .filter_map(|q| match q.state {
                ReqState::Booked {
                    slot,
                    day_off: true,
                    ..
                } => Some(day_of(slot)),
                _ => None,
            })
            .collect();
        let mut found: Option<(Tick, bool)> = None;
        // First without time off work; then, a week on, with it.
        'passes: for day_off in [false, true] {
            let last = if day_off {
                today + BOOK_DAYS
            } else {
                today + AFTER_WORK_DAYS
            };
            for day in today + 1..=last {
                let wd = weekday(day);
                if gp_days & (1 << wd) == 0 || gp_off.contains(&day) {
                    continue;
                }
                let Some((from, to)) = self.window(who, surgery, day, day_off) else {
                    continue;
                };
                for tod in slots() {
                    let slot = day_start(day) + tod;
                    if tod < from.max(gp_from)
                        || tod + CONSULT > to.min(gp_to)
                        || self.taken(surgery, slot)
                    {
                        continue;
                    }
                    let staff = self.shift_at(who, surgery, day).is_some();
                    found = Some((slot, day_off && !staff));
                    break 'passes;
                }
            }
        }
        let name = self.place(surgery).name.clone();
        match found {
            Some((slot, day_off)) => {
                let q = self.request_mut(id);
                q.state = ReqState::Booked {
                    at: surgery,
                    slot,
                    day_off,
                };
                let off = if day_off {
                    ", taking the day off work"
                } else {
                    ""
                };
                self.request_note(id, format!("booked at {name} for {}{off}", fmt_slot(slot)));
                self.schedule(slot, Event::Consult { request: id });
            }
            None => self.request_note(
                id,
                format!(
                    "waiting: no appointment at {name} in the next {BOOK_DAYS} days fits their day"
                ),
            ),
        }
    }

    /// When on `day` (as times of day) `who` could be at `at` for an
    /// appointment: after work or school, between school runs, or all day.
    fn window(
        &self,
        who: ResidentId,
        at: PlaceId,
        day: u64,
        day_off: bool,
    ) -> Option<(Tick, Tick)> {
        let res = self.resident(who);
        let home = res.home;
        let wd = weekday(day);
        let latest = SESSIONS[1].1;
        // The surgery's own staff: between patients, during their shift.
        if let Some((a, b)) = self.shift_at(who, at, day) {
            return Some((a, b.min(latest)));
        }
        // When an adult of the household is free to go, as a time of day.
        let free_from = |a: ResidentId| -> Option<Tick> {
            let ar = self.resident(a);
            let job = ar
                .job
                .map(|j| &self.jobs[j.index()])
                .filter(|j| j.holder == Some(a) && j.works_on(wd));
            match job {
                Some(j) if !day_off => {
                    let end = day_start(day) + j.end_tod;
                    let rider = self.is_region(j.place) && self.rides_bus(a);
                    let arr = self.reach_at(j.place, at, ar.home, rider, end);
                    Some(arr.saturating_sub(day_start(day)) + 10 * MIN)
                }
                _ => None,
            }
        };
        if needs_escort(res.age) {
            if needs_constant_care(res.age) {
                // With whoever looks after the baby during the day.
                return Some(DAYTIME);
            }
            // After school, with an adult who is free by then.
            let adults: Vec<ResidentId> = self.households[res.household.index()]
                .members
                .iter()
                .copied()
                .filter(|m| is_adult(self.resident(*m).age))
                .collect();
            // The adult fetches the child first (from school, or from home
            // with no school place), then walks them to the surgery: five
            // minutes at the gate, the walk, five minutes early.
            let fetch = res.school.unwrap_or(home);
            let onward = 10 * MIN + self.walk_est(fetch, at);
            let gate = if res.school.is_some() {
                (SCHOOL_END + onward).max(SCHOOL_END + 30 * MIN)
            } else {
                SCHOOL_END + 30 * MIN
            };
            let via_fetch = |a: ResidentId| -> Option<Tick> {
                let ar = self.resident(a);
                let j = ar
                    .job
                    .map(|j| &self.jobs[j.index()])
                    .filter(|j| j.holder == Some(a) && j.works_on(wd) && !day_off)?;
                let rider = self.is_region(j.place) && self.rides_bus(a);
                let there = self
                    .reach_at(j.place, fetch, ar.home, rider, day_start(day) + j.end_tod)
                    .saturating_sub(day_start(day));
                Some(there.max(SCHOOL_END) + onward)
            };
            let earliest = adults
                .iter()
                .map(|a| via_fetch(*a).unwrap_or(gate).max(gate))
                .min()?;
            return Some((earliest, latest));
        }
        if !is_adult(res.age) {
            // Teenagers go on their own after school.
            let from = match res.school {
                Some(s) => SCHOOL_END + self.walk_est(s, at) + 10 * MIN,
                None => DAYTIME.0,
            };
            return Some((from, latest));
        }
        match free_from(who) {
            Some(from) => Some((from, latest)),
            None => {
                let _ = home;
                Some(DAYTIME)
            }
        }
    }

    /// The towns' practice: the next weekday, after work in the towns for
    /// those who work there, otherwise mid-morning by car or bus.
    fn book_towns(&mut self, id: u32, today: u64) {
        let who = self.request(id).who;
        let Some(towns) = self.towns_place() else {
            self.request_note(id, "waiting: no road to the towns".into());
            return;
        };
        let res = self.resident(who);
        let mut day = today + 1;
        while weekday(day) >= 5 {
            day += 1;
        }
        let wd = weekday(day);
        let job = res
            .job
            .map(|j| &self.jobs[j.index()])
            .filter(|j| j.holder == Some(who) && j.works_on(wd));
        let (tod, day_off) = match job {
            Some(j) if self.is_region(j.place) => (j.end_tod + 15 * MIN, false),
            Some(_) => (10 * HOUR + 30 * MIN, true),
            None => (10 * HOUR + 30 * MIN, false),
        };
        let slot = day_start(day) + tod;
        self.request_mut(id).state = ReqState::Booked {
            at: towns,
            slot,
            day_off,
        };
        let off = if day_off {
            ", taking the day off work"
        } else {
            ""
        };
        self.request_note(
            id,
            format!(
                "booked at the practice in the towns for {}{off}",
                fmt_slot(slot)
            ),
        );
        self.schedule(slot, Event::Consult { request: id });
    }

    /// The start of an appointment.
    pub(crate) fn on_consult(&mut self, id: u32) {
        let Some(q) = self.health.open.iter().find(|q| q.id == id) else {
            return;
        };
        let ReqState::Booked { at, slot, .. } = q.state else {
            return;
        };
        if slot != self.tick {
            return;
        }
        let who = q.who;
        let place = self.place(at).name.clone();
        let towns = self.is_region(at);
        if self.resident(who).state == ResState::Gone {
            self.drop_request(id, "no longer here".into());
            return;
        }
        let gp_in = towns || self.gp_at(at).is_some_and(|g| self.is_at(g, at));
        let there = self.is_at(who, at);
        if gp_in && there {
            let t = self.tick;
            let i = self.health.open.iter().position(|q| q.id == id).unwrap();
            let mut q = self.health.open.remove(i);
            q.state = ReqState::Seen { at, tick: t };
            let what = if towns {
                "seen by a GP at the practice in the towns".to_string()
            } else {
                let gp = self.resident(self.gp_at(at).unwrap()).name.clone();
                format!("seen by Dr {} at {place}", surname(&gp))
            };
            q.history.push((t, what.clone()));
            q.why = what.clone();
            self.health.stats.wait_ticks += t - q.raised;
            if towns {
                self.health.stats.seen_towns += 1;
            } else {
                self.health.stats.seen_village += 1;
            }
            self.health_done(q);
            self.residents[who.index()].last_note = what;
            return;
        }
        let why = if !gp_in {
            format!("the GP was not in at {place}")
        } else {
            format!(
                "was not at {place} for {}: {}",
                fmt_clock(slot),
                self.where_now(who)
            )
        };
        self.health.stats.missed += 1;
        let tries = {
            let q = self.request_mut(id);
            q.tries += 1;
            q.state = ReqState::Waiting;
            q.tries
        };
        if tries >= MAX_TRIES {
            self.drop_request(id, format!("missed {tries} appointments; last: {why}"));
        } else {
            self.request_note(id, format!("missed the appointment ({why}); booking again"));
            let t = self.tick;
            self.residents[who.index()].exception(t, format!("missed a GP appointment: {why}"));
        }
    }

    /// A surgery the water has shut (SYS-13): its booked appointments are
    /// called off and the requests wait again (or go to the towns'
    /// practice), with no missed appointment against the patient.
    pub(crate) fn surgery_flooded(&mut self, surgery: PlaceId) {
        let name = self.place(surgery).name.clone();
        self.surgery_calls_off(surgery, &format!("{name} has flood water in it"));
    }

    /// Calls off every appointment booked at `surgery`, `why` (the requests
    /// wait again, or go to the towns' practice, with no missed appointment
    /// against the patient). How many.
    pub(crate) fn surgery_calls_off(&mut self, surgery: PlaceId, why: &str) -> usize {
        let ids: Vec<u32> = self
            .health
            .open
            .iter()
            .filter(|q| matches!(q.state, ReqState::Booked { at, .. } if at == surgery))
            .map(|q| q.id)
            .collect();
        let n = ids.len();
        for id in ids {
            self.request_mut(id).state = ReqState::Waiting;
            self.request_note(id, format!("appointment called off: {why}; booking again"));
        }
        n
    }

    /// Where someone is, for a reason (and why they stayed, if they did).
    fn where_now(&self, r: ResidentId) -> String {
        let note = &self.resident(r).last_note;
        let held = note.starts_with("did not go") || note.starts_with("waiting");
        let at = self.where_is(r);
        if held {
            format!("{at} ({note})")
        } else {
            at
        }
    }

    fn where_is(&self, r: ResidentId) -> String {
        match &self.resident(r).state {
            ResState::At(p) => format!("at {}", self.place(*p).name),
            ResState::Walking(t) | ResState::Driving(t) => {
                format!("still on the way to {}", self.place(t.to).name)
            }
            ResState::Riding { .. } => "still on the bus".into(),
            ResState::Train { .. } => "still on the train".into(),
            ResState::Line { .. } => "still on the metro or a tram".into(),
            ResState::WithCart { .. } => "out with the handcart".into(),
            ResState::Gone => "gone".into(),
            ResState::Care { .. } => "in hospital after a collision".into(),
            ResState::Crew { .. } => "out with the fire engine".into(),
            ResState::Patient { .. } => "in the ambulance service's care".into(),
        }
    }

    /// Appointments on `day` for these people: (patient, place, slot, day off).
    pub(crate) fn appointments_on(
        &self,
        day: u64,
        people: &[ResidentId],
    ) -> Vec<(ResidentId, PlaceId, Tick, bool)> {
        // Funerals (heritage) are booked visits too, and so are markets
        // and fêtes (Section 68).
        let mut v = self.funerals_on(day, people);
        v.extend(self.events_on(day, people));
        if !self.health.enabled {
            v.sort_by_key(|x| (x.2, x.0));
            return v;
        }
        v.extend(self.health.open.iter().filter_map(|q| match q.state {
            ReqState::Booked { at, slot, day_off }
                if day_of(slot) == day
                    && people.contains(&q.who)
                    && self.shift_at(q.who, at, day).is_none() =>
            {
                Some((q.who, at, slot, day_off))
            }
            _ => None,
        }));
        v.sort_by_key(|x| (x.2, x.0));
        v
    }

    // ------------------------------------------------------------ panels

    /// The surgery panel.
    pub fn surgery_lines(&self, surgery: PlaceId) -> Vec<String> {
        let mut v = vec![];
        if !self.health.enabled {
            v.push("GP visits are off in this world".into());
            return v;
        }
        let staff = |r: Option<ResidentId>| match r {
            Some(r) => {
                let here = if self.is_at(r, surgery) {
                    "in"
                } else {
                    "not in"
                };
                format!("{} ({here})", self.resident(r).name)
            }
            None => "vacant".into(),
        };
        v.push(format!(
            "GP: {}   Receptionist: {}",
            staff(self.gp_at(surgery)),
            staff(self.receptionist_at(surgery))
        ));
        let patients = self
            .residents
            .iter()
            .filter(|r| r.state != ResState::Gone)
            .filter(|r| self.practice_of(r.id) == Ok(Practice::Surgery(surgery)))
            .count();
        v.push(format!(
            "Patients (homes within half an hour's walk): {patients}"
        ));
        let waiting_room: Vec<String> = self
            .residents
            .iter()
            .filter(|r| r.state == ResState::At(surgery))
            .filter(|r| {
                self.gp_at(surgery) != Some(r.id) && self.receptionist_at(surgery) != Some(r.id)
            })
            .map(|r| r.name.clone())
            .collect();
        if !waiting_room.is_empty() {
            v.push(format!("In the surgery now: {}", waiting_room.join(", ")));
        }
        let mut booked: Vec<(Tick, ResidentId)> = self
            .health
            .open
            .iter()
            .filter_map(|q| match q.state {
                ReqState::Booked { at, slot, .. } if at == surgery => Some((slot, q.who)),
                _ => None,
            })
            .collect();
        booked.sort();
        let today = day_of(self.tick);
        let today_list: Vec<String> = booked
            .iter()
            .filter(|(s, _)| day_of(*s) == today)
            .map(|(s, r)| format!("{} {}", fmt_clock(*s), self.resident(*r).name))
            .collect();
        v.push(if today_list.is_empty() {
            "Today's list: none".into()
        } else {
            format!("Today's list: {}", today_list.join(", "))
        });
        let ahead = booked.iter().filter(|(s, _)| day_of(*s) > today).count();
        v.push(format!("Booked ahead: {ahead}"));
        let waiting: Vec<&Request> = self
            .health
            .open
            .iter()
            .filter(|q| q.state == ReqState::Waiting)
            .filter(|q| self.practice_of(q.who) == Ok(Practice::Surgery(surgery)))
            .collect();
        if !waiting.is_empty() {
            v.push(format!(
                "Waiting to be booked: {} ({})",
                waiting.len(),
                waiting[0].why
            ));
        }
        let seen: Vec<&Request> = self
            .health
            .done
            .iter()
            .filter(|q| matches!(q.state, ReqState::Seen { at, .. } if at == surgery))
            .collect();
        if !seen.is_empty() {
            let days: u64 = seen
                .iter()
                .map(|q| match q.state {
                    ReqState::Seen { tick, .. } => tick - q.raised,
                    _ => 0,
                })
                .sum::<u64>()
                / seen.len() as u64;
            v.push(format!(
                "Seen so far: {} (on average {:.1} days after asking)",
                seen.len(),
                days as f64 / TICKS_PER_DAY as f64
            ));
        }
        v
    }

    /// A person's GP lines for the inspector.
    pub fn health_lines(&self, r: ResidentId) -> Vec<String> {
        if !self.health.enabled {
            return vec![];
        }
        let mut v = vec![];
        v.push(match self.practice_of(r) {
            Ok(Practice::Surgery(s)) => format!("GP: {}", self.place(s).name),
            Ok(Practice::Towns) => "GP: the practice in the towns".into(),
            Err(why) => format!("GP: none ({why})"),
        });
        if let Some(q) = self.health.open.iter().find(|q| q.who == r) {
            v.push(format!("  {}", q.why));
        }
        if let Some(q) = self.health.done.iter().rev().find(|q| q.who == r) {
            let when = q.history.last().map(|h| h.0).unwrap_or(q.raised);
            v.push(format!(
                "  last: {} ({})",
                q.why,
                ec_sim_core::time::fmt_hm(when)
            ));
        }
        v
    }
}

fn surname(name: &str) -> &str {
    name.rsplit(' ').next().unwrap_or(name)
}

/// The save chunk, when GP visits are on or anything is recorded.
pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.health);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Health, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.health != Health::default()
}

#[cfg(test)]
#[path = "health_tests.rs"]
mod tests;
