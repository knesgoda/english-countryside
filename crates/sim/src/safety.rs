//! Everyday lapses on foot (SYS-27 COL-05 calibrated risk, COL-06
//! settings; T-31 G5).
//!
//! Until this section nobody in normal play ever stepped into the road
//! carelessly: people waited for a gap, drivers kept to the rules, and the
//! only collisions were the scripted ones in the T-31 fixtures. COL-05 asks
//! for risk calibrated to the conditions (traffic, the road's layout,
//! crossings, weather and how much people are out on foot), not crashes
//! spawned for effect. So:
//!
//! - **A lapse.** Someone on foot comes to a kerb where they would wait for
//!   a gap in the traffic. Once, on that first look, they may not look
//!   properly and step out anyway (the whole party with them, a dog on a
//!   lead too). Nothing else about them changes. Drivers who can see them
//!   brake after a second's reaction (as for the scripted faults): most stop
//!   short, some cannot. Whether anyone is touched, and how hard, is the
//!   contact check's ordinary work; how badly anyone is hurt is the
//!   ordinary outcome draw. A wet or icy road gives less grip, so the
//!   weather comes in through braking; the traffic and the road through the
//!   physics.
//! - **The chance.** `per_million` chances in a million, drawn once per
//!   person per kerb from the world's own `lapse` stream, keyed on who and
//!   when they reached it: never on who is watched or where the camera is.
//! - **Calibrated.** `LAPSE_PER_MILLION` is set so that, in the T-31 G5
//!   fixtures, people on foot are hurt about as often per mile walked as in
//!   Great Britain (DfT Reported road casualties GB, pedestrian factsheet
//!   2024: 1,262 casualties per billion miles walked; 27 killed, 383
//!   seriously hurt, 852 slightly). The report measures it over eight weeks
//!   at one gap wait in 20 and scales back, as real lapses are too rare to
//!   count in days (with more, the scenes of earlier lapses hold the traffic
//!   that would hit the next, and harm per lapse falls).
//! - **The setting.** `SetLapses` ("lapses"): 0 turns lapses off (people
//!   always wait for a gap: "avoidance only" when harm is off too). New
//!   games start at `LAPSE_PER_MILLION`. Worlds made before this section
//!   have no lapses and no `safety` chunk, so they load and run as before.

use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Tick};

/// Chances in a million that someone on foot steps out without looking at
/// a kerb where they would wait for a gap (calibrated: see the module
/// note and docs/sections/t31_g5_safety.md).
pub const LAPSE_PER_MILLION: u32 = 400;
/// The most the setting allows (every such kerb).
pub const LAPSE_MAX: u32 = 1_000_000;
/// The wait reason when a gap in the traffic is what they wait for.
pub const GAP_WAIT: &str = "waiting for a gap in the traffic";

/// Counts for the report and panels (kept while lapses are on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SafetyStats {
    /// Metres walked (each person in a party counts).
    pub walked_m: u64,
    /// Kerbs where someone would have waited for a gap (first look).
    pub chances: u64,
    /// Of those, the times they stepped out without looking.
    pub lapses: u64,
    /// People (and dogs on a lead) who stepped out with them.
    pub bodies: u64,
}
persist_struct!(SafetyStats {
    walked_m,
    chances,
    lapses,
    bodies
});

/// One lapse, for the record (the latest `KEPT`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lapse {
    pub at: Tick,
    pub who: Vec<ResidentId>,
    pub road: String,
}
persist_struct!(Lapse { at, who, road });

/// Lapses kept for the record.
pub const KEPT: usize = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Safety {
    /// Chances in a million of a lapse (0: none).
    pub per_million: u32,
    pub stats: SafetyStats,
    pub recent: Vec<Lapse>,
}
persist_struct!(Safety {
    per_million,
    stats,
    recent
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.safety);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Safety, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.safety != Safety::default()
}

/// "1 in 25,000", "none", "every time".
pub fn odds(per_million: u32) -> String {
    match per_million {
        0 => "none".into(),
        LAPSE_MAX => "every time".into(),
        p => {
            let n = (1_000_000 + p as u64 / 2) / p as u64;
            format!("1 in {}", group(n))
        }
    }
}

fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl World {
    /// `SetLapses`: how often people on foot step out without looking.
    pub(crate) fn cmd_set_lapses(&mut self, per_million: u32) -> Result<String, String> {
        if per_million > LAPSE_MAX {
            return Err(format!(
                "A lapse can happen at most every time ({LAPSE_MAX} in a million), not {per_million}"
            ));
        }
        if self.safety.per_million == per_million {
            return Ok(match per_million {
                0 => "People already always wait for a gap".into(),
                p => format!("Lapses are already {} kerbs", odds(p)),
            });
        }
        self.safety.per_million = per_million;
        // What has happened stays as it was (COL-06): only kerbs reached
        // from now on are drawn at the new chance.
        Ok(match per_million {
            0 => "People on foot always wait for a gap in the traffic now".into(),
            p => format!(
                "People on foot now step out without looking at {} kerbs where they should wait",
                odds(p)
            ),
        })
    }

    /// Lapses on: count `metres` walked.
    pub(crate) fn safety_walked(&mut self, metres: u64) {
        if self.safety.per_million > 0 {
            self.safety.stats.walked_m += metres;
        }
    }

    /// `rid` has just reached a kerb where they would wait for a gap (their
    /// first look there): do they step out without looking? Drawn once,
    /// from the `lapse` stream, keyed on who and when.
    pub(crate) fn lapse_now(&mut self, rid: ResidentId) -> bool {
        let p = self.safety.per_million;
        if p == 0 {
            return false;
        }
        self.safety.stats.chances += 1;
        let key = ((rid.index() as u64) << 40) ^ self.tick;
        let u = SimRng::stream(self.seed, "lapse", key).below(1_000_000) as u32;
        u < p
    }

    /// Record a lapse by `who` (and those with them) crossing `road`.
    pub(crate) fn note_lapse(&mut self, who: Vec<ResidentId>, bodies: u64, road: String) {
        let s = &mut self.safety;
        s.stats.lapses += 1;
        s.stats.bodies += bodies;
        s.recent.push(Lapse {
            at: self.tick,
            who,
            road,
        });
        if s.recent.len() > KEPT {
            s.recent.remove(0);
        }
    }

    /// Village panel line (nothing while lapses are off and none happened).
    pub fn safety_lines(&self) -> Vec<String> {
        let s = &self.safety;
        if s.per_million == 0 && s.stats == SafetyStats::default() {
            return vec![];
        }
        vec![format!(
            "On foot: lapses {} kerbs; {} km walked, {} waits for a gap, {} stepped out without looking",
            odds(s.per_million),
            s.stats.walked_m / 1000,
            s.stats.chances,
            s.stats.lapses
        )]
    }
}
