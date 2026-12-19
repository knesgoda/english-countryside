//! What a collision does to the people in it, and the emergency services
//! (SYS-27 COL-02/03, COL-06's harm setting; T-31 G2 part 1).
//!
//! - **Harm is a setting** (`SetHarm`), off in older worlds: with it off a
//!   contact is recorded as at G1 and nobody is hurt.
//! - **Outcome.** An impact (faster than the harmless limit) is drawn once,
//!   when it happens: minor, serious or fatal, from the speed between them,
//!   who was hit and their age, with seeded uncertainty (`injury` stream,
//!   keyed by the incident).
//! - **The scene.** Everyone a vehicle hits in one collision is one case.
//!   The person or dog stops where they were hit; whoever was walking with
//!   them stays with them; the vehicle brakes as hard as it can and stays.
//!   Other traffic stops short of the scene in each direction and waits.
//! - **The call.** The driver calls 999 a minute later, for an ambulance for
//!   each person hurt, the police for a serious or fatal injury or a dog
//!   killed, and the animal rescue van for a hurt dog or one left alone.
//! - **Responders** are real vehicles of county services in the towns
//!   (`crate::responders`): sent when free, otherwise the call waits and
//!   says why; they drive to the boundary and then by the real road route.
//! - **Afterwards.** Minor injuries are treated at the scene and the person
//!   goes on; serious ones go to hospital in the towns and come home by
//!   ambulance days later; a death is recorded once, in the lifecycle. Hurt
//!   dogs go to the vet and are brought home. The scene is cleared when
//!   nobody is left down in the road and every service has finished there.
//!
//! Everything here happens when the contact check finds the impact, which
//! (with harm on and anyone in the road near a vehicle) is the end of the
//! tick it happened in, however the run is split up.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{fmt_clock, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Route, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

/// The driver calls 999 this long after the impact.
pub const REPORT: Tick = MIN;
/// A call waiting for a vehicle or a road looks again this often.
pub const RETRY: Tick = 5 * MIN;
/// A hold with no end yet (released by name).
pub const HOLD: Tick = u64::MAX / 4;
/// Other traffic stops this far short of the scene, in a line behind.
pub const CORDON_MM: i64 = 30_000;
/// Emergency vehicles pull up this far short of the scene, one behind
/// another.
pub const BAY_MM: i64 = 8_000;
/// Time at the scene.
pub const TREAT_MINOR: Tick = 20 * MIN;
pub const TREAT_SERIOUS: Tick = 25 * MIN;
pub const CONFIRM_DEATH: Tick = 10 * MIN;
pub const POLICE_SERIOUS: Tick = 45 * MIN;
pub const POLICE_FATAL: Tick = 90 * MIN;
pub const POLICE_DOG: Tick = 30 * MIN;
pub const VAN_AT_SCENE: Tick = 10 * MIN;
/// Days in hospital for a serious injury, and at the vet.
pub const HOSPITAL_DAYS: (i64, i64) = (3, 10);
pub const VET_DAYS_SERIOUS: (i64, i64) = (2, 5);
pub const VET_DAYS_MINOR: i64 = 1;
/// Discharged at this time of day.
pub const DISCHARGE_AT: Tick = 10 * TICKS_PER_HOUR;

/// Chance (per thousand) of a severe injury or worse, and of death, by
/// impact speed (tenths of a mph). Severe: Tefft (2011), AAA Foundation for
/// Traffic Safety: 10% at 16 mph, 25% at 23, 50% at 31, 75% at 39, 90% at
/// 46. Death: UK figures (Richards 2010, DfT Road Safety Web Publication
/// 16, as cited by the NI Assembly research paper on speed): about 9% at 30
/// mph and 50% at 40, on a logistic curve through those two (1% at 20, 3%
/// at 25, 24% at 35, 76% at 45, 91% at 50). Section 70 moved death from
/// Tefft's US curve (20% at 30 mph), which made deaths about ten times
/// GB's share of pedestrian casualties. Ends are joined to 0 and 1,000 in
/// straight lines (provisional).
const SEVERE: [(i64, i64); 8] = [
    (45, 0),
    (160, 100),
    (230, 250),
    (310, 500),
    (390, 750),
    (460, 900),
    (600, 990),
    (800, 1000),
];
const DEATH: [(i64, i64); 11] = [
    (100, 0),
    (150, 3),
    (200, 10),
    (250, 30),
    (300, 90),
    (350, 240),
    (400, 500),
    (450, 760),
    (500, 910),
    (600, 990),
    (800, 1000),
];

/// How badly someone was hurt (COL-02 outcome classes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hurt {
    Unhurt,
    Minor,
    Serious,
    Fatal,
}
persist_unit_enum!(Hurt {
    Unhurt = 0,
    Minor = 1,
    Serious = 2,
    Fatal = 3
});

impl Hurt {
    pub fn label(self) -> &'static str {
        match self {
            Hurt::Unhurt => "unhurt",
            Hurt::Minor => "minor injury",
            Hurt::Serious => "serious injury",
            Hurt::Fatal => "killed",
        }
    }
}

/// A county emergency service based in the towns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Service {
    Ambulance,
    Police,
    AnimalRescue,
    /// The county's contracted recovery truck (a seized car).
    Recovery,
    /// A fire engine: the county's from the towns, or a village station's
    /// (Section 33, `crate::fire`).
    Fire,
    /// An ambulance answering a 999 medical call, or bringing a patient
    /// home (Section 34, `crate::medical`). Kept apart from the collision
    /// fleet (`Ambulance`) in this build.
    Medical,
}
persist_unit_enum!(Service {
    Ambulance = 0,
    Police = 1,
    AnimalRescue = 2,
    Recovery = 3,
    Fire = 4,
    Medical = 5
});

impl Service {
    pub fn label(self) -> &'static str {
        match self {
            Service::Ambulance => "an ambulance",
            Service::Police => "the police",
            Service::AnimalRescue => "the animal rescue van",
            Service::Recovery => "the recovery truck",
            Service::Fire => "a fire engine",
            Service::Medical => "an ambulance",
        }
    }
}

/// Where someone hurt (or with someone hurt) is in their case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CasState {
    /// Stopped at the scene: down in the road, or staying with someone who
    /// is.
    Down,
    /// Treated at the scene and gone on their way (or helped up and on).
    OnTheirWay,
    /// In an emergency vehicle.
    Aboard,
    /// In hospital, or at the vet, until `until`.
    Away,
    /// Ready to come home, waiting for transport.
    Waiting,
    /// Back home.
    Home,
    Died,
}
persist_unit_enum!(CasState {
    Down = 0,
    OnTheirWay = 1,
    Aboard = 2,
    Away = 3,
    Waiting = 4,
    Home = 5,
    Died = 6
});

/// Someone in a case: hit, or stopped with someone who was (`Unhurt`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Casualty {
    pub actor: Actor,
    /// The incident they were hit in (None: not hit, with someone who was,
    /// or a dog left at the scene).
    pub incident: Option<IncidentId>,
    pub hurt: Hurt,
    pub state: CasState,
    /// Where they stopped.
    pub pos: PosMm,
    /// The vehicle they are in or that is taking them home.
    pub unit: Option<ResponderId>,
    /// Out of hospital or the vet at (state `Away`).
    pub until: Tick,
}
persist_struct!(Casualty {
    actor,
    incident,
    hurt,
    state,
    pos,
    unit,
    until
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeedState {
    /// No vehicle sent yet (`why` says why).
    Waiting,
    Sent,
    /// At the scene.
    Working,
    Done,
}
persist_unit_enum!(NeedState {
    Waiting = 0,
    Sent = 1,
    Working = 2,
    Done = 3
});

/// One vehicle a call asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub service: Service,
    /// Ambulances: the casualty it is for (index in the case).
    pub for_who: Option<u32>,
    pub state: NeedState,
    pub unit: Option<ResponderId>,
    pub asked: Tick,
    pub sent: Option<Tick>,
    pub arrived: Option<Tick>,
    pub why: String,
}
persist_struct!(Need {
    service,
    for_who,
    state,
    unit,
    asked,
    sent,
    arrived,
    why
});

/// A vehicle stopped short of a scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub mover: MoverId,
    /// Which way along the scene's edge it was going (from `a` to `b`).
    pub forward: bool,
    /// An emergency vehicle pulled up beside the scene (not in the line).
    pub bay: bool,
    pub length_mm: i64,
}
persist_struct!(Held {
    mover,
    forward,
    bay,
    length_mm
});

/// Where a collision happened, on the road network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    pub edge: EdgeId,
    /// Distance from the edge's `a` end (mm).
    pub off_mm: i64,
    pub pos: PosMm,
    pub road: String,
    pub cleared: Option<Tick>,
    pub held: Vec<Held>,
}
persist_struct!(Scene {
    edge,
    off_mm,
    pos,
    road,
    cleared,
    held
});

/// One line of a case's story.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub at: Tick,
    pub text: String,
}
persist_struct!(Note { at, text });

/// One collision: the vehicle, everyone it hit (and who was with them),
/// the call and the vehicles sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub id: CaseId,
    pub vehicle: MoverId,
    /// The vehicle as it was named then ("Jo Driver's car").
    pub by: String,
    pub at: Tick,
    pub reported: Option<Tick>,
    pub scene: Scene,
    pub casualties: Vec<Casualty>,
    pub needs: Vec<Need>,
    /// Stamp of the pending case step; older ones are ignored.
    pub step: u64,
    pub notes: Vec<Note>,
}
persist_struct!(Case {
    id,
    vehicle,
    by,
    at,
    reported,
    scene,
    casualties,
    needs,
    step,
    notes
});

impl Case {
    pub fn open(&self) -> bool {
        self.scene.cleared.is_none()
    }
    pub fn worst(&self) -> Hurt {
        self.casualties
            .iter()
            .filter(|c| c.incident.is_some())
            .map(|c| c.hurt)
            .max()
            .unwrap_or(Hurt::Unhurt)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Free, at its base in the towns.
    Base,
    /// The crew getting going (or collecting a patient in the towns).
    Mobilising,
    /// On the county road to the boundary.
    ToBoundary,
    /// On the village roads.
    Driving,
    /// Waiting at the boundary: no road to where it is going.
    Held,
    /// At the scene, working.
    OnScene,
    /// Handing someone over at their home.
    AtHome,
    /// On the county road back to the towns.
    ToTowns,
    /// Handing over at the hospital or the vet.
    Handover,
    /// One of the next county's, on its way back there when it has
    /// finished (`crate::aid`).
    ToBase,
}
persist_unit_enum!(Stage {
    Base = 0,
    Mobilising = 1,
    ToBoundary = 2,
    Driving = 3,
    Held = 4,
    OnScene = 5,
    AtHome = 6,
    ToTowns = 7,
    Handover = 8,
    ToBase = 9
});

/// Where a responder's current leg on the village roads goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest {
    /// To the scene (it stops beside it).
    Scene,
    /// On to the end of the road it stopped on, after the scene.
    Onward,
    /// To a home (handing someone over).
    Home(PlaceId),
    /// Back to the county boundary.
    Boundary,
    /// A fire engine to a fire at this home (Section 33).
    Fire(PlaceId),
    /// A fire engine back to its village station.
    Station(PlaceId),
    /// An ambulance to a 999 medical call at this place (Section 34).
    Patient(PlaceId),
}

impl ec_sim_core::Persist for Dest {
    fn save(&self, e: &mut Enc) {
        match self {
            Dest::Scene => e.tag("scene"),
            Dest::Onward => e.tag("onward"),
            Dest::Home(p) => {
                e.tag("home");
                e.put(p)
            }
            Dest::Boundary => e.tag("boundary"),
            Dest::Fire(p) => {
                e.tag("fire");
                e.put(p)
            }
            Dest::Station(p) => {
                e.tag("station");
                e.put(p)
            }
            Dest::Patient(p) => {
                e.tag("patient");
                e.put(p)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "scene" => Dest::Scene,
            "onward" => Dest::Onward,
            "home" => Dest::Home(d.get()?),
            "boundary" => Dest::Boundary,
            "fire" => Dest::Fire(d.get()?),
            "station" => Dest::Station(d.get()?),
            "patient" => Dest::Patient(d.get()?),
            t => return Err(DecodeError(format!("bad destination `{t}`"))),
        })
    }
}

/// What a responder is doing: a case's scene (need `need`), or taking
/// casualty `who` of a case home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub case: CaseId,
    pub home: bool,
    pub need: u32,
    pub who: u32,
}
persist_struct!(Task {
    case,
    home,
    need,
    who
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub route: Route,
    pub depart: Tick,
    pub dest: Dest,
}
persist_struct!(Leg {
    route,
    depart,
    dest
});

/// An ambulance, police car or animal rescue van of a county service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Responder {
    pub id: ResponderId,
    pub service: Service,
    pub name: String,
    pub phase: Stage,
    pub job: Option<Task>,
    /// The end of the current timed phase.
    pub until: Tick,
    /// On blue lights.
    pub blue: bool,
    /// On the map, standing at (between legs).
    pub at: Option<NodeId>,
    pub leg: Option<Leg>,
    /// Pulling up beside the scene: comes to rest at `until`.
    pub arriving: bool,
    /// People and dogs aboard.
    pub carrying: Vec<Actor>,
    /// Dogs to drop at home on the way back: (dog, home).
    pub drops: Vec<(Actor, PlaceId)>,
    pub step: u64,
    pub note: String,
    pub jobs: u32,
    pub driven_m: i64,
}
persist_struct!(Responder {
    id,
    service,
    name,
    phase,
    job,
    until,
    blue,
    at,
    leg,
    arriving,
    carrying,
    drops,
    step,
    note,
    jobs,
    driven_m
});

/// Counts for evidence and panels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmergencyStats {
    /// Impacts with harm on, and their outcomes (people and dogs).
    pub impacts: u32,
    pub minor: u32,
    pub serious: u32,
    pub fatal: u32,
    pub calls: u32,
    /// Vehicles asked for, and those that had to wait to be sent.
    pub asked: u32,
    pub waited: u32,
    /// Call to arrival, summed over every arrival at a scene.
    pub response_ticks: u64,
    pub arrivals: u32,
    pub admitted: u32,
    pub home_again: u32,
}
persist_struct!(EmergencyStats {
    impacts,
    minor,
    serious,
    fatal,
    calls,
    asked,
    waited,
    response_ticks,
    arrivals,
    admitted,
    home_again
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Emergency {
    /// People and dogs can be hurt (COL-06): off in older worlds.
    pub harm: bool,
    pub cases: Vec<Case>,
    pub responders: Vec<Responder>,
    /// Dogs not at home because of a case (at the scene, in the van, at the
    /// vet), sorted.
    pub dogs_away: Vec<DogId>,
    pub stats: EmergencyStats,
    /// Fixture hook (T-31 scripted injuries): the outcomes of the next
    /// impacts, in order, instead of the draw. Empty in play.
    pub scripted: Vec<Hurt>,
}
persist_struct!(Emergency {
    harm,
    cases,
    responders,
    dogs_away,
    stats,
    scripted
});

/// The vehicles this part of the county can call on (provisional).
const FLEET: [(Service, &str); 4] = [
    (Service::Ambulance, "Ambulance 1"),
    (Service::Ambulance, "Ambulance 2"),
    (Service::Police, "Police car"),
    (Service::AnimalRescue, "Animal rescue van"),
];

/// Chance per thousand at `mph10` on a curve.
fn on_curve(curve: &[(i64, i64)], mph10: i64) -> i64 {
    if mph10 <= curve[0].0 {
        return curve[0].1;
    }
    for w in curve.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if mph10 <= x1 {
            return y0 + (y1 - y0) * (mph10 - x0) / (x1 - x0);
        }
    }
    curve[curve.len() - 1].1
}

/// mm/s to tenths of a mph.
pub fn mph10(mm_s: i64) -> i64 {
    mm_s * 10 * 3600 / 1_609_344
}

/// The chances (per thousand) of a severe injury or worse and of death for
/// an impact at `rel_mm_s`: a person of `age`, or a dog.
pub fn risk(rel_mm_s: i64, age: Option<u32>) -> (i64, i64) {
    let mut v = mph10(rel_mm_s);
    match age {
        // From 30, each year of age counts as a quarter of a mph more.
        Some(a) => v += (a as i64 - 30).max(0) * 25 / 10,
        // A dog: 5 mph more (provisional).
        None => v += 50,
    }
    let severe = on_curve(&SEVERE, v);
    let death = on_curve(&DEATH, v).min(severe);
    (severe, death)
}

/// "an ambulance", "3 ambulances and the police".
fn asked_for(needs: &[Need]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for s in [
        Service::Ambulance,
        Service::Police,
        Service::AnimalRescue,
        Service::Recovery,
    ] {
        let n = needs.iter().filter(|x| x.service == s).count();
        if n == 0 {
            continue;
        }
        parts.push(match (s, n) {
            (_, 1) => s.label().to_string(),
            (Service::Ambulance | Service::Medical, n) => format!("{n} ambulances"),
            (Service::Police, n) => format!("{n} police cars"),
            (Service::AnimalRescue, n) => format!("{n} animal rescue vans"),
            (Service::Recovery, n) => format!("{n} recovery trucks"),
            (Service::Fire, n) => format!("{n} fire engines"),
        });
    }
    match parts.len() {
        0 => "nothing".into(),
        1 => parts.remove(0),
        _ => {
            let last = parts.pop().unwrap();
            format!("{} and {last}", parts.join(", "))
        }
    }
}

fn day_of(t: Tick) -> u64 {
    t / TICKS_PER_DAY + 1
}

impl World {
    // ------------------------------------------------------- the setting

    pub(crate) fn cmd_set_harm(&mut self, on: bool) -> Result<String, String> {
        if self.emergency.harm == on {
            return Ok(if on {
                "People and dogs can already be hurt".into()
            } else {
                "Harm is already off".into()
            });
        }
        self.emergency.harm = on;
        // The county's fleet comes with harm (a fire engine may already be
        // on the books: Section 33).
        let fleet = self
            .emergency
            .responders
            .iter()
            .any(|r| r.service == Service::Ambulance);
        if on && !fleet {
            for (service, name) in FLEET.iter() {
                let i = self.emergency.responders.len();
                self.emergency.responders.push(Responder {
                    id: ResponderId(i as u32),
                    service: *service,
                    name: name.to_string(),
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
            }
        }
        // Turning harm off changes nothing that has happened: cases already
        // open carry on to the end (COL-06).
        Ok(if on {
            "People and dogs can now be hurt in collisions; the county's ambulance, police and animal rescue answer 999 calls".into()
        } else {
            "Harm turned off: contacts from now on hurt nobody".into()
        })
    }

    /// Is anyone or anything in the road near a vehicle while harm is on?
    /// Then the contact check runs every tick, so that what an impact sets
    /// off happens at the same tick however a run is split.
    pub(crate) fn harm_watch(&self) -> bool {
        self.emergency.harm
            && (!self.contact.watch.is_empty()
                || self.contact.exposures.iter().any(|e| !e.near.is_empty()))
    }

    // ------------------------------------------------------- the outcome

    /// The outcome of incident `inc`: drawn once, from its own stream.
    pub fn draw_hurt(&self, inc: &Incident) -> Hurt {
        if inc.harmless {
            return Hurt::Unhurt;
        }
        let age = match inc.actor {
            Actor::Resident(r) => Some(self.resident(r).age),
            Actor::Dog(_) => None,
        };
        let (severe, death) = risk(inc.rel_mm_s, age);
        let u = SimRng::stream(self.seed, "injury", inc.id.0 as u64).below(1000) as i64;
        if u < death {
            Hurt::Fatal
        } else if u < severe {
            Hurt::Serious
        } else {
            Hurt::Minor
        }
    }

    /// The contact check found a new impact (harm on): stop everyone, open
    /// or join the vehicle's case, and set the rest going.
    pub(crate) fn on_impact(&mut self, inc: IncidentId) {
        let now = self.tick;
        let i = self.contact.incidents[inc.index()].clone();
        let hurt = if self.emergency.scripted.is_empty() {
            self.draw_hurt(&i)
        } else {
            self.emergency.scripted.remove(0)
        };
        if hurt == Hurt::Unhurt {
            return;
        }
        // What can be seen of it now, before the vehicle stops.
        let evidence = self.evidence_of(inc, hurt);
        let st = &mut self.emergency.stats;
        st.impacts += 1;
        match hurt {
            Hurt::Minor => st.minor += 1,
            Hurt::Serious => st.serious += 1,
            Hurt::Fatal => st.fatal += 1,
            Hurt::Unhurt => {}
        }
        let open = self
            .emergency
            .cases
            .iter()
            .rposition(|c| c.vehicle == i.vehicle && c.open());
        let ci = match open {
            Some(ci) => ci,
            None => {
                let Some(scene) = self.scene_of(i.vehicle, i.at, i.at_milli, i.pos, &i.place)
                else {
                    return;
                };
                let id = CaseId(self.emergency.cases.len() as u32);
                let by = self.mover_name(i.vehicle);
                self.emergency.cases.push(Case {
                    id,
                    vehicle: i.vehicle,
                    by,
                    at: i.at,
                    reported: None,
                    scene,
                    casualties: vec![],
                    needs: vec![],
                    step: 0,
                    notes: vec![],
                });
                self.crash_stop(i.vehicle, i.at);
                let ci = id.index();
                self.case_note(
                    ci,
                    format!("{} stopped after the collision", self.mover_name(i.vehicle)),
                );
                self.hold_traffic(id);
                self.case_wake(ci, i.at + REPORT);
                ci
            }
        };
        let who = self.actor_name(i.actor);
        self.case_note(
            ci,
            format!(
                "{} hit by {} at {} mph: {}",
                who,
                self.mover_name(i.vehicle),
                mph10(i.rel_mm_s) / 10,
                hurt.label()
            ),
        );
        self.add_casualty(ci, i.actor, Some(inc), hurt, i.at, i.pos);
        self.keep_evidence(ci, evidence);
        if hurt == Hurt::Fatal {
            self.killed(ci, i.actor);
        } else {
            self.tell_family(
                i.actor,
                &format!("was hurt in a road collision ({})", hurt.label()),
                40,
            );
        }
        // The driver.
        if let MoverId::Car(v) = i.vehicle {
            if let VehicleState::Driven(d) = self.transport.vehicles[v.index()].state {
                let r = &mut self.residents[d.index()];
                r.exception(now, format!("hit {who} on {}", i.place));
                r.wellbeing = (r.wellbeing - 60).max(0);
                r.last_note = "stopped after a collision, waiting at the scene".into();
            }
        }
    }

    /// Where on the roads vehicle `id` was at `t` (its front).
    fn scene_of(&self, id: MoverId, t: Tick, milli: u32, pos: PosMm, place: &str) -> Option<Scene> {
        let (route, _) = self.mover_route_ref(id)?;
        // The vehicle's front at the moment of impact.
        let d0 = self.mover_mm_at(id, t)?;
        let d1 = self.mover_mm_at(id, t + 1).unwrap_or(d0);
        let d = d0 + (d1 - d0) * milli as i64 / 1000;
        let mut cum = 0;
        for (i, e) in route.edges.iter().enumerate() {
            let ed = self.graph.edge(*e);
            let l = ed.length_mm;
            if d <= cum + l || i + 1 == route.edges.len() {
                let along = (d - cum).clamp(0, l);
                let off = if ed.a == route.nodes[i] {
                    along
                } else {
                    l - along
                };
                return Some(Scene {
                    edge: *e,
                    off_mm: off,
                    pos,
                    road: place.to_string(),
                    cleared: None,
                    held: vec![],
                });
            }
            cum += l;
        }
        None
    }

    /// Add someone to case `ci` (or make their entry worse), and stop them
    /// where they are at `t`.
    fn add_casualty(
        &mut self,
        ci: usize,
        a: Actor,
        inc: Option<IncidentId>,
        hurt: Hurt,
        t: Tick,
        pos: PosMm,
    ) {
        let c = &mut self.emergency.cases[ci];
        if let Some(k) = c.casualties.iter().position(|x| x.actor == a) {
            let x = &mut c.casualties[k];
            if hurt > x.hurt {
                x.hurt = hurt;
                x.incident = inc.or(x.incident);
            }
            return;
        }
        c.casualties.push(Casualty {
            actor: a,
            incident: inc,
            hurt,
            state: CasState::Down,
            pos,
            unit: None,
            until: 0,
        });
        let why = if inc.is_some() {
            "down in the road after being hit".to_string()
        } else {
            "staying at the scene of a collision".to_string()
        };
        self.stop_actor(a, t, &why);
        // Whoever is walking with them stays with them.
        let mut with: Vec<Actor> = Vec::new();
        match a {
            Actor::Resident(r) => {
                if let Some(w) = self.walkers.walker(r) {
                    let party = w.party;
                    with.extend(
                        self.walkers
                            .walkers
                            .iter()
                            .filter(|x| x.party == party && x.who != r)
                            .map(|x| Actor::Resident(x.who)),
                    );
                }
            }
            Actor::Dog(d) => {
                if let Some(r) = self.dogs[d.index()].with {
                    with.push(Actor::Resident(r));
                }
            }
        }
        for o in with {
            let p = self.actor_body_at(o, t).unwrap_or(pos);
            self.add_casualty(ci, o, None, Hurt::Unhurt, t, p);
        }
    }

    /// `a` stops where they were at `t`.
    fn stop_actor(&mut self, a: Actor, t: Tick, why: &str) {
        if self.fault_down(a, t) {
            return;
        }
        match a {
            Actor::Resident(r) => self.walker_down(r, t, why),
            Actor::Dog(d) => {
                // On a lead: their person stops (the dog is just behind).
                if let Some(r) = self.dogs[d.index()].with {
                    self.walker_down(r, t, "staying with their dog at the scene of a collision");
                }
            }
        }
        self.contact.exposures.retain(|e| e.actor != a);
    }

    /// `a` was killed (recorded once, now).
    fn killed(&mut self, ci: usize, a: Actor) {
        let road = self.emergency.cases[ci].scene.road.clone();
        let k = self.emergency.cases[ci]
            .casualties
            .iter()
            .position(|x| x.actor == a)
            .expect("the casualty");
        self.emergency.cases[ci].casualties[k].state = CasState::Died;
        match a {
            Actor::Resident(r) => {
                // A dog with them is left at the scene.
                if let Some(d) = self.dog_with(r) {
                    let p = self
                        .actor_body_at(Actor::Dog(d), self.tick)
                        .unwrap_or(self.emergency.cases[ci].scene.pos);
                    self.strand_dog(ci, d, p);
                }
                self.contact.faults.retain(|f| f.actor != a);
                self.contact.exposures.retain(|e| e.actor != a);
                self.walk_ended(r);
                self.residents[r.index()].trip_seq += 1;
                let h = self.resident(r).household;
                let home = self.households[h.index()].home;
                self.residents[r.index()].state = ResState::At(home);
                self.pass_away_now(r, &format!("killed in a road collision on {road}"));
            }
            Actor::Dog(d) => {
                self.contact.faults.retain(|f| f.actor != a);
                self.contact.exposures.retain(|e| e.actor != a);
                let h = self.dogs[d.index()].household;
                self.dogs[d.index()].with = None;
                self.dogs[d.index()].gone = true;
                let name = self.dogs[d.index()].name.clone();
                self.tell_household(h, &format!("{name}, their dog, was killed on {road}"), 60);
                self.dog_index = Default::default();
            }
        }
    }

    /// Dog `d` is left at the scene (its person was killed or taken away):
    /// it waits there for the animal rescue van.
    fn strand_dog(&mut self, ci: usize, d: DogId, pos: PosMm) {
        self.dogs[d.index()].with = None;
        if let Err(i) = self.emergency.dogs_away.binary_search(&d) {
            self.emergency.dogs_away.insert(i, d);
        }
        let c = &mut self.emergency.cases[ci];
        match c.casualties.iter_mut().find(|x| x.actor == Actor::Dog(d)) {
            Some(x) => {
                x.pos = pos;
                x.state = CasState::Down;
            }
            None => c.casualties.push(Casualty {
                actor: Actor::Dog(d),
                incident: None,
                hurt: Hurt::Unhurt,
                state: CasState::Down,
                pos,
                unit: None,
                until: 0,
            }),
        }
    }

    /// A family hears: everyone related to `a` (or its household, for a
    /// dog).
    pub(crate) fn tell_family(&mut self, a: Actor, what: &str, hit: i64) {
        let now = self.tick;
        match a {
            Actor::Resident(r) => {
                let name = self.resident(r).name.clone();
                let kin = self.resident(r).kin.clone();
                for k in kin {
                    if self.is_gone(k.who) {
                        continue;
                    }
                    let o = &mut self.residents[k.who.index()];
                    o.exception(now, format!("{name}, their {}, {what}", k.rel.label()));
                    o.wellbeing = (o.wellbeing - hit).max(0);
                }
            }
            Actor::Dog(d) => {
                let h = self.dogs[d.index()].household;
                let name = self.dogs[d.index()].name.clone();
                self.tell_household(h, &format!("{name}, their dog, {what}"), hit / 2);
            }
        }
    }

    fn tell_household(&mut self, h: HouseholdId, what: &str, hit: i64) {
        let now = self.tick;
        for m in self.households[h.index()].members.clone() {
            let o = &mut self.residents[m.index()];
            o.exception(now, what.to_string());
            o.wellbeing = (o.wellbeing - hit).max(0);
        }
    }

    pub(crate) fn case_note(&mut self, ci: usize, text: String) {
        let now = self.tick;
        let id = self.emergency.cases[ci].id;
        self.log(format!("{id} {text}"));
        self.emergency.cases[ci].notes.push(Note { at: now, text });
    }

    /// Is `a` stopped at the scene of an open case (hurt, or staying with
    /// someone who is)?
    pub fn at_scene(&self, a: Actor) -> bool {
        self.emergency.cases.iter().any(|c| {
            c.open()
                && c.casualties
                    .iter()
                    .any(|x| x.actor == a && x.state == CasState::Down)
        })
    }

    /// The outcome of incident `i`, if harm was on when it happened.
    pub fn hurt_in(&self, i: IncidentId) -> Option<Hurt> {
        self.emergency
            .cases
            .iter()
            .flat_map(|c| c.casualties.iter())
            .find(|x| x.incident == Some(i))
            .map(|x| x.hurt)
    }

    /// Is `a` hurt and lying in the road at an open scene?
    pub fn is_down(&self, a: Actor) -> bool {
        self.emergency.cases.iter().any(|c| {
            c.open()
                && c.casualties.iter().any(|x| {
                    x.actor == a
                        && x.state == CasState::Down
                        && x.incident.is_some()
                        && x.hurt >= Hurt::Minor
                })
        })
    }

    /// Are the adults of child `rid`'s household all in an ambulance or in
    /// hospital (and at least one of them is)?
    pub fn carers_in_care(&self, rid: ResidentId) -> bool {
        if self.emergency.cases.is_empty() {
            return false;
        }
        let h = self.resident(rid).household;
        let adults: Vec<&Resident> = self.households[h.index()]
            .members
            .iter()
            .map(|m| self.resident(*m))
            // Not a foster carer on the way (Section 100): until they come,
            // the crews and the hospital look after the children.
            .filter(|m| {
                is_adult(m.age) && m.state != ResState::Gone && !self.is_foster_leaving(m.id)
            })
            .collect();
        !adults.is_empty()
            && adults
                .iter()
                .all(|m| matches!(m.state, ResState::Care { .. }))
    }

    /// Is dog `d` away from home because of a case?
    pub fn dog_away(&self, d: DogId) -> bool {
        !self.emergency.dogs_away.is_empty() && self.emergency.dogs_away.binary_search(&d).is_ok()
    }

    // ------------------------------------------------------- vehicles stop

    /// The vehicle that hit someone brakes as hard as it can from `t` and
    /// stays where it stops.
    fn crash_stop(&mut self, id: MoverId, t: Tick) {
        let Some(m) = self.traffic.mover(id).cloned() else {
            return;
        };
        if m.queued {
            return;
        }
        let brake = match m.brake.clone() {
            Some(mut b) => {
                b.until = HOLD;
                b
            }
            None => {
                let from = m.mm_at(t);
                let v = m.speed;
                let max = self.decels_at(id, from).0;
                Brake {
                    at: t,
                    from_mm: from,
                    decel: max,
                    stop_mm: from + v * v / (2 * max),
                    until: HOLD,
                }
            }
        };
        self.hold_mover(id, brake, "stopped after a collision");
    }

    /// Stop vehicle `id` on `brake` until released by name.
    fn hold_mover(&mut self, id: MoverId, brake: Brake, why: &str) {
        let past_all = self
            .traffic
            .mover(id)
            .is_some_and(|m| m.control().is_none());
        if past_all {
            self.cancel_motion_done(id);
        }
        for jt in &mut self.traffic.junctions {
            jt.coming.retain(|c| c.who != id);
        }
        let m = self.traffic.mover_mut(id).unwrap();
        m.brake = Some(brake);
        m.why = why.to_string();
        m.step += 1;
    }

    /// Everyone aboard `id` (a car's driver, a bus's riders) is held up on
    /// their way: noted on each, once, so that a child one of them is on
    /// the way to fetch is kept for them where they are (Section 72: a
    /// collision held the county buses and a queue of cars for an hour on a
    /// school afternoon, and the parents in them were not counted as held
    /// up).
    pub(crate) fn note_aboard(&mut self, id: MoverId, note: &str) {
        let now = self.tick;
        let who: Vec<ResidentId> = match id {
            MoverId::Car(v) => match self.transport.vehicles[v.index()].state {
                VehicleState::Driven(r) => vec![r],
                _ => vec![],
            },
            MoverId::Bus(b) => self
                .residents
                .iter()
                .filter(|r| matches!(r.state, ResState::Riding { bus, .. } if bus == b))
                .map(|r| r.id)
                .collect(),
            MoverId::Service(_) => vec![],
        };
        for r in who {
            let r = &mut self.residents[r.index()];
            if r.exceptions.last().is_none_or(|(_, n)| n != note) {
                r.exception(now, note);
            }
        }
    }

    /// Let a vehicle held at a scene go.
    pub(crate) fn release_held(&mut self, id: MoverId) {
        let now = self.tick;
        let Some(m) = self.traffic.mover_mut(id) else {
            return;
        };
        let Some(b) = m.brake.as_mut() else {
            return;
        };
        if b.until < HOLD {
            return;
        }
        b.until = now;
        self.traffic_step_at(id, now);
    }

    /// Where on `route` scene `sc` is (mm from its start, and whether the
    /// route goes along the edge from `a` to `b`).
    pub(crate) fn scene_on_route(&self, sc: &Scene, route: &Route) -> Option<(i64, bool)> {
        let mut cum = 0;
        for (i, e) in route.edges.iter().enumerate() {
            let ed = self.graph.edge(*e);
            if *e == sc.edge {
                let fwd = ed.a == route.nodes[i];
                return Some((
                    cum + if fwd {
                        sc.off_mm
                    } else {
                        ed.length_mm - sc.off_mm
                    },
                    fwd,
                ));
            }
            cum += ed.length_mm;
        }
        None
    }

    /// Room (mm) on `route` between `from_mm` and `to_mm` (a junction it
    /// is about to cross, and the next stop line or its end) before the
    /// back of the traffic held at an open collision scene there, and the
    /// road's name; None if no scene holds traffic there. A junction lets
    /// nobody onto a road with no room left (Section 70: cars let on
    /// regardless all stopped where they came on, one on top of another,
    /// and everyone crossing there walked into the stack).
    pub(crate) fn scene_room_on(
        &self,
        route: &Route,
        from_mm: i64,
        to_mm: i64,
    ) -> Option<(i64, String)> {
        let mut best: Option<(i64, String)> = None;
        for c in &self.emergency.cases {
            if !c.open() {
                continue;
            }
            let Some((sd, fwd)) = self.scene_on_route(&c.scene, route) else {
                continue;
            };
            if sd <= from_mm || sd > to_mm {
                continue;
            }
            let ahead: i64 = c
                .scene
                .held
                .iter()
                .filter(|h| h.forward == fwd && !h.bay)
                .map(|h| h.length_mm)
                .sum();
            let room = sd - CORDON_MM - ahead - from_mm;
            if best.as_ref().is_none_or(|b| room < b.0) {
                best = Some((room, c.scene.road.clone()));
            }
        }
        best
    }

    /// Every vehicle on its way to the new scene of case `id` stops short.
    fn hold_traffic(&mut self, id: CaseId) {
        let movers: Vec<MoverId> = self.traffic.movers.iter().map(|m| m.id).collect();
        let vehicle = self.emergency.cases[id.index()].vehicle;
        for m in movers {
            // Another way round if there is one, else stop short.
            if m != vehicle && !self.scene_detour(m) {
                self.scene_brake(m);
            }
        }
    }

    /// Before vehicle `id` moves on: if an open scene is ahead of it before
    /// its next stop line, it stops short of it (an emergency vehicle sent
    /// there pulls up beside it; other emergency vehicles go through).
    /// True if it stopped.
    pub(crate) fn scene_brake(&mut self, id: MoverId) -> bool {
        if self.emergency.cases.is_empty() || !self.emergency.cases.iter().any(|c| c.open()) {
            return false;
        }
        let now = self.tick;
        let Some(m) = self.traffic.mover(id).cloned() else {
            return false;
        };
        if m.brake.is_some() || m.queued {
            return false;
        }
        let Some((route, _)) = self.mover_route_ref(id) else {
            return false;
        };
        let route = route.clone();
        let here = m.mm_at(now);
        let cap = m.cap_mm();
        let own = match id {
            MoverId::Service(u) => self.bound_for(u),
            _ => None,
        };
        let mut best: Option<(i64, usize, bool, bool)> = None;
        for (ci, c) in self.emergency.cases.iter().enumerate() {
            if !c.open() || c.vehicle == id {
                continue;
            }
            let mine = own == Some(c.id);
            if !mine && matches!(id, MoverId::Service(_)) {
                continue;
            }
            let Some((sd, fwd)) = self.scene_on_route(&c.scene, &route) else {
                continue;
            };
            if sd <= here {
                continue; // past it
            }
            let ahead: i64 = c
                .scene
                .held
                .iter()
                .filter(|h| h.forward == fwd && h.bay == mine)
                .map(|h| h.length_mm)
                .sum();
            let back = if mine { BAY_MM } else { CORDON_MM };
            let stop = (sd - back - ahead).max(here);
            if stop > cap {
                continue; // a stop line or the end comes first
            }
            if best.is_none_or(|b| stop < b.0) {
                best = Some((stop, ci, fwd, mine));
            }
        }
        let Some((stop, ci, fwd, mine)) = best else {
            return false;
        };
        let v = m.speed.max(1);
        let (dmax, dfirm) = self.decels_at(id, here);
        let firm = stop - v * v / (2 * dfirm);
        let (at, from, decel) = if firm >= here {
            (m.time_to(firm).max(now), firm, dfirm)
        } else {
            let room = (stop - here).max(1);
            (now, here, (v * v / (2 * room) + 1).clamp(dfirm, dmax))
        };
        let rest = at + ((v + decel - 1) / decel) as Tick;
        let road = self.emergency.cases[ci].scene.road.clone();
        let why = if mine {
            format!("pulling up at the scene on {road}")
        } else {
            format!("stopped: a collision ahead on {road}")
        };
        self.hold_mover(
            id,
            Brake {
                at,
                from_mm: from,
                decel,
                stop_mm: stop,
                until: HOLD,
            },
            &why,
        );
        self.emergency.cases[ci].scene.held.push(Held {
            mover: id,
            forward: fwd,
            bay: mine,
            length_mm: m.length_mm,
        });
        if !mine {
            let note = format!("{}: a collision ahead on {road}", crate::folk::HELD_UP[1]);
            self.note_aboard(id, &note);
        }
        if let (true, MoverId::Service(u)) = (mine, id) {
            self.responder_arriving(u, rest);
        }
        true
    }

    // ------------------------------------------------------- the case clock

    /// Wake case `ci` at `t` (its earlier wake is called off).
    pub(crate) fn case_wake(&mut self, ci: usize, t: Tick) {
        let c = &mut self.emergency.cases[ci];
        c.step += 1;
        let (case, step) = (c.id, c.step);
        self.schedule(t, Event::CaseStep { case, step });
    }

    /// When case `ci` next needs looking at, if ever.
    fn case_due(&self, ci: usize) -> Option<Tick> {
        let now = self.tick;
        let c = &self.emergency.cases[ci];
        let mut due: Option<Tick> = None;
        let mut at = |t: Tick| due = Some(due.map_or(t, |d: Tick| d.min(t)));
        if c.reported.is_none() {
            at(c.at + REPORT);
        }
        if c.needs.iter().any(|n| n.state == NeedState::Waiting) {
            at(now + RETRY);
        }
        // The next county is asked on the minute.
        for (k, n) in c.needs.iter().enumerate() {
            if n.state == NeedState::Waiting {
                if let Some(t) = self.aid_due(ci, k).filter(|t| *t > now) {
                    at(t);
                }
            }
        }
        for x in &c.casualties {
            match x.state {
                CasState::Away => at(x.until.max(now)),
                CasState::Waiting if x.unit.is_none() => at(now + RETRY),
                _ => {}
            }
        }
        if let Some(t) = self.seizure_due(ci) {
            at(if t > now { t } else { now + RETRY });
        }
        due
    }

    pub(crate) fn case_rewake(&mut self, ci: usize) {
        if let Some(t) = self.case_due(ci) {
            self.case_wake(ci, t);
        }
    }

    pub(crate) fn on_case_step(&mut self, case: CaseId, step: u64) {
        let ci = case.index();
        if self.emergency.cases.get(ci).is_none_or(|c| c.step != step) {
            return;
        }
        let now = self.tick;
        if self.emergency.cases[ci].reported.is_none()
            && now >= self.emergency.cases[ci].at + REPORT
        {
            self.report(ci);
        }
        self.dispatch(ci);
        // Out of hospital or the vet: ready to come home.
        let ready: Vec<usize> = self.emergency.cases[ci]
            .casualties
            .iter()
            .enumerate()
            .filter(|(_, x)| x.state == CasState::Away && x.until <= now)
            .map(|(k, _)| k)
            .collect();
        for k in ready {
            self.emergency.cases[ci].casualties[k].state = CasState::Waiting;
            let a = self.emergency.cases[ci].casualties[k].actor;
            if self.arrested_in(case, a) {
                self.released(ci, k);
            } else {
                let who = self.actor_name(a);
                self.case_note(ci, format!("{who} is ready to come home"));
            }
        }
        self.send_home(ci);
        self.return_cars(ci);
        self.case_rewake(ci);
    }

    /// The driver's 999 call: what the casualties need.
    fn report(&mut self, ci: usize) {
        let now = self.tick;
        let c = self.emergency.cases[ci].clone();
        let mut needs: Vec<Need> = Vec::new();
        let need = |s: Service, w: Option<u32>| Need {
            service: s,
            for_who: w,
            state: NeedState::Waiting,
            unit: None,
            asked: now,
            sent: None,
            arrived: None,
            why: String::new(),
        };
        let mut police = false;
        let mut van = false;
        for (k, x) in c.casualties.iter().enumerate() {
            match x.actor {
                Actor::Resident(r) => {
                    if x.incident.is_some() && x.hurt >= Hurt::Minor {
                        needs.push(need(Service::Ambulance, Some(k as u32)));
                    }
                    if x.incident.is_some() && x.hurt >= Hurt::Serious {
                        police = true;
                        // Their dog will be left at the scene.
                        if x.hurt == Hurt::Serious && self.dog_with(r).is_some() {
                            van = true;
                        }
                    }
                }
                Actor::Dog(_) => {
                    if x.hurt == Hurt::Fatal {
                        police = true;
                    } else {
                        van = true;
                    }
                }
            }
        }
        if police {
            needs.push(need(Service::Police, None));
        }
        if van {
            needs.push(need(Service::AnimalRescue, None));
        }
        let caller = match c.vehicle {
            MoverId::Car(v) => match self.transport.vehicles[v.index()].state {
                VehicleState::Driven(d) => self.resident(d).name.clone(),
                _ => "the driver".into(),
            },
            MoverId::Bus(_) => "the bus driver".into(),
            MoverId::Service(_) => "the crew".into(),
        };
        let asked = asked_for(&needs);
        self.emergency.stats.calls += 1;
        self.emergency.stats.asked += needs.len() as u32;
        let c = &mut self.emergency.cases[ci];
        c.reported = Some(now);
        c.needs = needs;
        self.case_note(ci, format!("999 call by {caller}, asking for {asked}"));
        self.case_check_clear(ci);
    }

    /// Send a free vehicle for every waiting need of case `ci`, or say why
    /// not.
    fn dispatch(&mut self, ci: usize) {
        let now = self.tick;
        for k in 0..self.emergency.cases[ci].needs.len() {
            let n = &self.emergency.cases[ci].needs[k];
            if n.state != NeedState::Waiting {
                continue;
            }
            let service = n.service;
            if service == Service::Recovery {
                self.recovery_truck();
            }
            // Why it waits, and (for the case notes) the detail.
            let (why, detail) = match self.reach_scene(ci) {
                Err(why) => (why, String::new()),
                Ok(()) => match self.free_responder(service) {
                    Some(u) => {
                        self.send_responder(u, ci, k);
                        continue;
                    }
                    // Every county vehicle busy: the next county, in time.
                    None => match self.mutual_aid(ci, k) {
                        Some(u) => {
                            self.send_responder(u, ci, k);
                            continue;
                        }
                        None => {
                            let (why, detail) = self.busy_reason(service);
                            (why, format!("{detail}{}", self.aid_detail(ci, k)))
                        }
                    },
                },
            };
            let n = &mut self.emergency.cases[ci].needs[k];
            if n.why.is_empty() && now > n.asked {
                // Counted once, the first time it has to wait.
            }
            if n.why != why {
                if n.why.is_empty() {
                    self.emergency.stats.waited += 1;
                }
                let n = &mut self.emergency.cases[ci].needs[k];
                n.why = why.clone();
                self.case_note(ci, format!("{} must wait: {why}{detail}", service.label()));
            }
        }
    }

    /// Look again at every case waiting for a vehicle (one has come free,
    /// or the roads changed).
    pub(crate) fn dispatch_waiting(&mut self) {
        for ci in 0..self.emergency.cases.len() {
            let c = &self.emergency.cases[ci];
            let waits = c.needs.iter().any(|n| n.state == NeedState::Waiting)
                || c.casualties
                    .iter()
                    .any(|x| x.state == CasState::Waiting && x.unit.is_none());
            if waits {
                self.dispatch(ci);
                self.send_home(ci);
                self.case_rewake(ci);
            }
        }
    }

    /// Can a vehicle get from the county boundary to the scene of `ci`?
    fn reach_scene(&mut self, ci: usize) -> Result<(), String> {
        let Some(b) = self.bus_times().boundary else {
            return Err("there is no road from the towns into the village".into());
        };
        let e = self.emergency.cases[ci].scene.edge;
        let ed = self.graph.edge(e).clone();
        if ed.removed {
            return Err("the road where it happened has gone".into());
        }
        // A road closed for a while (works) does not stop a vehicle being
        // sent: it waits at the edge of the village until it can get in.
        let ok = [ed.a, ed.b].into_iter().any(|n| {
            n == b
                || self
                    .graph
                    .route_through_closures(b, n, crate::geo::Mode::Car)
                    .is_some()
        });
        if ok {
            Ok(())
        } else {
            Err("there is no road to the scene from the county road".into())
        }
    }

    /// The county's recovery truck: made the first time a car is seized
    /// (worlds that never need it are unchanged).
    pub(crate) fn recovery_truck(&mut self) {
        if self
            .emergency
            .responders
            .iter()
            .any(|r| r.service == Service::Recovery)
        {
            return;
        }
        let id = ResponderId(self.emergency.responders.len() as u32);
        self.emergency.responders.push(Responder {
            id,
            service: Service::Recovery,
            name: "Recovery truck".into(),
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
    }

    /// A county vehicle of service `s` free at base (never the next
    /// county's: they are asked for only when a call has waited).
    pub(crate) fn free_responder(&self, s: Service) -> Option<ResponderId> {
        self.emergency
            .responders
            .iter()
            .find(|r| r.service == s && r.phase == Stage::Base && !self.is_aid(r.id))
            .map(|r| r.id)
    }

    fn busy_reason(&self, s: Service) -> (String, String) {
        let busy: Vec<String> = self
            .emergency
            .responders
            .iter()
            .filter(|r| r.service == s && !self.is_aid(r.id))
            .map(|r| format!("{} {}", r.name, self.responder_doing(r)))
            .collect();
        let n = busy.len();
        (
            match n {
                1 => "the only one in the county is busy".to_string(),
                2 => "both in the county are busy".to_string(),
                _ => format!("all {n} in the county are busy"),
            },
            format!(" ({})", busy.join("; ")),
        )
    }

    /// Casualties of `ci` ready to come home: send a free vehicle for
    /// each (an ambulance for people, the van for dogs).
    fn send_home(&mut self, ci: usize) {
        for k in 0..self.emergency.cases[ci].casualties.len() {
            let x = &self.emergency.cases[ci].casualties[k];
            if x.state != CasState::Waiting || x.unit.is_some() {
                continue;
            }
            let s = match x.actor {
                _ if self.arrested_in(self.emergency.cases[ci].id, x.actor) => Service::Police,
                Actor::Resident(_) => Service::Ambulance,
                Actor::Dog(_) => Service::AnimalRescue,
            };
            if let Some(u) = self.free_responder(s) {
                self.take_home(u, ci, k);
            }
        }
    }

    // ------------------------------------------------------- at the scene

    /// Responder `u` has finished at the scene of its case.
    pub(crate) fn finished_at_scene(&mut self, u: ResponderId) {
        let Some(job) = self.emergency.responders[u.index()].job.clone() else {
            return;
        };
        let ci = job.case.index();
        let service = self.emergency.responders[u.index()].service;
        let name = self.emergency.responders[u.index()].name.clone();
        match service {
            Service::Fire | Service::Medical => {}
            Service::Ambulance => {
                let k = self.emergency.cases[ci].needs[job.need as usize]
                    .for_who
                    .unwrap_or(0) as usize;
                let x = self.emergency.cases[ci].casualties[k].clone();
                let who = self.actor_name(x.actor);
                match x.hurt {
                    Hurt::Minor => {
                        let mut going: Vec<usize> = std::iter::once(k)
                            .chain(self.companions(ci, x.actor))
                            .chain(self.waiting_with(ci, k))
                            .collect();
                        going.sort();
                        going.dedup();
                        let kids = self.left_without_grown_up(ci, &going);
                        // A child and their grown-up, both slightly hurt, go
                        // on together: whoever is seen to first waits for
                        // the other (Section 65 review).
                        let other = if kids.contains(&k) {
                            None
                        } else {
                            self.family_still_to_be_seen(ci, k)
                        };
                        if let Some(o) = other {
                            let them =
                                self.actor_name(self.emergency.cases[ci].casualties[o].actor);
                            self.case_note(
                                ci,
                                format!("{name}'s crew treated {who} at the scene; they wait for {them}"),
                            );
                        } else if kids.contains(&k) {
                            self.case_note(ci, format!("{name}'s crew treated {who} at the scene"));
                        } else {
                            self.case_note(
                                ci,
                                format!(
                                    "{name}'s crew treated {who} at the scene; they went on their way"
                                ),
                            );
                        }
                        for j in going {
                            if other.is_some() {
                                break;
                            }
                            if kids.contains(&j) {
                                self.take_to_family(ci, j, u);
                            } else {
                                let o = self.emergency.cases[ci].casualties[j].actor;
                                self.emergency.cases[ci].casualties[j].state = CasState::OnTheirWay;
                                self.release_actor(o);
                            }
                        }
                    }
                    Hurt::Serious => {
                        self.board_responder(ci, k, u);
                        self.case_note(ci, format!("{name} took {who} to hospital in the towns"));
                    }
                    _ => self.case_note(ci, format!("{name}'s crew confirmed that {who} had died")),
                }
            }
            Service::Police => {
                self.investigate(ci, u);
                self.case_note(ci, "the police finished at the scene".to_string());
            }
            Service::Recovery => self.car_loaded(ci, u),
            Service::AnimalRescue => {
                // Every dog of the case still at the scene, and the dog of
                // anyone still down there badly hurt (who will be taken to
                // hospital, perhaps after the van has gone).
                let waiting: Vec<(ResidentId, PosMm)> = self.emergency.cases[ci]
                    .casualties
                    .iter()
                    .filter(|x| x.state == CasState::Down && x.hurt == Hurt::Serious)
                    .filter_map(|x| match x.actor {
                        Actor::Resident(r) => Some((r, x.pos)),
                        Actor::Dog(_) => None,
                    })
                    .collect();
                for (r, at) in waiting {
                    if let Some(d) = self.dog_with(r) {
                        let p = self.actor_body_at(Actor::Dog(d), self.tick).unwrap_or(at);
                        self.strand_dog(ci, d, p);
                    }
                }
                let dogs: Vec<usize> = (0..self.emergency.cases[ci].casualties.len())
                    .filter(|k| {
                        let x = &self.emergency.cases[ci].casualties[*k];
                        matches!(x.actor, Actor::Dog(_)) && x.state == CasState::Down
                    })
                    .collect();
                for k in dogs {
                    let x = self.emergency.cases[ci].casualties[k].clone();
                    let Actor::Dog(d) = x.actor else { continue };
                    self.board_responder(ci, k, u);
                    let h = self.dogs[d.index()].household;
                    if x.hurt == Hurt::Unhurt && !self.households[h.index()].members.is_empty() {
                        let home = self.households[h.index()].home;
                        self.emergency.responders[u.index()]
                            .drops
                            .push((x.actor, home));
                    }
                    let who = self.actor_name(x.actor);
                    let to = if x.hurt == Hurt::Unhurt {
                        "to take home"
                    } else {
                        "to the vet in the towns"
                    };
                    self.case_note(ci, format!("{name} collected {who} {to}"));
                }
            }
        }
        let n = &mut self.emergency.cases[ci].needs[job.need as usize];
        n.state = NeedState::Done;
        self.case_check_clear(ci);
    }

    /// Unhurt people in case `ci` stopped because of `a` (its walking
    /// party, or a dog's person).
    fn companions(&self, ci: usize, a: Actor) -> Vec<usize> {
        let c = &self.emergency.cases[ci];
        let party = match a {
            Actor::Resident(r) => self.walkers.walker(r).map(|w| w.party),
            Actor::Dog(d) => self.dogs[d.index()].with,
        };
        c.casualties
            .iter()
            .enumerate()
            .filter(|(_, x)| x.incident.is_none() && x.state == CasState::Down && x.actor != a)
            .filter(|(_, x)| match x.actor {
                Actor::Resident(o) => {
                    party.is_some()
                        && (Some(o) == party
                            || self
                                .walkers
                                .walker(o)
                                .is_some_and(|w| Some(w.party) == party))
                }
                Actor::Dog(_) => false,
            })
            .map(|(j, _)| j)
            .collect()
    }

    /// Of casualties `going` of case `ci` (about to go on their way), the
    /// young children with no grown-up of theirs going with them whose
    /// grown-up is held at the scene, taken away or dead (Section 65: Ivy
    /// Ellery, 8, treated at the scene, walked on to the shop alone while
    /// her father was taken to hospital).
    fn left_without_grown_up(&self, ci: usize, going: &[usize]) -> Vec<usize> {
        let c = &self.emergency.cases[ci];
        let mine = |child: &Resident, r: ResidentId| {
            let o = self.resident(r);
            r != child.id
                && is_adult(o.age)
                && (o.household == child.household || child.kin.iter().any(|k| k.who == r))
        };
        going
            .iter()
            .copied()
            .filter(|j| {
                let Actor::Resident(r) = c.casualties[*j].actor else {
                    return false;
                };
                let child = self.resident(r);
                if !needs_escort(child.age) {
                    return false;
                }
                let with = going.iter().any(
                    |g| matches!(c.casualties[*g].actor, Actor::Resident(o) if mine(child, o)),
                );
                // Taken away: in an ambulance or a police car, in hospital,
                // dead, or down badly hurt (to be taken). One slightly hurt,
                // still to be seen to, goes on with them after.
                let left = c.casualties.iter().any(|x| {
                    matches!(x.actor, Actor::Resident(o) if mine(child, o))
                        && match x.state {
                            CasState::Aboard | CasState::Away | CasState::Died => true,
                            CasState::Down => matches!(x.hurt, Hurt::Serious | Hurt::Fatal),
                            _ => false,
                        }
                });
                !with && left
            })
            .collect()
    }

    /// Are `a` and `b` a young child and a grown-up of theirs (household or
    /// kin), either way round?
    fn child_and_grown_up(&self, a: ResidentId, b: ResidentId) -> bool {
        let of = |c: ResidentId, g: ResidentId| {
            let (c, g) = (self.resident(c), self.resident(g));
            c.id != g.id
                && needs_escort(c.age)
                && is_adult(g.age)
                && (g.household == c.household || c.kin.iter().any(|k| k.who == g.id))
        };
        of(a, b) || of(b, a)
    }

    /// Of case `ci`, the family of casualty `k` (a young child and a
    /// grown-up of theirs) who were hurt, have been seen to and wait at
    /// the scene to go on with them.
    fn waiting_with(&self, ci: usize, k: usize) -> Vec<usize> {
        let c = &self.emergency.cases[ci];
        let Actor::Resident(me) = c.casualties[k].actor else {
            return vec![];
        };
        (0..c.casualties.len())
            .filter(|i| *i != k)
            .filter(|i| {
                let x = &c.casualties[*i];
                x.state == CasState::Down
                    && x.incident.is_some()
                    && matches!(x.actor, Actor::Resident(o) if self.child_and_grown_up(me, o))
                    && c.needs.iter().any(|n| n.for_who == Some(*i as u32))
                    && c.needs
                        .iter()
                        .filter(|n| n.for_who == Some(*i as u32))
                        .all(|n| n.state == NeedState::Done)
            })
            .collect()
    }

    /// One of `k`'s family in case `ci` (a young child and a grown-up of
    /// theirs), slightly hurt, still down and not yet seen to.
    fn family_still_to_be_seen(&self, ci: usize, k: usize) -> Option<usize> {
        let c = &self.emergency.cases[ci];
        let Actor::Resident(me) = c.casualties[k].actor else {
            return None;
        };
        (0..c.casualties.len()).filter(|i| *i != k).find(|i| {
            let x = &c.casualties[*i];
            x.state == CasState::Down
                && x.incident.is_some()
                && x.hurt == Hurt::Minor
                && matches!(x.actor, Actor::Resident(o) if self.child_and_grown_up(me, o))
                && c.needs
                    .iter()
                    .any(|n| n.for_who == Some(*i as u32) && n.state != NeedState::Done)
        })
    }

    /// Who takes a child left at the scene of case `ci` to their family:
    /// the police there if they are, else `u`.
    fn crew_for_child(&self, ci: usize, u: ResponderId) -> ResponderId {
        let case = self.emergency.cases[ci].id;
        self.emergency
            .responders
            .iter()
            .find(|r| {
                r.service == Service::Police
                    && r.phase == Stage::OnScene
                    && r.job.as_ref().is_some_and(|j| j.case == case)
            })
            .map(|r| r.id)
            .unwrap_or(u)
    }

    /// Where a child's family is: home if a grown-up of theirs is there,
    /// else wherever in the villages one of them is, else home (where the
    /// crew wait with them until one comes).
    pub(crate) fn family_place(&self, child: ResidentId) -> PlaceId {
        let c = self.resident(child);
        let hh = &self.households[c.household.index()];
        let mut mine: Vec<ResidentId> = hh
            .members
            .iter()
            .copied()
            .chain(c.kin.iter().map(|k| k.who))
            .filter(|r| *r != child && is_adult(self.resident(*r).age))
            .collect();
        mine.sort();
        mine.dedup();
        let at = |r: &ResidentId| match self.resident(*r).state {
            ResState::At(p) if !self.is_region(p) => Some(p),
            _ => None,
        };
        if mine.iter().any(|r| at(r) == Some(c.home)) {
            return c.home;
        }
        mine.iter().find_map(at).unwrap_or(c.home)
    }

    /// The crew of `u` take young child `k` of case `ci` to their family
    /// rather than let them go on alone (Section 65).
    fn take_to_family(&mut self, ci: usize, k: usize, u: ResponderId) {
        let a = self.emergency.cases[ci].casualties[k].actor;
        let Actor::Resident(r) = a else {
            return;
        };
        let place = self.family_place(r);
        let case = self.emergency.cases[ci].id;
        let x = &mut self.emergency.cases[ci].casualties[k];
        x.state = CasState::Aboard;
        x.unit = Some(u);
        let resp = &mut self.emergency.responders[u.index()];
        resp.carrying.push(a);
        resp.drops.push((a, place));
        let name = resp.name.clone();
        self.contact.faults.retain(|f| f.actor != a);
        self.contact.exposures.retain(|e| e.actor != a);
        self.walk_ended(r);
        let to = self.place(place).name.clone();
        let res = &mut self.residents[r.index()];
        res.trip_seq += 1;
        res.plan.clear();
        res.plan_idx = 0;
        res.plan_gen += 1;
        res.itinerary.clear();
        res.state = ResState::Care { case };
        res.last_note = format!("with the crew of {name}, going to their family at {to}");
        self.part_touch(r);
        let who = self.actor_name(a);
        self.case_note(ci, format!("{name} took {who} to their family at {to}"));
    }

    /// Is a crew bringing a young child of `rid`'s to `here`? (They wait
    /// for them there.)
    pub(crate) fn child_coming(&self, rid: ResidentId, here: PlaceId) -> Option<ResidentId> {
        let me = self.resident(rid);
        if !is_adult(me.age) || self.emergency.responders.is_empty() {
            return None;
        }
        self.emergency
            .responders
            .iter()
            .flat_map(|u| u.drops.iter())
            .find_map(|(a, p)| match a {
                Actor::Resident(c) if *p == here => {
                    let child = self.resident(*c);
                    (child.household == me.household || child.kin.iter().any(|k| k.who == rid))
                        .then_some(*c)
                }
                _ => None,
            })
    }

    /// `a` stops being held in the road.
    fn release_actor(&mut self, a: Actor) {
        self.fault_up(a);
        if let Actor::Resident(r) = a {
            self.walker_up(r);
        }
    }

    /// Casualty `k` of `ci` gets into responder `u`.
    pub(crate) fn board_responder(&mut self, ci: usize, k: usize, u: ResponderId) {
        let a = self.emergency.cases[ci].casualties[k].actor;
        // Whoever was waiting with a person who is taken away goes on.
        if let Actor::Resident(r) = a {
            if let Some(d) = self.dog_with(r) {
                let p = self
                    .actor_body_at(Actor::Dog(d), self.tick)
                    .unwrap_or(self.emergency.cases[ci].scene.pos);
                self.strand_dog(ci, d, p);
            }
        }
        let mut with = self.companions(ci, a);
        // Family seen to and waiting for them (Section 65 review).
        with.extend(self.waiting_with(ci, k));
        with.sort();
        with.dedup();
        // The one taken away goes first, so their children waiting with
        // them are seen to be left (Section 65).
        {
            let x = &mut self.emergency.cases[ci].casualties[k];
            x.state = CasState::Aboard;
            x.unit = Some(u);
        }
        let kids = self.left_without_grown_up(ci, &with);
        for j in with {
            if kids.contains(&j) {
                let by = self.crew_for_child(ci, u);
                self.take_to_family(ci, j, by);
                continue;
            }
            let o = self.emergency.cases[ci].casualties[j].actor;
            self.emergency.cases[ci].casualties[j].state = CasState::OnTheirWay;
            self.release_actor(o);
        }
        let x = &mut self.emergency.cases[ci].casualties[k];
        x.state = CasState::Aboard;
        x.unit = Some(u);
        self.emergency.responders[u.index()].carrying.push(a);
        self.contact.faults.retain(|f| f.actor != a);
        self.contact.exposures.retain(|e| e.actor != a);
        match a {
            Actor::Resident(r) => {
                self.walk_ended(r);
                let case = self.emergency.cases[ci].id;
                let res = &mut self.residents[r.index()];
                res.trip_seq += 1;
                res.plan.clear();
                res.plan_idx = 0;
                res.plan_gen += 1;
                res.itinerary.clear();
                res.state = ResState::Care { case };
                res.last_note = match self.emergency.responders[u.index()].service {
                    Service::Police => "under arrest, in the police car".into(),
                    _ => "taken to hospital by ambulance".into(),
                };
                self.part_touch(r);
            }
            Actor::Dog(d) => {
                self.dogs[d.index()].with = None;
                if let Err(i) = self.emergency.dogs_away.binary_search(&d) {
                    self.emergency.dogs_away.insert(i, d);
                }
            }
        }
    }

    /// Nobody left down in the road and every service finished: the scene
    /// is cleared, the vehicle that hit them drives on and the traffic
    /// moves.
    pub(crate) fn case_check_clear(&mut self, ci: usize) {
        let c = &self.emergency.cases[ci];
        if !c.open() || c.reported.is_none() {
            return;
        }
        if c.needs.iter().any(|n| n.state != NeedState::Done) {
            return;
        }
        if c.casualties.iter().any(|x| {
            x.state == CasState::Down && (x.incident.is_some() || matches!(x.actor, Actor::Dog(_)))
        }) {
            return;
        }
        let now = self.tick;
        // Anyone still waiting with them goes on.
        let waiting: Vec<usize> = (0..c.casualties.len())
            .filter(|k| c.casualties[*k].state == CasState::Down)
            .collect();
        for k in waiting {
            let a = self.emergency.cases[ci].casualties[k].actor;
            self.emergency.cases[ci].casualties[k].state = CasState::OnTheirWay;
            self.release_actor(a);
        }
        let c = &mut self.emergency.cases[ci];
        c.scene.cleared = Some(now);
        let vehicle = c.vehicle;
        let held: Vec<MoverId> = c
            .scene
            .held
            .iter()
            .filter(|h| !h.bay)
            .map(|h| h.mover)
            .collect();
        let n = held.len();
        let seized = matches!(vehicle, MoverId::Car(v)
            if matches!(self.transport.vehicles[v.index()].state, VehicleState::Held(_)));
        self.release_held(vehicle);
        for m in held {
            self.release_held(m);
        }
        if let MoverId::Car(v) = vehicle {
            if let VehicleState::Driven(d) = self.transport.vehicles[v.index()].state {
                self.residents[d.index()].last_note = "drove on after the scene was cleared".into();
            }
        }
        let gone = if seized {
            format!("{} was taken away", self.emergency.cases[ci].by)
        } else {
            format!("{} drove on", self.mover_name(vehicle))
        };
        self.case_note(
            ci,
            format!(
                "scene cleared; {gone}{}",
                if n > 0 {
                    format!(
                        ", and {n} vehicle{} held behind the scene",
                        if n == 1 { "" } else { "s" }
                    )
                } else {
                    String::new()
                }
            ),
        );
    }

    // ------------------------------------------------------- in the towns

    /// Responder `u` reached the towns with whoever it carries: hospital,
    /// the vet, or a dog to be rehomed.
    pub(crate) fn hand_over_in_towns(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(job) = self.emergency.responders[u.index()].job.clone() else {
            return;
        };
        let ci = job.case.index();
        let carrying = std::mem::take(&mut self.emergency.responders[u.index()].carrying);
        for a in carrying {
            let Some(k) = self.emergency.cases[ci]
                .casualties
                .iter()
                .position(|x| x.actor == a)
            else {
                continue;
            };
            let hurt = self.emergency.cases[ci].casualties[k].hurt;
            if self.arrested_in(self.emergency.cases[ci].id, a) {
                let until = self.hold_in_custody(ci, k);
                let x = &mut self.emergency.cases[ci].casualties[k];
                x.state = CasState::Away;
                x.unit = None;
                x.until = until;
                continue;
            }
            let days = match (a, hurt) {
                (Actor::Resident(_), _) => {
                    let mut rng =
                        SimRng::stream(self.seed, "hospital", ((ci as u64) << 16) | k as u64);
                    rng.range(HOSPITAL_DAYS.0, HOSPITAL_DAYS.1)
                }
                (Actor::Dog(_), Hurt::Serious) => {
                    let mut rng = SimRng::stream(self.seed, "vet", ((ci as u64) << 16) | k as u64);
                    rng.range(VET_DAYS_SERIOUS.0, VET_DAYS_SERIOUS.1)
                }
                (Actor::Dog(_), Hurt::Minor) => VET_DAYS_MINOR,
                (Actor::Dog(d), _) => {
                    // A dog with no household left: rehomed by the rescue.
                    let x = &mut self.emergency.cases[ci].casualties[k];
                    x.state = CasState::Home;
                    x.unit = None;
                    self.dogs[d.index()].gone = true;
                    self.emergency.dogs_away.retain(|o| *o != d);
                    let who = self.actor_name(a);
                    self.case_note(ci, format!("{who} went to the rescue centre to be rehomed"));
                    continue;
                }
            };
            let until = (day_of(now) - 1 + days as u64) * TICKS_PER_DAY + DISCHARGE_AT;
            let x = &mut self.emergency.cases[ci].casualties[k];
            x.state = CasState::Away;
            x.unit = None;
            x.until = until;
            let who = self.actor_name(a);
            let place = match a {
                Actor::Resident(r) => {
                    self.emergency.stats.admitted += 1;
                    self.residents[r.index()].last_note =
                        format!("in hospital in the towns until {}", fmt_hm(until));
                    "hospital"
                }
                Actor::Dog(_) => "the vet",
            };
            self.tell_family(
                a,
                &format!("is in {place} in the towns until {}", fmt_hm(until)),
                0,
            );
            self.case_note(
                ci,
                format!("{who} admitted to {place} until {}", fmt_hm(until)),
            );
        }
        self.case_rewake(ci);
    }

    /// Responder `u` brought its passenger home.
    pub(crate) fn hand_over_at_home(&mut self, u: ResponderId, home: PlaceId) {
        let carrying = self.emergency.responders[u.index()].carrying.clone();
        let drops = self.emergency.responders[u.index()].drops.clone();
        // Only a crew bringing someone home lets out people who live here
        // without a drop; a crew stopping on the way from a scene (a child
        // for their family) keeps its patient or prisoner aboard (Section
        // 65 review).
        let bringing_home = self.emergency.responders[u.index()]
            .job
            .as_ref()
            .is_some_and(|j| j.home);
        let mut left = Vec::new();
        for a in carrying {
            let dropped = drops.iter().any(|(d, p)| *d == a && *p == home);
            let mine = match a {
                // A child brought to their family is handed over only to a
                // grown-up of theirs; until one is there the crew wait.
                // While every grown-up of theirs is in hospital, others look
                // after them (as the care rule has it; provisional: no carer
                // is modelled yet), and the crew leave them at home (Section
                // 65 review).
                Actor::Resident(r) if dropped => {
                    self.carers_present(r, home, None)
                        || self.carers_in_care(r)
                        || self.carer_is_patient(r)
                }
                Actor::Resident(r) => {
                    bringing_home
                        && self.resident(r).home == home
                        && !self.dropping_elsewhere(&drops, a)
                }
                Actor::Dog(_) => {
                    drops.iter().any(|(d, p)| *d == a && *p == home)
                        || self.dog_home(a) == Some(home)
                }
            };
            if !mine {
                left.push(a);
                continue;
            }
            let found = self.emergency.cases.iter().enumerate().find_map(|(ci, c)| {
                c.casualties
                    .iter()
                    .position(|x| x.actor == a && x.unit == Some(u) && x.state == CasState::Aboard)
                    .map(|k| (ci, k))
            });
            let Some((ci, k)) = found else {
                left.push(a);
                continue;
            };
            let x = &mut self.emergency.cases[ci].casualties[k];
            x.state = CasState::Home;
            x.unit = None;
            let who = self.actor_name(a);
            match a {
                Actor::Resident(r) if dropped => {
                    let now = self.tick;
                    let met = self.carers_present(r, home, None);
                    let res = &mut self.residents[r.index()];
                    res.state = ResState::At(home);
                    let (note, case) = if met {
                        (
                            "brought to their family by the crew",
                            "handed to their family at",
                        )
                    } else {
                        (
                            "brought home by the crew; a relative or a foster carer looks after them while their family are in hospital",
                            "handed to others to look after (their family are in hospital) at",
                        )
                    };
                    res.last_note = note.into();
                    res.exception(now, note);
                    let h = res.household;
                    self.part_touch(r);
                    self.schedule(now, crate::world::Event::Replan { household: h });
                    let place = self.place(home).name.clone();
                    self.case_note(ci, format!("{who} {case} {place}"));
                    continue;
                }
                Actor::Resident(r) => {
                    let now = self.tick;
                    let custody = self.arrested_in(self.emergency.cases[ci].id, a);
                    let res = &mut self.residents[r.index()];
                    res.state = ResState::At(home);
                    if custody {
                        res.last_note =
                            "home after police custody (released under investigation)".into();
                        res.exception(now, "came home after police custody");
                    } else {
                        res.last_note = "home from hospital".into();
                        res.exception(now, "came home from hospital");
                        self.emergency.stats.home_again += 1;
                    }
                    self.part_touch(r);
                }
                Actor::Dog(d) => {
                    self.emergency.dogs_away.retain(|o| *o != d);
                    self.dogs[d.index()].with = None;
                }
            }
            self.case_note(ci, format!("{who} brought home"));
        }
        let r = &mut self.emergency.responders[u.index()];
        r.drops
            .retain(|(a, p)| *p != home || (matches!(a, Actor::Resident(_)) && left.contains(a)));
        r.carrying = left;
    }

    /// Is `a` aboard to be dropped somewhere other than its home?
    fn dropping_elsewhere(&self, drops: &[(Actor, PlaceId)], a: Actor) -> bool {
        drops.iter().any(|(d, _)| *d == a)
    }

    fn dog_home(&self, a: Actor) -> Option<PlaceId> {
        match a {
            Actor::Dog(d) => {
                let h = self.dogs[d.index()].household;
                Some(self.households[h.index()].home)
            }
            Actor::Resident(r) => Some(self.resident(r).home),
        }
    }

    // ------------------------------------------------------- inspection

    /// Where a person in care is, at `t` (None: in the towns).
    pub fn care_pos_at(&self, rid: ResidentId, t: Tick) -> Option<PosMm> {
        let ResState::Care { case } = self.resident(rid).state else {
            return None;
        };
        let x = self.emergency.cases[case.index()]
            .casualties
            .iter()
            .find(|x| x.actor == Actor::Resident(rid))?;
        match (x.state, x.unit) {
            (CasState::Aboard, Some(u)) => self.responder_pos_at(u, t),
            _ => None,
        }
    }

    /// Where a dog away because of a case is at `t` (None: in the towns).
    pub fn dog_care_pos_at(&self, d: DogId, t: Tick) -> Option<PosMm> {
        let x = self
            .emergency
            .cases
            .iter()
            .rev()
            .flat_map(|c| c.casualties.iter())
            .find(|x| {
                x.actor == Actor::Dog(d)
                    && x.state != CasState::Home
                    && x.state != CasState::OnTheirWay
            })?;
        match (x.state, x.unit) {
            (CasState::Down, _) => Some(x.pos),
            (CasState::Aboard, Some(u)) => self.responder_pos_at(u, t),
            _ => None,
        }
    }

    /// "Down in the road on Mill Lane after being hit (serious injury);
    /// Ambulance 1 on its way" and the like, for the person panel.
    pub fn care_line(&self, a: Actor) -> Option<String> {
        let now = self.tick;
        let (c, x) = self
            .emergency
            .cases
            .iter()
            .rev()
            .find_map(|c| c.casualties.iter().find(|x| x.actor == a).map(|x| (c, x)))?;
        let road = &c.scene.road;
        if self.arrested_in(c.id, a) {
            return Some(match x.state {
                CasState::Down | CasState::Aboard => {
                    "Under arrest in the police car, on the way to custody in the towns".to_string()
                }
                CasState::Away => format!(
                    "In police custody in the towns until {} (arrested after a collision on {road})",
                    fmt_hm(x.until)
                ),
                CasState::Waiting => {
                    "Released under investigation, waiting for the police car to bring them home"
                        .to_string()
                }
                CasState::Home if now < x.until + TICKS_PER_DAY => {
                    "Home after police custody; released under investigation".to_string()
                }
                _ => return None,
            });
        }
        let unit_name = |u: Option<ResponderId>| {
            u.map(|u| self.emergency.responders[u.index()].name.clone())
                .unwrap_or_else(|| "the ambulance".into())
        };
        Some(match x.state {
            CasState::Down if x.incident.is_none() => {
                format!("Stopped at the scene of a collision on {road} ({})", c.id)
            }
            CasState::Down => {
                let coming: Vec<String> = c
                    .needs
                    .iter()
                    .filter(|n| {
                        n.for_who
                            .is_none_or(|w| c.casualties.get(w as usize) == Some(x))
                    })
                    .map(|n| match n.state {
                        NeedState::Waiting if c.reported.is_some() => {
                            format!("{} not sent yet: {}", n.service.label(), n.why)
                        }
                        NeedState::Waiting => String::new(),
                        NeedState::Sent => format!("{} on its way", unit_name(n.unit)),
                        NeedState::Working => format!("{} here", unit_name(n.unit)),
                        NeedState::Done => String::new(),
                    })
                    .filter(|s| !s.is_empty())
                    .collect();
                format!(
                    "Down in the road on {road} after being hit ({}); {}",
                    x.hurt.label(),
                    if c.reported.is_none() {
                        "999 not called yet".into()
                    } else if coming.is_empty() {
                        "help has been".to_string()
                    } else {
                        coming.join("; ")
                    }
                )
            }
            CasState::OnTheirWay if now < c.at + TICKS_PER_DAY => {
                format!(
                    "Hurt on {road} today ({}); treated at the scene",
                    x.hurt.label()
                )
            }
            CasState::OnTheirWay => return None,
            CasState::Aboard => format!(
                "In {} ({}, hit on {road})",
                unit_name(x.unit),
                x.hurt.label()
            ),
            CasState::Away => match x.actor {
                Actor::Resident(_) => format!(
                    "In hospital in the towns until {} ({}, hit on {road})",
                    fmt_hm(x.until),
                    x.hurt.label()
                ),
                Actor::Dog(_) => format!(
                    "At the vet in the towns until {} ({}, hit on {road})",
                    fmt_hm(x.until),
                    x.hurt.label()
                ),
            },
            CasState::Waiting => format!(
                "Ready to come home, waiting for {}",
                match x.actor {
                    Actor::Resident(_) => "an ambulance",
                    Actor::Dog(_) => "the animal rescue van",
                }
            ),
            CasState::Home if now < x.until + TICKS_PER_DAY => {
                format!("Home again after a collision on {road}")
            }
            CasState::Home => return None,
            CasState::Died => format!("Killed in a road collision on {road} ({})", fmt_hm(c.at)),
        })
    }

    /// One line per case: what happened and the response.
    pub fn case_lines(&self) -> Vec<String> {
        self.emergency
            .cases
            .iter()
            .map(|c| self.case_line(c))
            .collect()
    }

    pub fn case_line(&self, c: &Case) -> String {
        let hit: Vec<String> = c
            .casualties
            .iter()
            .filter(|x| x.incident.is_some())
            .map(|x| format!("{} ({})", self.actor_name(x.actor), x.hurt.label()))
            .collect();
        let resp: Vec<String> = c
            .needs
            .iter()
            .map(|n| {
                let name = n
                    .unit
                    .map(|u| self.emergency.responders[u.index()].name.clone())
                    .unwrap_or_else(|| n.service.label().to_string());
                match (n.arrived, c.reported) {
                    (Some(a), Some(r)) => {
                        format!("{name} after {} min", (a - r.max(n.asked)) / MIN)
                    }
                    _ => match n.state {
                        NeedState::Waiting => format!("{name} waiting: {}", n.why),
                        _ => format!("{name} on its way"),
                    },
                }
            })
            .collect();
        let police = self
            .investigation_of(c.id)
            .map(|k| &self.police.investigations[k])
            .filter(|v| v.outcome != crate::police::Outcome::Open)
            .map(|v| format!("; police: {}", v.outcome.label()))
            .unwrap_or_default();
        let round = self
            .detour_line(c.id.index())
            .map(|l| format!("; {l}"))
            .unwrap_or_default();
        format!(
            "{} {} {} on {}: {}; {}{}{round}{police}",
            c.id,
            fmt_clock(c.at),
            c.by,
            c.scene.road,
            hit.join(", "),
            if resp.is_empty() {
                "no call yet".to_string()
            } else {
                resp.join(", ")
            },
            match c.scene.cleared {
                Some(t) => format!("; cleared {}", fmt_clock(t)),
                None => "; scene open".into(),
            }
        )
    }

    /// Village panel lines (nothing while harm is off and nothing happened).
    pub fn emergency_lines(&self) -> Vec<String> {
        let e = &self.emergency;
        if !e.harm && e.cases.is_empty() {
            return self.controls_line().into_iter().collect();
        }
        let s = &e.stats;
        let mut v = vec![format!(
            "Collisions with harm: {} hurt ({} minor, {} serious, {} killed); 999 calls {}; mean response {} min; in hospital now {}",
            s.impacts,
            s.minor,
            s.serious,
            s.fatal,
            s.calls,
            if s.arrivals > 0 {
                (s.response_ticks / s.arrivals as u64 / MIN).to_string()
            } else {
                "-".into()
            },
            e.cases
                .iter()
                .flat_map(|c| c.casualties.iter())
                .filter(|x| matches!(x.actor, Actor::Resident(_)) && x.state == CasState::Away)
                .count()
        )];
        for r in &e.responders {
            if r.phase != Stage::Base {
                v.push(format!("  {}: {}", r.name, self.responder_doing(r)));
            }
        }
        if let Some(c) = e.cases.last() {
            v.push(format!("  Latest: {}", self.case_line(c)));
            if let Some(l) = self.investigation_line(c.id) {
                v.push(format!("  {l}"));
            }
        }
        v.extend(self.police_lines());
        if let Some(l) = self.aid_line() {
            v.push(l);
        }
        if let Some(l) = self.controls_line() {
            v.push(l);
        }
        v
    }

    // ------------------------------------------------------- checks

    /// No duplicates, and everyone where their records say.
    pub fn emergency_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let e = &self.emergency;
        if *e == Emergency::default() {
            return v;
        }
        let mut seen_inc: Vec<IncidentId> = Vec::new();
        for (ci, c) in e.cases.iter().enumerate() {
            if c.id.index() != ci {
                v.push(format!("case {} out of order", c.id));
            }
            let mut actors: Vec<Actor> = Vec::new();
            for x in &c.casualties {
                if actors.contains(&x.actor) {
                    v.push(format!("{} has {} twice", c.id, x.actor));
                }
                actors.push(x.actor);
                if let Some(i) = x.incident {
                    if seen_inc.contains(&i) {
                        v.push(format!("{i} is in more than one case"));
                    }
                    seen_inc.push(i);
                }
                match (x.actor, x.state) {
                    (Actor::Resident(r), CasState::Died) => {
                        if !self.is_gone(r) {
                            v.push(format!("{r} died in {} but is not gone", c.id));
                        }
                        let n = self.life.archive.iter().filter(|a| a.who == r).count();
                        if n != 1 {
                            v.push(format!(
                                "{r} died in {} but the archive has them {n} times",
                                c.id
                            ));
                        }
                    }
                    (Actor::Resident(r), CasState::Aboard | CasState::Away | CasState::Waiting) => {
                        if self.resident(r).state != (ResState::Care { case: c.id }) {
                            v.push(format!(
                                "{r} is in the care of {} but not in that state",
                                c.id
                            ));
                        }
                    }
                    (Actor::Dog(d), CasState::Died) if !self.dogs[d.index()].gone => {
                        v.push(format!("{d} was killed in {} but is not gone", c.id));
                    }
                    _ => {}
                }
                if x.state == CasState::Aboard {
                    let ok = x
                        .unit
                        .is_some_and(|u| e.responders[u.index()].carrying.contains(&x.actor));
                    if !ok {
                        v.push(format!(
                            "{} is aboard in {} but no vehicle carries them",
                            x.actor, c.id
                        ));
                    }
                }
            }
        }
        for r in &self.residents {
            if let ResState::Care { case } = r.state {
                let ok = e.cases.get(case.index()).is_some_and(|c| {
                    c.casualties.iter().any(|x| {
                        x.actor == Actor::Resident(r.id)
                            && matches!(
                                x.state,
                                CasState::Aboard | CasState::Away | CasState::Waiting
                            )
                    })
                });
                if !ok {
                    v.push(format!("{} is in care with no case to say where", r.id));
                }
            }
        }
        for u in &e.responders {
            // Medical calls' patients are checked by `crate::medical`.
            let carrying: &[Actor] = if u.service == Service::Medical {
                &[]
            } else {
                &u.carrying
            };
            for a in carrying {
                let n = e
                    .cases
                    .iter()
                    .flat_map(|c| c.casualties.iter())
                    .filter(|x| {
                        x.actor == *a && x.unit == Some(u.id) && x.state == CasState::Aboard
                    })
                    .count();
                if n != 1 {
                    v.push(format!("{} carries {a} but {n} records say so", u.id));
                }
            }
            if u.phase == Stage::Base && (u.job.is_some() || !u.carrying.is_empty()) {
                v.push(format!("{} is at base but still has work", u.id));
            }
        }
        // One case per incident with harm: every impact since harm was on
        // is in exactly one case (an outcome is drawn once).
        let impacts = seen_inc.len() as u32;
        if impacts != e.stats.impacts {
            v.push(format!(
                "{} impacts counted but {impacts} in cases",
                e.stats.impacts
            ));
        }
        v.extend(self.police_violations());
        v.extend(self.aid_violations());
        v.extend(self.detour_violations());
        v.extend(self.controls_violations());
        v
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.emergency);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Emergency, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.emergency != Emergency::default()
}

#[cfg(test)]
mod section65_review {
    use super::*;
    use crate::t31g2::{self, Act, Plan, Split};
    const MIN: Tick = 60;

    pub(super) fn family_scene_for(after: Tick) -> (t31g2::G2, World) {
        family_scene(after)
    }

    /// The family scene of `t31g2` (parent badly hurt, child slightly),
    /// stopped `after` seconds past the moment they step out.
    fn family_scene(after: Tick) -> (t31g2::G2, World) {
        let g = t31g2::build(t31g2::SEED);
        let (parent, child) = (g.family[0], g.family[2]);
        let plan = Plan {
            name: "parent serious, child minor",
            what: "",
            harm: true,
            scripted: vec![Hurt::Serious, Hurt::Minor],
            acts: vec![(
                g.family_t,
                Act::StepOut(vec![Actor::Resident(parent), Actor::Resident(child)]),
            )],
            peek: None,
            end: g.family_t + after,
        };
        let w = t31g2::play(&g, &plan, &Split::Seconds).w;
        (g, w)
    }

    /// Review finding 1: an ambulance taking a badly hurt parent to hospital
    /// that also carries their child to the family's door leaves only the
    /// child there; the parent is not unloaded "home from hospital".
    #[test]
    fn the_badly_hurt_parent_stays_aboard_at_their_childs_door() {
        let (g, mut w) = family_scene(2540);
        let (parent, child) = (g.family[0], g.family[2]);
        let ci = 0;
        let k = |w: &World, r| {
            w.emergency.cases[ci]
                .casualties
                .iter()
                .position(|x| x.actor == Actor::Resident(r))
                .unwrap()
        };
        let (kp, kc) = (k(&w, parent), k(&w, child));
        // The parent still waits for Ambulance 1 at the scene; the child is
        // aboard Ambulance 2, to be dropped at home.
        let amb1 = w.emergency.cases[ci].needs.iter().find_map(|n| {
            n.unit
                .filter(|u| w.emergency.responders[u.index()].phase == Stage::OnScene)
                .filter(|u| w.emergency.responders[u.index()].service == Service::Ambulance)
        });
        let amb1 = amb1.expect("an ambulance at the scene");
        let x = w.emergency.cases[ci].casualties[kc].clone();
        assert_eq!(
            x.state,
            CasState::Aboard,
            "{:?}",
            w.emergency.cases[ci].notes
        );
        assert_eq!(w.emergency.cases[ci].casualties[kp].state, CasState::Down);
        // Move the child to the ambulance that will take their parent (as
        // when the child waited with them and no police were there).
        let amb2 = x.unit.unwrap();
        assert_ne!(amb1, amb2);
        let drop = w.emergency.responders[amb2.index()]
            .drops
            .iter()
            .copied()
            .find(|d| d.0 == Actor::Resident(child))
            .unwrap();
        let a = Actor::Resident(child);
        let r2 = &mut w.emergency.responders[amb2.index()];
        r2.carrying.retain(|o| *o != a);
        r2.drops.retain(|o| o.0 != a);
        let r1 = &mut w.emergency.responders[amb1.index()];
        r1.carrying.push(a);
        r1.drops.push(drop);
        w.emergency.cases[ci].casualties[kc].unit = Some(amb1);
        let end = w.tick + 4 * 60 * MIN;
        w.run_until(end);
        let notes: Vec<String> = w.emergency.cases[ci]
            .notes
            .iter()
            .map(|n| n.text.clone())
            .collect();
        let pname = w.resident(parent).name.clone();
        let name = w.resident(child).name.clone();
        assert!(
            notes
                .iter()
                .any(|n| n.contains(&format!("{name} handed to their family"))),
            "{notes:?}"
        );
        assert!(
            !notes
                .iter()
                .any(|n| n.contains(&format!("{pname} brought home"))),
            "the parent was left at home: {notes:?}"
        );
        assert!(
            notes
                .iter()
                .any(|n| n.contains(&format!("{pname} admitted to hospital"))),
            "{notes:?}"
        );
        assert!(
            w.check_invariants().is_empty(),
            "{:?}",
            w.check_invariants()
        );
    }
}

#[cfg(test)]
mod section65_review_b {
    use super::*;
    use crate::t31g2::{self, Act, Plan, Split};

    /// Review finding 3: a child and their parent both slightly hurt: the
    /// child is not taken away from a parent who is about to be seen to and
    /// go on; they go on together.
    #[test]
    fn a_slightly_hurt_child_stays_with_their_slightly_hurt_parent() {
        let g = t31g2::build(t31g2::SEED);
        let (parent, child) = (g.family[0], g.family[2]);
        let plan = Plan {
            name: "both minor",
            what: "",
            harm: true,
            scripted: vec![Hurt::Minor, Hurt::Minor],
            acts: vec![(
                g.family_t,
                Act::StepOut(vec![Actor::Resident(parent), Actor::Resident(child)]),
            )],
            peek: None,
            end: g.family_t + 3 * 3600,
        };
        let run = t31g2::play(&g, &plan, &Split::Seconds);
        let w = &run.w;
        let notes: Vec<String> = w.emergency.cases[0]
            .notes
            .iter()
            .map(|n| format!("{} {}", n.at, n.text))
            .collect();
        let name = w.resident(child).name.clone();
        assert!(
            !notes
                .iter()
                .any(|n| n.contains(&format!("took {name} to their family"))),
            "{notes:#?}"
        );
        assert!(
            notes
                .iter()
                .any(|n| n.contains(&format!("{name} at the scene; they wait for"))),
            "{notes:#?}"
        );
        assert!(
            notes
                .iter()
                .any(|n| n.contains("at the scene; they went on their way")),
            "{notes:#?}"
        );
        let c = &w.emergency.cases[0];
        assert!(c.scene.cleared.is_some(), "{notes:#?}");
        assert!(c.casualties.iter().all(|x| x.state == CasState::OnTheirWay));
        assert!(run.violations.is_empty(), "{:?} {notes:#?}", run.violations);
    }

    /// Review finding 2: with both parents taken to hospital, the crew
    /// bringing their slightly hurt child home do not wait there forever:
    /// while every grown-up of theirs is in hospital, others look after the
    /// child (as the care rule has it), and the crew go back.
    #[test]
    fn the_crew_do_not_wait_forever_when_the_family_are_in_hospital() {
        let g = t31g2::build(t31g2::SEED);
        let fam: Vec<Actor> = g.family.iter().map(|r| Actor::Resident(*r)).collect();
        let child = g.family[2];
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
        let w = &run.w;
        let notes: Vec<String> = w.emergency.cases[0]
            .notes
            .iter()
            .map(|n| format!("{} {}", n.at, n.text))
            .collect();
        let name = w.resident(child).name.clone();
        assert!(
            notes
                .iter()
                .any(|n| n.contains(&format!("took {name} to their family"))),
            "{notes:#?}"
        );
        assert!(
            notes
                .iter()
                .any(|n| n.contains(&format!("{name} handed to"))),
            "{notes:#?}"
        );
        let c = &w.emergency.cases[0];
        assert!(
            c.casualties
                .iter()
                .all(|x| x.state != CasState::Aboard || x.actor != Actor::Resident(child)),
            "{notes:#?}"
        );
        assert!(
            w.emergency
                .responders
                .iter()
                .all(|r| r.phase != Stage::AtHome),
            "{notes:#?}"
        );
        assert!(run.violations.is_empty(), "{:?} {notes:#?}", run.violations);
    }

    /// Review finding 7: a parent waiting at home for the crew bringing one
    /// child does not stay in when they must fetch another child.
    #[test]
    fn a_parent_still_goes_to_fetch_another_child() {
        let (g, mut w) = section65_review::family_scene_for(2540);
        let (other, child) = (g.family[1], g.family[2]);
        let home = w.resident(child).home;
        assert_eq!(w.resident(other).state, ResState::At(home));
        assert!(w.child_coming(other, home).is_some());
        let away = w
            .places
            .iter()
            .find(|p| p.id != home && p.kind == PlaceKind::Home)
            .unwrap()
            .id;
        let now = w.tick;
        let a = &mut w.residents[other.index()];
        a.plan = vec![Activity {
            depart_at: now,
            dest: away,
            purpose: Purpose::Collect,
            carry: vec![],
        }];
        a.plan_idx = 0;
        a.plan_gen += 1;
        let stamp = a.plan_gen;
        w.schedule(
            now,
            Event::Depart {
                resident: other,
                stamp,
                idx: 0,
            },
        );
        w.run_until(now + 60);
        assert!(
            matches!(w.resident(other).state, ResState::Walking(_)),
            "{:?}: {}",
            w.resident(other).state,
            w.resident(other).last_note
        );
    }
}
