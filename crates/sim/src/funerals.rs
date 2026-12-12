//! Funerals and the churchyard (heritage part 1; G1 decision 6: "Funerals
//! and a churchyard come with heritage, when the church is built").
//!
//! With funerals on (`SetFunerals`, journal tag "funerals"; off by default,
//! so older worlds are unchanged), everyone who dies has a funeral about
//! three weeks later (38 h 40 min at a villager year every 28 game days), on
//! a weekday at 11:00 or 13:30. It is held at the parish church, the church
//! nearest their home that they could walk to, or, with none, at the
//! crematorium or cemetery in the towns. Their family in the village go:
//! the household they lived in and their relatives, adults and teenagers
//! (young children stay with whoever looks after them). They take the day
//! off work, teenagers miss school, and those going to the towns need a car
//! or the bus. Each goes there and back on their own feet or wheels; who was
//! there is counted when the service starts.
//!
//! Four in five are cremated in the towns after the service; one in five is
//! buried, in the churchyard of the church that held the service if it has
//! room (beside their partner if their partner lies there), otherwise in the
//! cemetery in the towns. Every grave keeps the names, ages and dates of
//! those in it, by their resident IDs.
//!
//! The funeral is paid for from the estate (the household's money), when the
//! village keeps accounts: the funeral director's charge for a simple
//! cremation or burial, plus the church's fees for a service in church and a
//! burial in its churchyard. What the estate cannot cover is met by family
//! beyond the village or a Funeral Expenses Payment, and recorded.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Persist, SimRng, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// From death to funeral: about three weeks (NAFD, via Golden Charter,
/// 2026), at a villager year every 28 game days.
pub const FUNERAL_GAP: Tick = 21 * TICKS_PER_DAY * 28 / 365;
/// Funerals start at these times of day, Monday to Friday.
pub const SLOTS: [Tick; 2] = [11 * HOUR, 13 * HOUR + 30 * MIN];
/// The service.
pub const SERVICE: Tick = 40 * MIN;
/// The committal at the graveside (a burial in the churchyard), or at the
/// crematorium or cemetery in the towns.
pub const COMMITTAL: Tick = 20 * MIN;
/// Mourners aim to be there this long before the start.
pub const ARRIVE_EARLY: Tick = 15 * MIN;
/// Burials per 10,000 funerals: 100% less the cremation rate of 80.25%
/// (Cremation Society, British Islands 2024, provisional).
pub const BURIAL_PER_10K: u64 = 1_975;
/// Simple attended cremation and burial (SunLife Cost of Dying 2026), pence.
pub const CREMATION_P: i64 = 351_800;
pub const BURIAL_P: i64 = 475_800;
/// Church of England fees, 2026: a funeral service in church, and burial in
/// the churchyard straight after a service in church.
pub const CHURCH_SERVICE_P: i64 = 24_400;
pub const CHURCHYARD_BURIAL_P: i64 = 39_000;
/// Graves a hectare holds: 4,000 to 5,000 (London Assembly burial space
/// study); the middle of the range.
pub const GRAVES_PER_HA: i64 = 4_500;
/// A churchyard's burial ground (game figure, provisional: a quarter of a
/// hectare, a typical small village churchyard).
pub const CHURCHYARD_M2: i64 = 2_500;
/// Finished funerals kept for the panels.
const KEEP_DONE: usize = 200;

/// Graves a churchyard has room for.
pub fn churchyard_graves() -> u32 {
    (CHURCHYARD_M2 * GRAVES_PER_HA / 10_000) as u32
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FuneralState {
    Arranged,
    /// Held at `tick`; who came, and why the rest did not.
    Held {
        tick: Tick,
        came: Vec<ResidentId>,
        missed: Vec<(ResidentId, String)>,
    },
}

impl Persist for FuneralState {
    fn save(&self, e: &mut Enc) {
        match self {
            FuneralState::Arranged => e.tag("arranged"),
            FuneralState::Held { tick, came, missed } => {
                e.tag("held");
                e.u64(*tick);
                e.put(came);
                e.put(missed);
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "arranged" => FuneralState::Arranged,
            "held" => FuneralState::Held {
                tick: d.u64()?,
                came: d.get()?,
                missed: d.get()?,
            },
            t => return Err(DecodeError(format!("bad funeral state `{t}`"))),
        })
    }
}

/// Where someone was laid to rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Cremated,
    /// In this churchyard, in grave number `grave`.
    Churchyard {
        church: PlaceId,
        grave: u32,
    },
    /// The cemetery in the towns.
    TownsCemetery,
}

impl Persist for Rest {
    fn save(&self, e: &mut Enc) {
        match self {
            Rest::Cremated => e.tag("cremated"),
            Rest::Churchyard { church, grave } => {
                e.tag("churchyard");
                e.put(church);
                e.u32(*grave);
            }
            Rest::TownsCemetery => e.tag("cemetery"),
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "cremated" => Rest::Cremated,
            "churchyard" => Rest::Churchyard {
                church: d.get()?,
                grave: d.u32()?,
            },
            "cemetery" => Rest::TownsCemetery,
            t => return Err(DecodeError(format!("bad resting place `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Funeral {
    pub id: u32,
    pub who: ResidentId,
    pub name: String,
    pub age: u32,
    pub died: Tick,
    /// The church, or the towns.
    pub place: PlaceId,
    pub slot: Tick,
    /// Buried rather than cremated.
    pub burial: bool,
    /// Where they were laid to rest; set once the funeral is held.
    pub rest: Option<Rest>,
    /// The family expected there.
    pub mourners: Vec<ResidentId>,
    /// The bill, what the estate paid and what others met.
    pub cost_p: i64,
    pub estate_p: i64,
    pub others_p: i64,
    pub state: FuneralState,
}
persist_struct!(Funeral {
    id,
    who,
    name,
    age,
    died,
    place,
    slot,
    burial,
    rest,
    mourners,
    cost_p,
    estate_p,
    others_p,
    state
});

impl Funeral {
    /// How long from the start until mourners leave.
    pub fn length(&self, in_church_yard: bool) -> Tick {
        if in_church_yard {
            SERVICE + COMMITTAL
        } else {
            SERVICE
        }
    }
}

/// Someone laid to rest in a grave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buried {
    pub who: ResidentId,
    pub name: String,
    pub age: u32,
    pub died: Tick,
}
persist_struct!(Buried {
    who,
    name,
    age,
    died
});

/// One grave: everyone in it, in the order they were laid there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grave {
    pub church: PlaceId,
    /// Numbered from 1 in each churchyard.
    pub number: u32,
    pub buried: Vec<Buried>,
}
persist_struct!(Grave {
    church,
    number,
    buried
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FuneralStats {
    pub arranged: u32,
    pub held: u32,
    pub in_church: u32,
    pub in_towns: u32,
    pub cremated: u32,
    pub buried_churchyard: u32,
    pub buried_towns: u32,
    /// Mourners expected, and those who were there.
    pub expected: u32,
    pub came: u32,
    pub paid_p: i64,
    pub others_p: i64,
}
persist_struct!(FuneralStats {
    arranged,
    held,
    in_church,
    in_towns,
    cremated,
    buried_churchyard,
    buried_towns,
    expected,
    came,
    paid_p,
    others_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Funerals {
    pub on: bool,
    pub next_id: u32,
    /// Funerals still to come, in the order they were arranged.
    pub open: Vec<Funeral>,
    /// Funerals held, oldest first (the last `KEEP_DONE`).
    pub done: Vec<Funeral>,
    /// Every grave in every churchyard, in the order they were dug.
    pub graves: Vec<Grave>,
    pub stats: FuneralStats,
}
persist_struct!(Funerals {
    on,
    next_id,
    open,
    done,
    graves,
    stats
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.funerals);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Funerals, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.funerals != Funerals::default()
}

fn day_of(t: Tick) -> u64 {
    t / TICKS_PER_DAY + 1
}

/// The first funeral time at or after `t`, Monday to Friday.
pub fn first_slot(t: Tick) -> Tick {
    let mut day = day_of(t);
    loop {
        if crate::daily::weekday(day) < 5 {
            for s in SLOTS {
                let at = (day - 1) * TICKS_PER_DAY + s;
                if at >= t {
                    return at;
                }
            }
        }
        day += 1;
    }
}

/// Is this death followed by a burial (the rest are cremated)?
pub fn buried(seed: u64, who: ResidentId) -> bool {
    SimRng::stream(seed, "funeral", who.0 as u64).below(10_000) < BURIAL_PER_10K
}

impl World {
    /// `SetFunerals`.
    pub(crate) fn cmd_set_funerals(&mut self, on: bool) -> Result<String, String> {
        if self.funerals.on == on {
            return Ok(if on {
                "Funerals are already held".into()
            } else {
                "Funerals are already off".into()
            });
        }
        self.funerals.on = on;
        if on {
            return Ok("Those who die now have a funeral, and a grave if they are buried".into());
        }
        // Funerals already arranged still go ahead.
        Ok("No more funerals will be arranged".into())
    }

    /// The parish church for a home: the nearest church its household
    /// could walk to that is not shut for repairs.
    pub(crate) fn parish_church(&self, home: PlaceId) -> Option<PlaceId> {
        let reach = self.walk_reach(self.place(home).node);
        let at = self.graph.node(self.place(home).node).pos;
        self.kind_index()[PlaceKind::Church as usize]
            .iter()
            .copied()
            .filter(|c| reach[self.place(*c).node.index()] && !self.shut_for_repairs(*c))
            .min_by_key(|c| (self.graph.node(self.place(*c).node).pos.dist_mm(at), *c))
    }

    /// Graves dug so far in `church`'s churchyard.
    pub fn graves_in(&self, church: PlaceId) -> u32 {
        self.funerals
            .graves
            .iter()
            .filter(|g| g.church == church)
            .count() as u32
    }

    /// Someone has just died (`pass_away_now`, before the household is
    /// wound up): arrange the funeral and pay for it from the estate.
    pub(crate) fn arrange_funeral(&mut self, rid: ResidentId, h: HouseholdId, home: PlaceId) {
        if !self.funerals.on {
            return;
        }
        let r = self.resident(rid);
        let (name, age) = (r.name.clone(), r.age);
        let church = self.parish_church(home);
        let place = match church {
            Some(c) => c,
            None => match self.region_place() {
                Some(p) => p,
                // No church and no road out: nowhere to hold it here.
                None => return,
            },
        };
        let burial = buried(self.seed, rid);
        let slot = first_slot(self.tick + FUNERAL_GAP);
        // The family: the household they lived in, and relatives in the
        // village; adults and teenagers.
        let mut mourners: Vec<ResidentId> = self.households[h.index()]
            .members
            .iter()
            .copied()
            .chain(self.resident(rid).kin.iter().map(|k| k.who))
            .filter(|m| *m != rid && !self.is_gone(*m))
            .filter(|m| !needs_escort(self.resident(*m).age))
            .collect();
        mourners.sort();
        mourners.dedup();
        let in_towns = church.is_none();
        let yard = !in_towns && burial && self.churchyard_room(place, rid).is_some();
        let cost = if burial { BURIAL_P } else { CREMATION_P }
            + if in_towns { 0 } else { CHURCH_SERVICE_P }
            + if yard { CHURCHYARD_BURIAL_P } else { 0 };
        let estate = if self.finance.enabled {
            let paid = self.move_money(
                Account::Household(h),
                Account::External,
                cost,
                "funeral (from the estate)",
                None,
            );
            self.funerals.stats.paid_p += paid;
            paid
        } else {
            0
        };
        let others = if self.finance.enabled {
            cost - estate
        } else {
            0
        };
        self.funerals.stats.others_p += others;
        let id = self.funerals.next_id;
        self.funerals.next_id += 1;
        self.funerals.stats.arranged += 1;
        let where_ = self.place(place).name.clone();
        let when = crate::health::fmt_slot(slot);
        for m in &mourners {
            let tick = self.tick;
            let o = &mut self.residents[m.index()];
            o.exception(tick, format!("{name}'s funeral: {where_}, {when}"));
        }
        self.log(format!(
            "{rid} {name}: funeral at {where_} {when} ({}, {} mourners)",
            if burial { "burial" } else { "cremation" },
            mourners.len()
        ));
        self.funerals.open.push(Funeral {
            id,
            who: rid,
            name,
            age,
            died: self.tick,
            place,
            slot,
            burial,
            rest: None,
            mourners,
            cost_p: cost,
            estate_p: estate,
            others_p: others,
            state: FuneralState::Arranged,
        });
        self.schedule(slot, Event::Funeral { id });
    }

    /// Where `rid` would be buried in `church`'s churchyard: their
    /// partner's grave (if they lie there alone), or a new grave if there is
    /// room. `Some(None)`: a new grave.
    fn churchyard_room(&self, church: PlaceId, rid: ResidentId) -> Option<Option<usize>> {
        let partners: Vec<ResidentId> = self
            .resident(rid)
            .kin
            .iter()
            .filter(|k| k.rel == Rel::Partner)
            .map(|k| k.who)
            .collect();
        if let Some(i) = self.funerals.graves.iter().position(|g| {
            g.church == church && g.buried.len() == 1 && partners.contains(&g.buried[0].who)
        }) {
            return Some(Some(i));
        }
        (self.graves_in(church) < churchyard_graves()).then_some(None)
    }

    /// The funeral starts: who is there, then the burial or cremation.
    pub(crate) fn on_funeral(&mut self, id: u32) {
        let Some(i) = self.funerals.open.iter().position(|f| f.id == id) else {
            return;
        };
        if self.funerals.open[i].slot != self.tick {
            return;
        }
        let mut f = self.funerals.open.remove(i);
        let (mut came, mut missed) = (vec![], vec![]);
        for m in &f.mourners {
            let r = self.resident(*m);
            if r.state == ResState::At(f.place) {
                came.push(*m);
            } else {
                let why = if r.state == ResState::Gone {
                    "no longer here".to_string()
                } else if self.is_region(f.place) && !self.towns_reachable(*m) {
                    "no way to the towns (no car, no bus)".to_string()
                } else if r.last_note.is_empty() {
                    "not there".to_string()
                } else {
                    r.last_note.clone()
                };
                missed.push((*m, why));
            }
        }
        let in_towns = self.is_region(f.place);
        let rest = if !f.burial {
            Rest::Cremated
        } else if in_towns {
            Rest::TownsCemetery
        } else {
            match self.churchyard_room(f.place, f.who) {
                Some(found) => {
                    let entry = Buried {
                        who: f.who,
                        name: f.name.clone(),
                        age: f.age,
                        died: f.died,
                    };
                    let gi = match found {
                        Some(gi) => {
                            self.funerals.graves[gi].buried.push(entry);
                            gi
                        }
                        None => {
                            let number = self.graves_in(f.place) + 1;
                            self.funerals.graves.push(Grave {
                                church: f.place,
                                number,
                                buried: vec![entry],
                            });
                            self.funerals.graves.len() - 1
                        }
                    };
                    Rest::Churchyard {
                        church: f.place,
                        grave: self.funerals.graves[gi].number,
                    }
                }
                // Filled since it was arranged.
                None => Rest::TownsCemetery,
            }
        };
        let s = &mut self.funerals.stats;
        s.held += 1;
        if in_towns {
            s.in_towns += 1;
        } else {
            s.in_church += 1;
        }
        match rest {
            Rest::Cremated => s.cremated += 1,
            Rest::Churchyard { .. } => s.buried_churchyard += 1,
            Rest::TownsCemetery => s.buried_towns += 1,
        }
        s.expected += f.mourners.len() as u32;
        s.came += came.len() as u32;
        let what = self.rest_text(rest);
        let note = format!("at {}'s funeral", f.name);
        for m in &came {
            self.residents[m.index()].last_note = note.clone();
        }
        self.log(format!(
            "funeral of {} {} at {}: {} of {} family there; {what}",
            f.who,
            f.name,
            self.place(f.place).name,
            came.len(),
            f.mourners.len()
        ));
        f.rest = Some(rest);
        f.state = FuneralState::Held {
            tick: self.tick,
            came,
            missed,
        };
        self.funerals.done.push(f);
        if self.funerals.done.len() > KEEP_DONE {
            self.funerals.done.remove(0);
        }
    }

    /// "buried in the churchyard at St Mary's (grave 3)".
    pub fn rest_text(&self, rest: Rest) -> String {
        match rest {
            Rest::Cremated => "cremated in the towns".into(),
            Rest::Churchyard { church, grave } => format!(
                "buried in the churchyard at {} (grave {grave})",
                self.place(church).name
            ),
            Rest::TownsCemetery => "buried in the cemetery in the towns".into(),
        }
    }

    /// Funerals someone in `people` is going to on `day`: (who, place,
    /// start, day off). Everyone takes the day off work for one.
    pub(crate) fn funerals_on(
        &self,
        day: u64,
        people: &[ResidentId],
    ) -> Vec<(ResidentId, PlaceId, Tick, bool)> {
        let mut v = vec![];
        for f in &self.funerals.open {
            if day_of(f.slot) != day {
                continue;
            }
            for m in &f.mourners {
                if people.contains(m) && self.could_go(f, *m) {
                    v.push((*m, f.place, f.slot, true));
                }
            }
        }
        // A funeral under way: those there stay to the end when their day
        // is re-planned (a missed bus, a flood) part way through.
        for f in &self.funerals.done {
            let FuneralState::Held { came, .. } = &f.state else {
                continue;
            };
            if day_of(f.slot) != day || self.held_end(f).is_none_or(|end| end <= self.tick) {
                continue;
            }
            for m in came {
                if people.contains(m) && !self.is_gone(*m) {
                    v.push((*m, f.place, f.slot, true));
                }
            }
        }
        v
    }

    /// Whether `who` can go to funeral `f`: still here, and to the towns
    /// only with a way there (a car or the bus).
    fn could_go(&self, f: &Funeral, who: ResidentId) -> bool {
        !self.is_gone(who) && (!self.is_region(f.place) || self.towns_reachable(who))
    }

    /// When a held funeral ends: the service, and the committal at a burial
    /// in the churchyard or anything in the towns.
    fn held_end(&self, f: &Funeral) -> Option<Tick> {
        let FuneralState::Held { tick, .. } = &f.state else {
            return None;
        };
        let committal = self.is_region(f.place) || matches!(f.rest, Some(Rest::Churchyard { .. }));
        Some(tick + f.length(committal))
    }

    /// Whether `who` keeps the rest of `day` off work for a funeral held
    /// earlier that day: the family who took the day off for it, when
    /// their day is re-planned after the service.
    pub(crate) fn funeral_day_off(&self, who: ResidentId, day: u64) -> bool {
        self.funerals.done.iter().any(|f| {
            day_of(f.slot) == day
                && matches!(f.state, FuneralState::Held { .. })
                && f.mourners.contains(&who)
                && self.could_go(f, who)
        })
    }

    /// The funeral `who` is going to at `place`, starting at `slot`, and
    /// when they leave: the service, and the committal with a burial in the
    /// churchyard or anything in the towns.
    pub(crate) fn funeral_for(&self, who: ResidentId, place: PlaceId, slot: Tick) -> Option<Tick> {
        let is = |f: &&Funeral| f.place == place && f.slot == slot && f.mourners.contains(&who);
        if let Some(f) = self.funerals.open.iter().find(is) {
            let committal =
                self.is_region(place) || (f.burial && self.churchyard_room(place, f.who).is_some());
            return Some(slot + f.length(committal));
        }
        // Already under way: its rest is settled.
        self.funerals
            .done
            .iter()
            .find(is)
            .and_then(|f| self.held_end(f))
    }

    /// What a booked visit is for `who`: a funeral, or a GP appointment
    /// (SYS-11). (purpose, when they leave, how early they arrive.)
    pub(crate) fn visit_kind(
        &self,
        who: ResidentId,
        place: PlaceId,
        slot: Tick,
    ) -> (Purpose, Tick, Tick) {
        if let Some(end) = self.funeral_for(who, place, slot) {
            return (Purpose::Funeral, end, ARRIVE_EARLY);
        }
        let stay = if self.is_region(place) {
            crate::health::TOWNS_VISIT
        } else {
            crate::health::CONSULT
        };
        (
            Purpose::Appointment,
            slot + stay,
            crate::health::ARRIVE_EARLY,
        )
    }

    /// Lines for a church's panel.
    pub fn church_lines(&self, church: PlaceId) -> Vec<String> {
        if !self.funerals.on && self.funerals == Funerals::default() {
            return vec![];
        }
        let mut out = vec![];
        let graves = self.graves_in(church);
        let laid: usize = self
            .funerals
            .graves
            .iter()
            .filter(|g| g.church == church)
            .map(|g| g.buried.len())
            .sum();
        out.push(format!(
            "Churchyard: {graves} grave(s) of room for about {} ({laid} laid to rest)",
            churchyard_graves()
        ));
        // A funeral under way: the service, and the committal at a burial.
        for f in self.funerals.done.iter().filter(|f| f.place == church) {
            let FuneralState::Held { tick, came, .. } = &f.state else {
                continue;
            };
            let yard = matches!(f.rest, Some(Rest::Churchyard { .. }));
            if self.tick < tick + f.length(yard) {
                out.push(format!(
                    "Funeral of {} ({}) under way: {} of {} family here; then {}",
                    f.name,
                    f.age,
                    came.len(),
                    f.mourners.len(),
                    f.rest.map(|r| self.rest_text(r)).unwrap_or_default()
                ));
            }
        }
        for f in self.funerals.open.iter().filter(|f| f.place == church) {
            out.push(format!(
                "Funeral of {} ({}), {}; {} family expected",
                f.name,
                f.age,
                crate::health::fmt_slot(f.slot),
                f.mourners.len()
            ));
        }
        for g in self
            .funerals
            .graves
            .iter()
            .filter(|g| g.church == church)
            .rev()
            .take(3)
        {
            let names: Vec<String> = g
                .buried
                .iter()
                .map(|b| {
                    format!(
                        "{} ({}, died year {})",
                        b.name,
                        b.age,
                        ec_sim_folk::life::year_of(b.died / TICKS_PER_DAY + 1)
                    )
                })
                .collect();
            out.push(format!("Grave {}: {}", g.number, names.join("; ")));
        }
        out
    }

    /// Lines for the village panel.
    pub fn funeral_lines(&self) -> Vec<String> {
        if !self.funerals.on && self.funerals == Funerals::default() {
            return vec![];
        }
        let s = &self.funerals.stats;
        let mut out = vec![format!(
            "Funerals: {} held ({} in church, {} in the towns), {} to come; {} cremated, {} buried in a churchyard, {} in the towns' cemetery; {} of {} family there",
            s.held,
            s.in_church,
            s.in_towns,
            self.funerals.open.len(),
            s.cremated,
            s.buried_churchyard,
            s.buried_towns,
            s.came,
            s.expected
        )];
        if let Some(f) = self.funerals.open.first() {
            out.push(format!(
                "Next: {} ({}) at {}, {}",
                f.name,
                f.age,
                self.place(f.place).name,
                crate::health::fmt_slot(f.slot)
            ));
        }
        out
    }
}
