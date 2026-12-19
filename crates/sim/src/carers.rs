//! A real carer for young children whose grown-ups are all in hospital
//! (G4 review recommendation 5; Section 100).
//!
//! Until now, while every adult of a household was in hospital (in an
//! ambulance or the towns' hospital after a collision, or a patient of the
//! ambulance service), "others" looked after its young children: a
//! placeholder in the care rules. Now somebody real does, as in England
//! where a relative is asked first and otherwise the council's children's
//! services find an emergency foster carer (Children Act 1989, s.20; the
//! duty team arranges it the same day):
//!
//! - **A relative in the villages** with room and reach, by the same order
//!   as for bereaved children (grandparents, then aunts and uncles, then
//!   older brothers and sisters), takes the children in for now: they join
//!   the relative's household, and the relative walks over to fetch them.
//!   The children wait where they are, all together (at home, where the
//!   crew brought them); if they are split up (one at school), the stay is
//!   arranged once they are together.
//! - **Otherwise an emergency foster carer** comes from the county's
//!   children's services, walking in from the main road, and stays with
//!   the children at home as one of the household, doing the school run
//!   and the rest. They bring no money and leave with none.
//!
//! The stay ends when one of the children's own grown-ups is home again:
//! the children rejoin their household (the parent fetches them from the
//! relative's), and the foster carer goes back to the towns. If none of
//! their grown-ups comes back (they died in hospital), a relative who took
//! them in keeps them as their guardian; a foster carer stays until the
//! relative who will take them in (from the villages or the region, as for
//! any bereaved child) has come, then leaves.
//!
//! Until the carer arrives the crews' and the hospital's care covers the
//! children as before: the carer is on the way within the hour.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, SimRng, Tick};
use ec_sim_folk::people::{is_adult, needs_escort, Activity, Purpose, ResState, Resident, Trip};

/// One stay: young children of `from` looked after by `carer` while their
/// grown-ups are in hospital.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stay {
    pub kids: Vec<ResidentId>,
    pub from: HouseholdId,
    /// A foster carer from children's services (else a relative).
    pub foster: bool,
    /// The household the children stay in: the relative's, or their own
    /// (with a foster carer).
    pub with: HouseholdId,
    pub carer: ResidentId,
    pub since: Tick,
    pub ended: Option<Tick>,
}
persist_struct!(Stay {
    kids,
    from,
    foster,
    with,
    carer,
    since,
    ended
});

/// Every stay, live and ended (`carers` save chunk, written once there is
/// one).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carers {
    pub stays: Vec<Stay>,
    /// Households whose children are apart while a relative could take
    /// them, since when (a foster carer comes after `APART_WAIT`).
    pub waits: Vec<(HouseholdId, Tick)>,
}
persist_struct!(Carers { stays, waits });

/// How long a relative's offer waits for children who are apart (one at
/// school, one with a crew) before children's services send a carer.
pub const APART_WAIT: Tick = 2 * ec_sim_core::time::TICKS_PER_HOUR;

pub(crate) fn wanted(w: &World) -> bool {
    w.carers != Carers::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.carers);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Carers, DecodeError> {
    Dec::new(s).get()
}

impl World {
    /// Is `h`'s every grown-up in hospital (in care after a collision, or
    /// a patient), with at least one of them there?
    fn all_in_hospital(&self, adults: &[ResidentId]) -> bool {
        !adults.is_empty()
            && adults.iter().all(|a| {
                matches!(
                    self.resident(*a).state,
                    ResState::Care { .. } | ResState::Patient { .. }
                )
            })
    }

    /// `h`'s own grown-ups still living (not a foster carer staying).
    pub(crate) fn own_adults(&self, h: HouseholdId) -> Vec<ResidentId> {
        self.households[h.index()]
            .members
            .iter()
            .copied()
            .filter(|m| {
                let r = self.resident(*m);
                is_adult(r.age) && r.state != ResState::Gone && !self.is_foster_leaving(*m)
            })
            .collect()
    }

    /// A foster carer, staying or on their way back to the towns.
    pub(crate) fn is_foster_leaving(&self, rid: ResidentId) -> bool {
        self.carers.stays.iter().any(|s| s.foster && s.carer == rid)
    }

    /// The live stay for the children of `h`.
    pub fn stay_for(&self, h: HouseholdId) -> Option<&Stay> {
        self.carers
            .stays
            .iter()
            .find(|s| s.from == h && s.ended.is_none())
    }

    /// Look after the young children of `h` if every grown-up of theirs is
    /// in hospital, and end a stay once one is home. Done whenever the
    /// household plans again and at its nightly upkeep. True: a carer was
    /// just found (the household plans again when they have come).
    pub(crate) fn carers_review(&mut self, h: HouseholdId) -> bool {
        self.stay_end_check(h);
        self.stay_start_check(h)
    }

    fn stay_start_check(&mut self, h: HouseholdId) -> bool {
        if self.stay_for(h).is_some() {
            return false;
        }
        let adults = self.own_adults(h);
        if !self.all_in_hospital(&adults) {
            return false;
        }
        let kids: Vec<ResidentId> = self.households[h.index()]
            .members
            .iter()
            .copied()
            .filter(|m| {
                let r = self.resident(*m);
                needs_escort(r.age)
                    && !matches!(
                        r.state,
                        ResState::Gone | ResState::Care { .. } | ResState::Patient { .. }
                    )
            })
            .collect();
        if kids.is_empty() {
            return false;
        }
        // All together somewhere in the villages: a relative can fetch them.
        let together = match self.resident(kids[0]).state {
            ResState::At(p) if !self.is_region(p) => kids
                .iter()
                .all(|k| self.resident(*k).state == ResState::At(p))
                .then_some(p),
            _ => None,
        };
        let now = self.tick;
        match together {
            Some(p) => {
                if let Some((kh, g)) = self.relative_to_take_in(h, &kids) {
                    self.carers.waits.retain(|x| x.0 != h);
                    self.stay_with_relative(h, kh, g, &kids, p);
                    return true;
                }
            }
            // Apart (one at school, one on the way home with a crew): a
            // relative who could take them waits until they are together,
            // for a while; anyone in the towns cannot be fetched.
            None => {
                let in_towns = kids.iter().any(
                    |k| matches!(self.resident(*k).state, ResState::At(p) if self.is_region(p)),
                );
                if !in_towns && self.relative_to_take_in(h, &kids).is_some() {
                    let since = match self.carers.waits.iter().find(|x| x.0 == h) {
                        Some(x) => x.1,
                        None => {
                            self.carers.waits.push((h, now));
                            now
                        }
                    };
                    if now < since + APART_WAIT {
                        return false;
                    }
                }
            }
        }
        let came = self.foster_carer_comes(h, &kids);
        if came {
            self.carers.waits.retain(|x| x.0 != h);
        }
        came
    }

    /// The relative who takes the children of `h` in for now, as for
    /// bereaved children: (their household, who walks over).
    fn relative_to_take_in(
        &self,
        h: HouseholdId,
        kids: &[ResidentId],
    ) -> Option<(HouseholdId, ResidentId)> {
        self.relative_with_room(h, kids)
    }

    fn stay_with_relative(
        &mut self,
        h: HouseholdId,
        kh: HouseholdId,
        guardian: ResidentId,
        kids: &[ResidentId],
        at: PlaceId,
    ) {
        let new_home = self.households[kh.index()].home;
        for k in kids {
            self.households[h.index()].members.retain(|m| m != k);
            self.households[kh.index()].members.push(*k);
            let r = &mut self.residents[k.index()];
            r.household = kh;
            r.home = new_home;
            self.life.bereaved.push((*k, guardian));
        }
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
                carry: kids.to_vec(),
            },
        ];
        let names = self.kid_names(kids);
        if at == new_home && self.resident(guardian).state == ResState::At(new_home) {
            // Already with them (a crew brought them to family).
            self.residents[guardian.index()].last_note =
                format!("looking after {names} while their family are in hospital");
            self.schedule(now, Event::Replan { household: kh });
        } else {
            self.set_plan(guardian, plan);
            self.residents[guardian.index()].last_note = format!(
                "going to fetch {names} to stay with them while their family are in hospital"
            );
        }
        let gname = self.resident(guardian).name.clone();
        for k in kids {
            let r = &mut self.residents[k.index()];
            r.last_note = format!("{gname} is coming to take them to stay");
            r.exception(
                now,
                format!("staying with {gname} while their family are in hospital"),
            );
        }
        self.carers.stays.push(Stay {
            kids: kids.to_vec(),
            from: h,
            foster: false,
            with: kh,
            carer: guardian,
            since: now,
            ended: None,
        });
        self.log(format!(
            "{kh} looks after the children of {h} while they are in hospital"
        ));
    }

    /// No relative can take them: children's services send an emergency
    /// foster carer from the towns to stay with them at home. False when
    /// none can come now (the road from the towns shut, or no way).
    fn foster_carer_comes(&mut self, h: HouseholdId, kids: &[ResidentId]) -> bool {
        let Some(gw) = self.gateway_place() else {
            return false;
        };
        if self.road_shut() {
            return false;
        }
        let home = self.households[h.index()].home;
        let Ok(route) = self.walk_route(self.place(gw).node, self.place(home).node) else {
            return false;
        };
        let rid = ResidentId(self.residents.len() as u32);
        let mut rng = SimRng::stream(self.seed, "foster", rid.0 as u64);
        let given = crate::fixture::GIVEN[rng.below(crate::fixture::GIVEN.len() as u64) as usize];
        let surname =
            crate::fixture::SURNAMES[rng.below(crate::fixture::SURNAMES.len() as u64) as usize];
        let age = 35 + rng.below(25) as u32;
        let dur = ((route.length_mm + crate::folk::WALK_MM_PER_TICK - 1)
            / crate::folk::WALK_MM_PER_TICK) as Tick;
        let now = self.tick;
        let arrive = now + dur;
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
                depart: now,
                arrive,
                purpose: Purpose::Home,
            }),
        );
        r.trip_seq = 1;
        r.plan_day = now / ec_sim_core::time::TICKS_PER_DAY + 1;
        r.traits = crate::settlement::seed_traits(self.seed, rid);
        let names = self.kid_names(kids);
        r.last_note = format!(
            "an emergency foster carer from children's services, coming to look after {names} at {} while their family are in hospital",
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
        for k in kids {
            self.life.bereaved.push((*k, rid));
            let fname = format!("{given} {surname}");
            let x = &mut self.residents[k.index()];
            x.last_note = format!("{fname}, a foster carer, is coming to look after them");
            x.exception(
                now,
                format!("looked after by {fname}, an emergency foster carer, while their family are in hospital"),
            );
        }
        self.carers.stays.push(Stay {
            kids: kids.to_vec(),
            from: h,
            foster: true,
            with: h,
            carer: rid,
            since: now,
            ended: None,
        });
        // The household plans again once the carer is there.
        self.schedule(arrive + 1, Event::Replan { household: h });
        self.log(format!(
            "children's services send a foster carer ({rid}) to the children of {h}"
        ));
        true
    }

    /// End the stay for `h`'s children once one of their own grown-ups is
    /// home; if none is left, a relative keeps them, or a foster carer
    /// hands them on.
    pub(crate) fn stay_end_check(&mut self, h: HouseholdId) {
        let live: Vec<usize> = (0..self.carers.stays.len())
            .filter(|i| {
                let s = &self.carers.stays[*i];
                (s.from == h || s.with == h) && s.ended.is_none()
            })
            .collect();
        for si in live {
            self.stay_end_one(si);
        }
    }

    fn stay_end_one(&mut self, si: usize) {
        let s = self.carers.stays[si].clone();
        let h = s.from;
        // A foster carer can only go back by the main road; children still
        // on the way somewhere are seen to once they are there.
        if s.foster && self.gateway_place().is_none() {
            return;
        }
        if !s.foster {
            let mut at: Vec<PlaceId> = s
                .kids
                .iter()
                .filter_map(|k| match self.resident(*k).state {
                    ResState::Gone => None,
                    ResState::At(p) => Some(p),
                    _ => Some(PlaceId(u32::MAX)),
                })
                .collect();
            at.sort();
            at.dedup();
            if at.len() > 1 || at.first() == Some(&PlaceId(u32::MAX)) {
                return; // apart, or on the way: once they are together
            }
        }
        let home = self.households[h.index()].home;
        let adults = self.own_adults(h);
        let back = adults
            .iter()
            .copied()
            .find(|a| self.resident(*a).state == ResState::At(home));
        let now = self.tick;
        if let Some(parent) = back {
            self.carers.stays[si].ended = Some(now);
            let pname = self.resident(parent).name.clone();
            if s.foster {
                self.foster_goes(s.carer, &format!("{pname} is home again"));
                for k in &s.kids {
                    self.residents[k.index()].last_note = format!("{pname} is home again");
                }
                self.schedule(now, Event::Replan { household: h });
            } else {
                self.children_go_home(&s, parent);
            }
            return;
        }
        if !adults.is_empty() {
            return; // still in hospital, or on the way home
        }
        // None of their grown-ups is coming back.
        if s.foster {
            // A relative is found as for any bereaved children (the foster
            // carer counted out); the foster carer goes only once one is
            // coming, and stays while none can yet (the road shut).
            if !self.life.leaving.contains(&s.carer) {
                self.life.leaving.push(s.carer);
            }
            self.care_for_children(s.from);
            let coming = s.kids.iter().all(|k| {
                self.resident(*k).state == ResState::Gone
                    || self
                        .life
                        .bereaved
                        .iter()
                        .any(|(c, g)| c == k && *g != s.carer)
            });
            if !coming {
                self.life.leaving.retain(|x| *x != s.carer);
                return;
            }
            self.carers.stays[si].ended = Some(now);
            self.foster_goes(s.carer, "a relative is taking the children in");
        } else {
            self.carers.stays[si].ended = Some(now);
            // The grown-up looking after them now (the one who first took
            // them in may have died or gone since).
            let carer = self.households[s.with.index()]
                .members
                .iter()
                .copied()
                .find(|m| {
                    let r = self.resident(*m);
                    is_adult(r.age) && r.state != ResState::Gone
                });
            let Some(carer) = carer else {
                return;
            };
            self.carers.stays[si].carer = carer;
            for k in &s.kids {
                if self.resident(*k).kin_of(carer).is_none() {
                    self.add_kin(carer, *k, Rel::Guardian);
                }
            }
            let gname = self.resident(carer).name.clone();
            for k in &s.kids {
                self.residents[k.index()].last_note = format!("living with {gname} now");
            }
        }
    }

    /// A relative's stay ends: the children rejoin their own household and
    /// `parent` fetches them home (or plans to, if they are apart).
    pub(crate) fn children_go_home(&mut self, s: &Stay, parent: ResidentId) {
        let home = self.households[s.from.index()].home;
        let kids: Vec<ResidentId> = s
            .kids
            .iter()
            .copied()
            .filter(|k| self.resident(*k).state != ResState::Gone)
            .collect();
        for k in &kids {
            let now_in = self.resident(*k).household;
            self.households[now_in.index()].members.retain(|m| m != k);
            if now_in != s.with {
                self.schedule(self.tick, Event::Replan { household: now_in });
            }
            self.households[s.from.index()].members.push(*k);
            let r = &mut self.residents[k.index()];
            r.household = s.from;
            r.home = home;
        }
        let now = self.tick;
        let together = kids.first().and_then(|k| match self.resident(*k).state {
            ResState::At(p) if !self.is_region(p) => kids
                .iter()
                .all(|x| self.resident(*x).state == ResState::At(p))
                .then_some(p),
            _ => None,
        });
        let pname = self.resident(parent).name.clone();
        match together {
            Some(p) if p != home => {
                for k in &kids {
                    self.life.bereaved.push((*k, parent));
                    self.residents[k.index()].last_note =
                        format!("{pname} is coming to take them home");
                }
                self.set_plan(
                    parent,
                    vec![
                        Activity {
                            depart_at: now,
                            dest: p,
                            purpose: Purpose::Collect,
                            carry: vec![],
                        },
                        Activity {
                            depart_at: now,
                            dest: home,
                            purpose: Purpose::Home,
                            carry: kids.clone(),
                        },
                    ],
                );
                self.residents[parent.index()].last_note =
                    format!("going to fetch {} home", self.kid_names(&kids));
            }
            _ => {
                self.schedule(now, Event::Replan { household: s.from });
            }
        }
        self.schedule(now, Event::Replan { household: s.with });
        self.log(format!("the children of {} go home", s.from));
    }

    /// A foster carer's stay is over: they go back to the towns.
    fn foster_goes(&mut self, rid: ResidentId, why: &str) {
        let Some(gw) = self.gateway_place() else {
            return;
        };
        if !self.life.leaving.contains(&rid) {
            self.life.leaving.push(rid);
        }
        let now = self.tick;
        self.residents[rid.index()].last_note = format!("going back to the towns: {why}");
        self.set_plan(
            rid,
            vec![Activity {
                depart_at: now,
                dest: gw,
                purpose: Purpose::Leaving,
                carry: vec![],
            }],
        );
    }

    fn kid_names(&self, kids: &[ResidentId]) -> String {
        let n: Vec<String> = kids
            .iter()
            .map(|k| self.resident(*k).name.clone())
            .collect();
        n.join(" and ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emergency::Hurt;
    use crate::t31g2::{self, Act, Plan, Split};
    use ec_sim_core::time::TICKS_PER_HOUR;
    use ec_sim_logistics::contact::Actor;

    /// Both parents seriously hurt and taken to hospital, their child
    /// slightly hurt and brought home: 8 hours watched, then on hour by
    /// hour until a parent is home and the child with them.
    fn both_parents_in_hospital(kin: bool) -> (World, Vec<ResidentId>, Vec<String>) {
        let mut g = t31g2::build(t31g2::SEED);
        if kin {
            // A grandmother along the street.
            let child = g.family[2];
            let gran =
                g.f.w
                    .households
                    .iter()
                    .find(|h| {
                        h.id != g.f.w.resident(child).household
                            && h.members.len() == 1
                            && h.members[0] != g.oncoming
                            && h.members[0] != g.hit.1
                            && h.members[0] != g.f.driver
                            && is_adult(g.f.w.resident(h.members[0]).age)
                    })
                    .map(|h| h.members[0])
                    .expect("someone living alone");
            g.f.w.add_kin(gran, child, Rel::Grandparent);
        }
        let fam: Vec<Actor> = g.family.iter().map(|r| Actor::Resident(*r)).collect();
        let plan = Plan {
            name: "both parents serious, child minor",
            what: "",
            harm: true,
            scripted: vec![Hurt::Serious, Hurt::Serious, Hurt::Minor],
            acts: vec![(g.family_t, Act::StepOut(fam))],
            peek: None,
            end: g.family_t + 8 * 3600,
        };
        let run = t31g2::play(&g, &plan, &Split::Seconds);
        let mut w = run.w;
        let mut bad = run.violations.clone();
        let end = w.tick + 12 * ec_sim_core::time::TICKS_PER_DAY;
        let home = w.resident(g.family[0]).home;
        while w.tick < end && bad.is_empty() {
            let t = w.tick;
            w.run_until(t + TICKS_PER_HOUR);
            bad = w.check_invariants();
            let back = g.family[..2]
                .iter()
                .any(|a| w.resident(*a).state == ResState::At(home));
            if back && w.carers.stays.iter().all(|s| s.ended.is_some()) && w.tick > t + 1 {
                // A few hours more with the family together again.
                let t = w.tick;
                w.run_until(t + 6 * TICKS_PER_HOUR);
                bad = w.check_invariants();
                break;
            }
        }
        (w, g.family.clone(), bad)
    }

    #[test]
    fn a_foster_carer_comes_when_no_relative_can() {
        let (w, fam, bad) = both_parents_in_hospital(false);
        assert!(bad.is_empty(), "{bad:?}");
        let s = w.carers.stays.first().expect("a stay");
        assert!(s.foster, "{s:?}");
        assert_eq!(s.kids, vec![fam[2]]);
        let carer = w.resident(s.carer);
        assert!(
            carer.last_note.contains("going back to the towns") || carer.state == ResState::Gone,
            "{}",
            carer.last_note
        );
        assert!(s.ended.is_some(), "a parent came home");
        assert_eq!(w.resident(fam[2]).household, w.resident(fam[0]).household);
    }

    #[test]
    fn a_grandparent_along_the_street_takes_the_child_in() {
        let (w, fam, bad) = both_parents_in_hospital(true);
        assert!(bad.is_empty(), "{bad:?}");
        let s = w.carers.stays.first().expect("a stay");
        assert!(!s.foster, "{s:?}");
        assert!(s.ended.is_some(), "a parent came home");
        // Home again, in their own household.
        let child = w.resident(fam[2]);
        assert_eq!(child.household, w.resident(fam[0]).household);
        assert_eq!(child.home, w.resident(fam[0]).home);
    }

    /// Review: a foster carer on their way back to the towns is not one of
    /// the household's own grown-ups.
    #[test]
    fn a_leaving_foster_carer_is_not_one_of_the_family() {
        let (mut w, fam, _) = both_parents_in_hospital(false);
        let s = w.carers.stays[0].clone();
        let h = w.resident(fam[0]).household;
        // Just set off back, still a member until they reach the main road.
        assert!(s.ended.is_some());
        let home = w.households[h.index()].home;
        w.residents[s.carer.index()].state = ResState::At(home);
        if !w.households[h.index()].members.contains(&s.carer) {
            w.households[h.index()].members.push(s.carer);
        }
        assert!(!w.own_adults(h).contains(&s.carer));
    }

    /// Review: children home again leave whichever household they were in
    /// (a relative's who was not the one who first took them).
    #[test]
    fn children_go_home_from_whichever_household_they_are_in() {
        let (mut w, fam, _) = both_parents_in_hospital(true);
        let child = fam[2];
        let h = w.resident(fam[0]).household;
        let mut s = w.carers.stays[0].clone();
        // As if the child had been moved on to a third household.
        let third = w
            .households
            .iter()
            .find(|x| x.id != h && x.id != s.with && !x.members.is_empty())
            .unwrap()
            .id;
        w.households[h.index()].members.retain(|m| *m != child);
        w.households[third.index()].members.push(child);
        w.residents[child.index()].household = third;
        s.ended = None;
        w.children_go_home(&s, fam[0]);
        let n = w
            .households
            .iter()
            .filter(|x| x.members.contains(&child))
            .count();
        assert_eq!(n, 1, "in one household");
        assert_eq!(w.resident(child).household, h);
    }

    /// Review: a second stay on a household (the relative's own grown-ups
    /// in hospital later) is ended on its own.
    #[test]
    fn each_stay_naming_a_household_is_reviewed() {
        let (mut w, fam, _) = both_parents_in_hospital(true);
        let h = w.resident(fam[0]).household;
        let first = w.carers.stays[0].clone();
        // The first stay live again; a second one for the relative's
        // household, whose grown-up is home.
        w.carers.stays[0].ended = None;
        let kh = first.with;
        w.carers.stays.push(Stay {
            kids: vec![],
            from: kh,
            foster: false,
            with: h,
            carer: fam[0],
            since: w.tick,
            ended: None,
        });
        // Both parents in hospital again (the first stay stays live).
        for a in &fam[..2] {
            w.residents[a.index()].state = ResState::Patient { call: 0 };
        }
        w.stay_end_check(kh);
        assert!(w.carers.stays[1].ended.is_some(), "{:?}", w.carers.stays);
        assert!(w.carers.stays[0].ended.is_none());
    }

    /// Second review: when the children's grown-ups do not come back and
    /// no relative can come yet (the county road shut), the foster carer
    /// stays with them.
    #[test]
    fn a_foster_carer_stays_until_a_relative_can_come() {
        let (mut w, fam, _) = both_parents_in_hospital(false);
        let h = w.resident(fam[0]).household;
        let carer = w.carers.stays[0].carer;
        // Back to mid-stay: the carer at home with the child.
        let home = w.households[h.index()].home;
        w.carers.stays[0].ended = None;
        w.life.leaving.retain(|x| *x != carer);
        w.residents[carer.index()].state = ResState::At(home);
        w.residents[fam[2].index()].state = ResState::At(home);
        w.residents[fam[2].index()].household = h;
        if !w.households[h.index()].members.contains(&carer) {
            w.households[h.index()].members.push(carer);
        }
        if !w.households[h.index()].members.contains(&fam[2]) {
            w.households[h.index()].members.push(fam[2]);
        }
        w.submit(crate::world::Command::SetGateways { on: true })
            .expect("gateways");
        w.submit(crate::world::Command::ShutCountyRoad { hours: 6 })
            .expect("shut");
        // Neither parent comes back.
        for a in &fam[..2] {
            w.residents[a.index()].state = ResState::Gone;
        }
        w.stay_end_check(h);
        assert!(w.carers.stays[0].ended.is_none(), "{:?}", w.carers.stays);
        assert!(!w.life.leaving.contains(&carer), "the carer stays");
    }

    #[test]
    fn a_stay_is_saved_and_loaded() {
        let (w, _, _) = both_parents_in_hospital(false);
        let back = World::load_string(&w.save_string()).expect("load");
        assert_eq!(back.carers, w.carers);
    }
}
