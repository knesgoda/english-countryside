//! Physical contact between vehicles and people or dogs (SYS-27 COL-01 and
//! the COL-02 incident contract, T-31 G1). Plain records; the rules live in
//! the `sim` facade (`sim::contact`).
//!
//! Someone is *exposed* while their body is in the road: crossing it, or
//! out of place there (a scripted fault: stepping out without looking, a
//! dog getting loose). Exposed bodies are checked against the vehicles that
//! can reach them, every tick, in sub-steps short enough that nothing passes
//! through anything between checks (swept, not sampled). Bodies on
//! different levels (a bridge and the road beneath) never touch.
//!
//! A contact opens an incident (one ID for the first touch and any that
//! follow between the same vehicle and body). Harmless contact (slow) leaves
//! people unhurt; injury outcomes, response and enforcement are G2.
//!
//! Nothing here is kept until vehicles are on the roads.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, PosMm, Tick};

use crate::traffic::MoverId;

/// A body that is not a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Actor {
    Resident(ResidentId),
    Dog(DogId),
}

impl Persist for Actor {
    fn save(&self, e: &mut Enc) {
        match self {
            Actor::Resident(r) => {
                e.tag("res");
                e.put(r)
            }
            Actor::Dog(d) => {
                e.tag("dog");
                e.put(d)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "res" => Actor::Resident(d.get()?),
            "dog" => Actor::Dog(d.get()?),
            t => return Err(DecodeError(format!("bad actor `{t}`"))),
        })
    }
}

impl std::fmt::Display for Actor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Actor::Resident(r) => write!(f, "{r}"),
            Actor::Dog(d) => write!(f, "{d}"),
        }
    }
}

/// A vehicle that can reach an exposed body: its route passes where they
/// are, `at_mm` along it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Near {
    pub mover: MoverId,
    pub at_mm: i64,
}
persist_struct!(Near { mover, at_mm });

/// A body in the road.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposure {
    pub actor: Actor,
    /// Where (the route node they cross at, or the node in front of them).
    pub node: NodeId,
    pub from: Tick,
    /// Out of the road by (a bound; checks stop once they are clear).
    pub until: Tick,
    pub near: Vec<Near>,
}
persist_struct!(Exposure {
    actor,
    node,
    from,
    until,
    near
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultKind {
    /// A person steps into the road without looking.
    StepOut,
    /// A dog gets out of the front garden into the road.
    DogLoose,
}
persist_unit_enum!(FaultKind {
    StepOut = 0,
    DogLoose = 1
});

impl FaultKind {
    pub fn label(self) -> &'static str {
        match self {
            FaultKind::StepOut => "stepped into the road without looking",
            FaultKind::DogLoose => "got out into the road",
        }
    }
}

/// A scripted, bounded fault (T-31 fixtures; SYS-10 allows explicit fault
/// events): someone goes out along `path` at `speed` from `start`, stays at
/// its end for `dwell`, and comes back the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub actor: Actor,
    pub kind: FaultKind,
    pub start: Tick,
    /// Millimetres per tick.
    pub speed: i64,
    pub path: Vec<PosMm>,
    pub dwell: Tick,
    /// The node of the road they go into.
    pub node: NodeId,
    /// Stopped where they were from the first tick to the second (SYS-27
    /// COL-02: hit, and down in the road until helped up or taken away);
    /// they carry on from there afterwards. The second is far off while it
    /// lasts.
    pub hold: Option<(Tick, Tick)>,
}

impl Persist for Fault {
    fn save(&self, e: &mut Enc) {
        // Never held: saved as at G1.
        e.tag(if self.hold.is_some() {
            "Fault2"
        } else {
            "Fault"
        });
        self.actor.save(e);
        self.kind.save(e);
        self.start.save(e);
        self.speed.save(e);
        self.path.save(e);
        self.dwell.save(e);
        self.node.save(e);
        if let Some(h) = self.hold {
            h.save(e);
        }
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v2 = match d.tag()? {
            "Fault" => false,
            "Fault2" => true,
            t => return Err(DecodeError(format!("bad fault record `{t}`"))),
        };
        let mut f = Fault {
            actor: Persist::load(d)?,
            kind: Persist::load(d)?,
            start: Persist::load(d)?,
            speed: Persist::load(d)?,
            path: Persist::load(d)?,
            dwell: Persist::load(d)?,
            node: Persist::load(d)?,
            hold: None,
        };
        if v2 {
            f.hold = Some(Persist::load(d)?);
        }
        Ok(f)
    }
}

impl Fault {
    pub fn length_mm(&self) -> i64 {
        self.path.windows(2).map(|w| w[0].dist_mm(w[1])).sum()
    }
    fn out_ticks(&self) -> Tick {
        ((self.length_mm() + self.speed - 1) / self.speed.max(1)) as Tick
    }
    /// Time spent held (stopped in the road).
    fn held_for(&self) -> Tick {
        self.hold.map(|(a, u)| u.saturating_sub(a)).unwrap_or(0)
    }
    /// The fault's own clock at `t`: it stands still while held.
    fn own(&self, t: Tick) -> Tick {
        match self.hold {
            Some((a, u)) if t >= a => {
                if t < u {
                    a
                } else {
                    t - (u - a)
                }
            }
            _ => t,
        }
    }
    /// Back where they started at.
    pub fn end(&self) -> Tick {
        (self.start + 2 * self.out_ticks() + self.dwell).saturating_add(self.held_for())
    }
    /// Held in the road at `t`?
    pub fn held_at(&self, t: Tick) -> bool {
        self.hold.is_some_and(|(a, u)| t >= a && t < u)
    }
    /// Distance out along the path at `t` (None outside the fault).
    pub fn out_mm_at(&self, t: Tick) -> Option<i64> {
        if t < self.start || t > self.end() {
            return None;
        }
        let len = self.length_mm();
        let e = self.own(t) - self.start;
        let out = self.out_ticks();
        Some(if e <= out {
            (e as i64 * self.speed).min(len)
        } else if e <= out + self.dwell {
            len
        } else {
            (len - (e - out - self.dwell) as i64 * self.speed).max(0)
        })
    }
    pub fn pos_at(&self, t: Tick) -> Option<PosMm> {
        let mut want = self.out_mm_at(t)?;
        for w in self.path.windows(2) {
            let l = w[0].dist_mm(w[1]);
            if want <= l {
                return Some(w[0].lerp(w[1], want, l.max(1)));
            }
            want -= l;
        }
        self.path.last().copied()
    }
}

/// One incident: a vehicle and a body touched (COL-02 contract, G1 part).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incident {
    pub id: IncidentId,
    /// First contact: tick, and thousandths of the tick after it.
    pub at: Tick,
    pub at_milli: u32,
    pub vehicle: MoverId,
    pub actor: Actor,
    /// Where, on the ground (and its level).
    pub pos: PosMm,
    /// Speeds at first contact (mm/s): between the two, and the vehicle's.
    pub rel_mm_s: i64,
    pub vehicle_mm_s: i64,
    /// Slow enough to leave them unhurt.
    pub harmless: bool,
    /// Touches between the same two in this incident (the first included).
    pub contacts: u32,
    /// Last tick they were touching.
    pub last: Tick,
    /// Would sampling once a tick (no sweep) have seen any of it?
    pub sampled: bool,
    /// Where and why: road, crossing and control, what the body was doing.
    pub place: String,
    pub cause: String,
}
persist_struct!(Incident {
    id,
    at,
    at_milli,
    vehicle,
    actor,
    pos,
    rel_mm_s,
    vehicle_mm_s,
    harmless,
    contacts,
    last,
    sampled,
    place,
    cause
});

/// Counters for evidence and the inspector.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactStats {
    /// Bodies that went into the road (crossings and faults).
    pub exposures: u64,
    /// Vehicle and body pairs checked in sub-steps, and the sub-steps.
    pub pair_ticks: u64,
    pub substeps: u64,
    /// Pair-ticks whose footprints overlapped on the map but on different
    /// levels (bridges): not contact.
    pub layer_apart: u64,
    /// Drivers who braked for someone in the road (out of turn, on a lapse,
    /// or, where the rules left a gap, crossing lawfully in their way); of
    /// those, stopped short.
    pub brakes: u32,
    pub stopped_short: u32,
    /// Crossings between junctions, and waits there.
    pub street_crossings: u64,
    pub street_waited: u64,
    pub street_longest: u64,
}
persist_struct!(ContactStats {
    exposures,
    pair_ticks,
    substeps,
    layer_apart,
    brakes,
    stopped_short,
    street_crossings,
    street_waited,
    street_longest
});

/// A watched area: every body in it is checked, not only those in the road
/// (detailed physics where the player looks; COL-05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watch {
    pub centre: PosMm,
    pub radius_mm: i64,
}
persist_struct!(Watch { centre, radius_mm });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contact {
    /// Positions are checked up to (not including) this tick.
    pub swept_to: Tick,
    pub exposures: Vec<Exposure>,
    pub faults: Vec<Fault>,
    pub incidents: Vec<Incident>,
    pub watch: Vec<Watch>,
    pub stats: ContactStats,
}
persist_struct!(Contact {
    swept_to,
    exposures,
    faults,
    incidents,
    watch,
    stats
});
