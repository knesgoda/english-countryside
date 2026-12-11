//! Help from the next county (SYS-27 COL-03; T-31 G2 part 3).
//!
//! The county has two ambulances and one police car. When a 999 call has
//! waited [`AID_AFTER`] with every one of them busy, control asks the next
//! county, which sends one of its own. It has further to come
//! ([`AID_LEG`] on blue lights to the edge of the village instead of
//! [`crate::responders::BLUE_LEG`]); then it works like any other: the real
//! village roads to the scene, the hospital or custody in the towns, and
//! then [`AID_HOME`] back to its own county, where it is free again.
//!
//! The county's own vehicles are always sent first when one is free, and
//! only they bring people home: help from the next county is for 999
//! calls. The animal rescue van and the recovery truck have no such
//! arrangement; their calls wait, with the reason.
//!
//! Records here (`aid` save chunk, written only once the next county has
//! been asked): which responders are the next county's.

use crate::emergency::{Responder, Service, Stage};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_hm, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

/// How long a 999 call waits with every county vehicle busy before the
/// next county is asked.
pub const AID_AFTER: Tick = 10 * MIN;
/// From the next county's base to the edge of the village on blue lights
/// (about 30 km).
pub const AID_LEG: Tick = 25 * MIN;
/// Back to its own county when it has finished.
pub const AID_HOME: Tick = 30 * MIN;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aid {
    /// The next county's vehicles that have come, in the order they first
    /// came (they are kept, and sent again when free).
    pub units: Vec<ResponderId>,
    /// Calls the next county has answered.
    pub sent: u32,
}
persist_struct!(Aid { units, sent });

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.aid);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Aid, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.aid != Aid::default()
}

/// Services the next county will send.
pub fn helps_with(s: Service) -> bool {
    matches!(s, Service::Ambulance | Service::Police)
}

impl World {
    /// Is `u` one of the next county's?
    pub fn is_aid(&self, u: ResponderId) -> bool {
        self.aid.units.contains(&u)
    }

    /// When the next county may be asked for need `k` of case `ci`, if it
    /// ever may.
    pub(crate) fn aid_due(&self, ci: usize, k: usize) -> Option<Tick> {
        let n = &self.emergency.cases[ci].needs[k];
        helps_with(n.service).then_some(n.asked + AID_AFTER)
    }

    /// Every county vehicle for need `k` of case `ci` is busy: one from the
    /// next county, if it is time to ask (one of theirs that is free, or
    /// another).
    pub(crate) fn mutual_aid(&mut self, ci: usize, k: usize) -> Option<ResponderId> {
        let due = self.aid_due(ci, k)?;
        if self.tick < due {
            return None;
        }
        let s = self.emergency.cases[ci].needs[k].service;
        let free = self.aid.units.iter().copied().find(|u| {
            let r = &self.emergency.responders[u.index()];
            r.service == s && r.phase == Stage::Base
        });
        let u = free.unwrap_or_else(|| self.aid_unit(s));
        self.aid.sent += 1;
        let what = match s {
            Service::Police => "police car",
            _ => "ambulance",
        };
        self.case_note(
            ci,
            format!("no {what} free in the county: the next county asked for help"),
        );
        Some(u)
    }

    /// A new vehicle from the next county.
    fn aid_unit(&mut self, s: Service) -> ResponderId {
        let id = ResponderId(self.emergency.responders.len() as u32);
        let n = self
            .emergency
            .responders
            .iter()
            .filter(|r| r.service == s)
            .count()
            + 1;
        let name = match s {
            Service::Police => format!("Police car {n} (next county)"),
            _ => format!("Ambulance {n} (next county)"),
        };
        self.emergency.responders.push(Responder {
            id,
            service: s,
            name,
            phase: Stage::Base,
            job: None,
            until: 0,
            blue: false,
            at: None,
            leg: None,
            arriving: false,
            carrying: vec![],
            drops: vec![],
            step: 0,
            note: String::new(),
            jobs: 0,
            driven_m: 0,
        });
        self.aid.units.push(id);
        id
    }

    /// " (the next county is asked at 08:12 if none is free by then)".
    pub(crate) fn aid_detail(&self, ci: usize, k: usize) -> String {
        match self.aid_due(ci, k) {
            Some(t) if t > self.tick => {
                format!(
                    "; the next county is asked at {} if none is free",
                    fmt_hm(t)
                )
            }
            _ => String::new(),
        }
    }

    /// "Next county: 2 calls answered (Ambulance 3 (next county))".
    pub fn aid_line(&self) -> Option<String> {
        if self.aid.units.is_empty() {
            return None;
        }
        let names: Vec<String> = self
            .aid
            .units
            .iter()
            .map(|u| {
                let r = &self.emergency.responders[u.index()];
                format!("{} {}", r.name, self.responder_doing(r))
            })
            .collect();
        Some(format!(
            "Help from the next county: {} {} ({})",
            self.aid.sent,
            if self.aid.sent == 1 { "call" } else { "calls" },
            names.join("; ")
        ))
    }

    pub(crate) fn aid_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, u) in self.aid.units.iter().enumerate() {
            if self.aid.units[..i].contains(u) {
                v.push(format!("{u} is listed twice as the next county's"));
            }
            match self.emergency.responders.get(u.index()) {
                Some(r) if helps_with(r.service) => {}
                _ => v.push(format!("{u} is not an ambulance or police car")),
            }
        }
        for r in &self.emergency.responders {
            if r.phase == Stage::ToBase {
                if !self.is_aid(r.id) {
                    v.push(format!(
                        "{} is going back to the next county but is not theirs",
                        r.id
                    ));
                }
                if r.job.is_some() || !r.carrying.is_empty() {
                    v.push(format!("{} is going back to its county with work", r.id));
                }
            }
        }
        v
    }
}
