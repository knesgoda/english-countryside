//! Residents, households, jobs and trips (SYS-08).
//!
//! Records saved before SYS-08 used the tags `Household`, `Job`, `Activity`
//! and `Resident`; they still load, with the new fields at their defaults.
//! New saves use `Household2`, `Job2`, `Activity2` and `Resident2`.

use ec_sim_core::ids::*;
use ec_sim_core::Route;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

// ---------------------------------------------------------------- life stages

/// Infants need a carer with them all day.
pub fn needs_constant_care(age: u32) -> bool {
    age <= 2
}
/// Children up to 10 are taken to and from school and never left alone.
pub fn needs_escort(age: u32) -> bool {
    age <= 10
}
/// Nursery class (3-4) and school (5-16) at the village school.
pub fn school_age(age: u32) -> bool {
    (3..=16).contains(&age)
}
pub fn is_adult(age: u32) -> bool {
    age >= 17
}
pub fn is_retired(age: u32) -> bool {
    age >= 67
}

pub fn stage_label(age: u32) -> &'static str {
    match age {
        0..=2 => "baby",
        3..=4 => "nursery child",
        5..=10 => "child",
        11..=16 => "teenager",
        17..=66 => "adult",
        _ => "retired",
    }
}

// ---------------------------------------------------------------- folk

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    pub id: HouseholdId,
    pub name: String,
    pub home: PlaceId,
    pub members: Vec<ResidentId>,
    pub cash_p: i64,
    pub pantry_units: i64,
    /// Last day this household's plans were made (0 = never).
    pub planned_day: u64,
    /// Units still to buy today.
    pub shop_list: i64,
    /// Care replans made today (bounded).
    pub replans: u32,
}

impl Persist for Household {
    fn save(&self, e: &mut Enc) {
        e.tag("Household2");
        e.put(&self.id);
        e.put(&self.name);
        e.put(&self.home);
        e.put(&self.members);
        e.i64(self.cash_p);
        e.i64(self.pantry_units);
        e.u64(self.planned_day);
        e.i64(self.shop_list);
        e.u32(self.replans);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v2 = match d.tag()? {
            "Household" => false,
            "Household2" => true,
            t => return Err(DecodeError(format!("expected Household, got `{t}`"))),
        };
        let mut h = Household {
            id: d.get()?,
            name: d.get()?,
            home: d.get()?,
            members: d.get()?,
            cash_p: d.i64()?,
            pantry_units: d.i64()?,
            planned_day: 0,
            shop_list: 0,
            replans: 0,
        };
        if v2 {
            h.planned_day = d.u64()?;
            h.shop_list = d.i64()?;
            h.replans = d.u32()?;
        }
        Ok(h)
    }
}

/// Days of the week as bits, Monday = bit 0.
pub const WEEKDAYS: u32 = 0b001_1111;
pub const MON_SAT: u32 = 0b011_1111;
pub const ALL_WEEK: u32 = 0b111_1111;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: JobId,
    pub place: PlaceId,
    pub title: String,
    pub holder: Option<ResidentId>,
    pub start_tod: Tick,
    pub end_tod: Tick,
    /// Working days, Monday = bit 0.
    pub days: u32,
}

impl Job {
    pub fn works_on(&self, weekday: u32) -> bool {
        self.days & (1 << weekday) != 0
    }
}

impl Persist for Job {
    fn save(&self, e: &mut Enc) {
        e.tag("Job2");
        e.put(&self.id);
        e.put(&self.place);
        e.put(&self.title);
        e.put(&self.holder);
        e.u64(self.start_tod);
        e.u64(self.end_tod);
        e.u32(self.days);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v2 = match d.tag()? {
            "Job" => false,
            "Job2" => true,
            t => return Err(DecodeError(format!("expected Job, got `{t}`"))),
        };
        Ok(Job {
            id: d.get()?,
            place: d.get()?,
            title: d.get()?,
            holder: d.get()?,
            start_tod: d.u64()?,
            end_tod: d.u64()?,
            days: if v2 { d.u32()? } else { ALL_WEEK },
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Home,
    Work,
    Shopping,
    School,
    Leisure,
    /// Taking children to school or to a carer.
    Escort,
    /// Collecting children.
    Collect,
    /// Visiting family.
    Visit,
    /// Walking out of the village for good, to the regional road.
    Leaving,
    /// To see the doctor (SYS-11).
    Appointment,
    /// Going back where they set off from: the water closed the way ahead
    /// and there was no other (SYS-13). They try again from there.
    TurnedBack,
    /// Farm workers on shift going between the farmyard and a field to
    /// sow or harvest it (SYS-12). Not a leg of their day's plan.
    FarmWork,
    /// To a funeral (heritage: G1 decision 6).
    Funeral,
    /// An on-call firefighter answering the pager: to the fire station
    /// (SYS-11 fire, Section 33). Not a leg of their day's plan.
    FireCall,
    /// A community first responder on duty answering a 999 call: to the
    /// patient (SYS-11 ambulance, Section 34). Not a leg of their day's
    /// plan.
    FirstAid,
    /// To a market or a fête on the community calendar (SYS-07, T-26).
    Event,
}
persist_unit_enum!(Purpose { Home = 0, Work = 1, Shopping = 2, School = 3, Leisure = 4, Escort = 5, Collect = 6, Visit = 7, Leaving = 8, Appointment = 9, TurnedBack = 10, FarmWork = 11, Funeral = 12, FireCall = 13, FirstAid = 14, Event = 15 });

impl Purpose {
    pub fn label(self) -> &'static str {
        match self {
            Purpose::Home => "going home",
            Purpose::Work => "going to work",
            Purpose::Shopping => "going shopping",
            Purpose::School => "going to school",
            Purpose::Leisure => "going out",
            Purpose::Escort => "taking the children",
            Purpose::Collect => "collecting the children",
            Purpose::Visit => "visiting family",
            Purpose::Leaving => "leaving the village",
            Purpose::Appointment => "going to see the doctor",
            Purpose::TurnedBack => "turning back",
            Purpose::FarmWork => "going to work in the fields",
            Purpose::Funeral => "going to a funeral",
            Purpose::FireCall => "answering the fire pager",
            Purpose::FirstAid => "answering a first responder call",
            Purpose::Event => "going to the market or fête",
        }
    }
    /// "going to work at Joiner's workshop 1"
    pub fn towards(self, dest: &str) -> String {
        match self {
            Purpose::Home => format!("going home to {dest}"),
            Purpose::Work => format!("going to work at {dest}"),
            Purpose::Shopping => format!("going shopping at {dest}"),
            Purpose::School => format!("going to school at {dest}"),
            Purpose::Leisure => format!("going out to {dest}"),
            Purpose::Escort => format!("taking the children to {dest}"),
            Purpose::Collect => format!("collecting the children from {dest}"),
            Purpose::Visit => format!("visiting {dest}"),
            Purpose::Leaving => "leaving the village by the regional road".to_string(),
            Purpose::Appointment => format!("going to see the doctor at {dest}"),
            Purpose::TurnedBack => format!("turning back to {dest}"),
            Purpose::FarmWork => format!("walking out to {dest}"),
            Purpose::Funeral => format!("going to a funeral at {dest}"),
            Purpose::FireCall => format!("answering the fire pager: to {dest}"),
            Purpose::FirstAid => format!("answering a first responder call: to {dest}"),
            Purpose::Event => format!("going to the market or fête at {dest}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    /// Earliest departure tick.
    pub depart_at: Tick,
    pub dest: PlaceId,
    pub purpose: Purpose,
    /// Dependants who walk with this person on this leg.
    pub carry: Vec<ResidentId>,
}

impl Persist for Activity {
    fn save(&self, e: &mut Enc) {
        e.tag("Activity2");
        e.u64(self.depart_at);
        e.put(&self.dest);
        e.put(&self.purpose);
        e.put(&self.carry);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v2 = match d.tag()? {
            "Activity" => false,
            "Activity2" => true,
            t => return Err(DecodeError(format!("expected Activity, got `{t}`"))),
        };
        Ok(Activity {
            depart_at: d.u64()?,
            dest: d.get()?,
            purpose: d.get()?,
            carry: if v2 { d.get()? } else { vec![] },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub from: PlaceId,
    pub to: PlaceId,
    pub route: Route,
    pub depart: Tick,
    pub arrive: Tick,
    pub purpose: Purpose,
}
persist_struct!(Trip {
    from,
    to,
    route,
    depart,
    arrive,
    purpose
});

#[derive(Clone, Debug)]
pub enum ResState {
    At(PlaceId),
    Walking(Trip),
    /// Working with a cart; position follows the cart. `from` is where they left.
    WithCart {
        cart: CartId,
        from: PlaceId,
    },
    /// Died or moved away. The record stays (IDs are never reused); the
    /// lifecycle archive says when and why. Only lifecycle worlds use it.
    Gone,
    /// Driving the household's car (worlds with transport). The car is the
    /// one whose driver this resident is.
    Driving(Trip),
    /// On the county bus, getting off at `to` (a village stop or the towns).
    /// Where they are is where the bus is.
    Riding {
        bus: BusId,
        to: PlaceId,
        since: Tick,
        purpose: Purpose,
    },
    /// Hurt in a road collision and in the care of the emergency services
    /// (SYS-27 COL-02/03): in an ambulance, or in hospital in the towns.
    /// Where they are is the case's to say.
    Care {
        case: CaseId,
    },
    /// An on-call firefighter out with the station's fire engine (SYS-11
    /// fire, Section 33). Where they are is where the engine is; they get
    /// off at the station when it is back.
    Crew {
        unit: ResponderId,
    },
    /// Taken ill and in the ambulance service's care (SYS-11 ambulance,
    /// Section 34): waiting where they were taken ill, in an ambulance, in
    /// hospital in the towns or being brought home. Where they are is the
    /// call's to say.
    Patient {
        call: u32,
    },
    /// On a train (SYS-10 rail, Section 35), getting off at `to` (a
    /// station, or the towns). Where they are is where the train is.
    Train {
        run: u32,
        to: PlaceId,
        since: Tick,
        purpose: Purpose,
    },
    /// On a metro train or a tram (T-22 G2 transit, Section 46), getting
    /// off at `to` (a stop on its line). Where they are is where it is.
    Line {
        run: u32,
        to: PlaceId,
        since: Tick,
        purpose: Purpose,
    },
}

// Written out so the common checks (`state == ResState::At(p)`, `Gone`)
// stay inline in hot loops; comparing two trips is the rare, slow case.
impl PartialEq for ResState {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ResState::At(a), ResState::At(b)) => a == b,
            (ResState::Gone, ResState::Gone) => true,
            (ResState::WithCart { cart: a, from: f }, ResState::WithCart { cart: b, from: g }) => {
                a == b && f == g
            }
            (ResState::Walking(a), ResState::Walking(b))
            | (ResState::Driving(a), ResState::Driving(b)) => trips_eq(a, b),
            (
                ResState::Riding {
                    bus: a,
                    to: t,
                    since: s,
                    purpose: p,
                },
                ResState::Riding {
                    bus: b,
                    to: u,
                    since: v,
                    purpose: q,
                },
            ) => a == b && t == u && s == v && p == q,
            (ResState::Care { case: a }, ResState::Care { case: b }) => a == b,
            (ResState::Crew { unit: a }, ResState::Crew { unit: b }) => a == b,
            (ResState::Patient { call: a }, ResState::Patient { call: b }) => a == b,
            (
                ResState::Train {
                    run: a,
                    to: t,
                    since: s,
                    purpose: p,
                },
                ResState::Train {
                    run: b,
                    to: u,
                    since: v,
                    purpose: q,
                },
            ) => a == b && t == u && s == v && p == q,
            (
                ResState::Line {
                    run: a,
                    to: t,
                    since: s,
                    purpose: p,
                },
                ResState::Line {
                    run: b,
                    to: u,
                    since: v,
                    purpose: q,
                },
            ) => a == b && t == u && s == v && p == q,
            _ => false,
        }
    }
}
impl Eq for ResState {}

#[inline(never)]
fn trips_eq(a: &Trip, b: &Trip) -> bool {
    a == b
}

impl ResState {
    /// The trip in progress, on foot or by car.
    pub fn trip(&self) -> Option<&Trip> {
        match self {
            ResState::Walking(t) | ResState::Driving(t) => Some(t),
            _ => None,
        }
    }
    pub fn trip_mut(&mut self) -> Option<&mut Trip> {
        match self {
            ResState::Walking(t) | ResState::Driving(t) => Some(t),
            _ => None,
        }
    }
}

impl Persist for ResState {
    fn save(&self, e: &mut Enc) {
        match self {
            ResState::At(p) => {
                e.tag("at");
                e.put(p)
            }
            ResState::Walking(t) => {
                e.tag("walk");
                e.put(t)
            }
            ResState::WithCart { cart, from } => {
                e.tag("cart");
                e.put(cart);
                e.put(from)
            }
            ResState::Gone => e.tag("gone"),
            ResState::Driving(t) => {
                e.tag("drive");
                e.put(t)
            }
            ResState::Riding {
                bus,
                to,
                since,
                purpose,
            } => {
                e.tag("ride");
                e.put(bus);
                e.put(to);
                e.u64(*since);
                e.put(purpose)
            }
            ResState::Care { case } => {
                e.tag("care");
                e.put(case)
            }
            ResState::Crew { unit } => {
                e.tag("crew");
                e.put(unit)
            }
            ResState::Patient { call } => {
                e.tag("patient");
                e.u32(*call)
            }
            ResState::Train {
                run,
                to,
                since,
                purpose,
            } => {
                e.tag("train");
                e.u32(*run);
                e.put(to);
                e.u64(*since);
                e.put(purpose)
            }
            ResState::Line {
                run,
                to,
                since,
                purpose,
            } => {
                e.tag("line");
                e.u32(*run);
                e.put(to);
                e.u64(*since);
                e.put(purpose)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "at" => ResState::At(d.get()?),
            "walk" => ResState::Walking(d.get()?),
            "cart" => ResState::WithCart {
                cart: d.get()?,
                from: d.get()?,
            },
            "gone" => ResState::Gone,
            "drive" => ResState::Driving(d.get()?),
            "ride" => ResState::Riding {
                bus: d.get()?,
                to: d.get()?,
                since: d.u64()?,
                purpose: d.get()?,
            },
            "care" => ResState::Care { case: d.get()? },
            "crew" => ResState::Crew { unit: d.get()? },
            "patient" => ResState::Patient { call: d.u32()? },
            "train" => ResState::Train {
                run: d.u32()?,
                to: d.get()?,
                since: d.u64()?,
                purpose: d.get()?,
            },
            "line" => ResState::Line {
                run: d.u32()?,
                to: d.get()?,
                since: d.u64()?,
                purpose: d.get()?,
            },
            t => return Err(DecodeError(format!("bad resident state `{t}`"))),
        })
    }
}

/// Family relationship of the resident holding the link to `who`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rel {
    Partner,
    /// I am `who`'s parent.
    Parent,
    /// I am `who`'s child.
    Child,
    Grandparent,
    Grandchild,
    Sibling,
    /// I look after `who` (a relative who took in an orphaned child).
    Guardian,
    /// `who` looks after me.
    Ward,
}
persist_unit_enum!(Rel { Partner = 0, Parent = 1, Child = 2, Grandparent = 3, Grandchild = 4, Sibling = 5, Guardian = 6, Ward = 7 });

impl Rel {
    pub fn inverse(self) -> Rel {
        match self {
            Rel::Partner => Rel::Partner,
            Rel::Parent => Rel::Child,
            Rel::Child => Rel::Parent,
            Rel::Grandparent => Rel::Grandchild,
            Rel::Grandchild => Rel::Grandparent,
            Rel::Sibling => Rel::Sibling,
            Rel::Guardian => Rel::Ward,
            Rel::Ward => Rel::Guardian,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Rel::Partner => "partner",
            Rel::Parent => "parent",
            Rel::Child => "child",
            Rel::Grandparent => "grandparent",
            Rel::Grandchild => "grandchild",
            Rel::Sibling => "sibling",
            Rel::Guardian => "guardian",
            Rel::Ward => "ward",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kin {
    pub who: ResidentId,
    pub rel: Rel,
}
persist_struct!(Kin { who, rel });

/// Personality, 0-9 each. Shapes choices; never overrides needs or access.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traits {
    pub sociable: u32,
    pub thrifty: u32,
    pub homebody: u32,
}
persist_struct!(Traits {
    sociable,
    thrifty,
    homebody
});

/// One line of today's itinerary: planned departure and, once verified, the
/// actual arrival. `with` is the carer (for a child) or empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub at: Tick,
    pub dest: PlaceId,
    pub purpose: Purpose,
    pub with: Option<ResidentId>,
    pub done: Option<Tick>,
    pub note: String,
}
persist_struct!(Step {
    at,
    dest,
    purpose,
    with,
    done,
    note
});

/// What went into today's wellbeing, for the inspector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FactorKind {
    Home,
    Food,
    Work,
    Commute,
    Care,
    Services,
    Social,
    Money,
    Missed,
    /// The state of the home: damp, cold (heritage, SYS-14).
    Housing,
}
persist_unit_enum!(FactorKind { Home = 0, Food = 1, Work = 2, Commute = 3, Care = 4, Services = 5, Social = 6, Money = 7, Missed = 8, Housing = 9 });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factor {
    pub kind: FactorKind,
    /// Contribution in thousandths of the 0-100 scale (10 = 1 point).
    pub score: i64,
}
persist_struct!(Factor { kind, score });

/// Running tallies for today, folded into wellbeing at the next plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayLog {
    pub went_hungry: bool,
    pub missed: u32,
    pub care_trouble: u32,
    pub commute_ticks: u64,
    pub social: bool,
    pub late: bool,
}
persist_struct!(DayLog {
    went_hungry,
    missed,
    care_trouble,
    commute_ticks,
    social,
    late
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub id: ResidentId,
    pub name: String,
    pub age: u32,
    pub household: HouseholdId,
    pub home: PlaceId,
    pub job: Option<JobId>,
    pub state: ResState,
    pub plan: Vec<Activity>,
    pub plan_day: u64,
    pub plan_idx: u32,
    /// Incremented on every departure so stale arrival events are ignored.
    pub trip_seq: u64,
    pub last_note: String,
    // ---- SYS-08
    /// Incremented on every new plan so stale departure events are ignored.
    pub plan_gen: u64,
    pub traits: Traits,
    pub kin: Vec<Kin>,
    /// Adult who wants a job and takes a vacancy when one is in reach.
    pub seeking_work: bool,
    pub school: Option<PlaceId>,
    pub wake_at: Tick,
    pub itinerary: Vec<Step>,
    /// Recent things that went wrong, newest last (at most 6).
    pub exceptions: Vec<(Tick, String)>,
    /// 0..=1000 (shown as 0-100), time-smoothed.
    pub wellbeing: i64,
    pub factors: Vec<Factor>,
    pub today: DayLog,
    pub days_since_social: u32,
}

impl Resident {
    pub fn new(
        id: ResidentId,
        name: String,
        age: u32,
        household: HouseholdId,
        home: PlaceId,
        state: ResState,
    ) -> Resident {
        Resident {
            id,
            name,
            age,
            household,
            home,
            job: None,
            state,
            plan: vec![],
            plan_day: 0,
            plan_idx: 0,
            trip_seq: 0,
            last_note: String::new(),
            plan_gen: 0,
            traits: Traits::default(),
            kin: vec![],
            seeking_work: false,
            school: None,
            wake_at: 0,
            itinerary: vec![],
            exceptions: vec![],
            wellbeing: 600,
            factors: vec![],
            today: DayLog::default(),
            days_since_social: 0,
        }
    }

    pub fn exception(&mut self, tick: Tick, note: impl Into<String>) {
        self.exceptions.push((tick, note.into()));
        if self.exceptions.len() > 6 {
            self.exceptions.remove(0);
        }
    }

    pub fn kin_of(&self, who: ResidentId) -> Option<Rel> {
        self.kin.iter().find(|k| k.who == who).map(|k| k.rel)
    }
}

impl Persist for Resident {
    fn save(&self, e: &mut Enc) {
        e.tag("Resident2");
        e.put(&self.id);
        e.put(&self.name);
        e.u32(self.age);
        e.put(&self.household);
        e.put(&self.home);
        e.put(&self.job);
        e.put(&self.state);
        e.put(&self.plan);
        e.u64(self.plan_day);
        e.u32(self.plan_idx);
        e.u64(self.trip_seq);
        e.put(&self.last_note);
        e.u64(self.plan_gen);
        e.put(&self.traits);
        e.put(&self.kin);
        e.bool(self.seeking_work);
        e.put(&self.school);
        e.u64(self.wake_at);
        e.put(&self.itinerary);
        e.put(&self.exceptions);
        e.i64(self.wellbeing);
        e.put(&self.factors);
        e.put(&self.today);
        e.u32(self.days_since_social);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v2 = match d.tag()? {
            "Resident" => false,
            "Resident2" => true,
            t => return Err(DecodeError(format!("expected Resident, got `{t}`"))),
        };
        let (id, name, age, household, home) = (d.get()?, d.get()?, d.u32()?, d.get()?, d.get()?);
        let (job, state) = (d.get()?, d.get()?);
        let mut r = Resident::new(id, name, age, household, home, state);
        r.job = job;
        r.plan = d.get()?;
        r.plan_day = d.u64()?;
        r.plan_idx = d.u32()?;
        r.trip_seq = d.u64()?;
        r.last_note = d.get()?;
        // Older saves stamped departures with the plan day.
        r.plan_gen = r.plan_day;
        if v2 {
            r.plan_gen = d.u64()?;
            r.traits = d.get()?;
            r.kin = d.get()?;
            r.seeking_work = d.bool()?;
            r.school = d.get()?;
            r.wake_at = d.u64()?;
            r.itinerary = d.get()?;
            r.exceptions = d.get()?;
            r.wellbeing = d.i64()?;
            r.factors = d.get()?;
            r.today = d.get()?;
            r.days_since_social = d.u32()?;
        }
        Ok(r)
    }
}

/// A household's dog (SYS-08 basic animals; SYS-27 body). It lives at its
/// household's home and goes out on a lead with one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dog {
    pub id: DogId,
    pub name: String,
    pub household: HouseholdId,
    /// Out on a lead with this resident (None: at home).
    pub with: Option<ResidentId>,
    /// Left the village with its household.
    pub gone: bool,
}
persist_struct!(Dog {
    id,
    name,
    household,
    with,
    gone
});
