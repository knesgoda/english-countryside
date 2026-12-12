//! Visitors from the towns (T-25 part 2; SYS-09, SYS-10).
//!
//! Friends and relatives come to see the village's households for the day,
//! by car over the county road, and go home again. With visitors on
//! (`SetVisitors`, journal tag "visitors"; it needs the gateway contract of
//! Section 40, is on in a new game and off in every world made before this
//! section) each household may be visited on any day:
//! - **how often**: the Great Britain Tourism Survey counts 293.80 million
//!   tourism day visits to friends or relatives in 2024 (29% of 1,028
//!   million), adults and children, by about 67.4 million people (the UK's
//!   69.28 million less Northern Ireland's 1.9 million): 4.36 a person a
//!   year. Every visit made is a visit received, so a household is visited
//!   by 4.36 people a member a year, in parties of `PARTY` in one car (a
//!   design call), on Saturdays and Sundays twice as often as on weekdays
//!   (a design call). These are real days: a visit is a matter of the
//!   week, not of the villager year.
//! - **when**: they cross the county boundary between 11:00 and 15:00 and
//!   stay three to five hours (a tourism day visit lasts at least three,
//!   travel included).
//! - **instantiated at entry and reconciled at exit**: a party exists from
//!   the moment it crosses the boundary until it crosses back. Each has a
//!   number, its hosts, how many people, and when it came, arrived, left
//!   and crossed out. People in less people out is always the people here.
//! - **the road shut**: a visit due while the county road is shut is
//!   called off (it never crosses); visitors in the village when it shuts
//!   stay with their hosts and leave once it opens; a party that finds it
//!   shut at the boundary on the way out turns back to its hosts.
//!
//! Their cars are counted at the boundary in its busiest hour; on the
//! village roads they take the drive's time but are not yet movers in the
//! traffic model (a limit shared with Section 40's freight vehicles).

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

/// Tourism day visits to friends or relatives in Great Britain, 2024
/// (Great Britain Tourism Survey).
pub const VFR_VISITS_GB: i64 = 293_800_000;
/// The people who made them: Great Britain, mid-2024 (ONS: the UK's
/// 69,281,400 less Northern Ireland's about 1.93 million).
pub const GB_PEOPLE: i64 = 67_350_000;
/// People in a visiting party, in one car (a design call).
pub const PARTY: u32 = 2;
/// Saturdays and Sundays carry this many times a weekday's visits.
pub const WEEKEND_TIMES: i64 = 2;
/// They cross the boundary from 11:00, within four hours ...
pub const ARRIVE_FROM: Tick = 11 * TICKS_PER_HOUR;
pub const ARRIVE_SPAN: Tick = 4 * TICKS_PER_HOUR;
/// ... and stay three to five hours.
pub const STAY_MIN: Tick = 3 * TICKS_PER_HOUR;
pub const STAY_SPAN: Tick = 2 * TICKS_PER_HOUR;
/// The day's visits are drawn at this time.
pub const DRAW_AT: Tick = 6 * TICKS_PER_HOUR;
/// Visitors held up try again this often.
pub const RETRY: Tick = 15 * TICKS_PER_MINUTE;
/// Finished visits kept for the record.
pub const KEPT: usize = 300;

/// Parties a household of one is visited by in a real day, in millionths:
/// a person's visits a year, divided among parties and days.
pub fn party_ppm_a_day() -> i64 {
    VFR_VISITS_GB * 1_000_000 / GB_PEOPLE / PARTY as i64 / 365
}

/// The chance, in millionths, that a household of `people` is visited on
/// `day`.
pub fn visit_ppm(people: usize, day: u64) -> i64 {
    // Five weekdays at 1 and two weekend days at WEEKEND_TIMES make a
    // week of seven average days.
    let week = 5 + 2 * WEEKEND_TIMES;
    let times = if crate::daily::weekday(day) >= 5 {
        WEEKEND_TIMES
    } else {
        1
    };
    (people as i64 * party_ppm_a_day() * 7 * times / week).min(1_000_000)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisitPhase {
    /// Drawn: due at the boundary.
    #[default]
    Due,
    /// Over the boundary, driving to their hosts (or back to them).
    Coming,
    /// With their hosts.
    With,
    /// Driving back to the boundary.
    Going,
    /// Crossed back out.
    Gone,
    /// Never came.
    CalledOff,
}
persist_unit_enum!(VisitPhase { Due = 0, Coming = 1, With = 2, Going = 3, Gone = 4, CalledOff = 5 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub id: u32,
    pub host: HouseholdId,
    pub people: u32,
    /// When they are due at the boundary.
    pub due_at: Tick,
    pub crossed_in: Option<Tick>,
    pub arrived: Option<Tick>,
    /// When they mean to set off home.
    pub leave_at: Tick,
    pub crossed_out: Option<Tick>,
    pub phase: VisitPhase,
    /// Stamp of the visit's pending step; older steps are ignored.
    pub step: u64,
    pub note: String,
}
persist_struct!(Visit {
    id,
    host,
    people,
    due_at,
    crossed_in,
    arrived,
    leave_at,
    crossed_out,
    phase,
    step,
    note
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VisitBook {
    pub drawn: u32,
    pub called_off: u32,
    pub parties_in: u32,
    pub people_in: u32,
    pub parties_out: u32,
    pub people_out: u32,
    /// Parties that stayed on because the county road was shut.
    pub held: u32,
    /// Parties that found nobody in when they came.
    pub nobody_in: u32,
}
persist_struct!(VisitBook {
    drawn,
    called_off,
    parties_in,
    people_in,
    parties_out,
    people_out,
    held,
    nobody_in
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visitors {
    pub on: bool,
    pub next_id: u32,
    /// Visits under way, and the latest finished (at most `KEPT`).
    pub visits: Vec<Visit>,
    pub book: VisitBook,
    /// The next draw.
    pub draw_at: Option<Tick>,
}
persist_struct!(Visitors {
    on,
    next_id,
    visits,
    book,
    draw_at
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.visitors);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Visitors, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.visitors != Visitors::default()
}

fn under_way(p: VisitPhase) -> bool {
    matches!(p, VisitPhase::Coming | VisitPhase::With | VisitPhase::Going)
}

impl World {
    // ------------------------------------------------------------ command

    /// `SetVisitors`: friends and relatives come from the towns, or not.
    pub(crate) fn cmd_set_visitors(&mut self, on: bool) -> Result<String, String> {
        if self.visitors.on == on {
            return Ok(if on {
                "visitors already come from the towns".into()
            } else {
                "no visitors come from the towns".into()
            });
        }
        if on {
            if !self.gateway.on {
                return Err(
                    "visitors need the county road's books (the gateway contract is off)".into(),
                );
            }
            self.visitors.on = true;
            let day = self.tick / TICKS_PER_DAY;
            let mut at = day * TICKS_PER_DAY + DRAW_AT;
            if at <= self.tick {
                at += TICKS_PER_DAY;
            }
            self.visitors.draw_at = Some(at);
            self.schedule(at, Event::VisitorsDraw { at });
            return Ok("friends and relatives come from the towns".into());
        }
        let here = self.visitors_here();
        if here > 0 {
            return Err(format!(
                "{here} visitor(s) are in the village: let them go home first"
            ));
        }
        self.visitors.on = false;
        self.visitors.draw_at = None;
        for v in self.visitors.visits.iter_mut() {
            if v.phase == VisitPhase::Due {
                v.phase = VisitPhase::CalledOff;
                v.note = "called off: visitors were stopped".into();
                self.visitors.book.called_off += 1;
            }
        }
        Ok("no more visitors come from the towns".into())
    }

    /// People over the boundary who have not crossed back.
    pub fn visitors_here(&self) -> u32 {
        self.visitors
            .visits
            .iter()
            .filter(|v| under_way(v.phase))
            .map(|v| v.people)
            .sum()
    }

    // ------------------------------------------------------------ the draw

    pub(crate) fn on_visitors_draw(&mut self, at: Tick) {
        if !self.visitors.on || self.visitors.draw_at != Some(at) {
            return;
        }
        let day = at / TICKS_PER_DAY + 1;
        let next = at + TICKS_PER_DAY;
        self.visitors.draw_at = Some(next);
        self.schedule(next, Event::VisitorsDraw { at: next });
        if self.gateway_place().is_none() {
            return;
        }
        let hosts: Vec<(HouseholdId, usize)> = self
            .households
            .iter()
            .filter(|h| !h.members.is_empty())
            .map(|h| (h.id, h.members.len()))
            .collect();
        for (h, n) in hosts {
            let mut rng = SimRng::stream(self.seed, "visit", (day << 32) | h.0 as u64);
            if (rng.below(1_000_000) as i64) >= visit_ppm(n, day) {
                continue;
            }
            let due = at - DRAW_AT + ARRIVE_FROM + rng.below(ARRIVE_SPAN);
            let stay = STAY_MIN + rng.below(STAY_SPAN);
            let id = self.visitors.next_id;
            self.visitors.next_id += 1;
            self.visitors.visits.push(Visit {
                id,
                host: h,
                people: PARTY,
                due_at: due,
                crossed_in: None,
                arrived: None,
                leave_at: due + stay,
                crossed_out: None,
                phase: VisitPhase::Due,
                step: 1,
                note: String::new(),
            });
            self.visitors.book.drawn += 1;
            self.schedule(due, Event::VisitStep { visit: id, step: 1 });
        }
        self.visits_prune();
    }

    /// Keep only the latest `KEPT` finished visits.
    fn visits_prune(&mut self) {
        let done = self
            .visitors
            .visits
            .iter()
            .filter(|v| !under_way(v.phase) && v.phase != VisitPhase::Due)
            .count();
        let mut drop = done.saturating_sub(KEPT);
        if drop == 0 {
            return;
        }
        self.visitors.visits.retain(|v| {
            if drop > 0 && !under_way(v.phase) && v.phase != VisitPhase::Due {
                drop -= 1;
                return false;
            }
            true
        });
    }

    fn visit_index(&self, id: u32) -> Option<usize> {
        self.visitors.visits.iter().position(|v| v.id == id)
    }

    fn visit_step_at(&mut self, i: usize, t: Tick) {
        let v = &mut self.visitors.visits[i];
        v.step += 1;
        let (visit, step) = (v.id, v.step);
        self.schedule(t, Event::VisitStep { visit, step });
    }

    /// The party's drive between its hosts' home and the boundary, if a
    /// road is open, and how long it takes now.
    fn visit_drive(&mut self, i: usize, inward: bool) -> Result<Tick, String> {
        let gw = self
            .gateway_place()
            .ok_or_else(|| "there is no county road".to_string())?;
        let host = self.visitors.visits[i].host;
        let home = self.households[host.index()].home;
        let (from, to) = if inward { (gw, home) } else { (home, gw) };
        let route = self.drive_route(from, to).map_err(|f| match f {
            ec_sim_geography::graph::RouteFail::Closed { .. } => "the way is closed".to_string(),
            _ => "no road between their hosts' home and the county road".to_string(),
        })?;
        let pace = self.drive_pace_now(&route).max(1) as i64;
        let speed = (crate::transport::CAR_MM_PER_TICK * pace / 1000).max(1);
        Ok(((route.length_mm + speed - 1) / speed).max(1) as Tick)
    }

    // ------------------------------------------------------------ steps

    pub(crate) fn on_visit_step(&mut self, visit: u32, step: u64) {
        let Some(i) = self.visit_index(visit) else {
            return;
        };
        if self.visitors.visits[i].step != step {
            return;
        }
        let now = self.tick;
        match self.visitors.visits[i].phase {
            VisitPhase::Due => self.visit_crosses_in(i),
            VisitPhase::Coming => {
                let host = self.visitors.visits[i].host;
                let first = self.visitors.visits[i].arrived.is_none();
                let v = &mut self.visitors.visits[i];
                v.phase = VisitPhase::With;
                if first {
                    v.arrived = Some(now);
                    let home = self.households[host.index()].home;
                    let in_now = self.households[host.index()]
                        .members
                        .iter()
                        .any(|m| self.resident(*m).state == ResState::At(home));
                    if !in_now {
                        self.visitors.book.nobody_in += 1;
                        self.visitors.visits[i].note = "found nobody in when they came".into();
                    }
                }
                let leave = self.visitors.visits[i].leave_at.max(now);
                self.visit_step_at(i, leave);
            }
            VisitPhase::With => self.visit_sets_off(i),
            VisitPhase::Going => self.visit_crosses_out(i),
            VisitPhase::Gone | VisitPhase::CalledOff => {}
        }
    }

    fn visit_called_off(&mut self, i: usize, why: String) {
        let v = &mut self.visitors.visits[i];
        v.phase = VisitPhase::CalledOff;
        v.note = format!("called off: {why}");
        self.visitors.book.called_off += 1;
    }

    fn visit_crosses_in(&mut self, i: usize) {
        let host = self.visitors.visits[i].host;
        if self.households[host.index()].members.is_empty() {
            self.visit_called_off(i, "the household they came to see is gone".into());
            return;
        }
        if let Some(why) = self.road_shut_why() {
            self.visit_called_off(i, why);
            return;
        }
        let drive = match self.visit_drive(i, true) {
            Ok(d) => d,
            Err(why) => {
                self.visit_called_off(i, why);
                return;
            }
        };
        let now = self.tick;
        let people = self.visitors.visits[i].people;
        let v = &mut self.visitors.visits[i];
        v.phase = VisitPhase::Coming;
        v.crossed_in = Some(now);
        let b = &mut self.visitors.book;
        b.parties_in += 1;
        b.people_in += people;
        self.gateway_vehicle(true);
        self.visit_step_at(i, now + drive);
    }

    fn visit_sets_off(&mut self, i: usize) {
        let now = self.tick;
        if let Some(why) = self.road_shut_why() {
            let v = &mut self.visitors.visits[i];
            // Counted once, whether they turned back at the boundary first
            // or not.
            if !v.note.starts_with("staying until") && !v.note.starts_with("turned back") {
                v.note = format!("staying until the county road opens: {why}");
                self.visitors.book.held += 1;
            }
            self.visit_step_at(i, now + RETRY);
            return;
        }
        match self.visit_drive(i, false) {
            Ok(d) => {
                self.visitors.visits[i].phase = VisitPhase::Going;
                self.visit_step_at(i, now + d);
            }
            Err(why) => {
                self.visitors.visits[i].note = format!("cannot set off home: {why}");
                self.visit_step_at(i, now + RETRY);
            }
        }
    }

    fn visit_crosses_out(&mut self, i: usize) {
        let now = self.tick;
        if let Some(why) = self.road_shut_why() {
            // Shut while they drove out: back to their hosts to wait.
            let back = self.visit_drive(i, true).unwrap_or(RETRY);
            let v = &mut self.visitors.visits[i];
            v.phase = VisitPhase::Coming;
            v.note = format!("turned back at the county boundary: {why}");
            self.visitors.book.held += 1;
            self.visit_step_at(i, now + back);
            return;
        }
        let people = self.visitors.visits[i].people;
        let v = &mut self.visitors.visits[i];
        v.phase = VisitPhase::Gone;
        v.crossed_out = Some(now);
        let b = &mut self.visitors.book;
        b.parties_out += 1;
        b.people_out += people;
        self.gateway_vehicle(false);
    }

    // ------------------------------------------------------------ panels

    pub fn visitor_lines(&self) -> Vec<String> {
        if !self.visitors.on && self.visitors.book == VisitBook::default() {
            return vec![];
        }
        let b = &self.visitors.book;
        let parties = self
            .visitors
            .visits
            .iter()
            .filter(|v| under_way(v.phase))
            .count();
        let mut v = vec![format!(
            "Visitors from the towns: {} here now ({parties} part{}); {} part{} came ({} people), {} went home, {} called off",
            self.visitors_here(),
            if parties == 1 { "y" } else { "ies" },
            b.parties_in,
            if b.parties_in == 1 { "y" } else { "ies" },
            b.people_in,
            b.parties_out,
            b.called_off
        )];
        let here = self.visitors_here();
        if here > 0 && self.road_shut_why().is_some() {
            v.push(format!(
                "{here} visitor(s) cannot go home until the county road opens"
            ));
        }
        if let Some(x) = self
            .visitors
            .visits
            .iter()
            .rev()
            .find(|x| x.phase != VisitPhase::Due && !x.note.is_empty())
        {
            v.push(format!("Latest visit {}: {}", x.id, x.note));
        }
        v
    }

    /// The visitors with household `h` now, for its panel.
    pub fn household_visitor_line(&self, h: HouseholdId) -> Option<String> {
        let x = self
            .visitors
            .visits
            .iter()
            .find(|x| x.host == h && x.phase == VisitPhase::With)?;
        let until = if self.tick >= x.leave_at {
            "the county road opens".to_string()
        } else {
            fmt_clock(x.leave_at)
        };
        Some(format!(
            "Visitors: {} from the towns, staying until {until}",
            x.people
        ))
    }

    /// Broken rules: people in and out not adding up.
    pub(crate) fn visitor_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let b = &self.visitors.book;
        let here: u32 = self.visitors_here();
        if b.people_in != b.people_out + here {
            v.push(format!(
                "visitors: {} in, {} out, {here} here",
                b.people_in, b.people_out
            ));
        }
        for x in &self.visitors.visits {
            if under_way(x.phase) && x.crossed_in.is_none() {
                v.push(format!("visit {} is here but never crossed in", x.id));
            }
            if x.phase == VisitPhase::Gone && x.crossed_out.is_none() {
                v.push(format!("visit {} is gone but never crossed out", x.id));
            }
        }
        v
    }
}
