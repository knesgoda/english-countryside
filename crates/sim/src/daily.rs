//! Household day planning (SYS-08): who takes the children, who works, who
//! shops, who goes out. Each household plans at dawn together with its
//! relatives' households, so a grandparent can collect a child. Plans are made
//! from where everyone actually is, so the same code replans mid-day when a
//! care trip fails.

use crate::folk::WALK_MM_PER_TICK;
use crate::geo::{Mode, RouteFail};
use crate::model::*;
use crate::world::{Event, Reach, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{SimRng, Tick};
use std::collections::BTreeMap;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// School day, as times of day.
pub const CLUB_OPEN: Tick = 7 * HOUR + 30 * MIN;
pub const CLUB_DROP: Tick = 7 * HOUR + 45 * MIN;
pub const GATE_DROP: Tick = 8 * HOUR + 30 * MIN;
pub const SCHOOL_START: Tick = 8 * HOUR + 45 * MIN;
pub const SCHOOL_END: Tick = 15 * HOUR + 15 * MIN;
pub const CLUB_END: Tick = 17 * HOUR + 30 * MIN;
/// A commuter's stop at home between the drive and the walk (the shortest
/// stay anywhere before setting off again).
pub const HOME_STOP: Tick = 5 * MIN;
/// Staff wait with a child collected late, but not beyond this.
pub const LATE_CARE_END: Tick = 18 * HOUR + 30 * MIN;
/// Households plan between 04:00 and 05:00.
pub(crate) const PLAN_BASE: Tick = 4 * HOUR;
/// Every household has planned by now.
pub(crate) const PLAN_END: Tick = PLAN_BASE + HOUR;
/// Walking routes kept before the cache starts again (memory bound).
const ROUTE_CACHE_MAX: usize = 200_000;

/// At most this many care replans per household per day.
const MAX_REPLANS: u32 = 4;

/// Monday = 0. Day 1 is a Monday.
pub fn weekday(day: u64) -> u32 {
    ((day.max(1) - 1) % 7) as u32
}

pub fn weekday_name(day: u64) -> &'static str {
    [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ][weekday(day) as usize]
}

/// When a household's dawn planning runs on `day`.
pub fn plan_slot(h: HouseholdId, day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY + PLAN_BASE + (h.0 as u64 * 7_919) % HOUR
}

/// Opening hours and how many people can be inside at once.
pub fn place_rules(kind: PlaceKind) -> (Tick, Tick, Option<u32>) {
    match kind {
        PlaceKind::Pub => (11 * HOUR, 23 * HOUR, Some(40)),
        PlaceKind::Church => (8 * HOUR, 20 * HOUR, Some(80)),
        PlaceKind::PostOffice => (9 * HOUR, 17 * HOUR + 30 * MIN, Some(10)),
        PlaceKind::School => (CLUB_OPEN, LATE_CARE_END, None),
        PlaceKind::Surgery => (8 * HOUR, 18 * HOUR + 30 * MIN, Some(20)),
        PlaceKind::Shop => (7 * HOUR, 19 * HOUR, Some(12)),
        _ => (0, TICKS_PER_DAY, None),
    }
}

/// Pupils a school can take.
pub const SCHOOL_ROLL: u32 = 120;

/// One person's day as it is being built: where they will be and when.
struct Tl {
    /// Their home: drives to and from the towns start or end there.
    home: PlaceId,
    /// No car of their own: legs to and from the towns are by bus or train.
    rider: bool,
    /// An adult: may take the train on their own within the villages.
    adult: bool,
    at: PlaceId,
    t: Tick,
    legs: Vec<Activity>,
}

impl Tl {
    fn go(
        &mut self,
        w: &World,
        dest: PlaceId,
        purpose: Purpose,
        not_before: Tick,
        carry: Vec<ResidentId>,
    ) {
        if dest == self.at {
            self.t = self.t.max(not_before);
            return;
        }
        // By bus: set off in time for the bus, get there when it does.
        if self.rider && w.is_bus_leg(self.at, dest) {
            let dep = self.t.max(not_before);
            let (set, arr) = w
                .transit_trip(self.at, dest, dep)
                .unwrap_or((dep, dep + w.walk_est(self.at, dest)));
            self.legs.push(Activity {
                depart_at: set,
                dest,
                purpose,
                carry,
            });
            self.at = dest;
            self.t = arr;
            return;
        }
        // Within the villages on their own: the train when it is quicker.
        if self.adult && carry.is_empty() && crate::rail::village_train_purpose(purpose) {
            let dep = self.t.max(not_before);
            if let Some((set, arr)) = w.village_train(self.at, dest, dep) {
                self.legs.push(Activity {
                    depart_at: set,
                    dest,
                    purpose,
                    carry,
                });
                self.at = dest;
                self.t = arr;
                return;
            }
            // Or the metro or a tram (Section 46).
            if let Some(p) = w.town_line(self.at, dest, dep) {
                self.legs.push(Activity {
                    depart_at: p.set_off,
                    dest,
                    purpose,
                    carry,
                });
                self.at = dest;
                self.t = p.arrive;
                return;
            }
        }
        // The car is kept at home: a drive to or from the towns goes by way
        // of home, and the rest of the way is walked.
        if self.via_home(w, dest) {
            let home = self.home;
            if w.is_region(self.at) {
                self.go(w, home, Purpose::Home, not_before, vec![]);
                self.go(w, dest, purpose, self.t + HOME_STOP, carry);
            } else {
                self.go(w, home, Purpose::Home, not_before, carry);
                self.go(w, dest, purpose, self.t + HOME_STOP, vec![]);
            }
            return;
        }
        let dep = self.t.max(not_before);
        let arr = dep + w.walk_est(self.at, dest);
        self.legs.push(Activity {
            depart_at: dep,
            dest,
            purpose,
            carry,
        });
        self.at = dest;
        self.t = arr;
    }
    fn via_home(&self, w: &World, dest: PlaceId) -> bool {
        !self.rider && w.via_home(self.at, dest, self.home)
    }
    fn arrive_by(
        &mut self,
        w: &World,
        dest: PlaceId,
        purpose: Purpose,
        by: Tick,
        carry: Vec<ResidentId>,
    ) {
        if self.rider && w.is_bus_leg(self.at, dest) {
            // The latest bus that gets there in time, if they can still
            // catch it; otherwise the next one.
            let set = w
                .transit_trip_by(self.at, dest, by)
                .map(|x| x.0)
                .filter(|s| *s >= self.t)
                .unwrap_or(self.t);
            self.go(w, dest, purpose, set, carry);
            return;
        }
        if self.adult && carry.is_empty() && crate::rail::village_train_purpose(purpose) {
            if let Some((set, _)) = w
                .village_train_by(self.at, dest, by)
                .filter(|x| x.0 >= self.t)
            {
                self.go(w, dest, purpose, set, carry);
                return;
            }
            if let Some((set, _)) = w.town_line_by(self.at, dest, by).filter(|x| x.0 >= self.t) {
                self.go(w, dest, purpose, set, carry);
                return;
            }
        }
        let est = w.trip_est(self.at, dest, self.home);
        self.go(w, dest, purpose, by.saturating_sub(est), carry);
    }
    fn stay(&mut self, until: Tick) {
        self.t = self.t.max(until);
    }
}

/// A care task given to one adult.
#[derive(Clone, Debug)]
enum Duty {
    /// Walk the children from their home to school, arriving at `arr`.
    /// A relative from another home comes to `from` first, by `come_by`
    /// when the last adult there leaves for work before then.
    Drop {
        kids: Vec<ResidentId>,
        from: PlaceId,
        school: PlaceId,
        arr: Tick,
        come_by: Option<Tick>,
    },
    /// Collect the children at school at `at`, then take them to `to`.
    Collect {
        kids: Vec<ResidentId>,
        school: PlaceId,
        at: Tick,
        to: PlaceId,
    },
    /// Collect the children from a relative's home after the day's other plans.
    CollectFrom {
        kids: Vec<ResidentId>,
        from: PlaceId,
    },
    /// Do the household's shopping.
    Shop,
    /// Keep these babies with you all day.
    Carer(Vec<ResidentId>),
    /// No work today.
    DayOff,
    /// Leave work at this time.
    LeaveAt(Tick),
    /// See a GP at `place` at `slot`: themselves (`kids` empty) or taking
    /// these children (SYS-11).
    Appointment {
        kids: Vec<ResidentId>,
        place: PlaceId,
        slot: Tick,
    },
}

impl World {
    // ------------------------------------------------------------ helpers

    /// Planning estimate of a walk: straight line plus a quarter, plus a minute.
    /// Everywhere reachable on foot from `node` (cached until the network changes).
    pub fn walk_reach(&self, node: NodeId) -> Reach {
        let comp = self
            .walk_comp
            .get_or_init(|| std::sync::Arc::new(self.graph.components(Mode::Walk)))
            .clone();
        Reach::new(comp, node)
    }

    /// Where `node` could walk to over every way built, closed or not:
    /// cut off only for now (works, flood water, deep snow) still counts.
    pub fn walk_reach_built(&self, node: NodeId) -> Reach {
        let comp = self
            .walk_comp_built
            .get_or_init(|| std::sync::Arc::new(self.graph.components_built(Mode::Walk)))
            .clone();
        Reach::new(comp, node)
    }

    /// A walking route, from the cache when the same trip was found since the
    /// network last changed. Counts as a path request either way.
    pub(crate) fn walk_route(
        &mut self,
        from: NodeId,
        to: NodeId,
    ) -> Result<ec_sim_core::Route, RouteFail> {
        if let Some(r) = self.walk_routes.get(&(from, to)) {
            self.graph.path_requests += 1;
            if let Some(log) = self.graph.route_log.as_mut() {
                log.push((from, to, Mode::Walk));
            }
            return Ok(r.clone());
        }
        let r = self.graph.route(from, to, Mode::Walk)?;
        if self.walk_routes.len() >= ROUTE_CACHE_MAX {
            self.walk_routes.clear();
        }
        self.walk_routes.insert((from, to), r.clone());
        Ok(r)
    }

    /// Place ids of every kind (cached until the network changes); index it
    /// with `kind as usize`.
    pub(crate) fn kind_index(&self) -> std::sync::Arc<Vec<Vec<PlaceId>>> {
        self.places_by_kind
            .get_or_init(|| {
                let mut v: Vec<Vec<PlaceId>> = vec![Vec::new(); PlaceKind::COUNT];
                for p in &self.places {
                    v[p.kind as usize].push(p.id);
                }
                std::sync::Arc::new(v)
            })
            .clone()
    }

    /// Does a trip from `a` to `b` by someone living at `home` go by way of
    /// home? Drives to and from the towns start and end there (the car is
    /// kept at home); the rest of the way is walked.
    pub fn via_home(&self, a: PlaceId, b: PlaceId, home: PlaceId) -> bool {
        self.drives(a, b) && a != home && b != home
    }

    /// Planning estimate for getting from `a` to `b` for someone living at
    /// `home`, including the stop at home for the car. Care duties and the
    /// day plan both use it, so a commuter's school run is timed as driven.
    pub fn trip_est(&self, a: PlaceId, b: PlaceId, home: PlaceId) -> Tick {
        if self.via_home(a, b, home) {
            self.walk_est(a, home) + HOME_STOP + self.walk_est(home, b)
        } else {
            self.walk_est(a, b)
        }
    }

    /// When someone leaving `a` at `dep` gets to `b`: by the trip estimate,
    /// or by the bus timetable for someone without a car going to or from
    /// the towns.
    pub fn reach_at(&self, a: PlaceId, b: PlaceId, home: PlaceId, rider: bool, dep: Tick) -> Tick {
        if rider && self.is_bus_leg(a, b) {
            return self
                .transit_trip(a, b, dep)
                .map(|x| x.1)
                .unwrap_or(Tick::MAX / 4);
        }
        dep + self.trip_est(a, b, home)
    }

    /// The latest time someone can leave `a` and still get to `b` by `by`.
    pub fn leave_by(
        &self,
        a: PlaceId,
        b: PlaceId,
        home: PlaceId,
        rider: bool,
        by: Tick,
    ) -> Option<Tick> {
        if rider && self.is_bus_leg(a, b) {
            return self.transit_trip_by(a, b, by).map(|x| x.0);
        }
        Some(by.saturating_sub(self.trip_est(a, b, home)))
    }

    /// Planning estimate for a leg: a walk, or a drive to or from the region.
    pub fn walk_est(&self, a: PlaceId, b: PlaceId) -> Tick {
        if self.drives(a, b) {
            return self.drive_est(a, b);
        }
        let pa = self.graph.node(self.place(a).node).pos;
        let pb = self.graph.node(self.place(b).node).pos;
        let d = pa.dist_mm(pb) * 5 / 4;
        (d / WALK_MM_PER_TICK) as Tick + MIN
    }

    /// Is `adult` someone who may look after `child`?
    pub fn responsible_for(&self, adult: ResidentId, child: ResidentId) -> bool {
        let (a, c) = (self.resident(adult), self.resident(child));
        is_adult(a.age) && (a.household == c.household || a.kin_of(child).is_some())
    }

    /// Where someone is, or will be when their current walk ends, and when.
    fn whereabouts(&self, r: &Resident) -> (PlaceId, Tick) {
        // Waiting at the fire station for the engine: as if already out.
        if let Some(st) = self.ready_base(r.id) {
            return (st, self.tick + TICKS_PER_HOUR);
        }
        // With a patient until the ambulance comes.
        if let Some(p) = self.cfr_holds(r.id) {
            return (p, self.tick + TICKS_PER_HOUR);
        }
        match &r.state {
            ResState::At(p) => (*p, self.tick),
            ResState::Walking(t) | ResState::Driving(t) => (t.to, t.arrive.max(self.tick)),
            ResState::WithCart { from, .. } => (*from, self.tick + 30 * MIN),
            ResState::Gone => (r.home, self.tick),
            ResState::Riding { bus, to, .. } => (*to, self.ride_due(*bus, *to)),
            ResState::Train { run, to, .. } => (*to, self.train_due(*run, *to)),
            ResState::Line { run, to, .. } => (*to, self.line_due(*run, *to)),
            ResState::Care { .. } | ResState::Patient { .. } => (r.home, self.tick + TICKS_PER_DAY),
            // Out with the fire engine: back at the station within the hour
            // or so (they plan again when they are).
            ResState::Crew { .. } => (
                self.crew_base(r.id).unwrap_or(r.home),
                self.tick + TICKS_PER_HOUR,
            ),
        }
    }

    /// Households planned together with `h`: itself and its relatives' homes.
    fn care_group(&self, h: HouseholdId) -> Vec<HouseholdId> {
        let mut g = vec![h];
        for m in &self.households[h.index()].members {
            for k in &self.resident(*m).kin {
                let o = self.resident(k.who);
                if o.state != ResState::Gone {
                    g.push(o.household);
                }
            }
        }
        g.sort();
        g.dedup();
        g
    }

    fn nearest_of(
        &self,
        kind: PlaceKind,
        from: PlaceId,
        reach: &Reach,
        open_at: Option<Tick>,
        rid: ResidentId,
    ) -> Option<PlaceId> {
        let fp = self.graph.node(self.place(from).node).pos;
        let key = |p: &Place| {
            let d = self.graph.node(p.node).pos.dist_mm(fp);
            // Seeded tie-break between equally near places.
            let k = SimRng::stream(self.seed, "pick", ((rid.0 as u64) << 24) ^ p.id.0 as u64)
                .next_u64();
            (d, k)
        };
        let tod = open_at.map(|t| t % TICKS_PER_DAY);
        if let (Some(tod), PlaceKind::Shop) = (tod, kind) {
            // Shops keep their own hours; look them up directly, not via
            // every place in the world.
            let at = open_at.unwrap_or(0);
            return self
                .shops
                .iter()
                .filter(|s| tod >= s.opens && tod + 15 * MIN <= s.closes)
                .filter(|s| self.staffed_at(s.place, at))
                .filter(|s| !self.shut_now(s.place))
                .map(|s| self.place(s.place))
                .filter(|p| p.kind == kind && reach[p.node.index()])
                .min_by_key(|p| key(p))
                .map(|p| p.id);
        }
        let (opens, closes, _) = place_rules(kind);
        let idx = self.kind_index();
        idx[kind as usize]
            .iter()
            .map(|p| self.place(*p))
            .filter(|p| reach[p.node.index()])
            .filter(|_| tod.is_none_or(|t| t >= opens && t < closes))
            .filter(|p| !self.shut_now(p.id))
            .min_by_key(|p| key(p))
            .map(|p| p.id)
    }

    // ------------------------------------------------------------ events

    /// Day boundary (also the hand-over from older saves): every household
    /// gets its own dawn planning event; those then repeat daily.
    pub(crate) fn plan_day(&mut self, day: u64) {
        if self.bus.enabled {
            self.bus_new_day(day);
        }
        for h in 0..self.households.len() {
            let hid = HouseholdId(h as u32);
            if self.households[h].planned_day < day && !self.households[h].members.is_empty() {
                let t = plan_slot(hid, day);
                self.schedule(
                    t,
                    Event::PlanHousehold {
                        household: hid,
                        day,
                    },
                );
            }
        }
    }

    pub(crate) fn on_plan_household(&mut self, h: HouseholdId, day: u64) {
        if self.households[h.index()].members.is_empty() {
            // Everyone has died or moved on: the household plans no more.
            return;
        }
        let next = plan_slot(h, day + 1);
        self.schedule(
            next,
            Event::PlanHousehold {
                household: h,
                day: day + 1,
            },
        );
        self.plan_household_now(h, day);
    }

    /// Plan `h` (and relatives not yet planned) for `day` from now on.
    pub(crate) fn plan_household_now(&mut self, h: HouseholdId, day: u64) {
        if self.households[h.index()].planned_day >= day {
            return;
        }
        let group: Vec<HouseholdId> = self
            .care_group(h)
            .into_iter()
            .filter(|g| self.households[g.index()].planned_day < day)
            .collect();
        for g in &group {
            self.upkeep(*g, day);
            self.health_upkeep(*g, day);
        }
        self.plan_group(&group, day, true);
    }

    /// Replan after a care trip failed: the household and all its relatives,
    /// from where everyone is now.
    /// A young child at home with no school place may be taken along by
    /// more than one grown-up of the household (to the doctor, the school
    /// run, the shop). Where two such outings overlap, the child goes on
    /// one only: an outing to an appointment of the child's own first, then
    /// the earlier one; the other grown-up goes without them (Section 65
    /// review).
    fn one_leader_at_a_time(
        &self,
        plans: &mut BTreeMap<ResidentId, Vec<Activity>>,
        members: &[ResidentId],
        appts: &[(ResidentId, PlaceId, Tick, bool)],
    ) {
        let kids: Vec<ResidentId> = members
            .iter()
            .copied()
            .filter(|k| {
                let kr = self.resident(*k);
                needs_escort(kr.age)
                    && !needs_constant_care(kr.age)
                    && kr.school.is_none()
                    && kr.state != ResState::Gone
            })
            .collect();
        if kids.is_empty() {
            return;
        }
        // (own appointment, start, who, kid, first leg, last leg, end)
        let mut outs: Vec<(bool, Tick, ResidentId, ResidentId, usize, usize, Tick)> = vec![];
        for (m, legs) in plans.iter() {
            for k in &kids {
                let mut i = 0;
                while i < legs.len() {
                    if !legs[i].carry.contains(k) {
                        i += 1;
                        continue;
                    }
                    let mut j = i;
                    while j + 1 < legs.len() && legs[j + 1].carry.contains(k) {
                        j += 1;
                    }
                    let own = legs[i..=j]
                        .iter()
                        .any(|a| appts.iter().any(|x| x.0 == *k && x.1 == a.dest));
                    let end = legs[j].depart_at + HOUR;
                    outs.push((!own, legs[i].depart_at, *m, *k, i, j, end));
                    i = j + 1;
                }
            }
        }
        outs.sort();
        let mut kept: Vec<(ResidentId, ResidentId, Tick, Tick)> = vec![];
        for (_, start, m, k, i, j, end) in outs {
            let clash = kept
                .iter()
                .any(|(kk, who, s, e)| *kk == k && *who != m && *s < end && start < *e);
            if clash {
                if let Some(legs) = plans.get_mut(&m) {
                    for a in &mut legs[i..=j] {
                        a.carry.retain(|c| *c != k);
                    }
                }
            } else {
                kept.push((k, m, start, end));
            }
        }
    }

    pub(crate) fn on_replan(&mut self, h: HouseholdId) {
        // Young children whose grown-ups are all in hospital get a real
        // carer, and go home when one is back (Section 100).
        if self.carers_review(h) {
            return;
        }
        let hh = &self.households[h.index()];
        let day = self.tick / TICKS_PER_DAY + 1;
        if hh.replans >= MAX_REPLANS || hh.planned_day < day {
            return;
        }
        self.households[h.index()].replans += 1;
        let group = self.care_group(h);
        self.plan_group(&group, day, false);
    }

    // ------------------------------------------------------------ upkeep

    /// Once a day per household: fold yesterday into wellbeing, eat, decide
    /// the shopping, look for work and school places.
    fn upkeep(&mut self, h: HouseholdId, day: u64) {
        if !self.carers.stays.is_empty()
            || !self.emergency.cases.is_empty()
            || !self.medical.calls.is_empty()
        {
            self.carers_review(h);
        }
        let home = self.households[h.index()].home;
        let reach = self.walk_reach(self.place(home).node);
        let idx = self.kind_index();
        let has = |kind: PlaceKind| {
            idx[kind as usize]
                .iter()
                .any(|p| reach[self.place(*p).node.index()])
        };
        let (has_shop, has_school) = (has(PlaceKind::Shop), has(PlaceKind::School));
        let members = self.households[h.index()].members.clone();
        let had_plans = self.households[h.index()].planned_day > 0;
        let cash = self.households[h.index()].cash_p;
        let kids = members.iter().any(|m| school_age(self.resident(*m).age));
        if had_plans {
            for m in &members {
                self.fold_wellbeing(*m, has_shop, has_school || !kids, cash);
            }
        }
        // Meals: one unit per person per day from the pantry. Anyone in
        // hospital in the towns is fed there (T-19: a man in hospital for a
        // week was counted hungry at home every day).
        let in_hospital = |m: &ResidentId| {
            matches!(
                self.resident(*m).state,
                ResState::Patient { .. } | ResState::Care { .. }
            )
        };
        let eaters: Vec<ResidentId> = members
            .iter()
            .copied()
            .filter(|m| !in_hospital(m))
            .collect();
        let need = eaters.len() as i64;
        let pantry = self.households[h.index()].pantry_units;
        let eat = need.min(pantry);
        if eat > 0 {
            self.households[h.index()].pantry_units -= eat;
            self.transfer(
                Ledger::Stock,
                Account::Pantry(h),
                Account::External,
                eat,
                "eaten",
                None,
            );
        }
        if eat < need {
            for m in &eaters {
                let r = &mut self.residents[m.index()];
                r.today.went_hungry = true;
            }
            self.log(format!("{h} had only {eat} of {need} meals"));
        }
        let pantry = self.households[h.index()].pantry_units;
        let hh = &mut self.households[h.index()];
        hh.shop_list = (3 * need - pantry).max(0);
        hh.replans = 0;
        // School places for children, nearest school in reach with room.
        // At a school shared under an agreement, the child's side needs a
        // place free and nobody on it waiting longer (shared.rs).
        let shared = !self.shared.agreements.is_empty();
        for m in &members {
            let r = self.resident(*m);
            if !school_age(r.age) {
                if shared {
                    self.off_waiting_list(*m);
                }
                continue;
            }
            let old = r.school;
            if let Some(s) = old {
                let sn = self.place(s).node.index();
                if reach[sn] {
                    continue;
                }
                // Cut off only for now (a road shut for works, flood water,
                // deep snow): the place is kept, and they go again once a
                // way opens (Section 33).
                if self.walk_reach_built(self.place(home).node)[sn] {
                    continue;
                }
            }
            if self.school_roll.is_none() {
                let mut roll: BTreeMap<PlaceId, u32> = BTreeMap::new();
                for o in &self.residents {
                    if let Some(s) = o.school {
                        *roll.entry(s).or_default() += 1;
                    }
                }
                self.school_roll = Some(roll);
            }
            let roll = self.school_roll.as_ref().expect("roll");
            let hp = self.graph.node(self.place(home).node).pos;
            let school = idx[PlaceKind::School as usize]
                .iter()
                .map(|p| self.place(*p))
                .filter(|p| {
                    reach[p.node.index()]
                        && roll.get(&p.id).copied().unwrap_or(0) < self.school_capacity(p.id)
                        && (!shared || self.seat_for(*m, p.id))
                })
                .min_by_key(|p| (self.graph.node(p.node).pos.dist_mm(hp), p.id))
                .map(|p| p.id);
            // With none free, the list of the nearest school in reach (if it
            // is shared).
            let near = if shared && school.is_none() {
                idx[PlaceKind::School as usize]
                    .iter()
                    .map(|p| self.place(*p))
                    .filter(|p| reach[p.node.index()])
                    .min_by_key(|p| (self.graph.node(p.node).pos.dist_mm(hp), p.id))
                    .map(|p| p.id)
            } else {
                None
            };
            let roll = self.school_roll.as_mut().expect("roll");
            if let Some(o) = old {
                if let Some(n) = roll.get_mut(&o) {
                    *n = n.saturating_sub(1);
                }
            }
            if let Some(s) = school {
                *roll.entry(s).or_default() += 1;
            }
            let tick = self.tick;
            let line = if shared {
                match school {
                    Some(_) => {
                        self.off_waiting_list(*m);
                        None
                    }
                    None => self
                        .wait_for_place(*m, near)
                        .zip(near)
                        .map(|(n, s)| (n, self.place(s).name.clone())),
                }
            } else {
                None
            };
            let r = &mut self.residents[m.index()];
            match (school, line) {
                (Some(s), _) => r.school = Some(s),
                (None, Some((_, name))) => {
                    let note = format!("waiting for a school place at {name}");
                    r.school = None;
                    if !r.exceptions.iter().any(|e| e.1 == note) {
                        r.exception(tick, note);
                    }
                }
                (None, None) => {
                    if r.school.take().is_some()
                        || !r.exceptions.iter().any(|e| e.1.contains("school place"))
                    {
                        r.exception(tick, "no school place within reach");
                    }
                }
            }
        }
        // A relief carter whose carter is back gives up the post first.
        for m in &members {
            self.end_relief(*m);
        }
        // Work: adults who want a job take the nearest vacancy in reach.
        for m in &members {
            let r = self.resident(*m);
            if !(r.seeking_work && r.job.is_none() && is_adult(r.age) && !is_retired(r.age)) {
                continue;
            }
            // The regional economy: newcomers spend moving day moving in,
            // and look for work from the next day.
            if self.regional.on && self.moving_day(h) {
                let why = "moving in today; looking for work from tomorrow";
                let r = &mut self.residents[m.index()];
                if r.last_note != why {
                    r.last_note = why.into();
                }
                continue;
            }
            // The day after moving in, those who moved with a job in the
            // towns start it, if they can get there (and nobody is left
            // minding a young child alone).
            let brought = self.regional.on
                && match self.regional.bringing.binary_search(m) {
                    Ok(i) => {
                        self.regional.bringing.remove(i);
                        true
                    }
                    Err(_) => false,
                };
            if brought {
                if self.cannot_leave_children(*m).is_some() {
                    self.regional.book.jobs_lost_minding += 1;
                } else if self.take_regional_post_as(*m, true).is_some() {
                    self.regional.book.jobs_brought += 1;
                    continue;
                } else {
                    self.regional.book.jobs_lost_no_way += 1;
                }
            }
            // Nobody takes work that would leave a young child alone at home
            // in the day.
            if let Some(why) = self.cannot_leave_children(*m) {
                let r = &mut self.residents[m.index()];
                if r.last_note != why {
                    r.last_note = why;
                }
                continue;
            }
            let hp = self.graph.node(self.place(home).node).pos;
            let job = self
                .jobs
                .iter()
                .filter(|j| j.holder.is_none() && reach[self.place(j.place).node.index()])
                .filter(|j| !self.is_regional_job(j.id) && self.hiring(j.id))
                .min_by_key(|j| {
                    (
                        self.graph.node(self.place(j.place).node).pos.dist_mm(hp),
                        j.id,
                    )
                })
                .map(|j| j.id);
            if job.is_none() {
                // Nothing in the village: work in the region, by car.
                self.take_regional_post(*m);
                continue;
            }
            if let Some(j) = job {
                self.jobs[j.index()].holder = Some(*m);
                let title = self.jobs[j.index()].title.clone();
                let at = self.place(self.jobs[j.index()].place).name.clone();
                let r = &mut self.residents[m.index()];
                r.job = Some(j);
                r.seeking_work = false;
                r.last_note = format!("started work as {title} at {at}");
            }
        }
        let _ = day;
    }

    /// Why `m` cannot take a job: a child in the household who needs
    /// looking after in the day (too young for school, or no school place)
    /// and no other adult of the household without a job. Within one
    /// upkeep, the first of two jobless parents may take a post and the
    /// second then stays home.
    pub fn cannot_leave_children(&self, m: ResidentId) -> Option<String> {
        let hh = &self.households[self.resident(m).household.index()];
        let kid = hh.members.iter().copied().find(|k| {
            let kr = self.resident(*k);
            kr.state != ResState::Gone && needs_escort(kr.age) && kr.school.is_none()
        })?;
        let someone_home = hh.members.iter().any(|a| {
            let ar = self.resident(*a);
            *a != m
                && ar.state != ResState::Gone
                && is_adult(ar.age)
                && (is_retired(ar.age) || ar.job.is_none())
        });
        if someone_home {
            return None;
        }
        let kr = self.resident(kid);
        let why = if school_age(kr.age) {
            "no school place"
        } else {
            "too young for school"
        };
        Some(format!(
            "looking for work, but nobody else could look after {} in the day ({why})",
            kr.name
        ))
    }

    fn fold_wellbeing(&mut self, rid: ResidentId, has_shop: bool, has_school: bool, cash: i64) {
        let r = &self.residents[rid.index()];
        let lg = r.today;
        let mut f: Vec<Factor> = Vec::new();
        let mut add = |kind: FactorKind, score: i64| {
            if score != 0 {
                f.push(Factor { kind, score });
            }
        };
        add(FactorKind::Home, 100);
        add(FactorKind::Food, if lg.went_hungry { -200 } else { 60 });
        if is_adult(r.age) && !is_retired(r.age) {
            add(
                FactorKind::Work,
                if r.job.is_some() {
                    60
                } else if r.seeking_work {
                    -120
                } else {
                    0
                },
            );
        } else if is_retired(r.age) {
            add(FactorKind::Work, 40);
        } else if school_age(r.age) {
            add(FactorKind::Work, if r.school.is_some() { 40 } else { -100 });
        }
        let c = lg.commute_ticks;
        add(
            FactorKind::Commute,
            if c > 25 * MIN {
                -60
            } else if c > 15 * MIN {
                -20
            } else {
                0
            },
        );
        add(FactorKind::Care, -50 * lg.care_trouble.min(3) as i64);
        add(
            FactorKind::Services,
            (if has_shop { 30 } else { -60 }) + (if has_school { 0 } else { -100 }),
        );
        let s = r.traits.sociable as i64;
        let since = if lg.social {
            0
        } else {
            r.days_since_social + 1
        };
        add(
            FactorKind::Social,
            if since <= 2 {
                10 + s * 8
            } else if since >= 5 {
                -s * 10
            } else {
                0
            },
        );
        let hid = r.household;
        if self.finance.enabled && is_adult(r.age) {
            let b = self.budget(hid);
            let mut m = 0;
            if b.cutting_back {
                m -= 40 + r.traits.thrifty as i64 * 8;
            }
            if b.arrears_p > 0 {
                m -= 80;
            }
            // Owing the utility companies (Section 45).
            if self.utility_owed(hid) > 0 {
                m -= 40;
            }
            add(FactorKind::Money, m);
        } else if is_adult(r.age) && cash < 5_000 {
            add(FactorKind::Money, -(40 + r.traits.thrifty as i64 * 8));
        }
        add(FactorKind::Missed, -40 * lg.missed.min(3) as i64);
        // Heritage: a damp or cold home (building records on); and a home
        // left without power on a heating day or without water yesterday
        // (utilities on, Section 45).
        if self.condition.on || self.utilities.on {
            let home = self.households[hid.index()].home;
            let mut score = 0;
            if self.condition.on {
                score += self.housing_score(home);
            }
            let yesterday = self.tick / TICKS_PER_DAY;
            score += self.utility_home_score(home, yesterday);
            add(FactorKind::Housing, score);
        }
        let target = (500 + f.iter().map(|x| x.score).sum::<i64>()).clamp(0, 1000);
        f.sort_by_key(|x| (-x.score.abs(), x.kind));
        let r = &mut self.residents[rid.index()];
        r.wellbeing = (r.wellbeing * 5 + target * 2) / 7;
        r.factors = f;
        r.days_since_social = since;
        r.today = DayLog::default();
    }

    // ------------------------------------------------------------ planning

    /// Build today's plans for every member of `group`, from now on.
    fn plan_group(&mut self, group: &[HouseholdId], day: u64, dawn: bool) {
        let now = self.tick;
        let ds = (day - 1) * TICKS_PER_DAY;
        let wd = weekday(day);
        let school_day = wd < 5;
        let tod = |t: Tick| ds + t;
        let mut duties: BTreeMap<ResidentId, Vec<Duty>> = BTreeMap::new();
        // Relatives already given a care task today.
        let mut busy: Vec<ResidentId> = Vec::new();
        let mut kid_notes: Vec<(ResidentId, String)> = Vec::new();
        let mut trouble: Vec<ResidentId> = Vec::new();

        let members: Vec<ResidentId> = group
            .iter()
            .flat_map(|h| self.present_members(*h))
            .collect();
        let pos: BTreeMap<ResidentId, (PlaceId, Tick)> = members
            .iter()
            .map(|m| (*m, self.whereabouts(self.resident(*m))))
            .collect();
        // Work today: (place, start, end) as absolute ticks.
        let work: BTreeMap<ResidentId, (PlaceId, Tick, Tick)> = members
            .iter()
            .filter_map(|m| {
                let r = self.resident(*m);
                let j = &self.jobs[r.job?.index()];
                // Running the shop's market stall today (Section 68): the
                // shift is at the stall, from setting up to packing up.
                if j.holder == Some(*m) {
                    if let Some((_, venue, from, to, _)) = self.stall_duty(*m, day) {
                        return Some((*m, (venue, from, to)));
                    }
                }
                // A workplace shut for flood repairs (SYS-13): nobody works.
                (j.holder == Some(*m)
                    && j.works_on(wd)
                    && !self.bus.is_off_work(*m, day)
                    && !self.rail_off_work(*m, day)
                    && !self.shut_now(j.place))
                .then(|| (*m, (j.place, tod(j.start_tod), tod(j.end_tod))))
            })
            .collect();
        // Who goes to and from the towns by bus.
        let riders: Vec<ResidentId> = members
            .iter()
            .copied()
            .filter(|m| work.get(m).is_some_and(|w| self.is_region(w.0)) && self.rides_bus(*m))
            .collect();
        let rider = |m: &ResidentId| riders.contains(m);
        // GP appointments today (SYS-11): a day off work where booked so.
        let appts = self.appointments_on(day, &members);
        for (who, _, _, off) in &appts {
            if !*off {
                continue;
            }
            if work.contains_key(who) {
                duties.entry(*who).or_default().push(Duty::DayOff);
            } else if needs_escort(self.resident(*who).age) {
                // A child booked "with a day off": nobody at home is free,
                // so a working parent takes the day off to take them.
                let hh = self.resident(*who).household;
                let adults: Vec<ResidentId> = members
                    .iter()
                    .copied()
                    .filter(|a| {
                        let ar = self.resident(*a);
                        ar.household == hh && is_adult(ar.age)
                    })
                    .collect();
                if adults.iter().all(|a| work.contains_key(a)) {
                    if let Some(a) = adults.first() {
                        let d = duties.entry(*a).or_default();
                        if !d.iter().any(|x| matches!(x, Duty::DayOff)) {
                            d.push(Duty::DayOff);
                        }
                    }
                }
            }
        }
        // The family keep the rest of a funeral day off (heritage), when
        // the day is re-planned after the service.
        for m in &members {
            if work.contains_key(m) && self.funeral_day_off(*m, day) {
                let d = duties.entry(*m).or_default();
                if !d.iter().any(|x| matches!(x, Duty::DayOff)) {
                    d.push(Duty::DayOff);
                }
            }
        }
        let reach_of: BTreeMap<HouseholdId, Reach> = group
            .iter()
            .map(|h| {
                let home = self.households[h.index()].home;
                (*h, self.walk_reach(self.place(home).node))
            })
            .collect();

        for &h in group {
            let home = self.households[h.index()].home;
            let mem = self.present_members(h);
            let adults: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| is_adult(self.resident(*m).age))
                .collect();
            let free = |m: &ResidentId, duties: &BTreeMap<ResidentId, Vec<Duty>>| {
                !work.contains_key(m)
                    || duties
                        .get(m)
                        .is_some_and(|d| d.iter().any(|x| matches!(x, Duty::DayOff)))
            };
            // Relatives who could help: free adults in other households of
            // the group, at home, linked to this household's children.
            // They must be able to walk to every place in `to`.
            let helpers =
                |kids: &[ResidentId], busy: &[ResidentId], to: &[PlaceId]| -> Vec<ResidentId> {
                    let mut v: Vec<ResidentId> = members
                        .iter()
                        .copied()
                        .filter(|m| {
                            let r = self.resident(*m);
                            r.household != h
                                && is_adult(r.age)
                                && !work.contains_key(m)
                                && !busy.contains(m)
                                && pos[m].0 == r.home
                                && kids.iter().any(|k| r.kin_of(*k).is_some())
                                && to
                                    .iter()
                                    .all(|p| reach_of[&r.household][self.place(*p).node.index()])
                        })
                        .collect();
                    v.sort();
                    v
                };

            // ---- babies: someone stays with them all day
            let infants: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| needs_constant_care(self.resident(*m).age))
                .collect();
            if !infants.is_empty() {
                // Whoever is with them (at home, or out with them when the
                // day is re-planned) stays with them.
                let with_them = pos[&infants[0]].0;
                let carer = adults
                    .iter()
                    .copied()
                    .find(|a| free(a, &duties) && pos[a].0 == with_them)
                    .or_else(|| {
                        // Last resort: the adult who starts latest stays home.
                        let a = adults
                            .iter()
                            .copied()
                            .filter(|a| pos[a].0 == with_them)
                            .max_by_key(|a| {
                                (work.get(a).map(|w| w.1).unwrap_or(0), std::cmp::Reverse(*a))
                            })?;
                        duties.entry(a).or_default().push(Duty::DayOff);
                        Some(a)
                    });
                if let Some(c) = carer {
                    duties
                        .entry(c)
                        .or_default()
                        .push(Duty::Carer(infants.clone()));
                }
            }

            // ---- children who need taking to school
            let pupils: Vec<ResidentId> = if school_day {
                mem.iter()
                    .copied()
                    .filter(|m| {
                        let r = self.resident(*m);
                        // A school shut by a flood (SYS-13) takes nobody, but
                        // children already in it are fetched home.
                        needs_escort(r.age)
                            && school_age(r.age)
                            && r.school.is_some_and(|s| {
                                (!self.shut_now(s)
                                    // Cut off from school for now: kept at
                                    // home (Section 33).
                                    && reach_of[&r.household][self.place(s).node.index()])
                                    || pos[m].0 == s
                            })
                    })
                    .collect()
            } else {
                vec![]
            };
            // Group by school (siblings normally share one).
            let mut by_school: BTreeMap<PlaceId, Vec<ResidentId>> = BTreeMap::new();
            for p in &pupils {
                by_school
                    .entry(self.resident(*p).school.unwrap())
                    .or_default()
                    .push(*p);
            }
            for (school, kids) in by_school {
                let shut = self.shut_now(school);
                let at_home: Vec<ResidentId> = kids
                    .iter()
                    .copied()
                    .filter(|k| pos[k].0 == home && now < tod(GATE_DROP) && !shut)
                    .collect();
                let at_school: Vec<ResidentId> = kids
                    .iter()
                    .copied()
                    .filter(|k| pos[k].0 == school)
                    .collect();
                // Drop-off.
                let mut going: Vec<ResidentId> = at_school.clone();
                if !at_home.is_empty() {
                    let home_adults: Vec<ResidentId> = adults
                        .iter()
                        .copied()
                        .filter(|a| pos[a].0 == home)
                        .collect();
                    // A working adult can drop off if work starts late enough.
                    let feasible = |a: &ResidentId, arr: Tick| {
                        work.get(a).is_some_and(|w| {
                            self.reach_at(school, w.0, home, rider(a), arr) + 5 * MIN <= w.1
                        })
                    };
                    let mut choice: Option<(ResidentId, Tick, bool)> = home_adults
                        .iter()
                        .copied()
                        .find(|a| free(a, &duties))
                        .map(|a| (a, tod(GATE_DROP), false));
                    if choice.is_none() {
                        for arr in [tod(GATE_DROP), tod(CLUB_DROP)] {
                            if let Some(a) = home_adults
                                .iter()
                                .copied()
                                .filter(|a| feasible(a, arr))
                                .max_by_key(|a| (work[a].1, std::cmp::Reverse(*a)))
                            {
                                choice = Some((a, arr, false));
                                break;
                            }
                        }
                    }
                    // A relative who comes round must be there before the
                    // last adult at home leaves for work (T-19: a lone
                    // parent on the carrier's 06:30 shift waited with her
                    // daughter for the grandfather due at 08:15, gave up
                    // work and left the village's shops without deliveries).
                    let mut come_by = None;
                    if choice.is_none() {
                        if let Some(rel) =
                            helpers(&at_home, &busy, &[home, school]).first().copied()
                        {
                            busy.push(rel);
                            choice = Some((rel, tod(GATE_DROP), false));
                            come_by = home_adults
                                .iter()
                                .filter_map(|a| {
                                    let w = work.get(a)?;
                                    self.leave_by(home, w.0, home, rider(a), w.1)
                                })
                                .max();
                        }
                    }
                    if choice.is_none() {
                        choice = home_adults
                            .iter()
                            .copied()
                            .max_by_key(|a| {
                                (work.get(a).map(|w| w.1).unwrap_or(0), std::cmp::Reverse(*a))
                            })
                            .map(|a| (a, tod(CLUB_DROP), true));
                    }
                    match choice {
                        Some((a, arr, late)) => {
                            let arr = arr.max(now + self.walk_est(home, school));
                            duties.entry(a).or_default().push(Duty::Drop {
                                kids: at_home.clone(),
                                from: home,
                                school,
                                arr,
                                come_by,
                            });
                            if late {
                                trouble.push(a);
                                kid_notes.push((
                                    a,
                                    "will be late for work: taking the children to school".into(),
                                ));
                            }
                            going.extend(at_home);
                        }
                        None => {
                            for k in &at_home {
                                kid_notes
                                    .push((*k, "missed school: no one could take them".into()));
                            }
                        }
                    }
                }
                if going.is_empty() {
                    continue;
                }
                going.sort();
                // Collection (straight away from a school the water has shut).
                let end = if shut { now } else { tod(SCHOOL_END).max(now) };
                // Free to be at the school gate at `t`: no work today, work
                // over in time to walk there, or work that starts only after
                // the children are home again.
                let free_by =
                    |a: &ResidentId, t: Tick, duties: &BTreeMap<ResidentId, Vec<Duty>>| {
                        free(a, duties)
                            || work.get(a).is_some_and(|w| {
                                self.reach_at(w.0, school, home, rider(a), w.2) <= t
                                    || self.reach_at(
                                        home,
                                        w.0,
                                        home,
                                        rider(a),
                                        t + 10 * MIN + self.walk_est(school, home),
                                    ) <= w.1
                            })
                    };
                let mut done = false;
                if let Some(a) = adults
                    .iter()
                    .copied()
                    .filter(|a| free_by(a, end, &duties))
                    .min_by_key(|a| (!free(a, &duties), *a))
                {
                    duties.entry(a).or_default().push(Duty::Collect {
                        kids: going.clone(),
                        school,
                        at: end,
                        to: home,
                    });
                    done = true;
                }
                if !done {
                    if let Some(rel) = helpers(&going, &busy, &[school]).first().copied() {
                        busy.push(rel);
                        let rel_home = self.resident(rel).home;
                        duties.entry(rel).or_default().push(Duty::Collect {
                            kids: going.clone(),
                            school,
                            at: end,
                            to: rel_home,
                        });
                        // A household adult fetches them in the evening.
                        if let Some(a) = adults.iter().copied().max_by_key(|a| {
                            (work.get(a).map(|w| w.2).unwrap_or(0), std::cmp::Reverse(*a))
                        }) {
                            duties.entry(a).or_default().push(Duty::CollectFrom {
                                kids: going.clone(),
                                from: rel_home,
                            });
                        }
                        done = true;
                    }
                }
                if !done {
                    // After-school club: the first parent finished in time.
                    let club = tod(CLUB_END);
                    if let Some(a) = adults
                        .iter()
                        .copied()
                        .filter(|a| free_by(a, club, &duties))
                        .min_by_key(|a| (work.get(a).map(|w| w.2).unwrap_or(0), *a))
                    {
                        let at = work
                            .get(&a)
                            .map(|w| self.reach_at(w.0, school, home, rider(&a), w.2))
                            .unwrap_or(end)
                            .max(end);
                        duties.entry(a).or_default().push(Duty::Collect {
                            kids: going.clone(),
                            school,
                            at,
                            to: home,
                        });
                        done = true;
                    }
                }
                if !done {
                    // Last resort: the earliest finisher leaves early.
                    if let Some(a) = adults
                        .iter()
                        .copied()
                        .min_by_key(|a| (work.get(a).map(|w| w.2).unwrap_or(0), *a))
                    {
                        let club = tod(CLUB_END);
                        let leave = work
                            .get(&a)
                            .map(|w| {
                                self.leave_by(w.0, school, home, rider(&a), club)
                                    .unwrap_or(w.1)
                            })
                            .unwrap_or(club);
                        let d = duties.entry(a).or_default();
                        d.push(Duty::LeaveAt(leave));
                        d.push(Duty::Collect {
                            kids: going.clone(),
                            school,
                            at: club,
                            to: home,
                        });
                        trouble.push(a);
                        kid_notes.push((a, "will leave work early to collect the children".into()));
                    } else {
                        for k in &going {
                            kid_notes.push((*k, "no one could collect them from school".into()));
                        }
                    }
                }
            }
            // Children already at a relative's (e.g. after a replan), or
            // left somewhere else in the village when the grown-up with them
            // was taken ill (Section 37: a boy of four waited at the shop for
            // days): fetch them, by a grown-up who is there if there is one.
            for k in mem
                .iter()
                .copied()
                .filter(|m| needs_escort(self.resident(*m).age))
            {
                let (p, _) = pos[&k];
                let kind = self.place(p).kind;
                let stranded = self.finance.enabled
                    && !matches!(kind, PlaceKind::Home | PlaceKind::School)
                    && !self.is_region(p);
                if p != home && (kind == PlaceKind::Home || stranded) {
                    let fetched = duties.values().flatten().any(|d| match d {
                        Duty::CollectFrom { kids, .. } => kids.contains(&k),
                        _ => false,
                    });
                    // A grown-up who is there; else one free today; else
                    // whoever finishes work first, who leaves work for them.
                    let there = adults
                        .iter()
                        .copied()
                        .find(|a| stranded && pos[a].0 == p)
                        .or_else(|| {
                            adults
                                .iter()
                                .copied()
                                .find(|a| stranded && free(a, &duties))
                        })
                        .or_else(|| {
                            adults
                                .iter()
                                .copied()
                                .filter(|_| stranded)
                                .min_by_key(|a| (work.get(a).map(|w| w.2).unwrap_or(0), *a))
                        });
                    if !fetched {
                        if let Some(a) = there.as_ref().or(adults.first()) {
                            // Brothers and sisters in the same place are
                            // fetched together (Section 37: a mother took one
                            // of two children home from the shop and could
                            // not leave the other, for years).
                            let d = duties.entry(*a).or_default();
                            match d.iter_mut().find_map(|x| match x {
                                Duty::CollectFrom { kids, from } if *from == p => Some(kids),
                                _ => None,
                            }) {
                                Some(kids) => kids.push(k),
                                None => d.push(Duty::CollectFrom {
                                    kids: vec![k],
                                    from: p,
                                }),
                            }
                        }
                    }
                }
            }

            // ---- shopping (not for a household going to a market today:
            // they buy at the stalls; Section 68)
            if self.households[h.index()].shop_list > 0
                && !adults.is_empty()
                && !self.shops_at_market(h, day)
            {
                let fetching = |a: &ResidentId| {
                    duties
                        .get(a)
                        .is_some_and(|d| d.iter().any(|x| matches!(x, Duty::CollectFrom { .. })))
                };
                // Whoever is free today, the one fetching children first;
                // else, with everyone working, the first to finish (Section
                // 37: a GP fetching the children at half past six was given
                // the shopping, every day, after the shops had shut).
                let pick = adults
                    .iter()
                    .copied()
                    .filter(|a| free(a, &duties))
                    .min_by_key(|a| (!fetching(a), *a))
                    .or_else(|| {
                        adults.iter().copied().min_by_key(|a| {
                            (work.get(a).map(|w| w.2).unwrap_or(0), !fetching(a), *a)
                        })
                    });
                if let Some(a) = pick {
                    duties.entry(a).or_default().push(Duty::Shop);
                }
            }
        }

        // GP appointments: adults and teenagers go themselves; a young child
        // goes with whoever collects them from school, or whoever looks
        // after them, or another adult at home who is free today.
        for (who, place, slot, _) in &appts {
            let r = self.resident(*who);
            if !needs_escort(r.age) {
                if is_adult(r.age) {
                    duties.entry(*who).or_default().push(Duty::Appointment {
                        kids: vec![],
                        place: *place,
                        slot: *slot,
                    });
                }
                continue;
            }
            let has = |a: &ResidentId, duties: &BTreeMap<ResidentId, Vec<Duty>>| {
                duties.get(a).is_some_and(|d| {
                    d.iter().any(|x| match x {
                        Duty::Collect { kids, .. } | Duty::Carer(kids) => kids.contains(who),
                        _ => false,
                    })
                })
            };
            let escort = members
                .iter()
                .copied()
                .find(|a| has(a, &duties))
                .or_else(|| {
                    members.iter().copied().find(|a| {
                        let ar = self.resident(*a);
                        ar.household == r.household
                            && is_adult(ar.age)
                            && pos[a].0 == ar.home
                            && (!work.contains_key(a)
                                || duties
                                    .get(a)
                                    .is_some_and(|d| d.iter().any(|x| matches!(x, Duty::DayOff))))
                    })
                });
            match escort {
                Some(a) => duties.entry(a).or_default().push(Duty::Appointment {
                    kids: vec![*who],
                    place: *place,
                    slot: *slot,
                }),
                None => {
                    let what = match self.visit_kind(*who, *place, *slot).0 {
                        Purpose::Event => "the market or fête",
                        Purpose::Funeral => "the funeral",
                        _ => "the doctor",
                    };
                    kid_notes.push((*who, format!("nobody could take them to {what}")))
                }
            }
        }

        // A replan that hands someone a new school run says so.
        if !dawn {
            for (a, list) in &duties {
                for d in list {
                    if let Duty::Collect {
                        kids, school, at, ..
                    } = d
                    {
                        let had = self
                            .resident(*a)
                            .plan
                            .iter()
                            .any(|x| x.dest == *school && x.purpose == Purpose::Collect);
                        if !had {
                            let names: Vec<String> = kids
                                .iter()
                                .map(|k| self.resident(*k).name.clone())
                                .collect();
                            kid_notes.push((
                                *a,
                                format!(
                                    "plans changed: collecting {} from {} at {}",
                                    names.join(" and "),
                                    self.place(*school).name,
                                    fmt_clock(*at)
                                ),
                            ));
                        }
                    }
                }
            }
        }

        // ---- build each person's day
        let mut plans: BTreeMap<ResidentId, Vec<Activity>> = BTreeMap::new();
        for &m in &members {
            let r = self.resident(m).clone();
            let (at, t0) = pos[&m];
            let reach = &reach_of[&r.household];
            let mut tl = Tl {
                home: r.home,
                rider: rider(&m) || (self.is_region(at) && self.rides_bus(m)),
                adult: is_adult(r.age),
                at,
                t: t0.max(now),
                legs: vec![],
            };
            let mut rng = SimRng::stream(self.seed, "day", ((m.0 as u64) << 20) | day);
            let my = duties.get(&m).cloned().unwrap_or_default();
            let babies: Vec<ResidentId> = my
                .iter()
                .flat_map(|d| match d {
                    Duty::Carer(v) => v.clone(),
                    _ => vec![],
                })
                .collect();
            let with = |v: &[ResidentId]| -> Vec<ResidentId> {
                let mut c: Vec<ResidentId> = v.iter().chain(babies.iter()).copied().collect();
                c.sort();
                c.dedup();
                c
            };
            if needs_escort(r.age) {
                // Carried by an adult; no legs of their own.
                plans.insert(m, vec![]);
                continue;
            }
            // In a place a flood has shut (SYS-13): home first.
            if at != r.home && self.shut_now(at) {
                tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
            }
            // At a market or fête that is over for them (closed early, or
            // their visit done): home first, unless fetching children from
            // there, which takes them home anyway (Section 68).
            let fetching_here = my
                .iter()
                .any(|d| matches!(d, Duty::CollectFrom { from, .. } if *from == at));
            if tl.at == at && at != r.home && !fetching_here && self.done_at_event(m, at) {
                tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
            }
            if !is_adult(r.age) {
                // Teenagers go to school on their own, unless they are going
                // to a family funeral today.
                let funeral_today = appts
                    .iter()
                    .any(|a| a.0 == m && self.funeral_for(m, a.1, a.2).is_some());
                // A funeral in the towns, by bus for those without a car.
                if appts.iter().any(|a| a.0 == m && self.is_region(a.1)) && self.rides_bus(m) {
                    tl.rider = true;
                }
                if school_day && !funeral_today {
                    if let Some(s) = r
                        .school
                        .filter(|s| !self.shut_now(*s) && reach[self.place(*s).node.index()])
                    {
                        if tl.t < tod(SCHOOL_START) {
                            tl.arrive_by(
                                self,
                                s,
                                Purpose::School,
                                tod(8 * HOUR + 40 * MIN),
                                vec![],
                            );
                        }
                        if tl.at == s || tl.t < tod(SCHOOL_END) {
                            tl.stay(tod(SCHOOL_END));
                            // No dawdling at the shop on the way to the doctor
                            // (the draw is made either way, so a day without an
                            // appointment is planned as before).
                            let browse = r.traits.sociable >= 6 && rng.chance(30);
                            let seeing_gp = appts.iter().any(|a| a.0 == m);
                            if browse && !seeing_gp {
                                if let Some(sh) =
                                    self.nearest_of(PlaceKind::Shop, s, reach, Some(tl.t), m)
                                {
                                    tl.go(self, sh, Purpose::Shopping, tod(SCHOOL_END), vec![]);
                                    tl.stay(tl.t + 10 * MIN);
                                }
                            }
                        }
                    }
                }
                // A GP appointment after school (or in the day, with no
                // school), on their own.
                for (_, place, slot, _) in appts.iter().filter(|a| a.0 == m) {
                    let (purpose, end, early) = self.visit_kind(m, *place, *slot);
                    // A teenager's GP appointment is a short one.
                    let end = if purpose == Purpose::Appointment {
                        slot + crate::health::CONSULT
                    } else {
                        end
                    };
                    tl.arrive_by(self, *place, purpose, slot.saturating_sub(early), vec![]);
                    tl.stay(end);
                }
                tl.go(self, r.home, Purpose::Home, tl.t, vec![]);
                plans.insert(m, tl.legs);
                continue;
            }
            let job = work.get(&m).copied();
            let day_off = my.iter().any(|d| matches!(d, Duty::DayOff));
            let leave_at = my.iter().find_map(|d| match d {
                Duty::LeaveAt(t) => Some(*t),
                _ => None,
            });
            let shop = my.iter().any(|d| matches!(d, Duty::Shop));
            let mut shopped = false;
            // GP appointments, earliest first (SYS-11).
            let mut visits: Vec<(Vec<ResidentId>, PlaceId, Tick)> = my
                .iter()
                .filter_map(|d| match d {
                    Duty::Appointment { kids, place, slot } => Some((kids.clone(), *place, *slot)),
                    _ => None,
                })
                .collect();
            visits.sort_by_key(|v| v.2);
            if visits.iter().any(|v| self.is_region(v.1)) && self.rides_bus(m) {
                tl.rider = true;
            }
            // Children at home with no school place come along to the
            // doctor rather than be left alone.
            let homebound: Vec<ResidentId> = self.households[r.household.index()]
                .members
                .iter()
                .copied()
                .filter(|k| {
                    let kr = self.resident(*k);
                    needs_escort(kr.age)
                        && !needs_constant_care(kr.age)
                        && kr.school.is_none()
                        && kr.state != ResState::Gone
                })
                .collect();
            // Back-to-back appointments at the same place (brothers and
            // sisters, or a parent and child) are one visit: nobody goes
            // home between them.
            let mut groups: Vec<Vec<usize>> = vec![];
            for (vi, v) in visits.iter().enumerate() {
                if let Some(g) = groups.last_mut() {
                    let last = &visits[*g.last().expect("a group has a visit")];
                    if last.1 == v.1
                        && !self.is_region(v.1)
                        && v.2 <= last.2 + crate::health::CONSULT + 30 * MIN
                    {
                        g.push(vi);
                        continue;
                    }
                }
                groups.push(vec![vi]);
            }
            let group_kids = |g: &[usize]| -> Vec<ResidentId> {
                let mut k: Vec<ResidentId> =
                    g.iter().flat_map(|vi| visits[*vi].0.clone()).collect();
                k.sort();
                k.dedup();
                k
            };
            let visit_leg = |tl: &mut Tl, g: &[usize]| {
                let first = &visits[g[0]];
                let last = &visits[*g.last().expect("a group has a visit")];
                let place = first.1;
                let back = tl.at;
                let mut kids = group_kids(g);
                if back == r.home && !self.is_region(place) {
                    for k in &homebound {
                        if !kids.contains(k) {
                            kids.push(*k);
                        }
                    }
                }
                let kids = &kids;
                // A GP appointment, or a funeral (heritage).
                let (purpose, _, early) = self.visit_kind(m, place, first.2);
                let (_, end, _) = self.visit_kind(m, place, last.2);
                tl.arrive_by(
                    self,
                    place,
                    purpose,
                    first.2.saturating_sub(early),
                    with(kids),
                );
                tl.stay(end);
                if !kids.is_empty() {
                    // Bring the children back to where they were.
                    let purpose = if back == r.home {
                        Purpose::Home
                    } else {
                        Purpose::Visit
                    };
                    tl.go(self, back, purpose, tl.t, with(kids));
                } else if purpose == Purpose::Event {
                    // Home from the market or fête rather than stand there
                    // until the next errand (Section 68).
                    tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
                }
            };
            let early = |g: &[usize]| visits[g[0]].2 % TICKS_PER_DAY < SCHOOL_END;
            let do_shop = |tl: &mut Tl, carry: Vec<ResidentId>, shopped: &mut bool| {
                if *shopped {
                    return;
                }
                if let Some(sh) =
                    self.nearest_of(PlaceKind::Shop, tl.at, reach, Some(tl.t + 10 * MIN), m)
                {
                    tl.go(self, sh, Purpose::Shopping, tl.t, carry);
                    tl.stay(tl.t + 15 * MIN);
                    *shopped = true;
                }
            };
            // Morning drop-off.
            for d in &my {
                if let Duty::Drop {
                    kids,
                    from,
                    school,
                    arr,
                    come_by,
                } = d
                {
                    if *from != tl.at {
                        let est = self.walk_est(*from, *school);
                        let by = arr.saturating_sub(est + 5 * MIN);
                        let by = come_by.map_or(by, |c| by.min(c.saturating_sub(15 * MIN)));
                        tl.arrive_by(self, *from, Purpose::Visit, by, with(&[]));
                    }
                    // Back home after: the children at home with no school
                    // place come along too (as to a collection, above).
                    let late_start = job.is_some_and(|w| w.1 > *arr + 2 * HOUR);
                    let back_home = job.is_none() || day_off || late_start;
                    let along: Vec<ResidentId> = if back_home && tl.at == r.home {
                        homebound.clone()
                    } else {
                        vec![]
                    };
                    let taken: Vec<ResidentId> = kids.iter().chain(along.iter()).copied().collect();
                    tl.arrive_by(self, *school, Purpose::Escort, *arr, with(&taken));
                    if back_home {
                        tl.go(self, r.home, Purpose::Home, tl.t, with(&along));
                    }
                }
            }
            let collects: Vec<(Vec<ResidentId>, PlaceId, Tick, PlaceId)> = my
                .iter()
                .filter_map(|d| match d {
                    Duty::Collect {
                        kids,
                        school,
                        at,
                        to,
                    } => Some((kids.clone(), *school, *at, *to)),
                    _ => None,
                })
                .collect();
            let mut fetch: Option<(Vec<ResidentId>, PlaceId)> = my.iter().find_map(|d| match d {
                Duty::CollectFrom { kids, from } => Some((kids.clone(), *from)),
                _ => None,
            });
            // Children left somewhere that is not a home (a grown-up with
            // them was taken ill) are fetched first, from work if need be,
            // and that grown-up stays home with them (Section 37: two girls
            // of seven and eight waited at the shop until their mother
            // finished work in the towns).
            let mut day_off = day_off;
            if let Some((kids, from)) = fetch.clone() {
                if self.place(from).kind != PlaceKind::Home {
                    if from != tl.at {
                        tl.go(self, from, Purpose::Collect, tl.t, with(&[]));
                    }
                    tl.go(self, r.home, Purpose::Home, tl.t, with(&kids));
                    fetch = None;
                    day_off = true;
                }
            }
            let regular = r.traits.sociable >= 8 && wd < 5;
            // An appointment after a school collection is reached from the
            // school gate, with all the children collected.
            let mut after_collect: Vec<Option<usize>> = vec![None; groups.len()];
            let mut used = vec![false; collects.len()];
            for (gi, g) in groups.iter().enumerate() {
                let v = &visits[g[0]];
                if self.is_region(v.1) {
                    continue;
                }
                let kids = group_kids(g);
                if let Some(ci) = (0..collects.len()).find(|&ci| {
                    !used[ci]
                        && collects[ci].2 + 5 * MIN <= v.2
                        && kids.iter().all(|k| collects[ci].0.contains(k))
                }) {
                    used[ci] = true;
                    after_collect[gi] = Some(ci);
                }
            }
            let collect_leg = |tl: &mut Tl,
                               ci: usize,
                               c: &(Vec<ResidentId>, PlaceId, Tick, PlaceId),
                               shopped: &mut bool| {
                let (kids, school, at, to) = c;
                // Children at home with no school place come along rather
                // than be left alone (Section 65: a mother at home with her
                // three-year-old could not leave him to fetch his brother and
                // sister, who waited at school until late care had closed).
                let along: Vec<ResidentId> = if tl.at == r.home {
                    homebound.clone()
                } else {
                    vec![]
                };
                tl.arrive_by(self, *school, Purpose::Collect, *at, with(&along));
                let kids: Vec<ResidentId> = kids.iter().chain(along.iter()).copied().collect();
                let kids = &kids;
                tl.stay(at + 5 * MIN);
                if let Some(gi) = after_collect.iter().position(|x| *x == Some(ci)) {
                    let g = &groups[gi];
                    let first = &visits[g[0]];
                    let last = &visits[*g.last().expect("a group has a visit")];
                    let (purpose, _, early) = self.visit_kind(m, first.1, first.2);
                    let end = if purpose == Purpose::Appointment {
                        last.2 + crate::health::CONSULT
                    } else {
                        self.visit_kind(m, first.1, last.2).1
                    };
                    tl.arrive_by(
                        self,
                        first.1,
                        purpose,
                        first.2.saturating_sub(early),
                        with(kids),
                    );
                    tl.stay(end);
                }
                if shop && fetch.is_none() {
                    do_shop(tl, with(kids), shopped);
                }
                tl.go(self, *to, Purpose::Home, tl.t, with(kids));
            };
            if let (Some((wp, ws, we)), false) = (job, day_off) {
                // A collection before a late shift comes first.
                for (ci, c) in collects.iter().enumerate().filter(|(_, c)| c.2 < ws) {
                    collect_leg(&mut tl, ci, c, &mut shopped);
                }
                // Before a late shift, the shopping is done in the morning
                // (not in the frozen G0 fixture, which keeps its routines).
                // Children fetched on the way home are no reason to wait
                // when every shop will have shut by then (T-19: a parent
                // on the pub's late shift never shopped at all).
                let shut_by_fetch = fetch.is_some()
                    && self
                        .nearest_of(PlaceKind::Shop, r.home, reach, Some(we + 10 * MIN), m)
                        .is_none();
                if shop
                    && self.finance.enabled
                    && !shopped
                    && (fetch.is_none() || shut_by_fetch)
                    && ws >= tod(11 * HOUR)
                    && tl.t < tod(10 * HOUR)
                {
                    let t = tod(9 * HOUR + 30 * MIN) + rng.below(30) * MIN;
                    tl.stay(t);
                    do_shop(&mut tl, with(&[]), &mut shopped);
                    if shopped && tl.t + HOUR < ws {
                        tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
                    }
                }
                if tl.t < we {
                    let dropped = my.iter().any(|d| matches!(d, Duty::Drop { .. }));
                    // A market stall's runner collects the stock from the
                    // shop on the way, and takes back what is left after
                    // (Section 68).
                    let stall = self.stall_duty(m, day).filter(|s| s.1 == wp);
                    if let Some((shop, venue, _, _, true)) = stall {
                        let walk = self.walk_est(shop, venue);
                        tl.arrive_by(
                            self,
                            shop,
                            Purpose::Work,
                            ws.saturating_sub(walk + 15 * MIN),
                            with(&[]),
                        );
                        tl.stay(tl.t + 5 * MIN);
                    }
                    if dropped && tl.t + HOUR >= ws {
                        // Straight on from the school gate rather than loiter.
                        tl.go(self, wp, Purpose::Work, tl.t, with(&[]));
                    } else {
                        tl.arrive_by(
                            self,
                            wp,
                            Purpose::Work,
                            ws.saturating_sub(5 * MIN),
                            with(&[]),
                        );
                    }
                    tl.stay(leave_at.unwrap_or(we).min(we));
                    if let Some((shop, venue, ..)) = stall {
                        if shop != venue {
                            tl.go(self, shop, Purpose::Work, tl.t, with(&[]));
                            tl.stay(tl.t + 5 * MIN);
                        }
                    }
                }
                for (ci, c) in collects.iter().enumerate().filter(|(_, c)| c.2 >= ws) {
                    collect_leg(&mut tl, ci, c, &mut shopped);
                }
                for (gi, g) in groups.iter().enumerate() {
                    if after_collect[gi].is_none() {
                        visit_leg(&mut tl, g);
                    }
                }
                if collects.is_empty()
                    && regular
                    && babies.is_empty()
                    && !self.cutting_back(r.household)
                {
                    if let Some(p) =
                        self.nearest_of(PlaceKind::Pub, tl.at, reach, Some(tl.t + 10 * MIN), m)
                    {
                        tl.go(self, p, Purpose::Leisure, tl.t, vec![]);
                        tl.stay(tl.t + 45 * MIN);
                    }
                }
            } else {
                // A day without work: errands in the morning, family in the afternoon.
                for (gi, g) in groups.iter().enumerate() {
                    if early(g) && after_collect[gi].is_none() {
                        visit_leg(&mut tl, g);
                    }
                }
                if shop && fetch.is_none() {
                    // Young children at home with no school today come
                    // along when no other grown-up in the household is free
                    // to mind them (Section 37: a father whose wife was in
                    // hospital waited all day with the twins and never
                    // shopped).
                    let others_free = members.iter().any(|a| {
                        let ar = self.resident(*a);
                        *a != m
                            && ar.household == r.household
                            && is_adult(ar.age)
                            && !work.contains_key(a)
                    });
                    let along: Vec<ResidentId> = if self.finance.enabled && !others_free {
                        self.households[r.household.index()]
                            .members
                            .iter()
                            .copied()
                            .filter(|k| {
                                let kr = self.resident(*k);
                                needs_escort(kr.age)
                                    && !needs_constant_care(kr.age)
                                    && pos.get(k).is_some_and(|p| p.0 == r.home)
                                    && (!school_day || kr.school.is_none_or(|s| self.shut_now(s)))
                            })
                            .collect()
                    } else {
                        vec![]
                    };
                    let t = tod(9 * HOUR + 30 * MIN) + rng.below(90) * MIN;
                    tl.stay(t);
                    do_shop(&mut tl, with(&along), &mut shopped);
                    tl.go(self, r.home, Purpose::Home, tl.t, with(&along));
                }
                let collecting = !collects.is_empty();
                if !collecting
                    && is_retired(r.age)
                    && babies.is_empty()
                    && rng.chance(25 + 5 * r.traits.sociable as u64)
                {
                    // Visit family in another household.
                    if let Some(k) = r
                        .kin
                        .iter()
                        .map(|k| self.resident(k.who).home)
                        .find(|p| *p != r.home && reach[self.place(*p).node.index()])
                    {
                        tl.go(
                            self,
                            k,
                            Purpose::Visit,
                            tod(14 * HOUR) + rng.below(30) * MIN,
                            vec![],
                        );
                        tl.stay(tl.t + 60 * MIN);
                        tl.go(self, r.home, Purpose::Home, tl.t, vec![]);
                    }
                }
                for (ci, c) in collects.iter().enumerate() {
                    collect_leg(&mut tl, ci, c, &mut shopped);
                }
                for (gi, g) in groups.iter().enumerate() {
                    if !early(g) && after_collect[gi].is_none() {
                        visit_leg(&mut tl, g);
                    }
                }
                if wd == 6 && r.traits.homebody < 6 && rng.chance(40) {
                    if let Some(c) = self.nearest_of(PlaceKind::Church, tl.at, reach, None, m) {
                        tl.go(self, c, Purpose::Leisure, tod(10 * HOUR), with(&[]));
                        tl.stay(tod(11 * HOUR + 15 * MIN));
                        tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
                    }
                }
            }
            if let Some((kids, from)) = &fetch {
                tl.go(self, *from, Purpose::Collect, tl.t, with(&[]));
                let c = with(kids);
                if shop {
                    do_shop(&mut tl, c.clone(), &mut shopped);
                }
                tl.go(self, r.home, Purpose::Home, tl.t, c);
            } else if shop && !shopped {
                do_shop(&mut tl, with(&[]), &mut shopped);
            }
            // Evening out, if someone else is home with any young children.
            let young_at_home = self.households[r.household.index()]
                .members
                .iter()
                .any(|k| needs_escort(self.resident(*k).age));
            let another_adult = self.households[r.household.index()]
                .members
                .iter()
                .any(|o| *o != m && is_adult(self.resident(*o).age));
            let fancy = 10 + 6 * r.traits.sociable as u64;
            if babies.is_empty()
                && !regular
                && !self.cutting_back(r.household)
                && (!young_at_home || another_adult)
                && rng.chance(fancy)
                && tl.t < tod(19 * HOUR)
            {
                if let Some(p) = self.nearest_of(
                    PlaceKind::Pub,
                    r.home,
                    reach,
                    Some(tod(19 * HOUR + 40 * MIN)),
                    m,
                ) {
                    tl.go(self, r.home, Purpose::Home, tl.t, vec![]);
                    tl.go(
                        self,
                        p,
                        Purpose::Leisure,
                        tod(19 * HOUR + 30 * MIN) + rng.below(30) * MIN,
                        vec![],
                    );
                    tl.stay(tod(21 * HOUR + 30 * MIN) + rng.below(45) * MIN);
                }
            }
            tl.go(self, r.home, Purpose::Home, tl.t, with(&[]));
            plans.insert(m, tl.legs);
        }

        // A young child at home with no school place goes out with one
        // grown-up at a time (Section 65 review).
        self.one_leader_at_a_time(&mut plans, &members, &appts);

        // ---- commit plans, itineraries, wake times; schedule departures
        let leaders: Vec<(ResidentId, Activity)> = plans
            .iter()
            .flat_map(|(m, legs)| legs.iter().map(|a| (*m, a.clone())))
            .filter(|(_, a)| !a.carry.is_empty())
            .collect();
        for &m in &members {
            let legs = plans.remove(&m).unwrap_or_default();
            let mut steps: Vec<Step> = legs
                .iter()
                .map(|a| Step {
                    at: a.depart_at,
                    dest: a.dest,
                    purpose: a.purpose,
                    with: None,
                    done: None,
                    note: String::new(),
                })
                .collect();
            for (l, a) in &leaders {
                if a.carry.contains(&m) {
                    steps.push(Step {
                        at: a.depart_at,
                        dest: a.dest,
                        purpose: if self.place(a.dest).kind == PlaceKind::School {
                            Purpose::School
                        } else if matches!(
                            a.purpose,
                            Purpose::Appointment | Purpose::Funeral | Purpose::Event
                        ) {
                            a.purpose
                        } else if a.dest == self.resident(m).home {
                            Purpose::Home
                        } else if self.place(a.dest).kind == PlaceKind::Shop {
                            Purpose::Shopping
                        } else {
                            Purpose::Visit
                        },
                        with: Some(*l),
                        done: None,
                        note: String::new(),
                    });
                }
            }
            steps.sort_by_key(|s| s.at);
            let walking = self.resident(m).state.trip().is_some()
                || matches!(
                    self.resident(m).state,
                    ResState::Riding { .. } | ResState::Train { .. } | ResState::Line { .. }
                );
            let tick = self.tick;
            let r = &mut self.residents[m.index()];
            let mut plan = legs;
            if walking {
                // The trip in progress is leg 0; its arrival moves on to leg 1.
                if let Some(t) = r.state.trip() {
                    plan.insert(
                        0,
                        Activity {
                            depart_at: t.depart,
                            dest: t.to,
                            purpose: t.purpose,
                            carry: vec![],
                        },
                    );
                } else if let ResState::Riding {
                    to, since, purpose, ..
                }
                | ResState::Train {
                    to, since, purpose, ..
                }
                | ResState::Line {
                    to, since, purpose, ..
                } = r.state
                {
                    plan.insert(
                        0,
                        Activity {
                            depart_at: since,
                            dest: to,
                            purpose,
                            carry: vec![],
                        },
                    );
                }
            }
            if dawn {
                // The first leg of today, not the walk already under way.
                let first = plan.get(usize::from(walking)).map(|a| a.depart_at);
                let prep = (40 + 3 * r.traits.homebody as u64) * MIN;
                // Up early enough for the first leg, but nobody lies in until
                // the evening just because their first outing is late.
                let natural = ds + 7 * HOUR + r.traits.homebody as u64 * 8 * MIN;
                r.wake_at = match first {
                    Some(t) => t.saturating_sub(prep).clamp(ds + 5 * HOUR, natural),
                    _ => natural,
                };
                r.itinerary = steps;
            } else {
                r.itinerary
                    .retain(|s| s.done.is_some() || !s.note.is_empty() || s.at < tick);
                r.itinerary
                    .extend(steps.into_iter().filter(|s| s.at >= tick));
                r.itinerary.sort_by_key(|s| s.at);
            }
            r.plan = plan;
            r.plan_day = day;
            r.plan_idx = 0;
            r.plan_gen += 1;
            let stamp = r.plan_gen;
            if !walking {
                if let Some(a) = r.plan.first() {
                    let t = a.depart_at;
                    self.schedule(
                        t,
                        Event::Depart {
                            resident: m,
                            stamp,
                            idx: 0,
                        },
                    );
                }
            }
        }
        // Children wake with the first adult up.
        if dawn {
            for &h in group {
                let mem = self.present_members(h);
                let wake = mem
                    .iter()
                    .filter(|m| is_adult(self.resident(**m).age))
                    .map(|m| self.resident(*m).wake_at)
                    .min();
                let kids: Vec<ResidentId> = mem
                    .iter()
                    .copied()
                    .filter(|m| needs_escort(self.resident(*m).age))
                    .collect();
                for k in kids {
                    if let Some(w) = wake {
                        self.residents[k.index()].wake_at = w;
                    }
                }
            }
        }
        for (who, note) in kid_notes {
            let tick = self.tick;
            let r = &mut self.residents[who.index()];
            if note.starts_with("missed") || note.starts_with("no one") {
                r.today.missed += 1;
            }
            r.exception(tick, note);
        }
        for t in trouble {
            self.residents[t.index()].today.care_trouble += 1;
        }
        for h in group {
            self.households[h.index()].planned_day = day;
        }
    }
}
