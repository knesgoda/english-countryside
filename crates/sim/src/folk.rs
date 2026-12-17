//! Residents on the move: real walking trips over the graph, children walking
//! with their carer, arrivals checked against opening hours and capacity, and
//! purchases. No resident ever jumps to a destination: every arrival is the end
//! of a routed trip that started where they were. Day planning is in `daily`.

use crate::daily::{place_rules, LATE_CARE_END};
use crate::geo::RouteFail;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, time_of_day, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{SimRng, Tick};

/// Walking speed: 1.3 m/s.
pub const WALK_MM_PER_TICK: i64 = 1_300;

const MIN: Tick = TICKS_PER_MINUTE;
/// How long a wait for a way shut for now (works, flood water, the road
/// from the towns) can excuse a child kept at school: the afternoon and
/// evening it happens in.
const HELD_UP_FOR: Tick = 12 * 60 * MIN;

/// What someone kept where they are by a way shut for now says, while
/// they wait to try again.
pub const HELD_UP: [&str; 3] = [
    "waiting for the water to go down",
    "waiting for the way to open",
    "waiting in the towns",
];

impl World {
    /// The young child who would be left with no responsible adult if `rid`
    /// walked away from `here` taking only `carry`.
    pub fn left_alone_if_leaves(
        &self,
        rid: ResidentId,
        here: PlaceId,
        carry: &[ResidentId],
    ) -> Option<ResidentId> {
        let r = self.resident(rid);
        if !is_adult(r.age) {
            return None;
        }
        let hh = &self.households[r.household.index()];
        let mut cands: Vec<ResidentId> = hh.members.clone();
        cands.extend(r.kin.iter().map(|k| k.who));
        cands.sort();
        cands.dedup();
        for d in cands {
            let dr = self.resident(d);
            if d == rid || !needs_escort(dr.age) || carry.contains(&d) {
                continue;
            }
            if dr.state != ResState::At(here) {
                continue;
            }
            if self.school_cares(here) {
                continue;
            }
            if !self.carers_present(d, here, Some(rid)) {
                return Some(d);
            }
        }
        None
    }

    /// Is the school at `p` looking after children right now?
    pub fn school_cares(&self, p: PlaceId) -> bool {
        let tod = time_of_day(self.tick);
        self.place(p).kind == PlaceKind::School
            && crate::daily::weekday(self.tick / TICKS_PER_DAY + 1) < 5
            && (crate::daily::CLUB_OPEN..LATE_CARE_END).contains(&tod)
    }

    /// Is a responsible adult for `child` (other than `except`) at `p`?
    /// Their family, or, in a home, an adult who lives there (T-19: a
    /// mother would not leave her small brother with her own partner at
    /// home to fetch her son, who was left at school overnight).
    pub fn carers_present(
        &self,
        child: ResidentId,
        p: PlaceId,
        except: Option<ResidentId>,
    ) -> bool {
        let c = self.resident(child);
        let hh = &self.households[c.household.index()];
        let ok = |a: &ResidentId| {
            Some(*a) != except
                && *a != child
                && is_adult(self.resident(*a).age)
                && self.resident(*a).state == ResState::At(p)
        };
        hh.members
            .iter()
            .chain(c.kin.iter().map(|k| &k.who))
            .any(ok)
            || (self.place(p).kind == PlaceKind::Home
                && self
                    .households
                    .iter()
                    .filter(|h| h.home == p)
                    .flat_map(|h| h.members.iter())
                    .any(ok))
    }

    /// Is a grown-up of `child`'s still to fetch them from `p`, having been
    /// held up today by a way shut for now (works, flood water, deep snow,
    /// the road from the towns)? Until they come, on their way or still
    /// waiting, the school keeps the child past its hours, as a school does
    /// with a child not yet collected (Section 65).
    pub fn fetcher_held_up(&self, child: ResidentId, p: PlaceId) -> bool {
        let c = self.resident(child);
        let hh = &self.households[c.household.index()];
        let now = self.tick;
        let held = |note: &str| HELD_UP.iter().any(|w| note.starts_with(w));
        hh.members
            .iter()
            .chain(c.kin.iter().map(|k| &k.who))
            .any(|a| {
                let a = self.resident(*a);
                if !is_adult(a.age) {
                    return false;
                }
                // Only a hold-up on the way to fetch them (Section 65
                // review: one from the morning, say, excuses nothing): the
                // fetch is still to come (or they are walking it), and they
                // were held up since they were due to set out for it, or on
                // the way to it (a commuter leaves work early).
                let fetch = a.plan[(a.plan_idx as usize).min(a.plan.len())..]
                    .iter()
                    .find(|x| x.purpose == Purpose::Collect && x.dest == p);
                let on_way = matches!(&a.state,
                    ResState::Walking(t) if t.to == p && t.purpose == Purpose::Collect);
                let since = match fetch {
                    Some(x) => x.depart_at.saturating_sub(2 * 60 * MIN),
                    None if on_way => now.saturating_sub(HELD_UP_FOR),
                    None => return false,
                };
                a.exceptions
                    .iter()
                    .any(|(t, note)| *t >= since && *t <= now && held(note))
            })
    }

    /// Is a grown-up of `child`'s on the way to fetch them from `p` now
    /// (walking, driving, on the bus or the train, with that fetch in hand,
    /// or next after the way home, or home from it for the stop before
    /// walking over), having set out before the school's late care ended? The
    /// school keeps the child for them, as for one held up (Section 72: a
    /// bus home through the evening rush brought a parent two minutes after
    /// closing). Not one who set out after closing.
    pub fn fetcher_on_the_way(&self, child: ResidentId, p: PlaceId) -> bool {
        let c = self.resident(child);
        let hh = &self.households[c.household.index()];
        let now = self.tick;
        hh.members
            .iter()
            .chain(c.kin.iter().map(|k| &k.who))
            .any(|a| {
                let a = self.resident(*a);
                let moving = matches!(
                    a.state,
                    ResState::Walking(_)
                        | ResState::Driving(_)
                        | ResState::Riding { .. }
                        | ResState::Train { .. }
                        | ResState::Line { .. }
                );
                let i = (a.plan_idx as usize).min(a.plan.len());
                let rest = &a.plan[i..];
                // The fetch in hand, or next after the way home (a commuter
                // drives home, then walks over).
                let fetch = match rest {
                    [x, ..] if x.purpose == Purpose::Collect => Some(x),
                    [h, x, ..] if h.purpose == Purpose::Home && x.purpose == Purpose::Collect => {
                        Some(x)
                    }
                    _ => None,
                };
                // Home from that drive, for the stop before walking over.
                let home_stop = a.state == ResState::At(a.home)
                    && i > 0
                    && a.plan[i - 1].purpose == Purpose::Home
                    && rest.first().is_some_and(|x| x.purpose == Purpose::Collect);
                is_adult(a.age)
                    && (moving || home_stop)
                    && fetch.is_some_and(|x| {
                        x.dest == p
                            && time_of_day(x.depart_at) < LATE_CARE_END
                            && now.saturating_sub(x.depart_at) <= HELD_UP_FOR
                    })
            })
    }

    /// Who may be with `child` on the way: their household, their kin, and
    /// the kin of the household's other children (the day planner asks a
    /// relative of one child to take the household's children together).
    pub(crate) fn carers_on_the_way(&self, child: ResidentId) -> Vec<ResidentId> {
        let c = self.resident(child);
        let hh = &self.households[c.household.index()];
        let mut v: Vec<ResidentId> = hh.members.clone();
        v.extend(c.kin.iter().map(|k| k.who));
        for m in &hh.members {
            let r = self.resident(*m);
            if *m != child && !is_adult(r.age) {
                v.extend(r.kin.iter().map(|k| k.who));
            }
        }
        v.sort();
        v.dedup();
        v.retain(|a| *a != child && is_adult(self.resident(*a).age));
        v
    }

    /// Is `rid` walking on a school run: taking or fetching children, being
    /// walked as a young child, or leading children on the current leg?
    pub(crate) fn on_care_trip(&self, rid: ResidentId) -> bool {
        let r = self.resident(rid);
        let ResState::Walking(t) = &r.state else {
            return false; // a drive is never a school run (yet)
        };
        matches!(t.purpose, Purpose::Escort | Purpose::Collect)
            || needs_escort(r.age)
            || r.plan
                .get(r.plan_idx as usize)
                .is_some_and(|a| !a.carry.is_empty())
    }

    pub(crate) fn step_note(&mut self, rid: ResidentId, dest: PlaceId, note: &str) {
        let r = &mut self.residents[rid.index()];
        if let Some(s) = r
            .itinerary
            .iter_mut()
            .find(|s| s.done.is_none() && s.dest == dest && s.note.is_empty())
        {
            s.note = note.to_string();
        }
    }

    pub(crate) fn on_depart(&mut self, rid: ResidentId, stamp: u64, idx: u32) {
        let r = &self.residents[rid.index()];
        if r.plan_gen != stamp || r.plan_idx != idx || idx as usize >= r.plan.len() {
            return; // superseded
        }
        // Waiting at the fire station for the engine: they plan again when
        // it goes without them or they come back (Section 33).
        if self.fire_ready(rid) {
            return;
        }
        // With a patient as a first responder until the crew come (Section
        // 34): they plan again when they hand over.
        if self.cfr_holds(rid).is_some() {
            return;
        }
        let here = match &r.state {
            ResState::At(p) => *p,
            ResState::Walking(_)
            | ResState::Driving(_)
            | ResState::Riding { .. }
            | ResState::Train { .. }
            | ResState::Line { .. }
            | ResState::Care { .. }
            | ResState::Crew { .. }
            | ResState::Patient { .. }
            | ResState::Gone => return, // arrival will schedule the next leg
            ResState::WithCart { .. } => {
                // Busy with a delivery; try again shortly.
                let t = self.tick + 5 * MIN;
                self.schedule(
                    t,
                    Event::Depart {
                        resident: rid,
                        stamp,
                        idx,
                    },
                );
                return;
            }
        };
        let act = r.plan[idx as usize].clone();
        if act.dest == here {
            self.residents[rid.index()].plan_idx += 1;
            self.schedule_next(rid);
            return;
        }
        // The regional economy: driving home from the towns with the
        // household's food still to buy, stop at a supermarket first.
        if self.regional.on
            && self.is_region(here)
            && act.purpose != Purpose::Leaving
            && self.towns_shop(rid, here)
        {
            let t = self.tick + crate::regional::TOWNS_SHOP_TIME;
            self.schedule(
                t,
                Event::Depart {
                    resident: rid,
                    stamp,
                    idx,
                },
            );
            return;
        }
        // Deciding at the door: an outing for pleasure may wait for better
        // weather.
        if self.stays_in(rid, here, idx as usize) {
            self.schedule_next(rid);
            return;
        }
        // A crew are bringing a child of theirs here (Section 65): they wait
        // for them, for a while, unless they are fetching or taking other
        // children, or another grown-up of the child's is here (Section 65
        // review).
        let care_leg =
            matches!(act.purpose, Purpose::Escort | Purpose::Collect) || !act.carry.is_empty();
        let coming = self
            .child_coming(rid, here)
            .filter(|_| !care_leg && self.tick < act.depart_at + 30 * MIN)
            .filter(|kid| !self.carers_present(*kid, here, Some(rid)));
        if let Some(kid) = coming {
            let kid_name = self.resident(kid).name.clone();
            self.residents[rid.index()].last_note =
                format!("waiting for {kid_name}, whom the crew are bringing");
            let t = self.tick + 10 * MIN;
            self.schedule(
                t,
                Event::Depart {
                    resident: rid,
                    stamp,
                    idx,
                },
            );
            return;
        }
        // Never walk away from a young child with nobody to look after them.
        if let Some(kid) = self.left_alone_if_leaves(rid, here, &act.carry) {
            let kid_name = self.resident(kid).name.clone();
            let dest_name = self.place(act.dest).name.clone();
            if self.tick < act.depart_at + 90 * MIN {
                self.residents[rid.index()].last_note =
                    format!("waiting with {kid_name} until someone can look after them");
                let t = self.tick + 10 * MIN;
                self.schedule(
                    t,
                    Event::Depart {
                        resident: rid,
                        stamp,
                        idx,
                    },
                );
            } else {
                let note = format!("did not go to {dest_name}: stayed with {kid_name}");
                self.step_note(rid, act.dest, &note);
                let tick = self.tick;
                let r = &mut self.residents[rid.index()];
                r.exception(tick, note.clone());
                r.last_note = note;
                r.today.missed += 1;
                r.today.care_trouble += 1;
                r.plan_idx += 1;
                let hh = r.household;
                if matches!(act.purpose, Purpose::Escort | Purpose::Collect)
                    || !act.carry.is_empty()
                {
                    // Someone else must fetch or take the children.
                    let t = self.tick;
                    self.schedule(t, Event::Replan { household: hh });
                }
                self.skip_to_after(rid, act.dest);
            }
            return;
        }
        // Without a car of their own, trips to and from the towns are by bus
        // or train, whichever gets them there first (Section 35); from a
        // bus stop, the bus; the bus too if they can pay its fare and not
        // the train's.
        if self.is_bus_leg(here, act.dest) && self.rides_bus(rid) {
            let train = self.rail.running
                && !(self.bus.enabled && self.place(here).kind == PlaceKind::BusStop)
                && self.rail_beats_bus(here, act.dest, self.tick)
                && (self.can_pay_train(rid, &act.carry)
                    || !self.bus_they_can_pay(rid, here, act.dest));
            if train {
                self.rail_depart(rid, here, &act);
            } else {
                self.bus_depart(rid, here, &act);
            }
            return;
        }
        // Within the villages, on their own, by train when it is quicker.
        if self
            .takes_village_train(rid, here, &act, self.tick)
            .is_some()
        {
            self.rail_depart(rid, here, &act);
            return;
        }
        // Within the map, on their own, by metro or tram when it is quicker
        // (Section 46).
        if let Some(plan) = self.takes_town_line(rid, here, &act, self.tick) {
            self.line_depart(rid, here, &act, plan);
            return;
        }
        self.leave_queue(rid);
        // Trips to and from the region are driven.
        if self.drives(here, act.dest) {
            if let Err(why) = self.start_drive(rid, here, &act) {
                if self.is_region(here) {
                    // Nobody is left in the towns: they wait there until
                    // the road home reopens.
                    let note = format!("{}: {why}", HELD_UP[2]);
                    if self.residents[rid.index()].last_note != note {
                        self.transport.failed_drives += 1;
                        self.log(format!("{rid} {note}"));
                        let tick = self.tick;
                        let r = &mut self.residents[rid.index()];
                        r.exception(tick, note.clone());
                        r.last_note = note;
                    }
                    let t = self.tick + 15 * MIN;
                    self.schedule(
                        t,
                        Event::Depart {
                            resident: rid,
                            stamp,
                            idx,
                        },
                    );
                    return;
                }
                self.transport.failed_drives += 1;
                let note = format!(
                    "could not go to {}: {why}",
                    self.places[act.dest.index()].name
                );
                self.log(format!("{rid} {note}"));
                self.step_note(rid, act.dest, &note);
                let tick = self.tick;
                let r = &mut self.residents[rid.index()];
                r.exception(tick, note.clone());
                r.last_note = note;
                r.today.missed += 1;
                r.plan_idx += 1;
                self.schedule_next(rid);
            }
            return;
        }
        match self.start_walk(rid, here, act.dest, act.purpose, &act.carry) {
            Ok(()) => {}
            Err(f) => {
                // Shut only for now (works, flood water, deep snow): the
                // way is built, and opens again.
                let for_now = match &f {
                    RouteFail::Closed { closed_edges } => Some(
                        match self.flooded_reason(closed_edges, crate::geo::Mode::Walk) {
                            Some(why) => (HELD_UP[0], why),
                            None => (HELD_UP[1], self.closed_reason(closed_edges)),
                        },
                    ),
                    RouteFail::NoConnection => None,
                };
                // Kept from home by flood water (SYS-13), or from home or the
                // children they are fetching by works (Section 65: a water
                // main dug up in Pump Lane kept parents from the school, and
                // the children were left there overnight): wait where they
                // are (with any children) until the way opens, trying again
                // every quarter hour, rather than giving up.
                let waits = matches!(act.purpose, Purpose::Home | Purpose::Collect);
                if let Some((waiting, why)) = for_now.as_ref().filter(|_| waits) {
                    if !self.residents[rid.index()].last_note.starts_with(waiting) {
                        let note = format!("{waiting}: {why}");
                        self.log(format!("{rid} {note}"));
                        let tick = self.tick;
                        let r = &mut self.residents[rid.index()];
                        r.exception(tick, note.clone());
                        r.last_note = note;
                        // Kept from the children they were to fetch: the
                        // family plan again, once, so a relative who can
                        // get there may go instead (Section 65 review); if
                        // none can, this grown-up still waits to go.
                        if act.purpose == Purpose::Collect {
                            let hh = r.household;
                            self.schedule(tick, Event::Replan { household: hh });
                        }
                    }
                    let t = self.tick + 15 * MIN;
                    self.schedule(
                        t,
                        Event::Depart {
                            resident: rid,
                            stamp,
                            idx,
                        },
                    );
                    return;
                }
                let why = match f {
                    RouteFail::Closed { closed_edges } => self
                        .flooded_reason(&closed_edges, crate::geo::Mode::Walk)
                        .unwrap_or_else(|| "the way is closed".into()),
                    RouteFail::NoConnection => "there is no walking route".into(),
                };
                let note = format!(
                    "could not go to {}: {why}",
                    self.places[act.dest.index()].name
                );
                self.log(format!("{rid} {note}"));
                self.step_note(rid, act.dest, &note);
                let tick = self.tick;
                let r = &mut self.residents[rid.index()];
                r.exception(tick, note.clone());
                r.last_note = note;
                r.today.missed += 1;
                r.plan_idx += 1;
                let care = matches!(act.purpose, Purpose::Escort | Purpose::Collect)
                    || !act.carry.is_empty();
                let hh = r.household;
                if care {
                    // Someone else must step in: replan with the relatives.
                    self.schedule(tick, Event::Replan { household: hh });
                }
                self.schedule_next(rid);
            }
        }
    }

    /// `rid` walks from `here` to `dest`, leading `carry` (those of them who
    /// are here). Err if there is no way.
    pub(crate) fn start_walk(
        &mut self,
        rid: ResidentId,
        here: PlaceId,
        dest: PlaceId,
        purpose: Purpose,
        carry: &[ResidentId],
    ) -> Result<(), RouteFail> {
        let from = self.places[here.index()].node;
        let to = self.places[dest.index()].node;
        let route = self.walk_route(from, to)?;
        // Walking off: no longer waiting for a bus (someone paged or sent
        // from the stop must not be picked up on the way).
        self.leave_queue(rid);
        // Leaving a field: the work done there so far counts (SYS-12).
        self.farm_left(rid, here);
        // Farm workers going between the farmyard and the fields are still
        // on shift.
        if purpose != Purpose::FarmWork {
            self.clock_off(rid, here);
        }
        // On ice or snow, slower (SYS-13 part 5): those with them too.
        let dur = self.walk_ticks_now(&[rid], route.length_mm);
        let trip_len_mm = route.length_mm.max(0) as u64;
        let trip = Trip {
            from: here,
            to: dest,
            route,
            depart: self.tick,
            arrive: self.tick + dur,
            purpose,
        };
        let arrive = trip.arrive;
        let dest_name = self.places[dest.index()].name.clone();
        let mut names = Vec::new();
        let mut led = Vec::new();
        for c in carry {
            if self.resident(*c).state != ResState::At(here) {
                continue;
            }
            led.push(*c);
            self.walk_along(*c);
            names.push(self.resident(*c).name.clone());
            let leader = self.resident(rid).name.clone();
            let cr = &mut self.residents[c.index()];
            cr.trip_seq += 1;
            let seq = cr.trip_seq;
            let mut t = trip.clone();
            t.purpose = Purpose::Home;
            cr.state = ResState::Walking(t);
            cr.last_note = format!("walking to {dest_name} with {leader}");
            self.part_touch(*c);
            self.schedule(arrive, Event::Arrive { resident: *c, seq });
        }
        let r = &mut self.residents[rid.index()];
        r.trip_seq += 1;
        let seq = r.trip_seq;
        r.state = ResState::Walking(trip);
        r.last_note = if names.is_empty() {
            purpose.towards(&dest_name)
        } else {
            format!("walking to {dest_name} with {}", names.join(" and "))
        };
        self.part_touch(rid);
        self.schedule(arrive, Event::Arrive { resident: rid, seq });
        self.dog_comes(rid, here, purpose);
        // Miles walked: how much people are out on foot (Section 70).
        let walked = (1 + led.len() as u64) * (trip_len_mm / 1000);
        self.safety_walked(walked);
        // At junction crossings they wait and cross together.
        self.walk_changed(rid, Some(rid));
        for c in led {
            self.walk_changed(c, Some(rid));
        }
        Ok(())
    }

    /// After giving up a leg, drop the stay there too: continue with the next
    /// leg that does not start from it.
    fn skip_to_after(&mut self, rid: ResidentId, _skipped: PlaceId) {
        self.schedule_next(rid);
    }

    /// Is a departure for `rid`'s current plan leg already waiting?
    pub(crate) fn depart_pending(&self, rid: ResidentId) -> bool {
        let r = &self.residents[rid.index()];
        let (gen, idx) = (r.plan_gen, r.plan_idx);
        self.events.values().any(|e| {
            matches!(e, Event::Depart { resident, stamp, idx: i }
                if *resident == rid && *stamp == gen && *i == idx)
        })
    }

    pub(crate) fn schedule_next(&mut self, rid: ResidentId) {
        let r = &self.residents[rid.index()];
        if let Some(a) = r.plan.get(r.plan_idx as usize) {
            let (t, stamp, idx) = (a.depart_at.max(self.tick + 5 * MIN), r.plan_gen, r.plan_idx);
            self.schedule(
                t,
                Event::Depart {
                    resident: rid,
                    stamp,
                    idx,
                },
            );
        }
    }

    pub(crate) fn on_arrive(&mut self, rid: ResidentId, seq: u64) {
        let r = &self.residents[rid.index()];
        let (trip, drove) = match &r.state {
            ResState::Walking(t) if r.trip_seq == seq => (t.clone(), false),
            ResState::Driving(t) if r.trip_seq == seq => (t.clone(), true),
            _ => return,
        };
        if drove {
            self.end_drive(rid, &trip);
        } else {
            self.walk_ended(rid);
        }
        debug_assert_eq!(
            *trip.route.nodes.last().unwrap(),
            self.places[trip.to.index()].node
        );
        // On the way to the bus or the train: wait at the stop or on the
        // platform.
        let kind = self.place(trip.to).kind;
        if !drove
            && matches!(kind, PlaceKind::MetroStation | PlaceKind::TramStop)
            && self.lines_running()
        {
            // The walk has ended (above); onto the platform if their
            // journey goes on from here.
            let on = self.lines.journeys.iter().any(|j| j.who == rid);
            if on && self.line_wait_here(rid, trip.to) {
                return;
            }
        }
        if !drove && !self.lines.journeys.is_empty() {
            self.line_reached(rid, trip.to);
        }
        if (self.bus.enabled && kind == PlaceKind::BusStop)
            || (self.rail.running && kind == PlaceKind::Station)
        {
            let r = &self.residents[rid.index()];
            let (gen, idx) = (r.plan_gen, r.plan_idx);
            let onward = r.plan.get(idx as usize).is_some_and(|a| {
                a.dest != trip.to && (kind == PlaceKind::Station || self.is_region(a.dest))
            });
            if onward {
                self.residents[rid.index()].state = ResState::At(trip.to);
                self.part_touch(rid);
                self.on_depart(rid, gen, idx);
                return;
            }
        }
        self.arrived(rid, trip.to, trip.purpose, trip.depart, seq);
    }

    /// `rid` has reached `to` at the end of a leg that set off at `depart`
    /// (on foot, by car, or off the bus).
    pub(crate) fn arrived(
        &mut self,
        rid: ResidentId,
        to: PlaceId,
        purpose: Purpose,
        depart: Tick,
        seq: u64,
    ) {
        let tick = self.tick;
        {
            let r = &mut self.residents[rid.index()];
            r.state = ResState::At(to);
            // The step this trip fulfils: planned to set off by now (not
            // when they only came back to where they set off).
            if let Some(s) = r
                .itinerary
                .iter_mut()
                .filter(|_| {
                    !matches!(
                        purpose,
                        Purpose::TurnedBack
                            | Purpose::FarmWork
                            | Purpose::FireCall
                            | Purpose::FirstAid
                    )
                })
                .find(|s| s.done.is_none() && s.dest == to && s.at <= depart)
            {
                s.done = Some(tick);
            }
        }
        self.part_touch(rid);
        self.dog_arrives(rid, to);
        // Leaving the village, or turned back on the way out (a removed
        // road can send a leaver home with a different purpose).
        if purpose == Purpose::Leaving || self.life.is_leaving(rid) {
            self.finish_leaving(rid, to);
            return;
        }
        // Turned back by flood water (SYS-13): back where they set off, they
        // try the same leg again in a quarter of an hour. While the water is
        // up it fails, saying why (or, in the towns, they wait there for the
        // road home); once another way opens or the water goes down, they go.
        if purpose == Purpose::TurnedBack {
            let r = &self.residents[rid.index()];
            let (stamp, idx) = (r.plan_gen, r.plan_idx);
            let t = tick + 15 * MIN;
            self.schedule(
                t,
                Event::Depart {
                    resident: rid,
                    stamp,
                    idx,
                },
            );
            return;
        }
        // Answering the fire pager (Section 33): in at the station.
        if purpose == Purpose::FireCall {
            self.fire_crew_arrived(rid, to);
            return;
        }
        // A first responder reaching a patient (Section 34).
        if purpose == Purpose::FirstAid {
            self.cfr_arrived(rid, to);
            return;
        }
        // Farm work (SYS-12): out at a field, or back in the farmyard. Not
        // a leg of the day's plan, so the plan does not move on; if its
        // next leg fell due on the way, it goes now.
        if purpose == Purpose::FarmWork {
            self.farm_arrived(rid, to);
            self.flock_arrived(rid, to);
            if !self.depart_pending(rid) {
                self.schedule_next(rid);
            }
            return;
        }
        // At a market or fête (Section 68): let in, or turned away at the
        // gate (full, called off, the admission) and re-planned.
        if purpose == Purpose::Event && self.event_arrived(rid, to, seq) {
            return;
        }
        // Shut after a flood (SYS-13), or without power or water (Section
        // 45): turned away at the door, saying why. Fetching children from
        // a shut place is let in.
        if !matches!(purpose, Purpose::Home | Purpose::Collect) && self.shut_now(to) {
            let note = format!("turned away: {}", self.shut_reason(to).unwrap_or_default());
            let r = &mut self.residents[rid.index()];
            r.today.missed += 1;
            r.exception(tick, note.clone());
            r.last_note = note;
            r.plan_idx += 1;
            let hh = r.household;
            self.schedule_next(rid);
            // The rest of the day re-planned from the door (home first).
            self.schedule(tick, Event::Replan { household: hh });
            return;
        }
        let place = self.place(to).clone();
        let tod = time_of_day(tick);
        self.clock_on(rid, to);
        match purpose {
            Purpose::Work => {
                let r = &self.residents[rid.index()];
                let start = r.job.map(|j| self.jobs[j.index()].start_tod);
                let r = &mut self.residents[rid.index()];
                r.today.commute_ticks += tick - depart;
                if let Some(s) = start {
                    if tod > s + 5 * MIN {
                        r.today.late = true;
                        r.exception(tick, format!("late for work (arrived {})", fmt_clock(tick)));
                    }
                }
            }
            Purpose::Leisure | Purpose::Visit | Purpose::Event => {
                self.residents[rid.index()].today.social = true;
            }
            _ => {}
        }
        // Opening hours and room inside.
        if matches!(purpose, Purpose::Leisure | Purpose::Shopping) {
            let (opens, closes, cap) = place_rules(place.kind);
            let open = place.kind == PlaceKind::Shop || (tod >= opens && tod < closes);
            let inside = cap.map(|_| {
                self.residents
                    .iter()
                    .filter(|o| o.state == ResState::At(place.id))
                    .count() as u32
            });
            let full = matches!((cap, inside), (Some(c), Some(n)) if n > c);
            if !open || full {
                let why = if !open { "was closed" } else { "was full" };
                let note = format!("turned away: {} {why}", place.name);
                let r = &mut self.residents[rid.index()];
                r.today.missed += 1;
                r.today.social = false;
                r.exception(tick, note.clone());
                r.last_note = note;
                if purpose == Purpose::Shopping {
                    self.shop_elsewhere(rid, to, "it was full");
                }
                let r = &mut self.residents[rid.index()];
                r.plan_idx += 1;
                // Nobody turned away stands about inside until they were
                // due to leave: they set off home now (Section 37: six
                // shoppers waiting in a full shop kept it full).
                let home = self.households[r.household.index()].home;
                if let Some(a) = r.plan.get_mut(r.plan_idx as usize) {
                    if a.dest == home && a.purpose == Purpose::Home {
                        a.depart_at = a.depart_at.min(tick);
                    }
                }
                if purpose == Purpose::Shopping {
                    self.shop_later(rid, to);
                }
                self.schedule_next(rid);
                return;
            }
        }
        if purpose == Purpose::Shopping {
            if let Some(why) = self.purchase(rid, to, seq) {
                self.shop_elsewhere(rid, to, &why);
            }
        } else if self.finance.enabled
            && purpose == Purpose::Work
            && place.kind == PlaceKind::Shop
            && self.households[self.resident(rid).household.index()].shop_list > 0
        {
            // Shop staff take the household's groceries from their own shop.
            self.purchase(rid, to, seq);
        }
        if purpose == Purpose::Leisure && place.kind == PlaceKind::Pub {
            if let Some(note) = self.pub_round(rid, to) {
                self.residents[rid.index()].last_note = note;
            }
        }
        if self.residents[rid.index()].plan_day == 0 {
            // Just moved in: the household plans the rest of today. With the
            // regional economy, once anyone still driving in from the towns
            // is home too.
            let day = tick / TICKS_PER_DAY + 1;
            let h = self.residents[rid.index()].household;
            if self.regional.on
                && self.households[h.index()].members.iter().any(|m| {
                    let r = self.resident(*m);
                    *m != rid && r.plan_day == 0 && matches!(r.state, ResState::Driving(_))
                })
            {
                return;
            }
            self.plan_household_now(h, day);
            return;
        }
        self.residents[rid.index()].plan_idx += 1;
        self.schedule_next(rid);
    }

    /// Buy the household's food at the shop at `place`. Returns why the
    /// shop turned them away (shut, nobody serving, empty shelves), if it
    /// did.
    fn purchase(&mut self, rid: ResidentId, place: PlaceId, seq: u64) -> Option<String> {
        let si = self.shops.iter().position(|s| s.place == place)?;
        let sid = self.shops[si].id;
        let hid = self.residents[rid.index()].household;
        let list = self.households[hid.index()].shop_list;
        let want = if list > 0 {
            list
        } else {
            let mut rng = SimRng::stream(self.seed, "buy", ((rid.0 as u64) << 32) | seq);
            1 + rng.below(2) as i64
        };
        let tod = time_of_day(self.tick);
        let shop = &self.shops[si];
        let econ = self.finance.enabled;
        // Staff can serve themselves outside opening hours.
        let staff = econ
            && self
                .resident(rid)
                .job
                .is_some_and(|j| self.jobs[j.index()].place == place);
        let fail = if !staff && (tod < shop.opens || tod >= shop.closes) {
            Some("shop closed".to_string())
        } else if econ && !staff && !self.jobs_at(place).is_empty() && !self.staffed_now(place) {
            Some("no one behind the counter".to_string())
        } else if shop.shelf_units == 0 {
            Some(if econ {
                format!("shelf empty: {}", self.shortage_reason(sid))
            } else {
                "shelf empty".to_string()
            })
        } else {
            None
        };
        if let Some(reason) = fail {
            if econ {
                self.book_turned_away(place);
                if self.shops[si].shelf_units == 0 {
                    self.book_wanted(sid, want);
                }
            }
            let s = &mut self.shops[si];
            s.unmet_visits += 1;
            s.last_unmet = Some((self.tick, reason.clone()));
            let note = format!("left {} empty-handed: {reason}", s.name);
            self.log(format!("{rid} {note}"));
            let tick = self.tick;
            let r = &mut self.residents[rid.index()];
            r.exception(tick, note.clone());
            r.last_note = note;
            r.today.missed += 1;
            return Some(reason);
        }
        let cash = self.households[hid.index()].cash_p;
        let price_p = shop.price_p.max(1);
        let qty = want.min(shop.shelf_units).min(cash / price_p);
        if qty <= 0 {
            let s = &mut self.shops[si];
            s.unmet_visits += 1;
            s.last_unmet = Some((self.tick, "could not afford".into()));
            let tick = self.tick;
            let r = &mut self.residents[rid.index()];
            r.exception(tick, "could not afford the shopping");
            r.last_note = "could not afford the shopping".into();
            return None;
        }
        let price = qty * price_p;
        self.shops[si].shelf_units -= qty;
        self.shops[si].till_p += price;
        self.shops[si].sales_units += qty as u64;
        let hh = &mut self.households[hid.index()];
        hh.cash_p -= price;
        hh.pantry_units += qty;
        hh.shop_list = (hh.shop_list - qty).max(0);
        self.transfer(
            Ledger::Stock,
            Account::Shelf(sid),
            Account::Pantry(hid),
            qty,
            "retail sale",
            None,
        );
        self.transfer(
            Ledger::Money,
            Account::Household(hid),
            Account::ShopTill(sid),
            price,
            "retail sale",
            None,
        );
        self.book_sale(sid, hid, qty, price);
        let note = format!("bought {qty} at {}", self.shops[si].name);
        self.log(format!("{rid} {note}"));
        self.residents[rid.index()].last_note = note;
        None
    }

    /// Turned away from the shop at `here` (`why`): walk on, with any
    /// children along, to the next shop that is farther from home than this
    /// one, within half an hour's walk, and open with someone serving when
    /// they get there, if what they do next can wait for it and they have
    /// not been turned away more than `SHOP_TRIES` times today (Section 37).
    /// Shops are tried in order of distance from home, so nobody goes back
    /// to one they have tried today.
    fn shop_elsewhere(&mut self, rid: ResidentId, here: PlaceId, why: &str) {
        if !self.finance.enabled {
            return;
        }
        let r = self.resident(rid);
        let idx = r.plan_idx as usize;
        let Some(act) = r.plan.get(idx).cloned() else {
            return;
        };
        // Turned away too often today: home, and try again tomorrow (a
        // street of empty corner shops is not walked end to end).
        if act.dest != here || act.purpose != Purpose::Shopping || r.today.missed > SHOP_TRIES {
            return;
        }
        let home = self.households[r.household.index()].home;
        let then = r.plan.get(idx + 1).cloned();
        let after = r.plan.get(idx + 2).cloned();
        let hp = self.graph.node(self.place(home).node).pos;
        let key = |w: &World, p: PlaceId| (w.graph.node(w.place(p).node).pos.dist_mm(hp), p);
        let this = key(self, here);
        let reach = self.walk_reach(self.place(here).node);
        let next = self
            .shops
            .iter()
            .map(|s| (s.place, s.opens, s.closes))
            .filter(|(p, ..)| *p != here && key(self, *p) > this)
            .filter(|(p, ..)| reach[self.place(*p).node.index()] && !self.shut_now(*p))
            .filter_map(|(p, opens, closes)| {
                let est = self.walk_est(here, p);
                let at = self.tick + est;
                let tod = time_of_day(at);
                let open = tod >= opens && tod + 15 * MIN <= closes;
                // What comes next must still be reachable in time; after
                // a walk home, so must what follows it (a child to fetch, an
                // appointment).
                let done = at + 15 * MIN;
                let fits = match &then {
                    None => true,
                    Some(a) if a.purpose == Purpose::Home && a.dest == home => after
                        .as_ref()
                        .is_none_or(|b| b.depart_at >= done + self.walk_est(p, home)),
                    Some(a) => a.depart_at >= done + self.walk_est(p, a.dest),
                };
                (est <= SHOP_ON_WALK && open && fits && self.staffed_at(p, at))
                    .then_some((key(self, p), p))
            })
            .min()
            .map(|(_, p)| p);
        let Some(next) = next else {
            return;
        };
        let note = format!(
            "left {} empty-handed ({why}): trying {}",
            self.place(here).name,
            self.place(next).name
        );
        self.log(format!("{rid} {note}"));
        let tick = self.tick;
        let r = &mut self.residents[rid.index()];
        r.last_note = note;
        r.plan.insert(
            idx + 1,
            Activity {
                depart_at: tick,
                dest: next,
                purpose: Purpose::Shopping,
                carry: act.carry,
            },
        );
    }

    /// Turned away from a full shop with no other shop near: home now, and
    /// back to the same shop in half an hour, if it is still open then and
    /// nothing else planned is in the way. `plan_idx` already points at the
    /// walk home.
    fn shop_later(&mut self, rid: ResidentId, shop: PlaceId) {
        if !self.finance.enabled {
            return;
        }
        let r = self.resident(rid);
        let idx = r.plan_idx as usize;
        let home = self.households[r.household.index()].home;
        let Some(next) = r.plan.get(idx).cloned() else {
            return;
        };
        if next.dest != home || next.purpose != Purpose::Home || r.today.missed > SHOP_TRIES {
            return;
        }
        let Some(s) = self.shops.iter().find(|s| s.place == shop) else {
            return;
        };
        let (opens, closes) = (s.opens, s.closes);
        let (out, back) = (self.walk_est(home, shop), self.walk_est(shop, home));
        let again = self.tick + back + SHOP_AGAIN;
        let arrive = again + out;
        let tod = time_of_day(arrive);
        let same_day = arrive / TICKS_PER_DAY == self.tick / TICKS_PER_DAY;
        if !same_day || tod < opens || tod + 15 * MIN > closes {
            return;
        }
        let done = arrive + 15 * MIN;
        if r.plan
            .get(idx + 1)
            .is_some_and(|a| a.depart_at < done + back)
        {
            return;
        }
        let note = format!("will try {} again", self.place(shop).name);
        self.log(format!("{rid} {note}"));
        let r = &mut self.residents[rid.index()];
        r.last_note = format!("{}; {note}", r.last_note);
        let carry = next.carry;
        r.plan.insert(
            idx + 1,
            Activity {
                depart_at: again,
                dest: shop,
                purpose: Purpose::Shopping,
                carry: carry.clone(),
            },
        );
        r.plan.insert(
            idx + 2,
            Activity {
                depart_at: done,
                dest: home,
                purpose: Purpose::Home,
                carry,
            },
        );
    }
}

/// The furthest a shopper turned away walks on to another shop.
pub const SHOP_ON_WALK: Tick = 30 * MIN;

/// How long a shopper turned away from a full shop waits at home before
/// trying again.
pub const SHOP_AGAIN: Tick = 30 * MIN;

/// Turned away from shops more than this many times today: try tomorrow.
pub const SHOP_TRIES: u32 = 3;

#[cfg(test)]
mod section65_review {
    use super::*;

    /// Review finding 6: a wait from earlier in the day does not excuse a
    /// child still at school after hours; only the grown-up's wait now (or
    /// their walk to fetch them after it) does.
    #[test]
    fn only_the_wait_now_excuses_a_child_kept_at_school() {
        let (mut w, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
        let school = w
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::School)
            .expect("a school")
            .id;
        let child = w
            .residents
            .iter()
            .find(|r| {
                needs_escort(r.age)
                    && w.households[r.household.index()]
                        .members
                        .iter()
                        .any(|m| is_adult(w.resident(*m).age))
            })
            .expect("a young child with a grown-up")
            .id;
        let hh = w.resident(child).household;
        let adult = *w.households[hh.index()]
            .members
            .iter()
            .find(|m| is_adult(w.resident(**m).age))
            .unwrap();
        w.tick = 3 * TICKS_PER_DAY + 19 * 3600;
        let now = w.tick;
        w.residents[child.index()].state = ResState::At(school);
        let a = &mut w.residents[adult.index()];
        a.plan = vec![Activity {
            depart_at: now,
            dest: school,
            purpose: Purpose::Collect,
            carry: vec![],
        }];
        a.plan_idx = 0;
        a.state = ResState::At(a.home);
        // Held up this morning, on the way to work, and since then fine.
        a.exception(
            now - 11 * 3600,
            format!("{}: the way is closed", HELD_UP[1]),
        );
        a.last_note = "at home".into();
        assert!(!w.fetcher_held_up(child, school));
        // Held up now, on the way to fetch them.
        let a = &mut w.residents[adult.index()];
        let note = format!("{}: the way is closed", HELD_UP[1]);
        a.exception(now - 20 * MIN, note.clone());
        a.last_note = note;
        assert!(w.fetcher_held_up(child, school));
    }
}

#[cfg(test)]
mod section72 {
    use super::*;

    /// Found by the stress day (on the unstressed day too): at 3,000
    /// people a parent left work in the towns early to collect their
    /// daughter, the county bus home crawled through the evening rush, and
    /// they stepped off at 18:25 and reached the school at 18:32, two
    /// minutes after late care closed. She was counted as left with no one
    /// (42 children so at 18:30). A school keeps a child for a grown-up on
    /// the way to fetch them, as it does for one held up.
    #[test]
    fn the_school_keeps_a_child_for_a_grown_up_on_the_way() {
        let (mut w, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
        let school = w
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::School)
            .expect("a school")
            .id;
        let child = w
            .residents
            .iter()
            .find(|r| {
                needs_escort(r.age)
                    && w.households[r.household.index()]
                        .members
                        .iter()
                        .any(|m| is_adult(w.resident(*m).age))
            })
            .expect("a young child with a grown-up")
            .id;
        let hh = w.resident(child).household;
        let adults: Vec<ResidentId> = w.households[hh.index()]
            .members
            .iter()
            .copied()
            .filter(|m| is_adult(w.resident(*m).age))
            .collect();
        let day = 3 * TICKS_PER_DAY;
        w.tick = day + LATE_CARE_END + 2 * MIN;
        let now = w.tick;
        w.residents[child.index()].state = ResState::At(school);
        let stop = w
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::BusStop)
            .map(|p| p.id)
            .unwrap_or(school);
        for (i, a) in adults.iter().enumerate() {
            let a = &mut w.residents[a.index()];
            a.exceptions.clear();
            if i > 0 {
                // Anyone else is out of the village, with no plan to fetch.
                a.plan.clear();
                a.plan_idx = 0;
                a.state = ResState::At(a.home);
                continue;
            }
            // Set out from work at 16:55 to be there by the club's end;
            // walking the last bit from the bus now, an hour late.
            a.plan = vec![Activity {
                depart_at: day + 16 * 3600 + 55 * MIN,
                dest: school,
                purpose: Purpose::Collect,
                carry: vec![],
            }];
            a.plan_idx = 0;
            a.state = ResState::Walking(Trip {
                from: stop,
                to: school,
                route: ec_sim_core::Route {
                    nodes: vec![],
                    edges: vec![],
                    length_mm: 0,
                },
                depart: now - 5 * MIN,
                arrive: now + 5 * MIN,
                purpose: Purpose::Collect,
            });
        }
        let alone = |w: &World| {
            w.care_violations()
                .iter()
                .any(|v| v.starts_with(&format!("{child} (")))
        };
        assert!(!alone(&w), "{:?}", w.care_violations());
        // Not one who only sets out after the school has closed.
        if let Some(a) = adults.first() {
            w.residents[a.index()].plan[0].depart_at = day + LATE_CARE_END + MIN;
        }
        assert!(alone(&w), "set out after closing");
        // At 10,000 people: driving home from the towns (to walk over to
        // the school after), stuck in the evening jam since 17:18.
        if let Some(a) = adults.first() {
            let home = w.resident(*a).home;
            let a = &mut w.residents[a.index()];
            a.plan = vec![
                Activity {
                    depart_at: day + 16 * 3600 + 58 * MIN,
                    dest: home,
                    purpose: Purpose::Home,
                    carry: vec![],
                },
                Activity {
                    depart_at: day + 17 * 3600 + 25 * MIN,
                    dest: school,
                    purpose: Purpose::Collect,
                    carry: vec![],
                },
            ];
            a.plan_idx = 0;
            a.state = ResState::Driving(Trip {
                from: stop,
                to: home,
                route: ec_sim_core::Route {
                    nodes: vec![],
                    edges: vec![],
                    length_mm: 0,
                },
                depart: day + 17 * 3600 + 18 * MIN,
                arrive: day + 17 * 3600 + 39 * MIN,
                purpose: Purpose::Home,
            });
        }
        assert!(!alone(&w), "{:?}", w.care_violations());
        // Home at last at 21:00, for the stop before walking over.
        if let Some(a) = adults.first() {
            let a = &mut w.residents[a.index()];
            a.plan_idx = 1;
            a.state = ResState::At(a.home);
        }
        assert!(!alone(&w), "{:?}", w.care_violations());
        // But not on the way home for the evening, with no fetch to come.
        if let Some(a) = adults.first() {
            let a = &mut w.residents[a.index()];
            a.plan_idx = 0;
            a.state = ResState::Walking(Trip {
                from: stop,
                to: a.home,
                route: ec_sim_core::Route {
                    nodes: vec![],
                    edges: vec![],
                    length_mm: 0,
                },
                depart: now - 5 * MIN,
                arrive: now + 5 * MIN,
                purpose: Purpose::Home,
            });
            a.plan[1].purpose = Purpose::Leisure;
        }
        assert!(alone(&w), "going home with no fetch to come");
    }
}

#[cfg(test)]
mod section72_kin {
    use super::*;

    /// Found by the stress day at 10,000 people (on the unstressed day
    /// too): two families had moved in together that night, and after
    /// school one child's grandmother walked both children back to her
    /// flat, as the day planner had asked her to. Her step-grandson was
    /// counted as walking with no responsible adult, since she is kin of
    /// the other child, not his. A relative who takes a household's
    /// children together looks after all of them, as the planner means.
    #[test]
    fn a_relative_walking_the_household_children_looks_after_them_all() {
        let (mut w, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
        let kids: Vec<ResidentId> = w
            .residents
            .iter()
            .filter(|r| needs_escort(r.age))
            .map(|r| r.id)
            .collect();
        let c = kids[0];
        let d = *kids
            .iter()
            .find(|k| w.resident(**k).household != w.resident(c).household)
            .expect("a child of another household");
        // d moves in with c's household.
        let (hc, hd) = (w.resident(c).household, w.resident(d).household);
        w.households[hd.index()].members.retain(|m| *m != d);
        w.households[hc.index()].members.push(d);
        w.residents[d.index()].household = hc;
        // A grown-up of neither household, kin of d only.
        let g = w
            .residents
            .iter()
            .find(|r| {
                is_adult(r.age)
                    && r.household != hc
                    && r.household != hd
                    && r.kin_of(c).is_none()
                    && w.resident(c).kin_of(r.id).is_none()
            })
            .expect("an unrelated grown-up")
            .id;
        w.add_kin(g, d, Rel::Grandparent);
        let school = w
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::School)
            .unwrap()
            .id;
        let to = w.resident(g).home;
        w.tick = 3 * TICKS_PER_DAY + 15 * 3600 + 30 * MIN;
        let now = w.tick;
        for who in [c, d, g] {
            w.residents[who.index()].state = ResState::Walking(Trip {
                from: school,
                to,
                route: ec_sim_core::Route {
                    nodes: vec![],
                    edges: vec![],
                    length_mm: 0,
                },
                depart: now - 5 * MIN,
                arrive: now + 5 * MIN,
                purpose: Purpose::Home,
            });
        }
        let alone = |w: &World, k: ResidentId| {
            w.care_violations()
                .iter()
                .any(|v| v.starts_with(&format!("{k} (")))
        };
        assert!(!alone(&w, d));
        assert!(!alone(&w, c), "{:?}", w.care_violations());
        // Walking on their own with someone else's grandmother: not so.
        w.households[hc.index()].members.retain(|m| *m != d);
        w.residents[d.index()].household = hd;
        assert!(alone(&w, c));
    }
}
