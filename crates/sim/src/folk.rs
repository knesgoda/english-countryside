//! Residents: daily plans, real walking trips over the graph, and purchases.
//! No resident ever jumps to a destination: every arrival is the end of a
//! routed trip that started where they were.

use crate::geo::{Mode, RouteFail};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, SimRng, Tick};

/// Walking speed: 1.3 m/s.
pub const WALK_MM_PER_TICK: i64 = 1_300;

/// Where residents can go, by kind, with positions for "nearest" choices.
pub struct Amenities {
    pub shops: Vec<(PlaceId, PosMm)>,
    pub pubs: Vec<(PlaceId, PosMm)>,
    pub schools: Vec<(PlaceId, PosMm)>,
    pub churches: Vec<(PlaceId, PosMm)>,
}

/// Nearest place in a straight line; ties go to the lower ID.
fn nearest(list: &[(PlaceId, PosMm)], from: PosMm) -> Option<PlaceId> {
    list.iter()
        .min_by_key(|(id, p)| (p.dist_mm(from), *id))
        .map(|(id, _)| *id)
}

impl World {
    pub(crate) fn plan_day(&mut self, day: u64) {
        let day_start = (day - 1) * TICKS_PER_DAY;
        self.schedule(day_start + TICKS_PER_DAY, Event::PlanDay { day: day + 1 });
        let am = self.amenities();
        for i in 0..self.residents.len() {
            self.plan_resident(i, day, 0, &am);
        }
    }

    pub(crate) fn amenities(&self) -> Amenities {
        let of = |k: PlaceKind| -> Vec<(PlaceId, PosMm)> {
            self.places
                .iter()
                .filter(|p| p.kind == k)
                .map(|p| (p.id, self.graph.node(p.node).pos))
                .collect()
        };
        Amenities {
            shops: self
                .shops
                .iter()
                .map(|s| (s.place, self.graph.node(self.place(s.place).node).pos))
                .collect(),
            pubs: of(PlaceKind::Pub),
            schools: of(PlaceKind::School),
            churches: of(PlaceKind::Church),
        }
    }

    /// Plan one resident's day. Activities due before `not_before` are dropped
    /// (used for people who arrive part way through a day).
    pub(crate) fn plan_resident(&mut self, i: usize, day: u64, not_before: Tick, am: &Amenities) {
        let day_start = (day - 1) * TICKS_PER_DAY;
        let home_pos = self.graph.node(self.place(self.residents[i].home).node).pos;
        let shop_place = nearest(&am.shops, home_pos);
        let pub_place = nearest(&am.pubs, home_pos);
        let school = nearest(&am.schools, home_pos);
        let church = nearest(&am.churches, home_pos);
        {
            let r = &self.residents[i];
            let mut rng = SimRng::stream(self.seed, "plan", ((r.id.0 as u64) << 20) | day);
            let home = r.home;
            let mut plan: Vec<Activity> = Vec::new();
            let mut go = |t: Tick, dest: PlaceId, purpose: Purpose| {
                plan.push(Activity {
                    depart_at: day_start + t,
                    dest,
                    purpose,
                })
            };
            let min = |h: u64, m: u64| h * TICKS_PER_HOUR + m * TICKS_PER_MINUTE;
            if let Some(j) = r.job {
                let job = &self.jobs[j.index()];
                let jitter = rng.below(10) * TICKS_PER_MINUTE;
                go(
                    job.start_tod.saturating_sub(15 * TICKS_PER_MINUTE) + jitter,
                    job.place,
                    Purpose::Work,
                );
                let after = job.end_tod;
                if after < min(17, 45) && rng.chance(45) {
                    if let Some(sp) = shop_place {
                        go(after, sp, Purpose::Shopping);
                    }
                }
                go(after, home, Purpose::Home);
                if after < min(19, 0) && rng.chance(20) {
                    if let Some(p) = pub_place {
                        go(
                            min(19, 0) + rng.below(40) * TICKS_PER_MINUTE,
                            p,
                            Purpose::Leisure,
                        );
                        go(
                            min(21, 30) + rng.below(50) * TICKS_PER_MINUTE,
                            home,
                            Purpose::Home,
                        );
                    }
                }
            } else if (5..=16).contains(&r.age) {
                if let Some(s) = school {
                    go(
                        min(8, 20) + rng.below(15) * TICKS_PER_MINUTE,
                        s,
                        Purpose::School,
                    );
                    go(
                        min(15, 15) + rng.below(15) * TICKS_PER_MINUTE,
                        home,
                        Purpose::Home,
                    );
                }
            } else if r.age > 16 {
                if rng.chance(70) {
                    let t = min(8, 0) + rng.below(9 * 60) * TICKS_PER_MINUTE;
                    if let Some(sp) = shop_place {
                        go(t, sp, Purpose::Shopping);
                        go(t + 25 * TICKS_PER_MINUTE, home, Purpose::Home);
                    }
                }
                if rng.chance(20) {
                    if let Some(c) = church {
                        go(
                            min(18, 0) + rng.below(30) * TICKS_PER_MINUTE,
                            c,
                            Purpose::Leisure,
                        );
                        go(min(19, 0), home, Purpose::Home);
                    }
                } else if rng.chance(20) {
                    if let Some(p) = pub_place {
                        go(min(19, 30), p, Purpose::Leisure);
                        go(min(21, 45), home, Purpose::Home);
                    }
                }
            }
            plan.retain(|a| a.depart_at >= not_before);
            // Drop consecutive duplicates (e.g. home -> home).
            plan.dedup_by(|b, a| a.dest == b.dest);
            let r = &mut self.residents[i];
            r.plan = plan;
            r.plan_day = day;
            r.plan_idx = 0;
            if let Some(a) = r.plan.first() {
                let (rid, t) = (r.id, a.depart_at);
                self.schedule(
                    t,
                    Event::Depart {
                        resident: rid,
                        day,
                        idx: 0,
                    },
                );
            }
        }
    }

    pub(crate) fn on_depart(&mut self, rid: ResidentId, day: u64, idx: u32) {
        let r = &self.residents[rid.index()];
        if r.plan_day != day || r.plan_idx != idx || idx as usize >= r.plan.len() {
            return; // superseded
        }
        let here = match &r.state {
            ResState::At(p) => *p,
            ResState::Walking(_) => return, // arrival will schedule the next leg
            ResState::WithCart { .. } => {
                // Busy with a delivery; try again shortly.
                let t = self.tick + 5 * TICKS_PER_MINUTE;
                self.schedule(
                    t,
                    Event::Depart {
                        resident: rid,
                        day,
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
        let from = self.places[here.index()].node;
        let to = self.places[act.dest.index()].node;
        match self.graph.route(from, to, Mode::Walk) {
            Ok(route) => {
                let dur = (route.length_mm + WALK_MM_PER_TICK - 1) / WALK_MM_PER_TICK;
                let trip = Trip {
                    from: here,
                    to: act.dest,
                    route,
                    depart: self.tick,
                    arrive: self.tick + dur as Tick,
                    purpose: act.purpose,
                };
                let arrive = trip.arrive;
                let r = &mut self.residents[rid.index()];
                r.trip_seq += 1;
                let seq = r.trip_seq;
                r.state = ResState::Walking(trip);
                r.last_note = format!(
                    "{} to {}",
                    act.purpose.label(),
                    self.places[act.dest.index()].name
                );
                self.schedule(arrive, Event::Arrive { resident: rid, seq });
            }
            Err(f) => {
                let why = match f {
                    RouteFail::Closed { .. } => "the way is closed",
                    RouteFail::NoConnection => "there is no walking route",
                };
                let note = format!(
                    "could not go to {}: {why}",
                    self.places[act.dest.index()].name
                );
                self.log(format!("{rid} {note}"));
                let r = &mut self.residents[rid.index()];
                r.last_note = note;
                r.plan_idx += 1;
                self.schedule_next(rid);
            }
        }
    }

    fn schedule_next(&mut self, rid: ResidentId) {
        let r = &self.residents[rid.index()];
        if let Some(a) = r.plan.get(r.plan_idx as usize) {
            let (t, day, idx) = (
                a.depart_at.max(self.tick + 10 * TICKS_PER_MINUTE),
                r.plan_day,
                r.plan_idx,
            );
            self.schedule(
                t,
                Event::Depart {
                    resident: rid,
                    day,
                    idx,
                },
            );
        }
    }

    pub(crate) fn on_arrive(&mut self, rid: ResidentId, seq: u64) {
        let r = &self.residents[rid.index()];
        let trip = match &r.state {
            ResState::Walking(t) if r.trip_seq == seq => t.clone(),
            _ => return,
        };
        debug_assert_eq!(
            *trip.route.nodes.last().unwrap(),
            self.places[trip.to.index()].node
        );
        self.residents[rid.index()].state = ResState::At(trip.to);
        if trip.purpose == Purpose::Shopping {
            self.purchase(rid, trip.to, seq);
        }
        if self.residents[rid.index()].plan_day == 0 {
            // Just moved in: plan the rest of today.
            let day = self.tick / TICKS_PER_DAY + 1;
            let now = self.tick;
            let am = self.amenities();
            self.plan_resident(rid.index(), day, now + 10 * TICKS_PER_MINUTE, &am);
            return;
        }
        self.residents[rid.index()].plan_idx += 1;
        self.schedule_next(rid);
    }

    fn purchase(&mut self, rid: ResidentId, place: PlaceId, seq: u64) {
        let Some(si) = self.shops.iter().position(|s| s.place == place) else {
            return;
        };
        let sid = self.shops[si].id;
        let hid = self.residents[rid.index()].household;
        let mut rng = SimRng::stream(self.seed, "buy", ((rid.0 as u64) << 32) | seq);
        let want = 1 + rng.below(3) as i64;
        let tod = time_of_day(self.tick);
        let shop = &self.shops[si];
        let fail = if tod < shop.opens || tod >= shop.closes {
            Some("shop closed".to_string())
        } else if shop.shelf_units == 0 {
            Some("shelf empty".to_string())
        } else {
            None
        };
        if let Some(reason) = fail {
            let s = &mut self.shops[si];
            s.unmet_visits += 1;
            s.last_unmet = Some((self.tick, reason.clone()));
            let note = format!("left {} empty-handed: {reason}", s.name);
            self.log(format!("{rid} {note}"));
            self.residents[rid.index()].last_note = note;
            return;
        }
        let qty = want.min(shop.shelf_units);
        let price = qty * shop.price_p;
        if self.households[hid.index()].cash_p < price {
            let s = &mut self.shops[si];
            s.unmet_visits += 1;
            s.last_unmet = Some((self.tick, "could not afford".into()));
            return;
        }
        self.shops[si].shelf_units -= qty;
        self.shops[si].till_p += price;
        self.shops[si].sales_units += qty as u64;
        self.households[hid.index()].cash_p -= price;
        self.households[hid.index()].pantry_units += qty;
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
        let note = format!("bought {qty} at {}", self.shops[si].name);
        self.log(format!("{rid} {note}"));
        self.residents[rid.index()].last_note = note;
    }
}
