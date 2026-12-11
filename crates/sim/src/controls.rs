//! Drivers who do not stop for traffic controls, and the evidence it leaves
//! (SYS-27 COL-04 with SYS-02/10; T-31 G2 part 4).
//!
//! Everyone obeys the lights, the zebras and people crossing unless a
//! fixture hook says otherwise ([`World::ignore_controls`], like
//! `stop_looking` in Section 15). A driver ignoring them goes on at the stop
//! line through:
//!
//! - a **red light** (red, or red and amber; amber is "stop if you can", and
//!   going on is not recorded);
//! - **pedestrian crossing lights** showing red to traffic;
//! - someone on, or stepping onto, a **zebra**;
//! - someone **crossing** an unmarked crossing of a road it uses (rule H2:
//!   turning traffic gives way to people crossing; nobody drives into
//!   someone already in the road).
//!
//! They still wait for vehicles inside the junction and give way to
//! priority traffic (vehicles do not collide with each other in this
//! version), and still stop at a Stop line.
//!
//! **Each time a control is broken it is recorded** ([`Breach`]): the
//! vehicle, the junction and approach, what it went through, when, and who
//! was on or stepping onto that crossing. An impact within [`LINK_WINDOW`]
//! with one of those people (or a dog with them) **follows from it**: the
//! police find the driver at fault on that evidence alone (red light,
//! zebra, crossing), whatever the speed or gap. The driver stops ignoring
//! the controls after any collision.
//!
//! Records (`controls` save chunk, written only once a driver ignores the
//! controls): who is ignoring them, every breach, and which impacts
//! followed from which breach.

use crate::geo::{CrossingKind, Turn};
use crate::model::*;
use crate::police::Finding;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

/// An impact this soon after a vehicle went on against a control, with
/// someone on or stepping onto that crossing then, followed from it.
pub const LINK_WINDOW: Tick = 20;

/// What a driver went through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Broke {
    RedLight,
    PedLights,
    Zebra,
    Crossing,
}
persist_unit_enum!(Broke {
    RedLight = 0,
    PedLights = 1,
    Zebra = 2,
    Crossing = 3
});

impl Broke {
    pub fn label(self) -> &'static str {
        match self {
            Broke::RedLight => "went through a red light",
            Broke::PedLights => "went through the pedestrian crossing lights on red",
            Broke::Zebra => "did not stop for someone at the zebra",
            Broke::Crossing => "did not give way to someone crossing",
        }
    }

    /// What the police find when an impact followed from it.
    pub fn finding(self) -> Finding {
        match self {
            Broke::RedLight | Broke::PedLights => Finding::RedLight,
            Broke::Zebra => Finding::Zebra,
            Broke::Crossing => Finding::Crossing,
        }
    }
}

/// One time a vehicle went on against a control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach {
    pub vehicle: MoverId,
    pub junction: JunctionId,
    pub approach: ApproachId,
    pub broke: Broke,
    pub at: Tick,
    /// People (and dogs with them) on that crossing or stepping onto it.
    pub people: Vec<Actor>,
    /// Where, in words ("at JCT-0000 from Mill Lane").
    pub place: String,
}
persist_struct!(Breach {
    vehicle,
    junction,
    approach,
    broke,
    at,
    people,
    place
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    /// Cars whose drivers ignore the controls (fixture hook), sorted.
    pub ignoring: Vec<VehicleId>,
    pub breaches: Vec<Breach>,
    /// Impacts that followed from a breach (incident, breach index).
    pub linked: Vec<(IncidentId, u32)>,
}
persist_struct!(Controls {
    ignoring,
    breaches,
    linked
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.controls);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Controls, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.controls != Controls::default()
}

impl World {
    // ------------------------------------------------------- fixture hook

    /// Test and fixture hook: the driver of car `v` does not stop for red
    /// lights, pedestrian crossing lights, zebras or people crossing, until
    /// a collision.
    #[doc(hidden)]
    pub fn ignore_controls(&mut self, v: VehicleId) {
        if let Err(i) = self.controls.ignoring.binary_search(&v) {
            self.controls.ignoring.insert(i, v);
        }
    }

    pub(crate) fn ignores_controls(&self, id: MoverId) -> bool {
        match id {
            MoverId::Car(v) => {
                !self.controls.ignoring.is_empty()
                    && self.controls.ignoring.binary_search(&v).is_ok()
            }
            _ => false,
        }
    }

    // ------------------------------------------------------- at the line

    /// What would have stopped a vehicle at the line of `c` now (lights,
    /// crossing lights, people on foot), with who was on or stepping onto
    /// the crossings it uses.
    pub(crate) fn control_stop(&self, c: &Control) -> Option<(Broke, Vec<Actor>)> {
        let people = self.people_on_legs(c);
        if matches!(
            self.aspect(c.junction, c.approach),
            Some(Aspect::Red | Aspect::RedAmber)
        ) {
            return Some((Broke::RedLight, people));
        }
        let (_, why, xing) = self.walkers_block(c)?;
        if why.starts_with("stopped at the pedestrian crossing lights") {
            return Some((Broke::PedLights, people));
        }
        let zebra = xing
            .and_then(|x| self.junctions.crossings.get(x.index()))
            .is_some_and(|x| x.kind == CrossingKind::Zebra);
        Some((if zebra { Broke::Zebra } else { Broke::Crossing }, people))
    }

    /// Everyone on foot a vehicle at the line of `c` would have stopped
    /// for, with dogs with them: on a crossing of a leg it uses, about to
    /// step onto one, or waiting at the kerb of one where they have
    /// priority (a zebra; an unmarked crossing of a road a turning vehicle
    /// goes into or out of, rule H2, away from traffic lights). The same
    /// people `walkers_block` stops for.
    fn people_on_legs(&self, c: &Control) -> Vec<Actor> {
        if !self.walkers.tracking {
            return vec![];
        }
        let now = self.tick;
        let j = c.junction;
        let mv = &self.junctions.movements[c.movement.index()];
        let legs = [mv.from, mv.to];
        let lit = self.traffic.lights(j).is_some();
        let turning = mv.turn != Turn::Straight;
        let priority = |a: &ApproachId| match self
            .junctions
            .crossing_on(*a)
            .map_or(CrossingKind::Unmarked, |x| x.kind)
        {
            CrossingKind::Zebra => true,
            CrossingKind::Unmarked => !lit && turning,
            CrossingKind::Signal => false,
        };
        let mut out: Vec<Actor> = Vec::new();
        for who in self.walkers.at(j) {
            let Some(w) = self.walkers.walker(*who) else {
                continue;
            };
            let on = w.kerbs.iter().enumerate().any(|(ki, k)| {
                if k.junction != Some(j) || !legs.iter().any(|a| k.legs.contains(a)) {
                    return false;
                }
                if w.on_crossing(ki, now) {
                    return true;
                }
                if w.next as usize != ki {
                    return false;
                }
                if w.held {
                    // Waiting at the kerb: owed priority there?
                    w.down_mm.is_none() && legs.iter().any(|a| k.legs.contains(a) && priority(a))
                } else {
                    w.time_to(k.kerb_mm) <= now + crate::crossings::STEP_SEE
                }
            });
            if on {
                out.push(Actor::Resident(*who));
                if let Some(d) = self.dog_with(*who) {
                    out.push(Actor::Dog(d));
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Vehicle `id`, ignoring the controls, goes on at `c` now: record what
    /// it went through, if anything.
    pub(crate) fn note_breach(&mut self, id: MoverId, c: &Control) {
        let Some((broke, people)) = self.control_stop(c) else {
            return;
        };
        let road = self.approach_label(c.approach);
        let place = format!("at {} from {road}", c.junction);
        let who = match id {
            MoverId::Car(v) => match self.transport.vehicles[v.index()].state {
                VehicleState::Driven(d) => self.resident(d).name.clone(),
                _ => self.mover_name(id),
            },
            _ => self.mover_name(id),
        };
        let n = people.len();
        let line = format!(
            "{who} {} {place}{}",
            broke.label(),
            match n {
                0 => String::new(),
                1 => " (1 person on foot there)".into(),
                _ => format!(" ({n} on foot there)"),
            }
        );
        self.log(line);
        self.controls.breaches.push(Breach {
            vehicle: id,
            junction: c.junction,
            approach: c.approach,
            broke,
            at: self.tick,
            people,
            place,
        });
    }

    // ------------------------------------------------------- impacts

    /// A new impact `inc`: did it follow from a breach? The driver stops
    /// ignoring the controls either way.
    pub(crate) fn controls_impact(&mut self, inc: IncidentId) {
        if self.controls.breaches.is_empty() && self.controls.ignoring.is_empty() {
            return;
        }
        let i = &self.contact.incidents[inc.index()];
        let (vehicle, actor, at) = (i.vehicle, i.actor, i.at);
        if let Some(k) = self.controls.breaches.iter().rposition(|b| {
            b.vehicle == vehicle
                && b.at <= at
                && at <= b.at + LINK_WINDOW
                && b.people.binary_search(&actor).is_ok()
        }) {
            self.controls.linked.push((inc, k as u32));
        }
        if let MoverId::Car(v) = vehicle {
            self.controls.ignoring.retain(|x| *x != v);
        }
    }

    /// The breach impact `inc` followed from, if any.
    pub fn breach_of(&self, inc: IncidentId) -> Option<&Breach> {
        self.controls
            .linked
            .iter()
            .find(|(i, _)| *i == inc)
            .map(|(_, k)| &self.controls.breaches[*k as usize])
    }

    /// Did `x`, inside junction `j`, go in on a recorded breach?
    pub(crate) fn inside_on_breach(&self, x: &Inside, j: JunctionId) -> bool {
        let turn = self.junctions.movements[x.movement.index()].turn;
        self.controls.breaches.iter().rev().any(|b| {
            b.vehicle == x.who
                && b.junction == j
                && b.at + crate::traffic::cross_ticks(turn) == x.until
        })
    }

    // ------------------------------------------------------- reports

    /// "Controls ignored: 2 red lights, 1 zebra; 1 collision followed" when
    /// any were.
    pub fn controls_line(&self) -> Option<String> {
        let b = &self.controls.breaches;
        if b.is_empty() {
            return None;
        }
        let count = |k: &[Broke]| b.iter().filter(|x| k.contains(&x.broke)).count();
        let parts: Vec<String> = [
            (count(&[Broke::RedLight]), "red light", "red lights"),
            (
                count(&[Broke::PedLights]),
                "crossing on red",
                "crossings on red",
            ),
            (count(&[Broke::Zebra]), "zebra", "zebras"),
            (
                count(&[Broke::Crossing]),
                "person crossing",
                "people crossing",
            ),
        ]
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| format!("{n} {}", if *n == 1 { one } else { many }))
        .collect();
        let n = self.controls.linked.len();
        Some(format!(
            "Drivers ignored the controls: {}; {n} collision{} followed",
            parts.join(", "),
            if n == 1 { "" } else { "s" }
        ))
    }

    pub fn controls_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let c = &self.controls;
        if c.ignoring.windows(2).any(|p| p[0] >= p[1]) {
            v.push("drivers ignoring the controls are not in order".into());
        }
        for (i, b) in c.breaches.iter().enumerate() {
            if b.people.windows(2).any(|p| p[0] >= p[1]) {
                v.push(format!("breach {i}: people not in order"));
            }
            if i > 0 && c.breaches[i - 1].at > b.at {
                v.push(format!("breach {i} is out of time order"));
            }
        }
        for (inc, k) in &c.linked {
            let Some(i) = self.contact.incidents.get(inc.index()) else {
                v.push(format!("{inc} is linked to a breach but does not exist"));
                continue;
            };
            match c.breaches.get(*k as usize) {
                Some(b) if b.vehicle == i.vehicle && b.people.contains(&i.actor) => {}
                _ => v.push(format!("{inc} is linked to a breach it did not follow")),
            }
        }
        v
    }
}
