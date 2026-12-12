//! Medical emergencies, the ambulance service and community first
//! responders (SYS-11 ambulance; T-08 part 3, Section 34).
//!
//! **How often.** With medical emergencies on (`SetMedical`), any adult in
//! the village can be taken ill or hurt badly enough to call 999: England's
//! ambulance services took 869,421 incidents in October 2026 (NHS England,
//! Ambulance Quality Indicators), 28,046 a day among 58.62 million people
//! (ONS, mid-2024), one real year's chance spread over the village's 28-day
//! year (time of day evenly, as for fires). Children's calls are left out
//! for now: their care needs a parent along, which comes later. Someone
//! taken ill away from the village (in the towns, or on the road) is not
//! the village's call. The fixtures take people ill on purpose
//! (`World::take_ill_now`).
//!
//! **The call.** The patient (or someone with them) calls 999 a minute in
//! and the call takes a minute to handle (design calls). Of England's
//! incidents 22% are dealt with on the phone ("hear and treat": a clinician
//! rings back with advice; nobody comes). The rest are categorised as the
//! ambulance services report them (AACE, the year to March 2026): category
//! 1 (life-threatening) 10% of all incidents, category 2 (emergency) 50%,
//! 3 (urgent) 17%, 4 (less urgent) 1%.
//!
//! **The county's ambulances** are based in the towns. A category 1 call
//! takes the nearest crew at once; for the others the patient waits for a
//! crew to come free, the wait drawn so that with the drive out the mean
//! response is England's (category 2 32 min 45 s, October 2026; category 3
//! 1 h 57 min 44 s and category 4 2 h 25 min 52 s, September 2026). The
//! crew get going in 3 minutes and drive the county road, on blue lights
//! for categories 1 and 2, then the village roads by the real route. A
//! category 1 call from the village comes out around 18 minutes: the
//! national mean (7 min 59 s) is mostly towns.
//!
//! **What happens.** Of incidents England's crews see, 28.5% of all are
//! treated where they are ("see and treat") and 49.6% taken to hospital
//! (45.0% to an emergency department, 4.6% elsewhere). Every category 1
//! patient goes in; the rest go in as often as keeps the share (58.2%).
//! About half of those brought in by ambulance are admitted (London
//! Ambulance Service linked data, 2019), for 3 to 10 days as after a road
//! collision; the rest go home after 2 to 6 hours in the department (74% of
//! attendances took 4 hours or less in 2024-25). The crew are on scene for
//! 30 minutes with someone they take in and 45 with someone they treat
//! (design calls), and hand over at hospital in 32 min 24 s (AACE mean,
//! the year to March 2026). Whoever comes out of hospital is brought home
//! by the ambulance service (a design call: patient transport, as after a
//! collision). Nobody dies of the emergency itself: deaths come from the
//! life tables, as before.
//!
//! **Community first responders** (`SetFirstResponders`) are volunteers
//! trained by the ambulance service to reach a patient first. A council
//! sets up a scheme for its villages; up to four adults (18 to 75) in each
//! village it covers volunteer, those without a job first (design calls).
//! Each books on for one evening a week, 5 pm to midnight (the NIHR study
//! of England's schemes: on average one 7-hour shift a week), the
//! scheme's volunteers on different evenings. When a category 1 or 2 call
//! comes from a village the scheme covers, control sends the volunteer on
//! duty who can get there quickest within ten minutes' walk (they walk, as
//! the fire crews do; most drive their own cars) along with the ambulance;
//! the volunteer stays with the patient until the crew come. A council
//! buys each volunteer's kit, a response bag (£2,000) and a defibrillator
//! (£1,300), and pays £350 a year for each (phone, training, pads and
//! batteries, uniform), all in 2024 money (Edlesborough Parish Council's
//! figures for the South Central scheme).
//!
//! **Sharing** (`ShareResponders`): a council can have its scheme cover
//! another council's villages, the other paying an agreed share of what the
//! scheme spends each week; the partner's villagers volunteer too. When a
//! road closure cuts a village off, its own volunteers can still reach its
//! patients on foot while the ambulance waits on the county road at the
//! edge of the village, going in as soon as a way opens. A patient coming
//! home from hospital waits there the same way.

use crate::emergency::{Dest, Leg, Note, Responder, Service, Stage, DISCHARGE_AT, HOSPITAL_DAYS};
use crate::fire::{drive_ticks, mins_secs, Cover};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_hm, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Route, SimRng, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

// ---------------------------------------------------------------- how often

/// Incidents England's ambulance services dealt with in October 2026.
pub const INCIDENTS_OCT_2026: u64 = 869_421;
pub const OCT_DAYS: u64 = 31;
/// England's people at mid-2024 (England and Wales 61,806,682 less
/// Wales's 3,187,000).
pub const ENGLAND: u64 = 58_620_000;

/// The chance (per billion) that an adult needs an ambulance on one of
/// the village's days: a real year's chance over its 28-day year.
pub fn daily_risk_per_billion() -> u64 {
    INCIDENTS_OCT_2026 * 365 * 1_000_000_000 / OCT_DAYS / ENGLAND / ec_sim_folk::life::YEAR_DAYS
}

// ------------------------------------------------------------ the call

/// How urgent a call is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// Dealt with on the phone: nobody comes.
    Phone,
    Cat1,
    Cat2,
    Cat3,
    Cat4,
}
persist_unit_enum!(Category {
    Phone = 0,
    Cat1 = 1,
    Cat2 = 2,
    Cat3 = 3,
    Cat4 = 4
});

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Phone => "advice on the phone",
            Category::Cat1 => "category 1 (life-threatening)",
            Category::Cat2 => "category 2 (emergency)",
            Category::Cat3 => "category 3 (urgent)",
            Category::Cat4 => "category 4 (less urgent)",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Category::Phone => "phone",
            Category::Cat1 => "cat 1",
            Category::Cat2 => "cat 2",
            Category::Cat3 => "cat 3",
            Category::Cat4 => "cat 4",
        }
    }
    /// 0 for category 1 .. 3 for category 4.
    pub fn index(self) -> usize {
        match self {
            Category::Phone | Category::Cat1 => 0,
            Category::Cat2 => 1,
            Category::Cat3 => 2,
            Category::Cat4 => 3,
        }
    }
    /// On blue lights, and first responders sent.
    pub fn emergency(self) -> bool {
        matches!(self, Category::Cat1 | Category::Cat2)
    }
}

/// Of every thousand incidents: hear and treat, then categories 1 to 4.
pub const PHONE_PER_MILLE: u64 = 220;
pub const CAT_PER_MILLE: [u64; 4] = [100, 500, 170, 10];
/// Of every thousand category 2 to 4 patients seen, those taken in (so
/// that with every category 1 patient taken in, 49.6% of all incidents
/// are).
pub const CONVEY_PER_MILLE: u64 = 582;
/// Of every thousand taken in, those admitted.
pub const ADMIT_PER_MILLE: u64 = 500;

/// Taken ill to the 999 call.
pub const CALL_AFTER: Tick = MIN;
/// Handling the call.
pub const CALL_HANDLING: Tick = MIN;
/// England's mean response by category: 7:59, 32:45, 1:57:44, 2:25:52.
pub const MEAN_RESPONSE: [Tick; 4] = [479, 1_965, 7_064, 8_752];
/// Allowed for the village roads when working out the wait.
pub const VILLAGE_ALLOWANCE: Tick = 2 * MIN;
/// On scene: with someone taken in, with someone treated there.
pub const ON_SCENE_CONVEY: Tick = 30 * MIN;
pub const ON_SCENE_TREAT: Tick = 45 * MIN;
/// Handing over at the hospital, 32 min 24 s.
pub const HANDOVER: Tick = 1_944;
/// Hours in the emergency department for those not admitted.
pub const ED_HOURS: (u64, u64) = (2, 6);
/// A call waiting for a way in is looked at again this often.
pub const RETRY: Tick = 5 * MIN;

/// The county road out: on blue lights or not.
pub fn county_leg(blue: bool) -> Tick {
    if blue {
        crate::responders::BLUE_LEG
    } else {
        crate::transport::REGION_LEG
    }
}

/// The mean wait for a crew to come free, by category.
pub fn mean_wait(c: Category) -> Tick {
    let i = c.index();
    if c == Category::Cat1 {
        return 0;
    }
    let drive = CALL_HANDLING
        + crate::responders::mobilise(Service::Medical)
        + county_leg(c.emergency())
        + VILLAGE_ALLOWANCE;
    MEAN_RESPONSE[i].saturating_sub(drive)
}

// ------------------------------------------------------- first responders

/// Volunteers in each village a scheme covers.
pub const PER_VILLAGE: usize = 4;
/// Ages that can volunteer.
pub const CFR_AGES: (u32, u32) = (18, 75);
/// On duty one evening a week, from and to (time of day).
pub const DUTY: (Tick, Tick) = (17 * HOUR, 24 * HOUR);
/// Sent only if they can walk there within this.
pub const CFR_REACH: Tick = 10 * MIN;
/// Each volunteer's kit, and their upkeep a year (2024 money).
pub const KIT_P_2024: i64 = 330_000;
pub const UPKEEP_P_2024: i64 = 35_000;

pub fn kit_p() -> i64 {
    crate::eras::buys_in_base(KIT_P_2024, 2024)
}
pub fn upkeep_week_p() -> i64 {
    crate::eras::buys_in_base(UPKEEP_P_2024, 2024) / 52
}

// ---------------------------------------------------------------- records

/// Where a call is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallState {
    /// Taken ill; the call being made, or waiting for a crew to come free.
    Waiting,
    /// An ambulance on its way.
    Coming,
    /// The crew with the patient.
    OnScene,
    /// In the ambulance to hospital.
    ToHospital,
    /// In hospital in the towns.
    InHospital,
    /// Being brought home.
    ToHome,
    Done,
}
persist_unit_enum!(CallState {
    Waiting = 0,
    Coming = 1,
    OnScene = 2,
    ToHospital = 3,
    InHospital = 4,
    ToHome = 5,
    Done = 6
});

/// One 999 call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub id: u32,
    pub patient: ResidentId,
    /// Where they were taken ill.
    pub place: PlaceId,
    pub cat: Category,
    pub conveyed: bool,
    pub admitted: bool,
    /// Days in hospital (admitted) or minutes in the department.
    pub stay: u32,
    pub state: CallState,
    pub started: Tick,
    pub called: Tick,
    /// When a crew is free to go.
    pub free_at: Tick,
    pub ambulance: Option<ResponderId>,
    pub sent: Option<Tick>,
    pub arrived: Option<Tick>,
    pub cfr: Option<ResidentId>,
    pub cfr_arrived: Option<Tick>,
    /// Why no first responder was sent (empty: one was, or none asked).
    pub no_cfr: String,
    pub in_hospital: Option<Tick>,
    pub ready: Option<Tick>,
    pub home: Option<Tick>,
    /// Why the ambulance is held.
    pub why: String,
    pub step: u64,
    pub notes: Vec<Note>,
}
persist_struct!(Call {
    id,
    patient,
    place,
    cat,
    conveyed,
    admitted,
    stay,
    state,
    started,
    called,
    free_at,
    ambulance,
    sent,
    arrived,
    cfr,
    cfr_arrived,
    no_cfr,
    in_hospital,
    ready,
    home,
    why,
    step,
    notes
});

impl Call {
    /// The first help to reach the patient (a volunteer or the crew).
    pub fn first_help(&self) -> Option<Tick> {
        match (self.cfr_arrived, self.arrived) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
    pub fn open(&self) -> bool {
        self.state != CallState::Done
    }
}

/// A community first responder scheme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheme {
    pub council: Account,
    pub name: String,
    pub since: Tick,
    pub volunteers: Vec<ResidentId>,
    pub cover: Vec<Cover>,
    /// Spent on kit and upkeep so far, and this week (shared on payday).
    pub kit_p: i64,
    pub upkeep_p: i64,
    pub week_p: i64,
    /// What the council could not pay.
    pub owed_p: i64,
    /// Calls a volunteer went to, and those they reached first.
    pub calls: u32,
    pub first: u32,
}
persist_struct!(Scheme {
    council,
    name,
    since,
    volunteers,
    cover,
    kit_p,
    upkeep_p,
    week_p,
    owed_p,
    calls,
    first
});

/// A fixture's next call, instead of the draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    pub cat: Category,
    pub conveyed: bool,
    pub admitted: bool,
    /// Minutes to wait for a crew.
    pub wait_min: u32,
    /// Days admitted, or minutes in the department.
    pub stay: u32,
}
persist_struct!(Script {
    cat,
    conveyed,
    admitted,
    wait_min,
    stay
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MedicalStats {
    pub calls: u32,
    pub phone: u32,
    pub treated: u32,
    pub conveyed: u32,
    pub admitted: u32,
    /// Drawn while away from the village (not its call).
    pub away: u32,
    /// By category 1..4: calls, arrivals and call-to-arrival summed.
    pub by_cat: Vec<u32>,
    pub arrivals: Vec<u32>,
    pub response: Vec<u64>,
    pub cfr_sent: u32,
    pub cfr_first: u32,
    /// Ambulances that had to wait for a way in.
    pub held: u32,
}
persist_struct!(MedicalStats {
    calls,
    phone,
    treated,
    conveyed,
    admitted,
    away,
    by_cat,
    arrivals,
    response,
    cfr_sent,
    cfr_first,
    held
});

/// Medical emergencies and the services that answer them (`medical` save
/// chunk, written once there is a call, a scheme or they are on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Medical {
    pub on: bool,
    pub calls: Vec<Call>,
    pub schemes: Vec<Scheme>,
    /// The county's ambulances that answer medical calls.
    pub units: Vec<ResponderId>,
    pub stats: MedicalStats,
    /// Fixture hook: the next calls' draws. Empty in play.
    pub scripted: Vec<Script>,
    /// The last day drawn.
    pub drawn: u64,
}
persist_struct!(Medical {
    on,
    calls,
    schemes,
    units,
    stats,
    scripted,
    drawn
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.medical);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Medical, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.medical != Medical::default()
}

fn bump(v: &mut Vec<u32>, i: usize) {
    if v.len() < 4 {
        v.resize(4, 0);
    }
    v[i] += 1;
}

impl World {
    // ----------------------------------------------------------- commands

    pub(crate) fn cmd_set_medical(&mut self, on: bool) -> Result<String, String> {
        if self.medical.on == on {
            return Ok(if on {
                "Medical emergencies are already on".into()
            } else {
                "Medical emergencies are already off".into()
            });
        }
        self.medical.on = on;
        if on {
            let day = (self.tick / TICKS_PER_DAY + 2).max(self.medical.drawn + 1);
            self.schedule(at(day, 0, 0) + 30, Event::MedicalDraw { day });
        }
        Ok(if on {
            "Villagers can now be taken ill and call 999; the county's ambulances answer".into()
        } else {
            "Medical emergencies turned off: no new calls (anyone in care is looked after as before)"
                .into()
        })
    }

    /// Start (or end) a first responder scheme run by `village`'s council.
    pub(crate) fn cmd_set_first_responders(
        &mut self,
        village: VillageId,
        on: bool,
    ) -> Result<String, String> {
        if village.index() >= self.region.villages.len().max(1) {
            return Err(format!("there is no village {village}"));
        }
        let council = self.council_of(village);
        let label = self.council_label(council);
        let had = self
            .medical
            .schemes
            .iter()
            .position(|s| s.council == council);
        match (had, on) {
            (Some(i), true) => Ok(format!(
                "{} is already running",
                self.medical.schemes[i].name
            )),
            (None, false) => Err(format!("{label} runs no first responder scheme")),
            (Some(i), false) => {
                let s = self.medical.schemes.remove(i);
                Ok(format!(
                    "{} wound up: its {} volunteers stand down",
                    s.name,
                    s.volunteers.len()
                ))
            }
            (None, true) => {
                let name = if self.region.villages.is_empty() {
                    "The village first responders".to_string()
                } else {
                    format!("{} First Responders", self.village_name(village))
                };
                self.medical.schemes.push(Scheme {
                    council,
                    name: name.clone(),
                    since: self.tick,
                    volunteers: vec![],
                    cover: vec![],
                    kit_p: 0,
                    upkeep_p: 0,
                    week_p: 0,
                    owed_p: 0,
                    calls: 0,
                    first: 0,
                });
                let si = self.medical.schemes.len() - 1;
                let n = self.cfr_recruit(si);
                Ok(format!(
                    "{name} set up by {label}: {n} volunteers, kit {} each",
                    self.money_of_day(kit_p())
                ))
            }
        }
    }

    /// Have the scheme run by `village`'s council cover `partner`'s
    /// council's villages, `share_pct` of its spending theirs; 0 ends it.
    pub(crate) fn cmd_share_responders(
        &mut self,
        village: VillageId,
        partner: VillageId,
        share_pct: u32,
    ) -> Result<String, String> {
        let n = self.region.villages.len().max(1);
        if village.index() >= n || partner.index() >= n {
            return Err("there is no such village".into());
        }
        if share_pct > 90 {
            return Err("a partner can pay at most 90% of the scheme's costs".into());
        }
        let host = self.council_of(village);
        let other = self.council_of(partner);
        let Some(si) = self.medical.schemes.iter().position(|s| s.council == host) else {
            return Err(format!(
                "{} runs no first responder scheme",
                self.council_label(host)
            ));
        };
        if host == other {
            return Err(format!(
                "{} is already covered: its council runs the scheme",
                self.village_name(partner)
            ));
        }
        let now = self.tick;
        let label = self.council_label(other);
        let s = &mut self.medical.schemes[si];
        let name = s.name.clone();
        let had = s.cover.iter().position(|c| c.partner == other);
        if share_pct == 0 {
            return match had {
                Some(i) => {
                    let c = s.cover.remove(i);
                    self.cfr_recruit(si);
                    Ok(format!(
                        "{name} no longer covers {label}'s villages{}",
                        if c.owed_p > 0 {
                            format!(" ({} still owed)", self.pounds_of_day(c.owed_p))
                        } else {
                            String::new()
                        }
                    ))
                }
                None => Err(format!("{name} does not cover {label}'s villages")),
            };
        }
        match had {
            Some(i) => s.cover[i].share_pct = share_pct,
            None => s.cover.push(Cover {
                partner: other,
                share_pct,
                since: now,
                paid_p: 0,
                owed_p: 0,
            }),
        }
        let n = self.cfr_recruit(si);
        Ok(format!(
            "{name} covers {label}'s villages from now ({n} volunteers); {label} pays {share_pct}% of what it spends each week"
        ))
    }

    // ------------------------------------------------------------ schemes

    /// Does scheme `si` answer calls in village `v`?
    pub fn scheme_covers(&self, si: usize, v: VillageId) -> bool {
        let s = &self.medical.schemes[si];
        let c = self.council_of(v);
        s.council == c || s.cover.iter().any(|x| x.partner == c)
    }

    fn cfr_eligible(&self, r: ResidentId) -> bool {
        let x = self.resident(r);
        x.state != ResState::Gone
            && (CFR_AGES.0..=CFR_AGES.1).contains(&x.age)
            && !self.life.is_leaving(r)
            && !self.fires.stations.iter().any(|s| s.roster.contains(&r))
    }

    /// Keep scheme `si`'s volunteers who still can, and fill each covered
    /// village's places, buying kit for each new one. Returns how many.
    pub(crate) fn cfr_recruit(&mut self, si: usize) -> usize {
        let villages: Vec<VillageId> = (0..self.region.villages.len().max(1))
            .map(|i| VillageId(i as u32))
            .filter(|v| self.scheme_covers(si, *v))
            .collect();
        let old = self.medical.schemes[si].volunteers.clone();
        let mut keep: Vec<ResidentId> = old
            .iter()
            .copied()
            .filter(|r| {
                self.cfr_eligible(*r)
                    && villages.contains(&self.village_of_household(self.resident(*r).household))
            })
            .collect();
        let on_any: Vec<ResidentId> = self
            .medical
            .schemes
            .iter()
            .flat_map(|s| s.volunteers.iter().copied())
            .collect();
        let mut new = Vec::new();
        for v in villages {
            let have = keep
                .iter()
                .filter(|r| self.village_of_household(self.resident(**r).household) == v)
                .count();
            if have >= PER_VILLAGE {
                continue;
            }
            let mut cands: Vec<(bool, ResidentId)> = self
                .residents
                .iter()
                .filter(|x| {
                    self.cfr_eligible(x.id)
                        && !on_any.contains(&x.id)
                        && !keep.contains(&x.id)
                        && self.village_of_household(x.household) == v
                })
                .map(|x| (x.job.is_some(), x.id))
                .collect();
            cands.sort();
            for (_, r) in cands.into_iter().take(PER_VILLAGE - have) {
                keep.push(r);
                new.push(r);
            }
        }
        self.medical.schemes[si].volunteers = keep;
        for r in new {
            self.cfr_kit(si, r);
        }
        self.medical.schemes[si].volunteers.len()
    }

    fn cfr_kit(&mut self, si: usize, r: ResidentId) {
        let host = self.medical.schemes[si].council;
        let price = kit_p();
        let who = self.resident(r).name.clone();
        let got = self.move_money(
            host,
            Account::External,
            price,
            &format!("first responder kit for {who}"),
            None,
        );
        let s = &mut self.medical.schemes[si];
        s.kit_p += got;
        s.week_p += got;
        s.owed_p += price - got;
        self.residents[r.index()].last_note = format!("volunteered with {}", s.name);
    }

    /// On duty now: volunteer `k` of a scheme has evening `k % 7`.
    pub fn cfr_on_duty(&self, k: usize) -> bool {
        let day = self.tick / TICKS_PER_DAY + 1;
        let tod = time_of_day(self.tick);
        crate::daily::weekday(day) as usize == k % 7 && (DUTY.0..DUTY.1).contains(&tod)
    }

    /// Scheme volunteer answering call `ci` (walking to or with the
    /// patient until the crew come).
    pub fn cfr_call(&self, rid: ResidentId) -> Option<usize> {
        if self.medical.calls.is_empty() {
            return None;
        }
        self.medical
            .calls
            .iter()
            .rposition(|c| c.cfr == Some(rid) && c.open() && c.arrived.is_none())
    }

    /// With a patient, waiting for the crew: they stay.
    pub fn cfr_holds(&self, rid: ResidentId) -> Option<PlaceId> {
        let ci = self.cfr_call(rid)?;
        let c = &self.medical.calls[ci];
        c.cfr_arrived.map(|_| c.place)
    }

    /// Volunteers who could answer a call at `place` now: (who, where,
    /// walk), quickest first.
    pub fn cfr_available(&mut self, place: PlaceId) -> (Vec<(ResidentId, PlaceId, Tick)>, String) {
        let v = self.village_of_place(place);
        let mut out = Vec::new();
        let mut covering = 0;
        let mut on_duty = 0;
        for si in 0..self.medical.schemes.len() {
            if !self.scheme_covers(si, v) {
                continue;
            }
            covering += 1;
            let vols = self.medical.schemes[si].volunteers.clone();
            for (k, r) in vols.into_iter().enumerate() {
                if !self.cfr_on_duty(k) {
                    continue;
                }
                on_duty += 1;
                let x = self.resident(r);
                let ResState::At(here) = x.state else {
                    continue;
                };
                let farming = self.farm.crew.iter().any(|c| c.resident == r)
                    || self.sheep.errands.iter().any(|e| e.shepherd == r);
                if self.is_region(here)
                    || farming
                    || self.cfr_call(r).is_some()
                    || self.fire_ready(r)
                    || self
                        .fires
                        .stations
                        .iter()
                        .any(|s| s.paged.iter().any(|p| p.0 == r))
                    || self.dog_with(r).is_some()
                    || self.life.is_leaving(r)
                    || self.left_alone_if_leaves(r, here, &[]).is_some()
                {
                    continue;
                }
                let t = if here == place {
                    Some(0)
                } else {
                    let (a, b) = (self.place(here).node, self.place(place).node);
                    self.walk_route(a, b).ok().map(|r| {
                        let v = crate::folk::WALK_MM_PER_TICK;
                        ((r.length_mm + v - 1) / v) as Tick
                    })
                };
                if let Some(t) = t.filter(|t| *t <= CFR_REACH) {
                    out.push((r, here, t));
                }
            }
        }
        out.sort_by_key(|x| (x.2, x.0));
        let why = if covering == 0 {
            format!("no first responder scheme covers {}", self.village_name(v))
        } else if on_duty == 0 {
            "no first responder on duty".to_string()
        } else {
            "no first responder on duty free within ten minutes' walk".to_string()
        };
        (out, why)
    }

    // -------------------------------------------------------------- calls

    /// Can `rid` be taken ill where they are now (in the village, at a
    /// place with a road, not busy with something that holds them)?
    fn can_take_ill(&self, rid: ResidentId) -> Option<PlaceId> {
        let x = self.resident(rid);
        let ResState::At(p) = x.state else {
            return None;
        };
        if !is_adult(x.age)
            || self.is_region(p)
            || self.home_kerb(p).is_none()
            || self.life.is_leaving(rid)
            || self.dog_with(rid).is_some()
            || self.fire_ready(rid)
            || self.cfr_call(rid).is_some()
            || self.on_fire(p)
            || self.farm.crew.iter().any(|c| c.resident == rid)
            || self.sheep.errands.iter().any(|e| e.shepherd == rid)
            // Waiting for the bus with children: they would be left at the
            // stop (a design call, as for someone out with the dog).
            || self.bus.waiter(rid).is_some_and(|w| !w.carry.is_empty())
            || self.rail.waiting.iter().any(|w| w.who == rid && !w.carry.is_empty())
        {
            return None;
        }
        Some(p)
    }

    /// `rid` is taken ill where they are, now (the draw's, or a fixture's).
    #[doc(hidden)]
    pub fn take_ill_now(&mut self, rid: ResidentId) -> Result<u32, String> {
        let Some(place) = self.can_take_ill(rid) else {
            return Err("not somewhere in the village they can be taken ill".into());
        };
        let now = self.tick;
        let id = self.medical.calls.len() as u32;
        let script = if self.medical.scripted.is_empty() {
            let mut rng = SimRng::stream(self.seed, "medical", id as u64);
            let mut roll = rng.below(1000);
            let cat = if roll < PHONE_PER_MILLE {
                Category::Phone
            } else {
                roll -= PHONE_PER_MILLE;
                let mut c = Category::Cat4;
                for (i, n) in CAT_PER_MILLE.iter().enumerate() {
                    if roll < *n {
                        c = [
                            Category::Cat1,
                            Category::Cat2,
                            Category::Cat3,
                            Category::Cat4,
                        ][i];
                        break;
                    }
                    roll -= n;
                }
                c
            };
            let conveyed = cat == Category::Cat1
                || (cat != Category::Phone && rng.below(1000) < CONVEY_PER_MILLE);
            let admitted = conveyed && rng.below(1000) < ADMIT_PER_MILLE;
            let wait = mean_wait(cat);
            let wait_s = if wait == 0 {
                0
            } else {
                rng.below(2 * wait + 1)
            };
            let stay = if admitted {
                rng.range(HOSPITAL_DAYS.0, HOSPITAL_DAYS.1) as u32
            } else {
                (ED_HOURS.0 * 60 + rng.below((ED_HOURS.1 - ED_HOURS.0) * 60 + 1)) as u32
            };
            (cat, conveyed, admitted, wait_s, stay)
        } else {
            let s = self.medical.scripted.remove(0);
            (
                s.cat,
                s.conveyed,
                s.admitted,
                s.wait_min as Tick * MIN,
                s.stay,
            )
        };
        let (cat, conveyed, admitted, wait, stay) = script;
        let called = now + CALL_AFTER;
        self.medical.calls.push(Call {
            id,
            patient: rid,
            place,
            cat,
            conveyed,
            admitted,
            stay,
            state: CallState::Waiting,
            started: now,
            called,
            free_at: called + CALL_HANDLING + wait,
            ambulance: None,
            sent: None,
            arrived: None,
            cfr: None,
            cfr_arrived: None,
            no_cfr: String::new(),
            in_hospital: None,
            ready: None,
            home: None,
            why: String::new(),
            step: 0,
            notes: vec![],
        });
        let ci = id as usize;
        let who = self.resident(rid).name.clone();
        let pname = self.place(place).name.clone();
        let st = &mut self.medical.stats;
        st.calls += 1;
        if cat == Category::Phone {
            st.phone += 1;
            let c = &mut self.medical.calls[ci];
            c.state = CallState::Done;
            c.home = Some(now);
            self.call_note(
                ci,
                format!("{who} was taken ill at {pname} and called 999; a clinician rang back with advice and no ambulance was needed"),
            );
            self.residents[rid.index()].last_note =
                "rang 999; a clinician gave advice on the phone".into();
            return Ok(id);
        }
        bump(&mut st.by_cat, cat.index());
        // Young children out with them, with nobody else there to mind
        // them: the family plan again so someone fetches them (Section 37).
        let home = self.households[self.resident(rid).household.index()].home;
        let stranded = place != home && self.left_alone_if_leaves(rid, place, &[]).is_some();
        // Not waiting for the bus any more, and off work: the time worked
        // so far today counts.
        self.leave_queue(rid);
        self.clock_off(rid, place);
        {
            let r = &mut self.residents[rid.index()];
            r.state = ResState::Patient { call: id };
            r.last_note = format!("taken ill at {pname}; waiting for an ambulance");
        }
        self.part_touch(rid);
        self.call_note(ci, format!("{who} was taken ill at {pname}"));
        self.call_wake(ci, called);
        if stranded {
            let hh = self.resident(rid).household;
            self.schedule(now, Event::Replan { household: hh });
        }
        Ok(id)
    }

    fn call_note(&mut self, ci: usize, text: String) {
        let at = self.tick;
        self.medical.calls[ci].notes.push(Note { at, text });
    }

    fn call_wake(&mut self, ci: usize, t: Tick) {
        let c = &mut self.medical.calls[ci];
        c.step += 1;
        let step = c.step;
        self.schedule(
            t,
            Event::MedicalStep {
                call: ci as u32,
                step,
            },
        );
    }

    pub(crate) fn on_medical_start(&mut self, rid: ResidentId) {
        if !self.medical.on {
            return;
        }
        if self.take_ill_now(rid).is_err() {
            self.medical.stats.away += 1;
        }
    }

    pub(crate) fn on_medical_step(&mut self, u: ResponderId) {
        let now = self.tick;
        let phase = self.emergency.responders[u.index()].phase;
        let ci = self.call_of_unit(u);
        match phase {
            Stage::Base => {}
            Stage::Mobilising => {
                let blue = self.emergency.responders[u.index()].blue;
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::ToBoundary;
                r.until = now + county_leg(blue);
                self.responder_wake(u, now + county_leg(blue));
            }
            Stage::ToBoundary => {
                let b = self.boundary();
                self.emergency.responders[u.index()].at = b;
                self.unit_set_off(u);
            }
            Stage::Held => self.unit_set_off(u),
            Stage::Driving => self.unit_leg_end(u),
            Stage::OnScene => self.unit_leave_scene(u),
            Stage::AtHome => {
                if let Some(ci) = ci {
                    self.patient_home(ci, u);
                }
                self.unit_set_off(u);
            }
            Stage::ToTowns => match ci {
                Some(ci) if self.medical.calls[ci].state == CallState::ToHospital => {
                    let r = &mut self.emergency.responders[u.index()];
                    r.phase = Stage::Handover;
                    r.until = now + HANDOVER;
                    self.responder_wake(u, now + HANDOVER);
                }
                _ => self.unit_free(u),
            },
            Stage::Handover => {
                if let Some(ci) = ci {
                    self.in_hospital(ci);
                }
                self.unit_free(u);
            }
            _ => {}
        }
    }

    /// The call step: the 999 call, a crew free, ready to come home.
    pub(crate) fn on_call_step(&mut self, call: u32, step: u64) {
        let ci = call as usize;
        let Some(c) = self.medical.calls.get(ci) else {
            return;
        };
        if c.step != step {
            return;
        }
        let now = self.tick;
        match c.state {
            CallState::Waiting if c.sent.is_none() && now < c.free_at => {
                // The 999 call: categorised; a volunteer sent if one can go.
                let cat = c.cat;
                let free_at = c.free_at;
                let note = if cat == Category::Cat1 {
                    format!("999 call: {}; the nearest crew sent at once", cat.label())
                } else {
                    format!(
                        "999 call: {}; a crew free to go at {}",
                        cat.label(),
                        fmt_hm(free_at)
                    )
                };
                self.call_note(ci, note);
                if cat.emergency() {
                    self.cfr_dispatch(ci);
                }
                self.call_wake(ci, free_at);
            }
            CallState::Waiting => self.send_ambulance(ci),
            CallState::InHospital => self.fetch_home(ci),
            _ => {}
        }
    }

    fn cfr_dispatch(&mut self, ci: usize) {
        let now = self.tick;
        let place = self.medical.calls[ci].place;
        let (avail, why) = self.cfr_available(place);
        let Some((r, here, t)) = avail.into_iter().next() else {
            self.medical.calls[ci].no_cfr = why.clone();
            self.call_note(ci, why);
            return;
        };
        let si = self
            .medical
            .schemes
            .iter()
            .position(|s| s.volunteers.contains(&r));
        if let Some(si) = si {
            self.medical.schemes[si].calls += 1;
        }
        self.medical.stats.cfr_sent += 1;
        self.medical.calls[ci].cfr = Some(r);
        let name = self.resident(r).name.clone();
        self.call_note(
            ci,
            format!(
                "{name}, a first responder on duty, sent from {} ({} on foot)",
                self.place(here).name,
                mins_secs(t)
            ),
        );
        if here == place {
            self.cfr_arrived(r, place);
            return;
        }
        if self
            .start_walk(r, here, place, Purpose::FirstAid, &[])
            .is_err()
        {
            self.medical.calls[ci].cfr = None;
        } else {
            self.residents[r.index()].last_note =
                format!("answering a first responder call ({})", fmt_hm(now));
        }
    }

    /// A volunteer has reached the patient.
    pub(crate) fn cfr_arrived(&mut self, rid: ResidentId, to: PlaceId) {
        let now = self.tick;
        let Some(ci) = self
            .cfr_call(rid)
            .filter(|ci| self.medical.calls[*ci].place == to)
        else {
            // Not needed now: the crew got there first.
            self.residents[rid.index()].last_note =
                "stood down: the ambulance crew got there first".into();
            let hh = self.resident(rid).household;
            self.schedule(now, Event::Replan { household: hh });
            return;
        };
        let c = &self.medical.calls[ci];
        let since = now - c.called;
        let who = self.resident(c.patient).name.clone();
        self.medical.calls[ci].cfr_arrived = Some(now);
        self.medical.stats.cfr_first += 1;
        if let Some(si) = self
            .medical
            .schemes
            .iter()
            .position(|s| s.volunteers.contains(&rid))
        {
            self.medical.schemes[si].first += 1;
        }
        let name = self.resident(rid).name.clone();
        self.call_note(
            ci,
            format!(
                "{name} reached {who}, {} after the call; staying until the crew come",
                mins_secs(since)
            ),
        );
        self.residents[rid.index()].last_note = format!("with {who} until the ambulance comes");
    }

    fn free_unit(&mut self) -> ResponderId {
        let free = self
            .medical
            .units
            .iter()
            .copied()
            .find(|u| self.emergency.responders[u.index()].phase == Stage::Base);
        if let Some(u) = free {
            return u;
        }
        let id = ResponderId(self.emergency.responders.len() as u32);
        let n = self.medical.units.len() + 1;
        self.emergency.responders.push(Responder {
            id,
            service: Service::Medical,
            name: format!("County ambulance {n}"),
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
        self.medical.units.push(id);
        id
    }

    fn call_of_unit(&self, u: ResponderId) -> Option<usize> {
        self.medical
            .calls
            .iter()
            .rposition(|c| c.ambulance == Some(u) && c.open())
    }

    fn send_ambulance(&mut self, ci: usize) {
        let now = self.tick;
        let u = self.free_unit();
        let blue = self.medical.calls[ci].cat.emergency();
        {
            let c = &mut self.medical.calls[ci];
            c.ambulance = Some(u);
            c.sent = Some(now);
            c.state = CallState::Coming;
        }
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Mobilising;
        r.blue = blue;
        r.jobs += 1;
        r.note.clear();
        let name = r.name.clone();
        let t = now + crate::responders::mobilise(Service::Medical);
        r.until = t;
        self.call_note(
            ci,
            format!(
                "{name} sent from the towns{}",
                if blue { " on blue lights" } else { "" }
            ),
        );
        self.responder_wake(u, t);
    }

    /// Where the unit goes next.
    fn unit_set_off(&mut self, u: ResponderId) {
        let now = self.tick;
        let ci = self.call_of_unit(u);
        let r = &self.emergency.responders[u.index()];
        let Some(from) = r.at else {
            return;
        };
        let name = r.name.clone();
        let (to, dest, why) = match ci.map(|ci| (ci, self.medical.calls[ci].state)) {
            Some((ci, CallState::Coming)) => {
                let p = self.medical.calls[ci].place;
                (
                    self.home_kerb(p),
                    Dest::Patient(p),
                    "there is no open road to the patient",
                )
            }
            Some((ci, CallState::ToHome))
                if !self.emergency.responders[u.index()].carrying.is_empty()
                    && self.medical.calls[ci].home.is_none() =>
            {
                let home = self.resident(self.medical.calls[ci].patient).home;
                (
                    self.home_kerb(home),
                    Dest::Home(home),
                    "there is no open road to the patient's home",
                )
            }
            _ => (
                self.boundary(),
                Dest::Boundary,
                "there is no open road back to the county road",
            ),
        };
        match to.and_then(|t| self.route_from(from, t)) {
            Some(route) => {
                let blue = matches!(dest, Dest::Patient(_))
                    && ci.is_some_and(|ci| self.medical.calls[ci].cat.emergency());
                self.emergency.responders[u.index()].blue = blue;
                self.responder_drive(u, route, dest);
            }
            None => {
                let r = &mut self.emergency.responders[u.index()];
                let first = r.phase != Stage::Held;
                r.phase = Stage::Held;
                r.at = Some(from);
                r.note = format!("waiting: {why}");
                if first {
                    if let Some(ci) = ci {
                        self.medical.stats.held += 1;
                        self.medical.calls[ci].why = why.to_string();
                        self.call_note(ci, format!("{name} held on the county road: {why}"));
                    }
                }
                self.responder_wake(u, now + RETRY);
            }
        }
    }

    fn unit_leg_end(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(leg) = self.emergency.responders[u.index()].leg.take() else {
            return;
        };
        self.end_motion(MoverId::Service(u));
        let at = *leg.route.nodes.last().unwrap();
        {
            let r = &mut self.emergency.responders[u.index()];
            r.driven_m += leg.route.length_mm / 1000;
            r.at = Some(at);
        }
        let ci = self.call_of_unit(u);
        let stand = |w: &mut World, dest: Dest, until: Tick, phase: Stage| {
            let r = &mut w.emergency.responders[u.index()];
            r.phase = phase;
            r.blue = false;
            r.leg = Some(Leg {
                route: Route {
                    nodes: vec![at],
                    edges: vec![],
                    length_mm: 0,
                },
                depart: now,
                dest,
            });
            r.until = until;
            w.responder_wake(u, until);
        };
        match leg.dest {
            Dest::Patient(_) => {
                let Some(ci) = ci else {
                    self.unit_set_off(u);
                    return;
                };
                let c = self.medical.calls[ci].clone();
                let k = c.cat.index();
                {
                    let c = &mut self.medical.calls[ci];
                    c.arrived = Some(now);
                    c.state = CallState::OnScene;
                    c.why.clear();
                }
                let st = &mut self.medical.stats;
                bump(&mut st.arrivals, k);
                if st.response.len() < 4 {
                    st.response.resize(4, 0);
                }
                st.response[k] += now - c.called;
                let name = self.emergency.responders[u.index()].name.clone();
                self.call_note(
                    ci,
                    format!(
                        "{name} arrived, {} after the call",
                        long_span(now - c.called)
                    ),
                );
                // The volunteer hands over and goes back to their day.
                if let Some(v) = c.cfr {
                    if c.cfr_arrived.is_some() {
                        let vn = self.resident(v).name.clone();
                        self.call_note(ci, format!("{vn} handed over to the crew"));
                        self.residents[v.index()].last_note =
                            "handed over to the ambulance crew".into();
                        let hh = self.resident(v).household;
                        self.schedule(now, Event::Replan { household: hh });
                    }
                }
                let t = if c.conveyed {
                    ON_SCENE_CONVEY
                } else {
                    ON_SCENE_TREAT
                };
                stand(self, leg.dest, now + t, Stage::OnScene);
            }
            Dest::Home(p) => {
                stand(
                    self,
                    Dest::Home(p),
                    now + crate::responders::HANDOVER_HOME,
                    Stage::AtHome,
                );
            }
            Dest::Boundary => {
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::ToTowns;
                r.at = None;
                r.blue = false;
                r.until = now + crate::transport::REGION_LEG;
                self.responder_wake(u, now + crate::transport::REGION_LEG);
            }
            _ => {}
        }
    }

    /// The crew have finished at the scene: in to hospital, or left at
    /// home treated.
    fn unit_leave_scene(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(ci) = self.call_of_unit(u) else {
            self.unit_set_off(u);
            return;
        };
        let c = self.medical.calls[ci].clone();
        let who = self.resident(c.patient).name.clone();
        if c.conveyed {
            self.medical.stats.conveyed += 1;
            self.medical.calls[ci].state = CallState::ToHospital;
            self.emergency.responders[u.index()].carrying = vec![Actor::Resident(c.patient)];
            self.residents[c.patient.index()].last_note = "in an ambulance to hospital".into();
            self.call_note(ci, format!("{who} taken to hospital in the towns"));
        } else {
            self.medical.stats.treated += 1;
            {
                let c = &mut self.medical.calls[ci];
                c.state = CallState::Done;
                c.home = Some(now);
            }
            self.back_to_day(
                c.patient,
                c.place,
                "treated by the ambulance crew where they were",
            );
            self.call_note(
                ci,
                format!("{who} treated where they were; no need for hospital"),
            );
        }
        self.unit_set_off(u);
    }

    fn back_to_day(&mut self, rid: ResidentId, place: PlaceId, note: &str) {
        let now = self.tick;
        {
            let r = &mut self.residents[rid.index()];
            r.state = ResState::At(place);
            r.last_note = note.to_string();
        }
        // Treated at work: back on shift from now.
        self.clock_on(rid, place);
        self.part_touch(rid);
        let hh = self.resident(rid).household;
        self.schedule(now, Event::Replan { household: hh });
    }

    /// Handed over at hospital.
    fn in_hospital(&mut self, ci: usize) {
        let now = self.tick;
        let c = self.medical.calls[ci].clone();
        let ready = if c.admitted {
            (ec_sim_core::time::day_of(now) - 1 + c.stay as u64) * TICKS_PER_DAY + DISCHARGE_AT
        } else {
            now + c.stay as Tick * MIN
        };
        {
            let c = &mut self.medical.calls[ci];
            c.state = CallState::InHospital;
            c.in_hospital = Some(now);
            c.ready = Some(ready);
            c.ambulance = None;
        }
        if c.admitted {
            self.medical.stats.admitted += 1;
        }
        let who = self.resident(c.patient).name.clone();
        let text = if c.admitted {
            format!("{who} admitted to hospital; home on {}", self.when(ready))
        } else {
            format!(
                "{who} seen in the emergency department; ready to go home at {}",
                fmt_hm(ready)
            )
        };
        self.residents[c.patient.index()].last_note = if c.admitted {
            "in hospital in the towns".into()
        } else {
            "in the emergency department in the towns".into()
        };
        self.call_note(ci, text);
        self.call_wake(ci, ready);
    }

    /// Ready to come home: an ambulance collects them.
    fn fetch_home(&mut self, ci: usize) {
        let now = self.tick;
        let u = self.free_unit();
        {
            let c = &mut self.medical.calls[ci];
            c.state = CallState::ToHome;
            c.ambulance = Some(u);
        }
        let patient = self.medical.calls[ci].patient;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Mobilising;
        r.blue = false;
        r.jobs += 1;
        r.note.clear();
        r.carrying = vec![Actor::Resident(patient)];
        let name = r.name.clone();
        let t = now + crate::responders::PICK_UP;
        r.until = t;
        let who = self.resident(patient).name.clone();
        self.residents[patient.index()].last_note = "being brought home from hospital".into();
        self.call_note(
            ci,
            format!("{name} collecting {who} from hospital to bring them home"),
        );
        self.responder_wake(u, t);
    }

    /// Dropped at home.
    fn patient_home(&mut self, ci: usize, u: ResponderId) {
        let now = self.tick;
        let c = self.medical.calls[ci].clone();
        if c.home.is_some() {
            return;
        }
        self.emergency.responders[u.index()].carrying.clear();
        let home = self.resident(c.patient).home;
        {
            let c = &mut self.medical.calls[ci];
            c.home = Some(now);
        }
        self.back_to_day(c.patient, home, "home from hospital");
        let who = self.resident(c.patient).name.clone();
        let pname = self.place(home).name.clone();
        self.call_note(ci, format!("{who} back home at {pname}"));
    }

    fn unit_free(&mut self, u: ResponderId) {
        if let Some(ci) = self.call_of_unit(u) {
            let c = &mut self.medical.calls[ci];
            if c.state == CallState::ToHome && c.home.is_some() {
                c.state = CallState::Done;
            }
        }
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Base;
        r.at = None;
        r.leg = None;
        r.blue = false;
        r.carrying.clear();
        r.note.clear();
    }

    /// The roads changed: held ambulances look again.
    pub(crate) fn medical_network_changed(&mut self) {
        if self.medical.units.is_empty() {
            return;
        }
        let now = self.tick;
        let held: Vec<ResponderId> = self
            .medical
            .units
            .iter()
            .copied()
            .filter(|u| self.emergency.responders[u.index()].phase == Stage::Held)
            .collect();
        for u in held {
            self.responder_wake(u, now);
        }
    }

    // --------------------------------------------------------------- daily

    /// The night's draw: who is taken ill today, and when.
    pub(crate) fn on_medical_draw(&mut self, day: u64) {
        if !self.medical.on || day <= self.medical.drawn {
            return;
        }
        self.medical.drawn = day;
        self.schedule(at(day + 1, 0, 0) + 30, Event::MedicalDraw { day: day + 1 });
        let risk = daily_risk_per_billion();
        let adults: Vec<ResidentId> = self
            .residents
            .iter()
            .filter(|r| r.state != ResState::Gone && is_adult(r.age))
            .map(|r| r.id)
            .collect();
        for r in adults {
            let mut rng = SimRng::stream(self.seed, "medrisk", (day << 24) | r.0 as u64);
            if rng.below(1_000_000_000) < risk {
                let t = at(day, 0, 0) + rng.below(TICKS_PER_DAY);
                self.schedule(t.max(self.tick), Event::MedicalStart { resident: r });
            }
        }
    }

    /// Weekly: volunteers topped up, upkeep paid, partners' shares.
    pub(crate) fn medical_payday(&mut self) {
        for si in 0..self.medical.schemes.len() {
            self.cfr_recruit(si);
            let s = self.medical.schemes[si].clone();
            let want = upkeep_week_p() * s.volunteers.len() as i64 + s.owed_p;
            let got = if want > 0 {
                self.move_money(
                    s.council,
                    Account::External,
                    want,
                    &format!("{} upkeep", s.name),
                    None,
                )
            } else {
                0
            };
            {
                let x = &mut self.medical.schemes[si];
                x.upkeep_p += got;
                x.week_p += got;
                x.owed_p = want - got;
            }
            let week = self.medical.schemes[si].week_p;
            self.medical.schemes[si].week_p = 0;
            for k in 0..s.cover.len() {
                let c = self.medical.schemes[si].cover[k].clone();
                let want = week * c.share_pct as i64 / 100 + c.owed_p;
                if want <= 0 {
                    continue;
                }
                let why = format!(
                    "first responder cover from {} for {}",
                    s.name,
                    self.council_label(c.partner)
                );
                let got = self.move_money(c.partner, s.council, want, &why, None);
                let c = &mut self.medical.schemes[si].cover[k];
                c.paid_p += got;
                c.owed_p = want - got;
            }
        }
    }

    // ------------------------------------------------------------- where

    /// Where a patient is at `t` (None: in the towns).
    pub fn patient_pos_at(&self, rid: ResidentId, t: Tick) -> Option<ec_sim_core::PosMm> {
        let ResState::Patient { call } = self.resident(rid).state else {
            return None;
        };
        let c = self.medical.calls.get(call as usize)?;
        match c.state {
            CallState::Waiting | CallState::Coming | CallState::OnScene => {
                Some(self.graph.node(self.place(c.place).node).pos)
            }
            CallState::ToHospital | CallState::ToHome => {
                let u = c.ambulance?;
                let r = &self.emergency.responders[u.index()];
                if r.carrying.contains(&Actor::Resident(rid)) {
                    self.responder_pos_at(u, t)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Some adult of `rid`'s household is a patient: the ambulance service
    /// sees the children looked after (as after a collision).
    pub fn carer_is_patient(&self, rid: ResidentId) -> bool {
        if self.medical.calls.is_empty() {
            return false;
        }
        let h = self.resident(rid).household;
        self.households[h.index()].members.iter().any(|m| {
            let x = self.resident(*m);
            is_adult(x.age) && matches!(x.state, ResState::Patient { .. })
        })
    }

    // -------------------------------------------------------------- panels

    pub fn medical_doing(&self, r: &Responder) -> String {
        let call = self
            .medical
            .calls
            .iter()
            .rfind(|c| c.ambulance == Some(r.id) && c.open());
        let who = call
            .map(|c| self.resident(c.patient).name.clone())
            .unwrap_or_default();
        let blue = if r.blue { " on blue lights" } else { "" };
        match r.phase {
            Stage::Base => "free in the towns".into(),
            Stage::Mobilising => match call.map(|c| c.state) {
                Some(CallState::ToHome) => format!("collecting {who} from hospital"),
                _ => format!("getting ready to go to {who}"),
            },
            Stage::ToBoundary => format!("on the county road{blue}"),
            Stage::Driving => match r.leg.as_ref().map(|l| l.dest) {
                Some(Dest::Patient(_)) => format!("on its way to {who}{blue}"),
                Some(Dest::Home(p)) => format!("taking {who} home to {}", self.place(p).name),
                _ if !r.carrying.is_empty() => format!("taking {who} to hospital"),
                _ => "leaving the village".into(),
            },
            Stage::Held => r.note.clone(),
            Stage::OnScene => format!("with {who}"),
            Stage::AtHome => format!("seeing {who} into their home"),
            Stage::ToTowns if !r.carrying.is_empty() => format!("taking {who} to hospital"),
            Stage::ToTowns => "on the county road back to the towns".into(),
            Stage::Handover => format!("handing {who} over at hospital"),
            _ => String::new(),
        }
    }

    /// One line for a call.
    pub fn call_line(&self, c: &Call) -> String {
        let who = self.resident(c.patient).name.clone();
        let when = fmt_hm(c.started);
        let first = c
            .first_help()
            .map(|t| format!(", help after {}", long_span(t - c.called)))
            .unwrap_or_default();
        let state = match c.state {
            CallState::Waiting => match &c.no_cfr {
                w if !w.is_empty() => format!("waiting for an ambulance ({w})"),
                _ => "waiting for an ambulance".into(),
            },
            CallState::Coming => {
                let held = c
                    .ambulance
                    .is_some_and(|u| self.emergency.responders[u.index()].phase == Stage::Held);
                match (held, c.cfr_arrived) {
                    (true, Some(_)) => {
                        "a first responder with them; the ambulance held on the county road".into()
                    }
                    (true, None) => "the ambulance held on the county road".into(),
                    (false, Some(_)) => {
                        "a first responder with them; the ambulance on its way".into()
                    }
                    (false, None) => "the ambulance on its way".into(),
                }
            }
            CallState::OnScene => "the crew with them".into(),
            CallState::ToHospital => "on the way to hospital".into(),
            CallState::InHospital if c.admitted => format!(
                "in hospital until {}",
                c.ready.map(|t| self.when(t)).unwrap_or_default()
            ),
            CallState::InHospital => "in the emergency department".into(),
            CallState::ToHome => "being brought home".into(),
            CallState::Done if c.cat == Category::Phone => "advice on the phone".into(),
            CallState::Done if c.conveyed => "home again".into(),
            CallState::Done => "treated where they were".into(),
        };
        format!("999 for {who} ({when}, {}): {state}{first}", c.cat.short())
    }

    /// Village panel lines: open calls and schemes.
    pub fn medical_lines(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .medical
            .calls
            .iter()
            .filter(|c| c.open())
            .map(|c| self.call_line(c))
            .collect();
        for s in &self.medical.schemes {
            let on: Vec<String> = s
                .volunteers
                .iter()
                .enumerate()
                .filter(|(k, _)| self.cfr_on_duty(*k))
                .map(|(_, r)| self.resident(*r).name.clone())
                .collect();
            v.push(format!(
                "{}: {} volunteers{}; {} calls, first there {}",
                s.name,
                s.volunteers.len(),
                if on.is_empty() {
                    String::new()
                } else {
                    format!(", on duty now: {}", on.join(", "))
                },
                s.calls,
                s.first
            ));
            for c in &s.cover {
                v.push(format!(
                    "  covers {}'s villages ({}% of costs), paid {}{}",
                    self.council_label(c.partner),
                    c.share_pct,
                    self.pounds_of_day(c.paid_p),
                    if c.owed_p > 0 {
                        format!(", owes {}", self.pounds_of_day(c.owed_p))
                    } else {
                        String::new()
                    }
                ));
            }
        }
        v
    }

    /// A resident's line about their scheme, if they volunteer.
    pub fn volunteer_line(&self, rid: ResidentId) -> Option<String> {
        let (si, k) = self
            .medical
            .schemes
            .iter()
            .enumerate()
            .find_map(|(si, s)| s.volunteers.iter().position(|r| *r == rid).map(|k| (si, k)))?;
        let day = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ][k % 7];
        Some(format!(
            "First responder with {}: on duty {day} evenings, 5 pm to midnight",
            self.medical.schemes[si].name
        ))
    }

    /// Records that do not hold together.
    pub fn medical_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for c in &self.medical.calls {
            let r = self.resident(c.patient);
            let patient = matches!(r.state, ResState::Patient { call } if call == c.id);
            let should = c.open() && c.home.is_none();
            if should && !patient && r.state != ResState::Gone {
                v.push(format!(
                    "call {} is open but {} is not its patient",
                    c.id, c.patient
                ));
            }
            if !c.open() && patient {
                v.push(format!(
                    "call {} is done but {} is still its patient",
                    c.id, c.patient
                ));
            }
            if c.state == CallState::OnScene && c.ambulance.is_none() {
                v.push(format!(
                    "call {} has a crew on scene but no ambulance",
                    c.id
                ));
            }
        }
        for r in &self.residents {
            if let ResState::Patient { call } = r.state {
                match self.medical.calls.get(call as usize) {
                    Some(c) if c.patient == r.id => {}
                    _ => v.push(format!("{} is the patient of no call {call}", r.id)),
                }
            }
        }
        for u in &self.medical.units {
            let r = &self.emergency.responders[u.index()];
            if r.phase == Stage::Base && !r.carrying.is_empty() {
                v.push(format!("{} is at base with someone aboard", r.name));
            }
        }
        v
    }
}

/// "18 min 4 s", or "6 h 29 min" past an hour.
pub fn long_span(t: Tick) -> String {
    if t < HOUR {
        mins_secs(t)
    } else {
        let m = t.div_ceil(MIN);
        format!("{} h {} min", m / 60, m % 60)
    }
}

/// A drive of `len_mm` on the village roads.
pub fn village_drive(len_mm: i64) -> Tick {
    drive_ticks(len_mm)
}

#[cfg(test)]
#[path = "medical_tests.rs"]
mod tests;
