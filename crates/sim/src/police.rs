//! Police and accountability after a collision (SYS-27 COL-04; T-31 G2
//! part 2).
//!
//! - **Evidence** is taken at the moment of impact and kept with the case:
//!   the vehicle's speed and the limit, its speed at impact, whether the
//!   driver was braking, how far away it was when the person or dog left
//!   the pavement, and what they were doing.
//! - **The police decide** when they finish at the scene, from that
//!   evidence alone: speed (well over the limit, and from the limit it would
//!   have stopped), not looking (no braking when it could have stopped), or
//!   unavoidable.
//! - **Outcomes** follow simple fictional rules kept as data: arrest when
//!   the driver was at fault and someone was killed, reported for an
//!   offence when at fault otherwise, no further action when it could not
//!   have been avoided.
//! - **Arrest** takes the driver in the police car to custody in the towns
//!   for some hours; they are released under investigation and brought
//!   home. **Their car is seized**: the county's recovery truck takes it to
//!   the police compound, and brings it home days later.

use crate::emergency::{CasState, Casualty, Hurt, Need, NeedState, Service, Stage, Task};
use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

/// The speed limit on village streets: 30 mph (every street in this
/// version).
pub const LIMIT_MM_S: i64 = 13_411;
/// Loading a car onto the recovery truck.
pub const LOAD_CAR: Tick = 20 * MIN;
/// A `Task::need` that means "bring a seized car home" (`who` is the
/// seizure).
pub const RETURN_CAR: u32 = u32::MAX;

/// Reaction (one second) then the hardest braking, from `v` mm/s.
pub fn stop_mm(v: i64) -> i64 {
    v * crate::contact::REACT_TICKS as i64 + v * v / (2 * crate::contact::DECEL_MAX)
}

fn mph(v: i64) -> i64 {
    (crate::emergency::mph10(v) + 5) / 10
}

/// Fictional, provisional rules (not a statement of UK law).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Over the limit by more than this per cent plus `margin_mm_s`.
    pub margin_pct: i64,
    pub margin_mm_s: i64,
    /// At this per cent of the limit or more, driving is "dangerous".
    pub dangerous_pct: i64,
    /// Arrest a driver at fault when someone was killed.
    pub arrest_if_killed: bool,
    /// Hours in custody, and days the car is kept (seeded within).
    pub custody_hours: (i64, i64),
    pub compound_days: (i64, i64),
}
persist_struct!(Rules {
    margin_pct,
    margin_mm_s,
    dangerous_pct,
    arrest_if_killed,
    custody_hours,
    compound_days
});

impl Default for Rules {
    fn default() -> Self {
        Rules {
            margin_pct: 10,
            margin_mm_s: 894,
            dangerous_pct: 150,
            arrest_if_killed: true,
            custody_hours: (8, 20),
            compound_days: (7, 14),
        }
    }
}

/// What was seen of one impact, at the moment it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub incident: IncidentId,
    pub actor: Actor,
    pub hurt: Hurt,
    /// The vehicle's speed on the road, and when it hit.
    pub speed_mm_s: i64,
    pub impact_mm_s: i64,
    pub braked: bool,
    /// The driver was looking at the road (a fixture hook can say not).
    pub looking: bool,
    /// How far the vehicle was from where it hit them when they left the
    /// pavement (None: not known).
    pub gap_mm: Option<i64>,
    /// What the person or dog was doing, and where.
    pub doing: String,
    pub place: String,
}
persist_struct!(Evidence {
    incident,
    actor,
    hurt,
    speed_mm_s,
    impact_mm_s,
    braked,
    looking,
    gap_mm,
    doing,
    place
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Finding {
    /// Not decided yet.
    Open,
    /// Neither speed nor the driver's attention: it could not be avoided.
    Unavoidable,
    /// Over the limit, but too close to stop even from the limit: the
    /// speed did not cause it.
    Speeding,
    /// Too fast: from the limit it would have stopped.
    Speed,
    /// Did not brake when it could have stopped.
    NotLooking,
    /// Both.
    SpeedNotLooking,
    /// Did not give way to someone already crossing (Section 17).
    Crossing,
    /// Did not stop for someone at a zebra.
    Zebra,
    /// Went through a red light (traffic or crossing lights).
    RedLight,
}
persist_unit_enum!(Finding {
    Open = 0,
    Unavoidable = 1,
    Speed = 2,
    NotLooking = 3,
    SpeedNotLooking = 4,
    Speeding = 5,
    RedLight = 6,
    Zebra = 7,
    Crossing = 8
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    NoFurtherAction,
    Reported,
    Arrested,
}
persist_unit_enum!(Outcome {
    Open = 0,
    NoFurtherAction = 1,
    Reported = 2,
    Arrested = 3
});

impl Outcome {
    pub fn label(self) -> &'static str {
        match self {
            Outcome::Open => "under investigation",
            Outcome::NoFurtherAction => "no further action",
            Outcome::Reported => "reported for an offence",
            Outcome::Arrested => "arrested",
        }
    }
}

/// The police's work on one case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Investigation {
    pub case: CaseId,
    pub vehicle: MoverId,
    pub driver: Option<ResidentId>,
    pub limit_mm_s: i64,
    pub evidence: Vec<Evidence>,
    pub finding: Finding,
    pub outcome: Outcome,
    /// The offence, if any ("causing death by careless driving").
    pub offence: String,
    /// Why, in words.
    pub reason: String,
    pub decided: Option<Tick>,
    /// In custody until, and released at.
    pub custody_until: Tick,
    pub released: Option<Tick>,
}
persist_struct!(Investigation {
    case,
    vehicle,
    driver,
    limit_mm_s,
    evidence,
    finding,
    outcome,
    offence,
    reason,
    decided,
    custody_until,
    released
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seized {
    /// Still at the scene, waiting for the truck.
    AtScene,
    /// On the recovery truck.
    OnTruck,
    /// In the police compound in the towns until `until`.
    Compound,
    /// On the truck on its way home.
    Returning,
    /// Back at its owner's home.
    Returned,
    /// Sold when the police released it: its household had ended with no
    /// family to pass it to.
    Sold,
}
persist_unit_enum!(Seized {
    AtScene = 0,
    OnTruck = 1,
    Compound = 2,
    Returning = 3,
    Returned = 4,
    Sold = 5
});

impl Seized {
    /// Done with: back home, or sold.
    pub fn done(self) -> bool {
        matches!(self, Seized::Returned | Seized::Sold)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seizure {
    pub vehicle: VehicleId,
    pub case: CaseId,
    pub state: Seized,
    pub truck: Option<ResponderId>,
    pub until: Tick,
}
persist_struct!(Seizure {
    vehicle,
    case,
    state,
    truck,
    until
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoliceStats {
    pub investigations: u32,
    pub no_further_action: u32,
    pub reported: u32,
    pub arrested: u32,
    pub seized: u32,
    pub returned: u32,
}
persist_struct!(PoliceStats {
    investigations,
    no_further_action,
    reported,
    arrested,
    seized,
    returned
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Police {
    pub rules: Rules,
    pub investigations: Vec<Investigation>,
    pub seizures: Vec<Seizure>,
    /// Fixture hook (T-31): cars whose drivers do not look at the road (no
    /// braking for someone in it). Sorted.
    pub not_looking: Vec<VehicleId>,
    pub stats: PoliceStats,
}
persist_struct!(Police {
    rules,
    investigations,
    seizures,
    not_looking,
    stats
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.police);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Police, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.police != Police::default()
}

/// What evidence `ev` says about the driver, with the limit `limit`.
pub fn finding(r: &Rules, ev: &Evidence, limit: i64) -> Finding {
    let over = ev.speed_mm_s > limit * (100 + r.margin_pct) / 100 + r.margin_mm_s;
    let speed = over && ev.gap_mm.is_some_and(|g| g > stop_mm(limit));
    let careless = !ev.braked && ev.gap_mm.is_some_and(|g| g > stop_mm(ev.speed_mm_s));
    match (speed, careless) {
        (true, true) => Finding::SpeedNotLooking,
        (true, false) => Finding::Speed,
        (false, true) => Finding::NotLooking,
        (false, false) if over => Finding::Speeding,
        (false, false) => Finding::Unavoidable,
    }
}

/// Did the driver cause it (not just speed)?
pub fn at_fault(f: Finding) -> bool {
    matches!(
        f,
        Finding::Speed
            | Finding::NotLooking
            | Finding::SpeedNotLooking
            | Finding::Crossing
            | Finding::Zebra
            | Finding::RedLight
    )
}

/// What the police decide on a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub finding: Finding,
    /// The impact it turns on (index in the evidence).
    pub lead: usize,
    pub outcome: Outcome,
    pub offence: String,
}

/// Decide a case from the evidence of each of its impacts. Each impact is
/// judged on its own evidence, and a death or serious injury counts
/// against the driver only when that impact was their fault: an
/// unavoidable death in the same collision as an avoidable dog's is not
/// "causing death". The case turns on a death the driver caused, else a
/// serious injury they caused, else the worst finding.
pub fn decide(r: &Rules, limit: i64, evidence: &[Evidence], driver: bool) -> Decision {
    decide_with(r, limit, evidence, &[], driver)
}

/// As [`decide`], where impact `i` followed from the driver going through
/// control `broke[i]` (Section 17; missing: none). An impact that followed
/// from a red light, a zebra or someone crossing is the driver's fault on
/// that alone, whatever the speed or the gap.
pub fn decide_with(
    r: &Rules,
    limit: i64,
    evidence: &[Evidence],
    broke: &[Option<crate::controls::Broke>],
    driver: bool,
) -> Decision {
    let judged: Vec<(usize, Finding)> = evidence
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let f = match broke.get(i).copied().flatten() {
                Some(b) => b.finding(),
                None => finding(r, e, limit),
            };
            (i, f)
        })
        .collect();
    let person = |i: usize, h: Hurt| {
        evidence[i].hurt == h && matches!(evidence[i].actor, Actor::Resident(_))
    };
    let caused = |h: Hurt| {
        judged
            .iter()
            .filter(|(i, f)| at_fault(*f) && person(*i, h))
            .max_by_key(|(_, f)| *f)
            .copied()
    };
    let killed = caused(Hurt::Fatal);
    let serious = caused(Hurt::Serious);
    let worst = judged.iter().max_by_key(|(_, f)| *f).copied();
    let Some((lead, finding)) = killed.or(serious).or(worst) else {
        return Decision {
            finding: Finding::Unavoidable,
            lead: 0,
            outcome: Outcome::NoFurtherAction,
            offence: String::new(),
        };
    };
    let ev = &evidence[lead];
    let speed = matches!(finding, Finding::Speed | Finding::SpeedNotLooking);
    let manner = if (speed && ev.speed_mm_s * 100 >= limit * r.dangerous_pct)
        || finding == Finding::RedLight
    {
        "dangerous"
    } else {
        "careless"
    };
    let speeding = format!(
        "speeding ({} mph in a {} limit)",
        mph(ev.speed_mm_s),
        mph(limit)
    );
    let (outcome, offence) = match finding {
        Finding::Unavoidable | Finding::Open => (Outcome::NoFurtherAction, String::new()),
        Finding::Speeding => (Outcome::Reported, speeding),
        _ if killed.is_some() => (
            if r.arrest_if_killed && driver {
                Outcome::Arrested
            } else {
                Outcome::Reported
            },
            format!("causing death by {manner} driving"),
        ),
        _ if serious.is_some() => (
            Outcome::Reported,
            format!("causing serious injury by {manner} driving"),
        ),
        Finding::Speed => (Outcome::Reported, speeding),
        Finding::RedLight => (
            Outcome::Reported,
            "failing to stop at a red light".to_string(),
        ),
        Finding::Zebra => (
            Outcome::Reported,
            "failing to give way at a zebra crossing".to_string(),
        ),
        _ => (Outcome::Reported, "careless driving".to_string()),
    };
    Decision {
        finding,
        lead,
        outcome,
        offence,
    }
}

impl World {
    // ------------------------------------------------------- fixture hooks

    /// Test and fixture hook: `rid` drives to `dest` now at `mm_s` (not the
    /// usual speed).
    #[doc(hidden)]
    pub fn drive_now_at(
        &mut self,
        rid: ResidentId,
        dest: PlaceId,
        mm_s: i64,
    ) -> Result<(), String> {
        self.drive_now(rid, dest)?;
        let car = self
            .transport
            .driven_by(rid)
            .ok_or_else(|| "no car".to_string())?;
        self.speed_up(car, mm_s)
    }

    /// Test and fixture hook: car `v`, being driven, goes at `mm_s` for the
    /// rest of this drive.
    #[doc(hidden)]
    pub fn speed_up(&mut self, v: VehicleId, mm_s: i64) -> Result<(), String> {
        let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
            return Err("nobody is driving it".into());
        };
        let id = MoverId::Car(v);
        let m = self.traffic.mover(id).cloned().ok_or("not on the road")?;
        let ResState::Driving(trip) = self.resident(rid).state.clone() else {
            return Err("not driving".into());
        };
        self.set_motion(id, &trip.route, m.start, m.waited, mm_s, m.length_mm);
        Ok(())
    }

    /// Test and fixture hook: the driver of car `v` stops looking at the
    /// road (does not brake for anyone in it) until a collision.
    #[doc(hidden)]
    pub fn stop_looking(&mut self, v: VehicleId) {
        if let Err(i) = self.police.not_looking.binary_search(&v) {
            self.police.not_looking.insert(i, v);
        }
    }

    pub(crate) fn looking(&self, id: MoverId) -> bool {
        match id {
            MoverId::Car(v) => {
                self.police.not_looking.is_empty()
                    || self.police.not_looking.binary_search(&v).is_err()
            }
            _ => true,
        }
    }

    // ------------------------------------------------------- evidence

    /// What can be seen of impact `inc` as it happens (before the vehicle
    /// stops).
    pub(crate) fn evidence_of(&self, inc: IncidentId, hurt: Hurt) -> Evidence {
        let i = self.contact.incidents[inc.index()].clone();
        let m = self.traffic.mover(i.vehicle);
        let speed = m.map(|m| m.speed).unwrap_or(i.vehicle_mm_s);
        let braked = m
            .and_then(|m| m.brake.as_ref())
            .is_some_and(|b| b.at <= i.at);
        let fault = self
            .fault_of(i.actor, i.at)
            .map(|k| &self.contact.faults[k]);
        let gap_mm = fault.and_then(|f| {
            let to_kerb = f.path[0].dist_mm(f.path[1]);
            let seen = f.start + ((to_kerb + f.speed - 1) / f.speed.max(1)) as Tick;
            let d_seen = self.mover_mm_at(i.vehicle, seen)?;
            let d0 = self.mover_mm_at(i.vehicle, i.at)?;
            let d1 = self.mover_mm_at(i.vehicle, i.at + 1).unwrap_or(d0);
            Some(d0 + (d1 - d0) * i.at_milli as i64 / 1000 - d_seen)
        });
        let doing = match fault {
            Some(f) => f.kind.label().to_string(),
            None => i.cause.clone(),
        };
        Evidence {
            incident: inc,
            actor: i.actor,
            hurt,
            speed_mm_s: speed,
            impact_mm_s: i.vehicle_mm_s,
            braked,
            looking: self.looking(i.vehicle),
            gap_mm,
            doing,
            place: i.place.clone(),
        }
    }

    /// Keep `ev` with case `ci` (its investigation starts with the first).
    pub(crate) fn keep_evidence(&mut self, ci: usize, ev: Evidence) {
        let case = self.emergency.cases[ci].id;
        let vehicle = self.emergency.cases[ci].vehicle;
        let k = match self.investigation_of(case) {
            Some(k) => k,
            None => {
                let driver = match vehicle {
                    MoverId::Car(v) => match self.transport.vehicles[v.index()].state {
                        VehicleState::Driven(d) => Some(d),
                        _ => None,
                    },
                    _ => None,
                };
                self.police.investigations.push(Investigation {
                    case,
                    vehicle,
                    driver,
                    limit_mm_s: LIMIT_MM_S,
                    evidence: vec![],
                    finding: Finding::Open,
                    outcome: Outcome::Open,
                    offence: String::new(),
                    reason: String::new(),
                    decided: None,
                    custody_until: 0,
                    released: None,
                });
                self.police.investigations.len() - 1
            }
        };
        self.police.investigations[k].evidence.push(ev);
    }

    pub fn investigation_of(&self, case: CaseId) -> Option<usize> {
        self.police
            .investigations
            .iter()
            .rposition(|v| v.case == case)
    }

    // ------------------------------------------------------- deciding

    /// What evidence `ev` says about the driver (with the limit `limit`).
    pub fn finding_of(&self, ev: &Evidence, limit: i64) -> Finding {
        finding(&self.police.rules, ev, limit)
    }

    /// The reason for finding `f` on `ev`, in words.
    fn reason_of(&self, f: Finding, ev: &Evidence, limit: i64, driver: &str) -> String {
        let who = self.actor_name(ev.actor);
        if let Some(b) = self.breach_of(ev.incident) {
            let place = &b.place;
            let doing = &ev.doing;
            return match f {
                Finding::RedLight => format!(
                    "{driver} {} {place} and hit {who}, who was {doing}: the car should have stopped at the line",
                    b.broke.label()
                ),
                Finding::Zebra => format!(
                    "{driver} did not stop for {who} at the zebra {place}: people on a zebra, or stepping onto it, have priority"
                ),
                _ => format!(
                    "{driver} drove on {place} while {who} was {doing}: people already crossing have priority (and turning traffic gives way to them, Highway Code rule H2)"
                ),
            };
        }
        let gap = ev
            .gap_mm
            .map(|g| format!("{} m ahead", (g + 500) / 1000))
            .unwrap_or_else(|| "close ahead".into());
        let at_limit = (stop_mm(limit) + 500) / 1000;
        let own = (stop_mm(ev.speed_mm_s) + 500) / 1000;
        match f {
            Finding::Speed | Finding::SpeedNotLooking => format!(
                "{driver} was driving at {} mph in a {} limit. {who} {} {gap}: at {} mph the car would have stopped in {at_limit} m; at {} it needed {own} m{}",
                mph(ev.speed_mm_s),
                mph(limit),
                ev.doing,
                mph(limit),
                mph(ev.speed_mm_s),
                if f == Finding::SpeedNotLooking {
                    ", and it did not brake"
                } else {
                    ""
                }
            ),
            Finding::Speeding => format!(
                "{driver} was driving at {} mph in a {} limit, but {who} {} {gap}: even at {} mph the car needed {at_limit} m to stop, so the speed did not cause it",
                mph(ev.speed_mm_s),
                mph(limit),
                ev.doing,
                mph(limit)
            ),
            Finding::NotLooking => format!(
                "{driver} did not brake for {who}, who {} {gap}; the car could have stopped in {own} m",
                ev.doing
            ),
            _ => format!(
                "{who} {} {gap}; {driver} was within the limit ({} mph) and needed {own} m to stop: it could not be avoided",
                ev.doing,
                mph(ev.speed_mm_s)
            ),
        }
    }

    /// The police have finished at the scene of case `ci` (police car
    /// `u`): decide, tell the driver, and arrest if the rules say so.
    pub(crate) fn investigate(&mut self, ci: usize, u: ResponderId) {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        let Some(k) = self.investigation_of(case) else {
            return;
        };
        if self.police.investigations[k].finding != Finding::Open {
            return;
        }
        let v = self.police.investigations[k].clone();
        let limit = v.limit_mm_s;
        let driver_name = v
            .driver
            .map(|d| self.resident(d).name.clone())
            .unwrap_or_else(|| "the driver".into());
        let broke: Vec<Option<crate::controls::Broke>> = v
            .evidence
            .iter()
            .map(|e| self.breach_of(e.incident).map(|b| b.broke))
            .collect();
        let d = decide_with(
            &self.police.rules,
            limit,
            &v.evidence,
            &broke,
            v.driver.is_some(),
        );
        let (finding, outcome, offence) = (d.finding, d.outcome, d.offence);
        let ev = v.evidence[d.lead].clone();
        let reason = self.reason_of(finding, &ev, limit, &driver_name);
        let inv = &mut self.police.investigations[k];
        inv.finding = finding;
        inv.outcome = outcome;
        inv.offence = offence.clone();
        inv.reason = reason.clone();
        inv.decided = Some(now);
        let st = &mut self.police.stats;
        st.investigations += 1;
        match outcome {
            Outcome::NoFurtherAction => st.no_further_action += 1,
            Outcome::Reported => st.reported += 1,
            Outcome::Arrested => st.arrested += 1,
            Outcome::Open => {}
        }
        self.case_note(ci, format!("the police found: {reason}"));
        match outcome {
            Outcome::NoFurtherAction => {
                self.case_note(ci, format!("no further action against {driver_name}"));
                if let Some(d) = v.driver {
                    self.residents[d.index()]
                        .exception(now, "the police took no further action".to_string());
                }
            }
            Outcome::Reported => {
                self.case_note(ci, format!("{driver_name} reported for {offence}"));
                if let Some(d) = v.driver {
                    self.residents[d.index()]
                        .exception(now, format!("reported by the police for {offence}"));
                }
            }
            Outcome::Arrested => self.arrest(ci, k, u, &offence),
            Outcome::Open => {}
        }
        if let MoverId::Car(car) = v.vehicle {
            self.police.not_looking.retain(|o| *o != car);
        }
    }

    /// The driver of case `ci` is arrested by police car `u`; their car is
    /// seized and the recovery truck called.
    fn arrest(&mut self, ci: usize, k: usize, u: ResponderId, offence: &str) {
        let now = self.tick;
        let Some(d) = self.police.investigations[k].driver else {
            return;
        };
        let case = self.emergency.cases[ci].id;
        let name = self.resident(d).name.clone();
        // The car stays where it stopped until the truck takes it.
        if let MoverId::Car(car) = self.emergency.cases[ci].vehicle {
            self.transport.vehicles[car.index()].state = VehicleState::Held(case);
            self.police.seizures.push(Seizure {
                vehicle: car,
                case,
                state: Seized::AtScene,
                truck: None,
                until: 0,
            });
            self.police.stats.seized += 1;
            self.emergency.cases[ci].needs.push(Need {
                service: Service::Recovery,
                for_who: None,
                state: NeedState::Waiting,
                unit: None,
                asked: now,
                sent: None,
                arrived: None,
                why: String::new(),
            });
            self.case_note(
                ci,
                format!("{name}'s car seized for examination; the recovery truck called"),
            );
        }
        // The driver goes in the police car.
        let pos = self.emergency.cases[ci].scene.pos;
        self.emergency.cases[ci].casualties.push(Casualty {
            actor: Actor::Resident(d),
            incident: None,
            hurt: Hurt::Unhurt,
            state: CasState::Down,
            pos,
            unit: None,
            until: 0,
        });
        let kk = self.emergency.cases[ci].casualties.len() - 1;
        self.board_responder(ci, kk, u);
        let r = &mut self.residents[d.index()];
        r.last_note = format!("arrested on suspicion of {offence}");
        r.exception(now, format!("arrested on suspicion of {offence}"));
        self.tell_family(
            Actor::Resident(d),
            &format!(
                "was arrested after a collision on {}",
                self.emergency.cases[ci].scene.road
            ),
            30,
        );
        let unit = self.emergency.responders[u.index()].name.clone();
        self.case_note(
            ci,
            format!("{name} arrested on suspicion of {offence}; taken in the {unit} to custody in the towns"),
        );
        self.dispatch_waiting();
    }

    /// Is `a` aboard or held because they were arrested (not hurt)?
    pub fn arrested_in(&self, case: CaseId, a: Actor) -> bool {
        let Actor::Resident(r) = a else {
            return false;
        };
        self.investigation_of(case).is_some_and(|k| {
            let v = &self.police.investigations[k];
            v.outcome == Outcome::Arrested && v.driver == Some(r)
        })
    }

    /// An arrested person handed over at custody in the towns: held for
    /// some hours (the case's casualty `x`).
    pub(crate) fn hold_in_custody(&mut self, ci: usize, k: usize) -> Tick {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        let (lo, hi) = self.police.rules.custody_hours;
        let mut rng = SimRng::stream(self.seed, "custody", case.0 as u64);
        let hours = rng.range(lo, hi + 1) as u64;
        let until = now + hours * TICKS_PER_HOUR;
        if let Some(j) = self.investigation_of(case) {
            self.police.investigations[j].custody_until = until;
        }
        let a = self.emergency.cases[ci].casualties[k].actor;
        if let Actor::Resident(r) = a {
            self.residents[r.index()].last_note =
                format!("in police custody in the towns until {}", fmt_hm(until));
        }
        let who = self.actor_name(a);
        self.case_note(
            ci,
            format!("{who} in police custody until {}", fmt_hm(until)),
        );
        until
    }

    /// Released at the end of custody (casualty `k` of `ci`, now waiting to
    /// be brought home).
    pub(crate) fn released(&mut self, ci: usize, k: usize) {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        if let Some(j) = self.investigation_of(case) {
            self.police.investigations[j].released = Some(now);
        }
        let a = self.emergency.cases[ci].casualties[k].actor;
        if let Actor::Resident(r) = a {
            let res = &mut self.residents[r.index()];
            res.exception(now, "released under investigation".to_string());
            res.last_note = "released under investigation, waiting to be taken home".into();
        }
        let who = self.actor_name(a);
        self.case_note(ci, format!("{who} released under investigation"));
    }

    // ------------------------------------------------------- the seized car

    pub(crate) fn car_held_by(&self, v: VehicleId, case: CaseId) -> bool {
        self.police
            .seizures
            .iter()
            .any(|s| s.vehicle == v && s.case == case && !s.state.done())
    }

    fn seizure_of_case(&self, case: CaseId) -> Option<usize> {
        self.police.seizures.iter().position(|s| s.case == case)
    }

    /// The truck towing a car (to the compound or home), if `u` is.
    pub fn towing(&self, u: ResponderId) -> Option<VehicleId> {
        self.police
            .seizures
            .iter()
            .find(|s| s.truck == Some(u) && matches!(s.state, Seized::OnTruck | Seized::Returning))
            .map(|s| s.vehicle)
    }

    /// The recovery truck has finished loading at the scene of case `ci`.
    pub(crate) fn car_loaded(&mut self, ci: usize, u: ResponderId) {
        let case = self.emergency.cases[ci].id;
        let Some(s) = self.seizure_of_case(case) else {
            return;
        };
        if self.police.seizures[s].state != Seized::AtScene {
            return;
        }
        let v = self.police.seizures[s].vehicle;
        self.end_motion(MoverId::Car(v));
        self.emergency.cases[ci]
            .scene
            .held
            .retain(|h| h.mover != MoverId::Car(v));
        let sz = &mut self.police.seizures[s];
        sz.state = Seized::OnTruck;
        sz.truck = Some(u);
        let name = self.emergency.responders[u.index()].name.clone();
        self.case_note(
            ci,
            format!("{name} loaded the car and is taking it to the police compound"),
        );
    }

    /// Truck `u` reached the towns: a car it tows goes into the compound.
    pub(crate) fn car_to_compound(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(s) = self
            .police
            .seizures
            .iter()
            .position(|s| s.truck == Some(u) && s.state == Seized::OnTruck)
        else {
            return;
        };
        let case = self.police.seizures[s].case;
        let (lo, hi) = self.police.rules.compound_days;
        let mut rng = SimRng::stream(self.seed, "compound", case.0 as u64);
        let days = rng.range(lo, hi + 1) as u64;
        let until = (now / TICKS_PER_DAY + days) * TICKS_PER_DAY + crate::emergency::DISCHARGE_AT;
        let sz = &mut self.police.seizures[s];
        sz.state = Seized::Compound;
        sz.truck = None;
        sz.until = until;
        self.case_note(
            case.index(),
            format!("the car is in the police compound until {}", fmt_hm(until)),
        );
        self.case_rewake(case.index());
    }

    /// When case `ci`'s seized car is next due (out of the compound).
    pub(crate) fn seizure_due(&self, ci: usize) -> Option<Tick> {
        let case = self.emergency.cases[ci].id;
        let s = &self.police.seizures[self.seizure_of_case(case)?];
        (s.state == Seized::Compound).then_some(s.until)
    }

    /// Case `ci`'s car is due out of the compound: the truck brings it home
    /// when one is free.
    pub(crate) fn return_cars(&mut self, ci: usize) {
        let now = self.tick;
        let case = self.emergency.cases[ci].id;
        let Some(s) = self.seizure_of_case(case) else {
            return;
        };
        let sz = &self.police.seizures[s];
        if sz.state != Seized::Compound || sz.until > now {
            return;
        }
        if self.owner_gone(sz.vehicle) {
            self.sell_held_car(s);
            return;
        }
        let Some(u) = self.free_responder(Service::Recovery) else {
            return;
        };
        let sz = &mut self.police.seizures[s];
        sz.state = Seized::Returning;
        sz.truck = Some(u);
        self.send_truck_home(u, case, s as u32);
        let name = self.emergency.responders[u.index()].name.clone();
        self.case_note(
            ci,
            format!("{name} bringing the car home from the police compound"),
        );
    }

    /// Where truck `u` is taking a car home, if it is.
    pub(crate) fn car_home_of(&self, u: ResponderId) -> Option<PlaceId> {
        let r = &self.emergency.responders[u.index()];
        let j = r.job.as_ref()?;
        if !j.home || j.need != RETURN_CAR {
            return None;
        }
        let s = self.police.seizures.get(j.who as usize)?;
        let owner = self.transport.vehicles[s.vehicle.index()].owner;
        Some(self.households[owner.index()].home)
    }

    /// Truck `u` at home: the car is parked there and back with its owner.
    pub(crate) fn car_returned(&mut self, u: ResponderId, home: PlaceId) {
        let Some(s) = self
            .police
            .seizures
            .iter()
            .position(|s| s.truck == Some(u) && s.state == Seized::Returning)
        else {
            return;
        };
        let v = self.police.seizures[s].vehicle;
        let case = self.police.seizures[s].case;
        // The household ended while it was on its way: sold instead.
        if self.owner_gone(v) {
            self.sell_held_car(s);
            return;
        }
        let sz = &mut self.police.seizures[s];
        sz.state = Seized::Returned;
        sz.truck = None;
        self.transport.vehicles[v.index()].state = VehicleState::Parked(home);
        self.police.stats.returned += 1;
        let owner = self.transport.vehicles[v.index()].owner;
        let now = self.tick;
        for m in self.households[owner.index()].members.clone() {
            self.residents[m.index()].exception(now, "the car came back from the police compound");
        }
        self.case_note(case.index(), "the car was brought home".to_string());
    }

    /// Has the household that owns `v` ended (with no family to pass it
    /// to: an heir would own it by now)?
    fn owner_gone(&self, v: VehicleId) -> bool {
        let owner = self.transport.vehicles[v.index()].owner;
        self.households[owner.index()].members.is_empty()
    }

    /// Seizure `s`'s car is released but its household has ended: it is
    /// sold, like the household's other cars.
    fn sell_held_car(&mut self, s: usize) {
        let (v, case) = (
            self.police.seizures[s].vehicle,
            self.police.seizures[s].case,
        );
        let sz = &mut self.police.seizures[s];
        sz.state = Seized::Sold;
        sz.truck = None;
        let c = &mut self.transport.vehicles[v.index()];
        c.state = VehicleState::Gone;
        c.commuter = None;
        c.note = "sold when the police released it: the household had ended".into();
        self.case_note(
            case.index(),
            "the car was sold when the police released it: its household had ended".to_string(),
        );
    }

    /// "Held by the police: in the compound until Day 12 10:00".
    pub fn held_car_line(&self, v: VehicleId) -> String {
        let Some(s) = self
            .police
            .seizures
            .iter()
            .rev()
            .find(|s| s.vehicle == v && !s.state.done())
        else {
            return "held by the police".into();
        };
        match s.state {
            Seized::AtScene => format!("seized by the police, at the scene of {}", s.case),
            Seized::OnTruck => "seized by the police, on the recovery truck".into(),
            Seized::Compound => format!("in the police compound until {}", fmt_hm(s.until)),
            Seized::Returning => "on the recovery truck, coming home".into(),
            Seized::Returned => "parked at home".into(),
            Seized::Sold => "sold".into(),
        }
    }

    // ------------------------------------------------------- inspection

    /// Panel lines for case `case`'s investigation.
    pub fn investigation_line(&self, case: CaseId) -> Option<String> {
        let v = &self.police.investigations[self.investigation_of(case)?];
        Some(match v.outcome {
            Outcome::Open => "Police: under investigation".to_string(),
            Outcome::NoFurtherAction => format!("Police: no further action. {}", v.reason),
            Outcome::Reported => format!("Police: reported for {}. {}", v.offence, v.reason),
            Outcome::Arrested => format!(
                "Police: arrested on suspicion of {}{}. {}",
                v.offence,
                match v.released {
                    Some(t) => format!(", released under investigation at {}", fmt_hm(t)),
                    None => String::new(),
                },
                v.reason
            ),
        })
    }

    pub fn police_lines(&self) -> Vec<String> {
        let s = &self.police.stats;
        if s.investigations == 0 {
            return vec![];
        }
        vec![format!(
            "Police: {} investigation{}; {} no further action, {} reported, {} arrested; {} car{} seized, {} returned",
            s.investigations,
            if s.investigations == 1 { "" } else { "s" },
            s.no_further_action,
            s.reported,
            s.arrested,
            s.seized,
            if s.seized == 1 { "" } else { "s" },
            s.returned
        )]
    }

    /// Checks: every held car is held by its case's seizure and is where
    /// that says; every arrest has its driver in custody or released.
    pub fn police_violations(&self) -> Vec<String> {
        let mut out = Vec::new();
        for s in &self.police.seizures {
            let st = self.transport.vehicles[s.vehicle.index()].state;
            let on_road = self.traffic.mover(MoverId::Car(s.vehicle)).is_some();
            let ok = match s.state {
                Seized::AtScene => st == VehicleState::Held(s.case) && on_road,
                Seized::OnTruck | Seized::Returning => {
                    st == VehicleState::Held(s.case)
                        && !on_road
                        && s.truck.is_some_and(|u| {
                            self.emergency.responders[u.index()].phase != Stage::Base
                        })
                }
                Seized::Compound => st == VehicleState::Held(s.case) && !on_road,
                Seized::Returned => st != VehicleState::Held(s.case),
                Seized::Sold => st == VehicleState::Gone,
            };
            if !ok {
                out.push(format!(
                    "{} seized in {} is {:?} but the car is {:?}",
                    s.vehicle, s.case, s.state, st
                ));
            }
        }
        for v in &self.police.investigations {
            if v.outcome != Outcome::Arrested {
                continue;
            }
            let Some(d) = v.driver else { continue };
            let st = &self.resident(d).state;
            let held = matches!(st, ResState::Care { case } if *case == v.case);
            if v.released.is_none() && !held {
                out.push(format!("{d} was arrested in {} but is not held", v.case));
            }
        }
        out
    }
}

/// The task for a truck bringing seizure `s` home.
pub(crate) fn return_task(case: CaseId, s: u32) -> Task {
    Task {
        case,
        home: true,
        need: RETURN_CAR,
        who: s,
    }
}
