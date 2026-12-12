//! Watching a distant resident (T-16; SYS-06, SYS-08).
//!
//! The PRD's scale design (SYS-06) keeps every resident at one of three
//! levels of detail: micro (exact path, position and timed interactions),
//! meso (identity, household, work or school, obligations and itinerary,
//! with discrete trip segments and a scheduled arrival, no per-frame path
//! calculation) and macro (flows between districts and the region). A
//! person the player picks is pinned at micro and stays there however far
//! the camera goes. T-16 asks that watching and unwatching a distant
//! resident never changes their actual schedule, family or completed
//! actions.
//!
//! How this build meets that:
//! - **Every resident already runs at meso or better.** Trips are
//!   discrete segments with a departure and a scheduled arrival, and
//!   nobody's path is worked out per frame: a person is looked at when they
//!   set off, arrive, wait at a crossing or junction, or come near a
//!   vehicle (the contact sweep runs for everyone near traffic, watched or
//!   not, so who is watched never decides who is hit).
//! - **Watching expands the detail shown, never the truth.** `Watch`
//!   (journal tag "watch") pins a person at micro: their panel gives where
//!   they are to the millimetre, which road or path they are on and how far
//!   along it, what they are waiting for, and the whole day's itinerary,
//!   even when they are beyond the map (then it says so, and when they are
//!   due back). `Unwatch` ("unwatch") lets them go back to the itinerary
//!   alone. Neither touches the person, their household or the world: the
//!   only record is this module's list of who is watched and a note of
//!   each change, with what was true at that second.
//! - **The proof is the twin.** `fidelity_report` runs the same two days
//!   twice, once watching and unwatching people in every state they pass
//!   through, and checks the person is the same before, after and in the
//!   twin at every change, and that the two worlds end identical apart
//!   from this record. A future cheaper tier must pass the same test.

use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, fmt_tick};
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Tick};

/// People watched at once (a design call: a watch list the player can read
/// at a glance).
pub const MAX_WATCHED: usize = 8;
/// Changes kept for the record.
pub const TURNS_KEPT: usize = 200;

/// How much of a person the simulation spells out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Pinned: every detail, to the second and the millimetre.
    Micro,
    /// Itinerary, trips and scheduled arrivals.
    Meso,
}

/// One change of watch: who, when, and what was true at that second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub at: Tick,
    pub who: ResidentId,
    /// Watched from here (promoted), or no longer (demoted).
    pub watch: bool,
    pub whereabouts: String,
    /// Steps of the day's itinerary done, of all.
    pub done: u32,
    pub steps: u32,
    pub cash_p: i64,
    pub family: u32,
}
persist_struct!(Turn {
    at,
    who,
    watch,
    whereabouts,
    done,
    steps,
    cash_p,
    family
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fidelity {
    /// Watched now, in the order they were picked.
    pub watched: Vec<ResidentId>,
    /// The latest changes (at most `TURNS_KEPT`).
    pub turns: Vec<Turn>,
    pub promotions: u32,
    pub demotions: u32,
}
persist_struct!(Fidelity {
    watched,
    turns,
    promotions,
    demotions
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.fidelity);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Fidelity, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.fidelity != Fidelity::default()
}

impl World {
    // ------------------------------------------------------------ commands

    /// `Watch`: pin a person at full detail.
    pub(crate) fn cmd_watch(&mut self, rid: ResidentId) -> Result<String, String> {
        let Some(r) = self.residents.get(rid.index()) else {
            return Err(format!("there is no one numbered {rid}"));
        };
        let name = r.name.clone();
        if r.state == ResState::Gone {
            let story = self.life_story(rid).join("; ");
            return Err(if story.is_empty() {
                format!("{name} is no longer here: there is no one to watch")
            } else {
                format!("{name} is no longer here: {story}")
            });
        }
        if self.fidelity.watched.contains(&rid) {
            return Ok(format!("already watching {name}"));
        }
        if self.fidelity.watched.len() >= MAX_WATCHED {
            return Err(format!(
                "you can watch at most {MAX_WATCHED} people at once: stop watching someone first"
            ));
        }
        self.fidelity.watched.push(rid);
        self.fidelity.promotions += 1;
        let turn = self.turn(rid, true);
        let now = turn.whereabouts.clone();
        self.push_turn(turn);
        Ok(format!("watching {name}: {now}"))
    }

    /// `Unwatch`: back to the itinerary alone.
    pub(crate) fn cmd_unwatch(&mut self, rid: ResidentId) -> Result<String, String> {
        let Some(i) = self.fidelity.watched.iter().position(|w| *w == rid) else {
            return Err(match self.residents.get(rid.index()) {
                Some(r) => format!("{} is not being watched", r.name),
                None => format!("there is no one numbered {rid}"),
            });
        };
        self.fidelity.watched.remove(i);
        self.fidelity.demotions += 1;
        let turn = self.turn(rid, false);
        self.push_turn(turn);
        Ok(format!("no longer watching {}", self.resident(rid).name))
    }

    fn turn(&self, rid: ResidentId, watch: bool) -> Turn {
        let r = self.resident(rid);
        Turn {
            at: self.tick,
            who: rid,
            watch,
            whereabouts: self.doing_now(rid),
            done: r.itinerary.iter().filter(|s| s.done.is_some()).count() as u32,
            steps: r.itinerary.len() as u32,
            cash_p: self.households[r.household.index()].cash_p,
            family: r.kin.len() as u32,
        }
    }

    fn push_turn(&mut self, t: Turn) {
        self.fidelity.turns.push(t);
        if self.fidelity.turns.len() > TURNS_KEPT {
            self.fidelity.turns.remove(0);
        }
    }

    // ------------------------------------------------------------ queries

    /// How much of `r` the simulation spells out now.
    pub fn tier_of(&self, r: ResidentId) -> Tier {
        if self.fidelity.watched.contains(&r) {
            Tier::Micro
        } else {
            Tier::Meso
        }
    }

    pub fn is_watched(&self, r: ResidentId) -> bool {
        self.fidelity.watched.contains(&r)
    }

    /// Where `rid` is and what they are doing, in words: the same at every
    /// level of detail.
    pub fn doing_now(&self, rid: ResidentId) -> String {
        let r = self.resident(rid);
        let now = match &r.state {
            ResState::At(p) => match self.bus.waiter(rid) {
                Some(_) => r.last_note.clone(),
                None if self.rail.waiting.iter().any(|x| x.who == rid) => r.last_note.clone(),
                None if self.lines.waiting.iter().any(|x| x.who == rid) => r.last_note.clone(),
                None if self.is_region(*p) => {
                    format!("in {} (beyond the map)", self.place(*p).name)
                }
                None => format!("at {}", self.place(*p).name),
            },
            ResState::Walking(t) => {
                let dog = self
                    .dog_with(rid)
                    .map(|d| format!(", with {} the dog", self.dogs[d.index()].name))
                    .unwrap_or_default();
                match self
                    .walker_wait_line(rid)
                    .or_else(|| self.on_stairs_line(rid))
                    .or_else(|| self.walker_replan_line(rid))
                {
                    Some(l) => format!("{}{dog}\n  {l}", t.purpose.towards(&self.place(t.to).name)),
                    None => format!(
                        "{}{dog} (arrives {})",
                        t.purpose.towards(&self.place(t.to).name),
                        fmt_clock(t.arrive)
                    ),
                }
            }
            ResState::Driving(t) => format!(
                "driving to {} (arrives {}){}",
                self.place(t.to).name,
                fmt_clock(t.arrive),
                self.driver_wait_line(rid)
                    .map(|l| format!("\n  {l}"))
                    .unwrap_or_default()
            ),
            ResState::Riding { bus, to, .. } => format!(
                "on the county bus ({bus}) to {} (due {}){}",
                self.place(*to).name,
                fmt_clock(self.ride_due(*bus, *to)),
                self.mover_wait_line(MoverId::Bus(*bus))
                    .map(|l| format!("\n  {l}"))
                    .unwrap_or_default()
            ),
            ResState::Train { run, to, .. } => self.train_line(*run, *to),
            ResState::Line { run, to, .. } => self.line_ride_line(*run, *to),
            ResState::WithCart { .. } => "working with a cart".into(),
            ResState::Gone => "no longer in the village".into(),
            ResState::Care { .. } => self
                .care_line(Actor::Resident(rid))
                .unwrap_or_else(|| "in the care of the emergency services".into()),
            ResState::Crew { unit } => format!(
                "on call, out with {}: {}",
                self.emergency.responders[unit.index()].name,
                self.engine_doing(&self.emergency.responders[unit.index()])
            ),
            ResState::Patient { call } => self
                .medical
                .calls
                .get(*call as usize)
                .map(|c| self.call_line(c))
                .unwrap_or_else(|| "in the ambulance service's care".into()),
        };
        // Stopped at the scene of a collision, or out in the road on a
        // scripted fault (T-31): that, before anything.
        if self.at_scene(Actor::Resident(rid)) {
            format!(
                "{}\n  (otherwise {now})",
                self.care_line(Actor::Resident(rid)).unwrap_or_default()
            )
        } else {
            match self.in_road_line(Actor::Resident(rid)) {
                Some(l) => format!("{l}\n  (otherwise {now})"),
                None => now,
            }
        }
    }

    /// How far along their way `rid` is: (millimetres done, of all, the
    /// road or path they are on), walking or driving on the map.
    pub fn way_along(&self, rid: ResidentId) -> Option<(i64, i64, String)> {
        let r = self.resident(rid);
        let (route, done) = match &r.state {
            ResState::Walking(t) => (&t.route, self.walk_mm_at(rid, self.tick).unwrap_or(0)),
            // Beyond the map the road is not drawn: the itinerary says
            // when they are due.
            ResState::Driving(_) if !self.drive_pos(rid, self.tick).1 => return None,
            ResState::Driving(t) => {
                let speed = self.car_speed(rid);
                let dt = self.drive_times_at(t.from, t.to, t.route.length_mm, speed);
                let since = self.tick.saturating_sub(t.depart);
                if since < dt.before {
                    return None;
                }
                let d = self
                    .transport
                    .driven_by(rid)
                    .and_then(|c| self.mover_mm_at(MoverId::Car(c), self.tick))
                    .unwrap_or((since - dt.before) as i64 * speed);
                (&t.route, d)
            }
            _ => return None,
        };
        let total = route.length_mm;
        let done = done.clamp(0, total);
        let mut cum = 0;
        let mut label = String::new();
        for e in &route.edges {
            let ed = self.graph.edge(*e);
            label = ed.label.clone();
            if cum + ed.length_mm >= done {
                break;
            }
            cum += ed.length_mm;
        }
        Some((done, total, label))
    }

    /// Where a person is when they are beyond the map (the towns have no
    /// ground to stand on), or None on the map. Their drawn position is
    /// then only a stand-in at the edge of the map, not where they are.
    pub fn beyond_map(&self, rid: ResidentId) -> Option<&'static str> {
        let t = self.tick;
        let beyond = match &self.resident(rid).state {
            ResState::At(p) => self.is_region(*p),
            ResState::Driving(_) => !self.drive_pos(rid, t).1,
            ResState::Riding { bus, .. } => self.bus_pos_at(*bus, t).is_none(),
            ResState::Train { run, .. } => self.train_pos_at(*run, t).is_none(),
            ResState::Care { .. } => self.care_pos_at(rid, t).is_none(),
            ResState::Patient { .. } => self.patient_pos_at(rid, t).is_none(),
            ResState::Crew { .. } => self.crew_pos_at(rid, t).is_none(),
            _ => false,
        };
        if !beyond {
            return None;
        }
        Some(match &self.resident(rid).state {
            ResState::Riding { .. } => "aboard the bus to and from the towns",
            ResState::Train { .. } => "aboard the train to and from the towns",
            ResState::Care { .. } | ResState::Patient { .. } => "in hospital in the towns",
            ResState::Crew { .. } => "with the fire engine",
            ResState::At(_) => "in the towns",
            _ => "on the road to and from the towns",
        })
    }

    /// Everything known about a watched person now: the detail that
    /// watching adds, then their day.
    pub fn watch_detail(&self, rid: ResidentId) -> Vec<String> {
        let r = self.resident(rid);
        let mut v = Vec::new();
        let tier = match self.tier_of(rid) {
            Tier::Micro => "watched: shown in full detail",
            Tier::Meso => "not watched: shown by their itinerary",
        };
        v.push(format!("{} ({tier})", r.name));
        if r.state == ResState::Gone {
            for l in self.life_story(rid) {
                v.push(l);
            }
            return v;
        }
        v.push(format!(
            "Now: {}",
            self.doing_now(rid).replace("\n  ", "; ")
        ));
        if self.tier_of(rid) == Tier::Micro {
            match self.beyond_map(rid) {
                None => {
                    let p = self.resident_pos(rid);
                    v.push(format!(
                        "Position: {:.3} m east, {:.3} m north",
                        p.x as f64 / 1000.0,
                        p.y as f64 / 1000.0
                    ));
                }
                Some(where_) => v.push(format!("Position: beyond the map, {where_}")),
            }
            if let Some((done, total, label)) = self.way_along(rid) {
                v.push(format!(
                    "On {label}: {:.0} m of {:.0} m done",
                    done as f64 / 1000.0,
                    total as f64 / 1000.0
                ));
            }
        }
        let done = r.itinerary.iter().filter(|s| s.done.is_some()).count();
        v.push(format!("Today ({} of {} done):", done, r.itinerary.len()));
        for s in &r.itinerary {
            let mark = match s.done {
                Some(t) => format!("done {}", fmt_clock(t)),
                None => "to come".into(),
            };
            let where_ = if self.is_region(s.dest) {
                format!("{} (beyond the map)", self.place(s.dest).name)
            } else {
                self.place(s.dest).name.clone()
            };
            v.push(format!(
                "  {} {} {where_} ({mark})",
                fmt_clock(s.at),
                s.purpose.label()
            ));
        }
        v
    }

    /// The watch list, for the village panel.
    pub fn watch_lines(&self) -> Vec<String> {
        if self.fidelity.watched.is_empty() {
            return vec![];
        }
        let mut v = vec![format!(
            "Watching {} of at most {MAX_WATCHED}:",
            self.fidelity.watched.len()
        )];
        for &rid in &self.fidelity.watched {
            let first = self.doing_now(rid);
            let first = first.lines().next().unwrap_or("").to_string();
            v.push(format!("  {}: {first}", self.resident(rid).name));
        }
        v
    }

    /// The latest changes, for reports.
    pub fn turn_lines(&self) -> Vec<String> {
        self.fidelity
            .turns
            .iter()
            .map(|t| {
                format!(
                    "{}: {} {} ({}; {} of {} steps done)",
                    fmt_tick(t.at),
                    if t.watch {
                        "watching"
                    } else {
                        "no longer watching"
                    },
                    self.resident(t.who).name,
                    t.whereabouts.replace("\n  ", "; "),
                    t.done,
                    t.steps
                )
            })
            .collect()
    }

    /// Broken rules: someone watched twice, gone from the records, or too
    /// many at once.
    pub(crate) fn fidelity_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let w = &self.fidelity.watched;
        if w.len() > MAX_WATCHED {
            v.push(format!("{} watched, more than {MAX_WATCHED}", w.len()));
        }
        for (i, r) in w.iter().enumerate() {
            if r.index() >= self.residents.len() {
                v.push(format!("watching {r}, who does not exist"));
            }
            if w[..i].contains(r) {
                v.push(format!("watching {r} twice"));
            }
        }
        v
    }
}
