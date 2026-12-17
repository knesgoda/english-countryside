//! A restored castle reopened to visitors (Section 59; T-10, SYS-14).
//!
//! `ReopenCastle { castle, opening, admission_p }` (journal tag "reopen")
//! opens a castle as an open ruin, a museum, a heritage attraction or a
//! community venue. Its way in becomes a place on the network (a door at
//! the entrance, a path to the street), with posts for staff that the
//! village's job seekers take like any other. Then, each morning, the
//! day's visitors are drawn: parties that cross the county boundary by car,
//! drive to the castle, pay at the door if someone is on duty and there is
//! room, look round, call at the pub if it is open, and drive home. Every
//! party is counted in and out at the boundary, like the friends and
//! relatives of Section 41; the admission is the council's, what they spend
//! at the pub is the pub's takings, the staff are paid from the council's
//! account at each payday, and the castle's upkeep is billed with them.
//!
//! How many come, a design call on these figures:
//! - VisitEngland's survey of visits to attractions in 2024 counts 80
//!   castles and forts with 117,506 visits each on average, 98% of them
//!   charging, at £12.41 for an adult on average. Sites that answer that
//!   survey lean to the larger; a village castle newly reopened is given
//!   [`BASE_PEOPLE_A_YEAR`], about a third of that.
//! - What it is open as sets the interest ([`Use::interest_pm`]); what
//!   stands of it sets more ([`condition_pm`]); an admission above the
//!   going rate puts people off, linearly to nobody at three times it
//!   ([`price_pm`]).
//! - Summer brings half as many again and winter fewer; Saturdays and
//!   Sundays twice a weekday's (as Section 41).
//! - **Shared, not multiplied**: open castles share one region's interest.
//!   The best draws what it would alone; all of them together draw at most
//!   twice that ([`pool_pm`]), shared in proportion. Twenty castles do not
//!   bring twenty times the visitors, and a castle that is not open, or
//!   that nobody can drive to, draws no one.
//!
//! The parties are not yet movers in the traffic model between the
//! boundary and the castle (the limit of Section 41's visitors).

use crate::castle::{door_of, entrance, upkeep_p, Castle};
use crate::geo::EdgeKind;
use crate::model::*;
use crate::works::{Quote, WorksMode};
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{day_of, fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};
use ec_sim_economy::ledger::Account;

/// People a year a village castle reopened as a museum draws on its own,
/// whole (a design call: about a third of VisitEngland's 2024 average for
/// castles and forts, 117,506).
pub const BASE_PEOPLE_A_YEAR: i64 = 40_000;
/// The average adult admission at castles and forts that charge
/// (VisitEngland, 2024), pence.
pub const GOING_RATE_P: i64 = 1_241;
/// People in a party, in one car (as Section 41).
pub const PARTY: u32 = 2;
/// What a visitor spends at the pub after the castle (a design call: food
/// and drink, out of the £53 a day trip in England cost in 2025).
pub const PUB_SPEND_P: i64 = 1_200;
/// They cross the county boundary from 10:00, within five hours ...
pub const ARRIVE_FROM: Tick = 10 * TICKS_PER_HOUR;
pub const ARRIVE_SPAN: Tick = 5 * TICKS_PER_HOUR;
/// ... look round for one and a half to three hours ...
pub const STAY_MIN: Tick = 90 * TICKS_PER_MINUTE;
pub const STAY_SPAN: Tick = 90 * TICKS_PER_MINUTE;
/// ... and stay at the pub three quarters of an hour to an hour and a
/// quarter.
pub const PUB_MIN: Tick = 45 * TICKS_PER_MINUTE;
pub const PUB_SPAN: Tick = 30 * TICKS_PER_MINUTE;
/// The day's visitors are drawn at this time.
pub const DRAW_AT: Tick = 6 * TICKS_PER_HOUR;
/// Held up: they try again this often.
pub const RETRY: Tick = 15 * TICKS_PER_MINUTE;
/// Finished visits kept for the record.
pub const KEPT: usize = 300;
/// The most an admission may be (pence).
pub const MAX_ADMISSION_P: i64 = 5_000;
/// Room a visitor needs inside a roofed castle, and on an open ruin's
/// ground (mm², design calls).
pub const ROOM_MM2: i128 = 4_000_000;
pub const RUIN_ROOM_MM2: i128 = 10_000_000;
/// Fitting out an open ruin: signs, rails and paths (a design call).
pub const RUIN_FIT_OUT_P: i64 = 800_000;
/// The way in must be within this of a street or footpath (as a door).
pub const REACH_MM: i64 = crate::castle::REACH_MM;

/// What a castle is reopened as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Use {
    /// Made safe and left a ruin, to walk round.
    #[default]
    OpenRuin,
    Museum,
    /// A working heritage attraction: guides and demonstrations.
    Attraction,
    /// A community venue: events and hire.
    Venue,
}
persist_unit_enum!(Use { OpenRuin = 0, Museum = 1, Attraction = 2, Venue = 3 });

impl Use {
    pub const ALL: [Use; 4] = [Use::OpenRuin, Use::Museum, Use::Attraction, Use::Venue];

    pub fn label(self) -> &'static str {
        match self {
            Use::OpenRuin => "an open ruin",
            Use::Museum => "a museum",
            Use::Attraction => "a heritage attraction",
            Use::Venue => "a community venue",
        }
    }

    /// How much interest it draws, a museum being 1000 (design calls).
    pub fn interest_pm(self) -> i64 {
        match self {
            Use::OpenRuin => 350,
            Use::Museum => 1_000,
            Use::Attraction => 1_250,
            Use::Venue => 150,
        }
    }

    /// The admission it opens with unless another is given (pence).
    pub fn usual_admission_p(self) -> i64 {
        match self {
            Use::OpenRuin => 500,
            Use::Museum => 1_200,
            Use::Attraction => 1_400,
            Use::Venue => 0,
        }
    }

    /// The going rate for what it is: above it, fewer come.
    pub fn going_rate_p(self) -> i64 {
        match self {
            Use::OpenRuin | Use::Venue => 500,
            Use::Museum | Use::Attraction => GOING_RATE_P,
        }
    }

    /// It needs a roofed piece to be open as this.
    pub fn needs_roof(self) -> bool {
        self != Use::OpenRuin
    }

    /// Fitting out, a square metre of roofed floor (pence; design calls).
    pub fn fit_out_p_m2(self) -> i64 {
        match self {
            Use::OpenRuin => 0,
            Use::Museum => 15_000,
            Use::Attraction => 12_000,
            Use::Venue => 6_000,
        }
    }

    /// Its posts: title, from, to, days (design calls).
    pub fn staff(self) -> Vec<(&'static str, Tick, Tick, u32)> {
        let h = |x: u64, m: u64| x * TICKS_PER_HOUR + m * TICKS_PER_MINUTE;
        match self {
            Use::OpenRuin => vec![("Custodian", h(10, 0), h(16, 0), ALL_WEEK)],
            Use::Museum => vec![
                ("Museum manager", h(9, 30), h(17, 30), WEEKDAYS),
                ("Visitor assistant", h(10, 0), h(17, 0), ALL_WEEK),
                ("Visitor assistant", h(10, 0), h(17, 0), ALL_WEEK),
            ],
            Use::Attraction => vec![
                ("Site manager", h(9, 30), h(17, 30), WEEKDAYS),
                ("Guide", h(10, 0), h(17, 0), ALL_WEEK),
                ("Guide", h(10, 0), h(17, 0), ALL_WEEK),
                ("Visitor assistant", h(10, 0), h(17, 0), ALL_WEEK),
            ],
            Use::Venue => vec![("Caretaker", h(10, 0), h(17, 0), ALL_WEEK)],
        }
    }
}

/// What a castle's condition adds: 400 for nothing standing, 1000 whole.
pub fn condition_pm(c: &Castle) -> i64 {
    400 + 600 * c.standing_pm() / 1000
}

/// What the admission takes off: nothing up to the going rate, all of it at
/// three times the going rate.
pub fn price_pm(u: Use, admission_p: i64) -> i64 {
    let r = u.going_rate_p().max(1);
    if admission_p <= r {
        1000
    } else if admission_p >= 3 * r {
        0
    } else {
        1000 - 1000 * (admission_p - r) / (2 * r)
    }
}

/// A whole number with its thousands marked: 32,120.
pub fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// How much `n` open castles draw together, the best alone being 1000:
/// 1000, 1500, 1750, ... never 2000.
pub fn pool_pm(n: usize) -> i64 {
    if n == 0 {
        return 0;
    }
    2_000 - (1_000 >> (n - 1).min(10))
}

/// Summer brings half as many again, winter fewer (design calls; they
/// average 1000 over the villager year).
pub fn season_pm(day: u64) -> i64 {
    [1_000, 1_500, 900, 600][crate::weather::season_of(day).min(3)]
}

/// A day's share of a week, Saturdays and Sundays counting twice (pm).
pub fn weekday_pm(day: u64) -> i64 {
    let week = 5 + 2 * 2;
    let times = if crate::daily::weekday(day) >= 5 {
        2
    } else {
        1
    };
    1000 * 7 * times / week
}

/// Where a party is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// Drawn: due at the boundary.
    #[default]
    Due,
    /// Over the boundary, driving to the castle.
    Coming,
    /// Looking round.
    Seeing,
    /// Driving to the pub.
    ToPub,
    /// At the pub.
    AtPub,
    /// Driving back to the boundary.
    Going,
    /// Crossed back out.
    Gone,
    /// Never came.
    CalledOff,
    /// At the castle, waiting until they can set off home (turned away or
    /// done, the way back cut).
    WaitCastle,
    /// At the pub, waiting until they can set off home.
    WaitPub,
}
persist_unit_enum!(Phase {
    Due = 0,
    Coming = 1,
    Seeing = 2,
    ToPub = 3,
    AtPub = 4,
    Going = 5,
    Gone = 6,
    CalledOff = 7,
    WaitCastle = 8,
    WaitPub = 9
});

fn under_way(p: Phase) -> bool {
    !matches!(p, Phase::Due | Phase::Gone | Phase::CalledOff)
}

/// One party of visitors to a castle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visit {
    pub id: u32,
    pub castle: u32,
    pub people: u32,
    pub due_at: Tick,
    pub crossed_in: Option<Tick>,
    pub arrived: Option<Tick>,
    pub crossed_out: Option<Tick>,
    pub phase: Phase,
    /// Stamp of the party's pending step; older steps are ignored.
    pub step: u64,
    /// Paid at the door (pence).
    pub paid_p: i64,
    /// Spent at the pub (pence).
    pub spent_p: i64,
    pub note: String,
}
persist_struct!(Visit {
    id,
    castle,
    people,
    due_at,
    crossed_in,
    arrived,
    crossed_out,
    phase,
    step,
    paid_p,
    spent_p,
    note
});

/// A castle's visitors and money since it reopened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub drawn: u32,
    pub called_off: u32,
    pub parties_in: u32,
    pub people_in: u32,
    pub parties_out: u32,
    pub people_out: u32,
    /// People who paid and looked round.
    pub admitted: u32,
    /// Parties who found nobody on duty.
    pub closed: u32,
    /// Parties turned away because it was full.
    pub full: u32,
    /// Parties who would have come but could not drive there.
    pub unreachable: u32,
    pub admission_p: i64,
    /// Spent at the pub by its visitors.
    pub spend_p: i64,
    pub wages_p: i64,
    pub upkeep_p: i64,
    pub fit_out_p: i64,
}
persist_struct!(Book {
    drawn,
    called_off,
    parties_in,
    people_in,
    parties_out,
    people_out,
    admitted,
    closed,
    full,
    unreachable,
    admission_p,
    spend_p,
    wages_p,
    upkeep_p,
    fit_out_p
});

/// A castle open to visitors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub castle: u32,
    pub opening: Use,
    pub admission_p: i64,
    pub since: Tick,
    /// Its way in, as a place.
    pub place: PlaceId,
    pub jobs: Vec<JobId>,
    /// Visitors can drive to it from the county road (as of the latest
    /// draw): only castles they can reach share the region's visitors.
    pub reachable: bool,
    pub book: Book,
}
persist_struct!(Opening {
    castle,
    opening,
    admission_p,
    since,
    place,
    jobs,
    reachable,
    book
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Landmarks {
    pub list: Vec<Opening>,
    pub next_id: u32,
    /// Parties under way, and the latest finished (at most `KEPT`).
    pub visits: Vec<Visit>,
    /// The next draw.
    pub draw_at: Option<Tick>,
}
persist_struct!(Landmarks {
    list,
    next_id,
    visits,
    draw_at
});

pub(crate) fn wanted(w: &World) -> bool {
    w.landmarks != Landmarks::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.landmarks);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Landmarks, DecodeError> {
    let l: Landmarks = Dec::new(s).get()?;
    for (i, o) in l.list.iter().enumerate() {
        if l.list[..i].iter().any(|x| x.castle == o.castle) {
            return Err(DecodeError(format!("castle {} is open twice", o.castle)));
        }
    }
    if l.visits
        .iter()
        .any(|v| !l.list.iter().any(|o| o.castle == v.castle))
    {
        return Err(DecodeError(
            "a visit is to a castle that is not open".into(),
        ));
    }
    Ok(l)
}

impl World {
    /// After loading: every open castle is a castle the save has, its way in
    /// a landmark place, its posts jobs at that place.
    pub(crate) fn landmarks_after_load(&self) -> Result<(), DecodeError> {
        for o in &self.landmarks.list {
            if o.castle as usize >= self.castles.list.len() {
                return Err(DecodeError(format!(
                    "castle {} is open but the save has no such castle",
                    o.castle
                )));
            }
            let place_ok = (o.place.index() < self.places.len())
                && self.place(o.place).kind == PlaceKind::Landmark;
            if !place_ok {
                return Err(DecodeError(format!(
                    "castle {}'s way in is not a landmark place",
                    o.castle
                )));
            }
            if o.jobs
                .iter()
                .any(|j| j.index() >= self.jobs.len() || self.jobs[j.index()].place != o.place)
            {
                return Err(DecodeError(format!(
                    "castle {}'s posts are not at its way in",
                    o.castle
                )));
            }
        }
        Ok(())
    }

    fn opening_index(&self, castle: u32) -> Option<usize> {
        self.landmarks.list.iter().position(|o| o.castle == castle)
    }

    /// What castle `castle` is open as, if it is.
    pub fn opening_of(&self, castle: u32) -> Option<&Opening> {
        self.landmarks.list.iter().find(|o| o.castle == castle)
    }

    /// Roofed floor a castle has (mm²): its roofed pieces standing whole,
    /// every floor of them.
    pub fn roofed_floor_mm2(c: &Castle) -> i128 {
        c.pieces
            .iter()
            .filter(|p| p.roofed && p.full() && p.spec.kind.roofable())
            .map(|p| p.spec.plan_mm2() * (p.spec.floors() as i128 + 1))
            .sum()
    }

    /// People a castle open as `u` has room for at once.
    pub fn landmark_room(c: &Castle, u: Use) -> u32 {
        let n = if u.needs_roof() {
            Self::roofed_floor_mm2(c) / ROOM_MM2
        } else {
            c.pieces
                .iter()
                .filter(|p| p.standing_mm() > 0)
                .map(|p| p.spec.plan_mm2())
                .sum::<i128>()
                / RUIN_ROOM_MM2
        };
        n.clamp(0, u32::MAX as i128) as u32
    }

    /// Why castle `castle` cannot open as `u`, if it cannot.
    fn reopen_check(&self, castle: u32, u: Use, admission_p: i64) -> Result<(), String> {
        let c = self
            .castles
            .list
            .get(castle as usize)
            .ok_or_else(|| format!("there is no castle {castle}"))?;
        if !(0..=MAX_ADMISSION_P).contains(&admission_p) {
            return Err(format!(
                "an admission is £0 to {}",
                self.pounds_of_day(MAX_ADMISSION_P)
            ));
        }
        if let Some(w) = &c.works {
            return Err(format!(
                "{} has works under way ({}): it reopens when they are done",
                c.name,
                crate::castle::PHASES[(w.phase as usize).min(2)]
            ));
        }
        let specs = c.specs();
        let Some(e) = entrance(&specs) else {
            return Err(format!("{} has no way in", c.name));
        };
        let way = &c.pieces[e];
        if way.standing_mm() == 0 {
            return Err(format!(
                "its way in, {}, is gone: restore it first",
                way.spec.name
            ));
        }
        if way.unsafe_ {
            return Err(format!(
                "its way in, {}, is unsafe: make it safe first",
                way.spec.name
            ));
        }
        if self.castle_reach(&specs).is_none() {
            return Err(format!(
                "nobody could get in: {} needs a street or footpath within {} m",
                way.spec.name,
                REACH_MM / 1000
            ));
        }
        if u.needs_roof() {
            if Self::roofed_floor_mm2(c) == 0 {
                return Err(format!(
                    "{} needs a roofed piece: restore the keep, the gatehouse or the hall",
                    u.label()
                ));
            }
        } else if let Some(p) = c.pieces.iter().find(|p| p.unsafe_) {
            return Err(format!(
                "{} is unsafe: an open ruin is made safe throughout first",
                p.spec.name
            ));
        }
        if Self::landmark_room(c, u) < PARTY {
            return Err(format!("{} has no room for visitors", c.name));
        }
        Ok(())
    }

    /// Fitting it out (pence).
    pub fn fit_out_p(c: &Castle, u: Use) -> i64 {
        match u {
            Use::OpenRuin => RUIN_FIT_OUT_P,
            _ => (Self::roofed_floor_mm2(c) / 1_000_000) as i64 * u.fit_out_p_m2(),
        }
    }

    /// `ReopenCastle`.
    pub(crate) fn cmd_reopen_castle(
        &mut self,
        castle: u32,
        u: Use,
        admission_p: i64,
    ) -> Result<String, String> {
        if let Some(i) = self.opening_index(castle) {
            let o = &self.landmarks.list[i];
            if o.opening != u {
                return Err(format!(
                    "{} is open as {} already",
                    self.castles.list[castle as usize].name,
                    o.opening.label()
                ));
            }
            if !(0..=MAX_ADMISSION_P).contains(&admission_p) {
                return Err(format!(
                    "an admission is £0 to {}",
                    self.pounds_of_day(MAX_ADMISSION_P)
                ));
            }
            self.landmarks.list[i].admission_p = admission_p;
            let name = self.castles.list[castle as usize].name.clone();
            let msg = format!(
                "admission at {name} is now {}",
                self.pounds_of_day(admission_p)
            );
            let when = self.date_label(day_of(self.tick));
            let t = self.tick;
            self.castles.list[castle as usize].note(when, t, msg.clone());
            return Ok(msg);
        }
        self.reopen_check(castle, u, admission_p)?;
        let ci = castle as usize;
        let fit = Self::fit_out_p(&self.castles.list[ci], u);
        let payer = self.castle_payer(&self.castles.list[ci]);
        if self.works.mode == WorksMode::Management && self.balance(payer) < fit {
            return Err(format!(
                "{} cannot afford to fit it out: it costs {} and {} has {}",
                self.council_label(payer),
                self.pounds_of_day(fit),
                self.council_label(payer),
                self.pounds_of_day(self.balance(payer))
            ));
        }
        // Its way in, on the network: a door at the entrance and a path to
        // the street (or the footpath) within reach.
        let mut g = self.graph.clone();
        let c = &self.castles.list[ci];
        let specs = c.specs();
        let door = door_of(&specs[entrance(&specs).unwrap_or(0)]);
        let name = c.name.clone();
        let street: fn(EdgeKind) -> bool = |k| k == EdgeKind::Street;
        let any: fn(EdgeKind) -> bool = |k| matches!(k, EdgeKind::Street | EdgeKind::Footpath);
        let (e, q) = crate::construction::nearest_on_edges(&g, door, REACH_MM, street, &[])
            .or_else(|| crate::construction::nearest_on_edges(&g, door, REACH_MM, any, &[]))
            .ok_or_else(|| format!("nobody could get in to {name}"))?;
        let n = g.add_node(door, "castle entrance");
        let s = crate::construction::join_at(&mut g, e, q, "doorstep")?;
        g.add_edge(n, s, EdgeKind::Footpath, &format!("{name} path"));
        self.graph = g;
        let fit_note = match self.works.mode {
            WorksMode::Off => String::new(),
            _ if fit == 0 => String::new(),
            _ => self.works_pay(Quote {
                what: format!("{name}: fitting out as {}", u.label()),
                p: fit,
                lights: None,
                crossings: vec![],
                payer,
                grant: None,
            }),
        };
        let bid = BuildingId(self.buildings.len() as u32);
        let uid = UnitId(self.units.len() as u32);
        let aid = AccessId(self.accesses.len() as u32);
        let pid = PlaceId(self.places.len() as u32);
        self.units.push(Unit {
            id: uid,
            building: bid,
            floor: 0,
            usage: UnitUse::Workplace,
            label: cap_first(u.label().trim_start_matches("an ").trim_start_matches("a ")),
        });
        self.accesses.push(AccessPoint {
            id: aid,
            building: bid,
            unit: uid,
            kind: AccessKind::Public,
            node: n,
            label: format!("{name} entrance"),
        });
        self.buildings.push(Building {
            id: bid,
            name: name.clone(),
            units: vec![uid],
            accesses: vec![aid],
        });
        self.building_defs.push("ec.castle".into());
        self.places.push(Place {
            id: pid,
            name: name.clone(),
            kind: PlaceKind::Landmark,
            building: bid,
            unit: uid,
            access: aid,
            node: n,
        });
        let mut jobs = Vec::new();
        for (title, from, to, days) in u.staff() {
            let id = JobId(self.jobs.len() as u32);
            self.jobs.push(Job {
                id,
                place: pid,
                title: title.to_string(),
                holder: None,
                start_tod: from,
                end_tod: to,
                days,
            });
            jobs.push(id);
        }
        let posts = jobs.len();
        let t = self.tick;
        self.landmarks.list.push(Opening {
            castle,
            opening: u,
            admission_p,
            since: t,
            place: pid,
            jobs,
            reachable: false,
            book: Book {
                fit_out_p: if self.works.mode == WorksMode::Off {
                    0
                } else {
                    fit
                },
                ..Book::default()
            },
        });
        self.network_changed();
        self.landmarks_reach();
        let when = self.date_label(day_of(t));
        let room = Self::landmark_room(&self.castles.list[ci], u);
        let msg = format!(
            "{name} reopened as {} (admission {}): room for {room} at once, {posts} post{} to fill{fit_note}",
            u.label(),
            self.pounds_of_day(admission_p),
            if posts == 1 { "" } else { "s" }
        );
        let line = format!(
            "reopened as {} (admission {})",
            u.label(),
            self.pounds_of_day(admission_p)
        );
        self.castles.list[ci].note(when, t, line);
        if self.landmarks.draw_at.is_none() {
            let day = t / TICKS_PER_DAY;
            let mut at = day * TICKS_PER_DAY + DRAW_AT;
            if at <= t {
                at += TICKS_PER_DAY;
            }
            self.landmarks.draw_at = Some(at);
            self.schedule(at, Event::LandmarkDraw { at });
        }
        self.log(msg.clone());
        Ok(msg)
    }

    // ------------------------------------------------------------ demand

    /// Which open castles visitors can drive to from the county road now.
    fn landmarks_reach(&mut self) {
        let gw = self.gateway_place();
        for i in 0..self.landmarks.list.len() {
            let place = self.landmarks.list[i].place;
            let ok = gw.is_some_and(|g| self.drive_route(g, place).is_ok());
            self.landmarks.list[i].reachable = ok;
        }
    }

    /// People a year castle `castle` would draw on its own, as it stands
    /// and is open now (0 if it is not open, or nobody can drive there).
    pub fn alone_people_a_year(&self, castle: u32) -> i64 {
        let Some(o) = self.opening_of(castle) else {
            return 0;
        };
        if !o.reachable {
            return 0;
        }
        self.drawn_alone_a_year(castle)
    }

    /// People a year each open castle draws, sharing the region's interest
    /// (in the order of `landmarks.list`).
    pub fn shared_people_a_year(&self) -> Vec<i64> {
        let alone: Vec<i64> = self
            .landmarks
            .list
            .iter()
            .map(|o| self.alone_people_a_year(o.castle))
            .collect();
        let total: i64 = alone.iter().sum();
        let best = alone.iter().copied().max().unwrap_or(0);
        if total == 0 {
            return alone;
        }
        // Only castles visitors can get to share the region's interest.
        let drawing = alone.iter().filter(|a| **a > 0).count();
        let pool = best as i128 * pool_pm(drawing) as i128 / 1000;
        alone
            .iter()
            .map(|a| (pool * *a as i128 / total as i128) as i64)
            .collect()
    }

    /// People expected at castle `castle` on `day`, in thousandths.
    pub fn expected_people_milli(&self, castle: u32, day: u64) -> i64 {
        let Some(i) = self.opening_index(castle) else {
            return 0;
        };
        let a = self.shared_people_a_year()[i];
        a * 1000 / 365 * season_pm(day) / 1000 * weekday_pm(day) / 1000
    }

    /// People a day castle `castle` would draw if visitors could reach it,
    /// in thousandths (for the count of those who could not).
    fn unreached_people_milli(&self, castle: u32, day: u64) -> i64 {
        let a = self.drawn_alone_a_year(castle);
        a * 1000 / 365 * season_pm(day) / 1000 * weekday_pm(day) / 1000
    }

    /// People a year castle `castle` would draw on its own if visitors
    /// could get there (0 if it is not open).
    pub fn drawn_alone_a_year(&self, castle: u32) -> i64 {
        let Some(o) = self.opening_of(castle) else {
            return 0;
        };
        let c = &self.castles.list[castle as usize];
        BASE_PEOPLE_A_YEAR * o.opening.interest_pm() / 1000 * condition_pm(c) / 1000
            * price_pm(o.opening, o.admission_p)
            / 1000
    }

    // ------------------------------------------------------------ the draw

    pub(crate) fn on_landmark_draw(&mut self, at: Tick) {
        if self.landmarks.draw_at != Some(at) {
            return;
        }
        let day = at / TICKS_PER_DAY + 1;
        let next = at + TICKS_PER_DAY;
        self.landmarks.draw_at = Some(next);
        self.schedule(next, Event::LandmarkDraw { at: next });
        if self.gateway_place().is_none() {
            return;
        }
        self.landmarks_reach();
        let castles: Vec<u32> = self.landmarks.list.iter().map(|o| o.castle).collect();
        for castle in castles {
            let i = self.opening_index(castle).expect("open");
            if !self.landmarks.list[i].reachable {
                // Those it would draw on its own, could they get there.
                let milli = self.unreached_people_milli(castle, day);
                let parties = (milli / (PARTY as i64 * 1000)) as u32;
                self.landmarks.list[i].book.unreachable += parties;
                continue;
            }
            let milli = self.expected_people_milli(castle, day);
            let mut rng = SimRng::stream(self.seed, "landmark", (day << 32) | castle as u64);
            // Whole parties, and a chance of one more for the part.
            let per = PARTY as i64 * 1000;
            let mut n = milli / per;
            if (rng.below(per as u64) as i64) < milli % per {
                n += 1;
            }
            for _ in 0..n {
                let due = at - DRAW_AT + ARRIVE_FROM + rng.below(ARRIVE_SPAN);
                let id = self.landmarks.next_id;
                self.landmarks.next_id += 1;
                self.landmarks.visits.push(Visit {
                    id,
                    castle,
                    people: PARTY,
                    due_at: due,
                    step: 1,
                    ..Visit::default()
                });
                self.landmarks.list[i].book.drawn += 1;
                self.schedule(due, Event::LandmarkStep { visit: id, step: 1 });
            }
        }
        self.landmark_prune();
    }

    fn landmark_prune(&mut self) {
        let done = self
            .landmarks
            .visits
            .iter()
            .filter(|v| matches!(v.phase, Phase::Gone | Phase::CalledOff))
            .count();
        let mut drop = done.saturating_sub(KEPT);
        if drop == 0 {
            return;
        }
        self.landmarks.visits.retain(|v| {
            if drop > 0 && matches!(v.phase, Phase::Gone | Phase::CalledOff) {
                drop -= 1;
                return false;
            }
            true
        });
    }

    fn lvisit_index(&self, id: u32) -> Option<usize> {
        self.landmarks.visits.iter().position(|v| v.id == id)
    }

    fn lvisit_next(&mut self, i: usize, phase: Phase, t: Tick) {
        let v = &mut self.landmarks.visits[i];
        v.phase = phase;
        v.step += 1;
        let (visit, step) = (v.id, v.step);
        self.schedule(t, Event::LandmarkStep { visit, step });
    }

    /// A car's drive between two places now.
    pub(crate) fn drive_ticks(&mut self, from: PlaceId, to: PlaceId) -> Result<Tick, String> {
        let route = self.drive_route(from, to).map_err(|f| match f {
            ec_sim_geography::graph::RouteFail::Closed { .. } => "the way is closed".to_string(),
            _ => "no road there".to_string(),
        })?;
        let pace = self.drive_pace_now(&route).max(1) as i64;
        let speed = (crate::transport::CAR_MM_PER_TICK * pace / 1000).max(1);
        Ok(((route.length_mm + speed - 1) / speed).max(1) as Tick)
    }

    /// The pub nearest the castle.
    fn landmark_pub(&self, place: PlaceId) -> Option<PlaceId> {
        let at = self.graph.node(self.place(place).node).pos;
        self.places
            .iter()
            .filter(|p| p.kind == PlaceKind::Pub)
            .min_by_key(|p| (self.graph.node(p.node).pos.dist_mm(at), p.id))
            .map(|p| p.id)
    }

    /// People at castle `castle` now.
    pub fn people_seeing(&self, castle: u32) -> u32 {
        self.landmarks
            .visits
            .iter()
            .filter(|v| v.castle == castle && v.phase == Phase::Seeing)
            .map(|v| v.people)
            .sum()
    }

    /// Visitors to castles over the boundary who have not crossed back.
    pub fn landmark_visitors_here(&self) -> u32 {
        self.landmarks
            .visits
            .iter()
            .filter(|v| under_way(v.phase))
            .map(|v| v.people)
            .sum()
    }

    pub(crate) fn on_landmark_step(&mut self, visit: u32, step: u64) {
        let Some(i) = self.lvisit_index(visit) else {
            return;
        };
        if self.landmarks.visits[i].step != step {
            return;
        }
        match self.landmarks.visits[i].phase {
            Phase::Due => self.lvisit_cross_in(i),
            Phase::Coming => self.lvisit_arrive(i),
            Phase::Seeing => self.lvisit_leave_castle(i),
            Phase::ToPub => self.lvisit_at_pub(i),
            Phase::AtPub | Phase::WaitPub => self.lvisit_home(i, true),
            Phase::WaitCastle => self.lvisit_home(i, false),
            Phase::Going => self.lvisit_cross_out(i),
            Phase::Gone | Phase::CalledOff => {}
        }
    }

    fn lvisit_book(&mut self, i: usize) -> &mut Book {
        let castle = self.landmarks.visits[i].castle;
        let o = self.opening_index(castle).expect("open");
        &mut self.landmarks.list[o].book
    }

    fn lvisit_place(&self, i: usize) -> PlaceId {
        let castle = self.landmarks.visits[i].castle;
        self.opening_of(castle).expect("open").place
    }

    fn lvisit_call_off(&mut self, i: usize, why: String) {
        let v = &mut self.landmarks.visits[i];
        v.phase = Phase::CalledOff;
        v.note = format!("called off: {why}");
        self.lvisit_book(i).called_off += 1;
    }

    fn lvisit_cross_in(&mut self, i: usize) {
        if let Some(why) = self.road_shut_why() {
            self.lvisit_call_off(i, why);
            return;
        }
        let gw = self.gateway_place().expect("a county road");
        let place = self.lvisit_place(i);
        let d = match self.drive_ticks(gw, place) {
            Ok(d) => d,
            Err(why) => {
                self.lvisit_call_off(i, why);
                return;
            }
        };
        let now = self.tick;
        let people = self.landmarks.visits[i].people;
        self.landmarks.visits[i].crossed_in = Some(now);
        let b = self.lvisit_book(i);
        b.parties_in += 1;
        b.people_in += people;
        self.gateway_vehicle(true);
        self.lvisit_next(i, Phase::Coming, now + d);
    }

    fn lvisit_arrive(&mut self, i: usize) {
        let now = self.tick;
        let castle = self.landmarks.visits[i].castle;
        let place = self.lvisit_place(i);
        let people = self.landmarks.visits[i].people;
        self.landmarks.visits[i].arrived = Some(now);
        let o = self.opening_of(castle).expect("open").clone();
        let c = &self.castles.list[castle as usize];
        let room = Self::landmark_room(c, o.opening);
        let name = c.name.clone();
        if c.works.is_some() {
            self.landmarks.visits[i].note = format!("found {name} closed for works");
            self.lvisit_book(i).closed += 1;
            self.lvisit_home(i, false);
            return;
        }
        if !self.staffed_now(place) {
            self.landmarks.visits[i].note = format!("found {name} shut: nobody on duty");
            self.lvisit_book(i).closed += 1;
            self.lvisit_home(i, false);
            return;
        }
        if self.people_seeing(castle) + people > room {
            self.landmarks.visits[i].note = format!("turned away: {name} was full");
            self.lvisit_book(i).full += 1;
            self.lvisit_home(i, false);
            return;
        }
        let payer = self.castle_payer(&self.castles.list[castle as usize]);
        let paid = self.move_money(
            Account::External,
            payer,
            o.admission_p * people as i64,
            &format!("admission to {name}"),
            None,
        );
        self.landmarks.visits[i].paid_p = paid;
        let b = self.lvisit_book(i);
        b.admitted += people;
        b.admission_p += paid;
        let mut rng = SimRng::stream(
            self.seed,
            "landmark_stay",
            self.landmarks.visits[i].id as u64,
        );
        let stay = STAY_MIN + rng.below(STAY_SPAN);
        self.lvisit_next(i, Phase::Seeing, now + stay);
    }

    fn lvisit_leave_castle(&mut self, i: usize) {
        let now = self.tick;
        let place = self.lvisit_place(i);
        if let Some(p) = self.landmark_pub(place) {
            if let Ok(d) = self.drive_ticks(place, p) {
                self.lvisit_next(i, Phase::ToPub, now + d);
                return;
            }
        }
        self.lvisit_home(i, false);
    }

    fn lvisit_at_pub(&mut self, i: usize) {
        let now = self.tick;
        let place = self.lvisit_place(i);
        let Some(p) = self.landmark_pub(place) else {
            self.lvisit_home(i, false);
            return;
        };
        let biz = self.business_at(p);
        let pub_name = self.place(p).name.clone();
        if !self.staffed_now(p) || biz.is_none() {
            self.landmarks.visits[i].note = format!("{pub_name} was shut");
            self.lvisit_home_from(i, p);
            return;
        }
        let b = biz.expect("a business");
        let people = self.landmarks.visits[i].people as i64;
        let castle = self.landmarks.visits[i].castle;
        let name = self.castles.list[castle as usize].name.clone();
        let to = self.business_account(b);
        let paid = self.move_money(
            Account::External,
            to,
            PUB_SPEND_P * people,
            &format!("visitors' spend ({name})"),
            None,
        );
        self.finance.businesses[b.index()].week.takings_p += paid;
        self.landmarks.visits[i].spent_p = paid;
        self.lvisit_book(i).spend_p += paid;
        let mut rng = SimRng::stream(
            self.seed,
            "landmark_pub",
            self.landmarks.visits[i].id as u64,
        );
        let stay = PUB_MIN + rng.below(PUB_SPAN);
        self.lvisit_next(i, Phase::AtPub, now + stay);
    }

    /// They set off for the boundary, from the pub (`at_pub`) or the
    /// castle.
    fn lvisit_home(&mut self, i: usize, at_pub: bool) {
        let place = self.lvisit_place(i);
        let from = if at_pub {
            self.landmark_pub(place).unwrap_or(place)
        } else {
            place
        };
        self.lvisit_home_from(i, from);
    }

    fn lvisit_home_from(&mut self, i: usize, from: PlaceId) {
        let now = self.tick;
        let gw = self.gateway_place().expect("a county road");
        match self.drive_ticks(from, gw) {
            Ok(d) => self.lvisit_next(i, Phase::Going, now + d),
            Err(why) => {
                // Wait where they are (not looking round, not at the bar)
                // and try again.
                let at_castle = from == self.lvisit_place(i);
                let was = std::mem::take(&mut self.landmarks.visits[i].note);
                let was = was
                    .split("; cannot set off home")
                    .next()
                    .unwrap_or_default()
                    .to_string();
                self.landmarks.visits[i].note = if was.is_empty() {
                    format!("cannot set off home: {why}")
                } else {
                    format!("{was}; cannot set off home: {why}")
                };
                let ph = if at_castle {
                    Phase::WaitCastle
                } else {
                    Phase::WaitPub
                };
                self.lvisit_next(i, ph, now + RETRY);
            }
        }
    }

    fn lvisit_cross_out(&mut self, i: usize) {
        let now = self.tick;
        if let Some(why) = self.road_shut_why() {
            self.landmarks.visits[i].note =
                format!("waiting at the county boundary until it opens: {why}");
            self.lvisit_next(i, Phase::Going, now + RETRY);
            return;
        }
        let people = self.landmarks.visits[i].people;
        let v = &mut self.landmarks.visits[i];
        v.phase = Phase::Gone;
        v.crossed_out = Some(now);
        let b = self.lvisit_book(i);
        b.parties_out += 1;
        b.people_out += people;
        self.gateway_vehicle(false);
    }

    // ------------------------------------------------------------ payday

    /// A landmark's staff wages, as they are paid.
    pub(crate) fn landmark_wages(&mut self, place: PlaceId, paid: i64) {
        if let Some(o) = self.landmarks.list.iter_mut().find(|o| o.place == place) {
            o.book.wages_p += paid;
        }
    }

    /// The council that pays for the open castle whose way in is `place`:
    /// its fit-out, upkeep and staff, and takes its admissions.
    pub(crate) fn landmark_payer(&self, place: PlaceId) -> Option<Account> {
        let o = self.landmarks.list.iter().find(|o| o.place == place)?;
        Some(self.castle_payer(&self.castles.list[o.castle as usize]))
    }

    /// Is `place` a reopened castle's?
    pub fn is_landmark(&self, place: PlaceId) -> bool {
        self.place(place).kind == PlaceKind::Landmark
    }

    /// Payday: each open castle's upkeep for the week (a quarter of its
    /// villager year's), billed to its council in Management.
    pub(crate) fn landmark_payday(&mut self) {
        if self.works.mode != WorksMode::Management {
            return;
        }
        for i in 0..self.landmarks.list.len() {
            let castle = self.landmarks.list[i].castle as usize;
            let c = &self.castles.list[castle];
            let due = upkeep_p(c) / 4;
            let payer = self.castle_payer(c);
            let name = c.name.clone();
            let paid = self.move_money(
                payer,
                Account::External,
                due,
                &format!("upkeep of {name}"),
                None,
            );
            self.landmarks.list[i].book.upkeep_p += paid;
        }
    }

    // ------------------------------------------------------------ panels

    /// What reopening castle `castle` as `u` at `admission_p` would do, tried
    /// on a copy of the world: the fit-out and who pays, the room, the posts
    /// and the visitors it would draw; or why it cannot.
    pub fn reopen_preview(
        &self,
        castle: u32,
        u: Use,
        admission_p: i64,
    ) -> Result<Vec<String>, String> {
        if let Some(o) = self.opening_of(castle) {
            if o.opening != u {
                return Err(format!(
                    "{} is open as {} already",
                    self.castles.list[castle as usize].name,
                    o.opening.label()
                ));
            }
        }
        let mut t = self.clone();
        t.cmd_reopen_castle(castle, u, admission_p)?;
        let i = t.opening_index(castle).expect("open");
        let c = &t.castles.list[castle as usize];
        let fit = Self::fit_out_p(c, u);
        let fitting = match self.works.mode {
            _ if fit == 0 => "nothing to fit out".to_string(),
            WorksMode::Off => "the fit-out costs nothing".to_string(),
            WorksMode::Management => format!(
                "{} to fit out from {}",
                self.pounds_of_day(fit),
                self.council_label(self.castle_payer(c))
            ),
            WorksMode::Creative => format!(
                "{} to fit out (paid by the Creative subsidy)",
                self.pounds_of_day(fit)
            ),
        };
        let mut posts: Vec<(String, u32)> = Vec::new();
        for (title, _, _, _) in u.staff() {
            match posts.iter_mut().find(|(t, _)| t == title) {
                Some((_, n)) => *n += 1,
                None => posts.push((title.to_string(), 1)),
            }
        }
        let posts: Vec<String> = posts
            .iter()
            .map(|(t, n)| {
                if *n == 1 {
                    t.clone()
                } else {
                    format!("{n} {t}s")
                }
            })
            .collect();
        let shared = t.shared_people_a_year()[i];
        Ok(vec![
            format!(
                "Reopen as {} at {}: {fitting}; room for {} at once",
                u.label(),
                self.pounds_of_day(admission_p),
                Self::landmark_room(c, u)
            ),
            format!("Posts to fill: {}", posts.join(", ")),
            if t.landmarks.list[i].reachable {
                format!("Would draw about {} people a year", grouped(shared))
            } else {
                "Would draw nobody: visitors cannot drive to it".to_string()
            },
        ])
    }

    /// The castle's lines once it is open, for its panel.
    pub fn landmark_lines(&self, castle: u32) -> Vec<String> {
        let Some(o) = self.opening_of(castle) else {
            return vec![];
        };
        let c = &self.castles.list[castle as usize];
        let b = &o.book;
        let duty = if c.works.is_some() {
            "closed for works"
        } else if self.staffed_now(o.place) {
            "open now"
        } else {
            "shut now: nobody on duty"
        };
        let mut v = vec![format!(
            "Open as {} since {}: admission {}; {duty}; room for {} at once",
            o.opening.label(),
            self.date_label(day_of(o.since)),
            self.pounds_of_day(o.admission_p),
            Self::landmark_room(c, o.opening)
        )];
        let staff: Vec<String> = o
            .jobs
            .iter()
            .map(|j| {
                let job = &self.jobs[j.index()];
                match job.holder {
                    Some(r) => format!("{} ({})", job.title, self.resident(r).name),
                    None => format!("{} (vacant)", job.title),
                }
            })
            .collect();
        v.push(format!("Staff: {}", staff.join(", ")));
        let here = self.people_seeing(castle);
        let alone = self.alone_people_a_year(castle);
        let i = self.opening_index(castle).expect("open");
        let shared = self.shared_people_a_year()[i];
        let mut draw = format!(
            "Draws about {} people a year at this admission",
            grouped(shared)
        );
        if shared < alone {
            draw.push_str(&format!(
                " ({} if it were the only castle open: the others share the region's visitors)",
                grouped(alone)
            ));
        }
        v.push(format!("Looking round now: {here}. {draw}"));
        v.push(format!(
            "Since it opened: {} visitors paid ({} parties came, {} called off); {} admission, {} spent at the pub; {} wages, {} upkeep, {} to fit out",
            b.admitted,
            b.parties_in,
            b.called_off,
            self.pounds_of_day(b.admission_p),
            self.pounds_of_day(b.spend_p),
            self.pounds_of_day(b.wages_p),
            self.pounds_of_day(b.upkeep_p),
            self.pounds_of_day(b.fit_out_p)
        ));
        if b.closed + b.full + b.unreachable > 0 {
            v.push(format!(
                "Missed: {} parties found it shut, {} found it full, {} could not drive there",
                b.closed, b.full, b.unreachable
            ));
        }
        if let Some(x) = self
            .landmarks
            .visits
            .iter()
            .rev()
            .find(|x| x.castle == castle && !x.note.is_empty())
        {
            v.push(format!("Latest party {}: {}", x.id, x.note));
        }
        v
    }

    /// Broken rules: people in and out not adding up, a visit under way
    /// that never crossed, an open castle whose place is not a landmark.
    pub(crate) fn landmark_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for o in &self.landmarks.list {
            let b = &o.book;
            let here: u32 = self
                .landmarks
                .visits
                .iter()
                .filter(|x| x.castle == o.castle && under_way(x.phase))
                .map(|x| x.people)
                .sum();
            if b.people_in != b.people_out + here {
                v.push(format!(
                    "castle {}: {} visitors in, {} out, {here} here",
                    o.castle, b.people_in, b.people_out
                ));
            }
            if o.castle as usize >= self.castles.list.len() {
                v.push(format!("castle {} is open but not there", o.castle));
            }
            if self.places.get(o.place.index()).map(|p| p.kind) != Some(PlaceKind::Landmark) {
                v.push(format!("castle {}'s way in is not a landmark", o.castle));
            }
        }
        for x in &self.landmarks.visits {
            if under_way(x.phase) && x.crossed_in.is_none() {
                v.push(format!(
                    "castle visit {} is here but never crossed in",
                    x.id
                ));
            }
            if x.phase == Phase::Gone && x.crossed_out.is_none() {
                v.push(format!(
                    "castle visit {} is gone but never crossed out",
                    x.id
                ));
            }
        }
        v
    }

    /// The party's line for a clock: when it left, if it has.
    pub fn landmark_visit_line(&self, id: u32) -> Option<String> {
        let x = self.landmarks.visits.iter().find(|x| x.id == id)?;
        Some(format!(
            "party {} of {}: {:?}{}",
            x.id,
            x.people,
            x.phase,
            x.crossed_out
                .map(|t| format!(", crossed out {}", fmt_clock(t)))
                .unwrap_or_default()
        ))
    }
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod review {
    use super::*;
    use crate::landmark_report::{museum, restored_world};

    fn visit(w: &World, id: u32) -> Visit {
        w.landmarks
            .visits
            .iter()
            .find(|v| v.id == id)
            .expect("the party")
            .clone()
    }

    /// Review: a party turned away that could not set off home became
    /// `Seeing`: it counted as looking round, and its retry took it to the
    /// pub to spend. It waits to go home, and then goes home.
    #[test]
    fn a_party_turned_away_that_cannot_go_home_waits_and_never_spends() {
        let mut w = restored_world();
        // Nobody to staff it: every party finds it shut.
        w.submit(museum()).expect("open");
        let mut n = 0;
        let id = loop {
            if let Some(v) = w.landmarks.visits.iter().find(|v| v.phase == Phase::Coming) {
                break v.id;
            }
            let t = w.tick + 300;
            w.run_until(t);
            n += 1;
            assert!(n < 2_000, "no party came");
        };
        // The way out of the castle is cut while they drive there.
        let e = w
            .graph
            .edges
            .iter()
            .position(|e| e.label == "Ashendell Castle path" && !e.removed)
            .expect("the path");
        w.graph.edges[e].removed = true;
        w.network_changed();
        while visit(&w, id).arrived.is_none() {
            let t = w.tick + 60;
            w.run_until(t);
        }
        let v = visit(&w, id);
        assert!(v.note.contains("cannot set off home"), "{}", v.note);
        assert_ne!(v.phase, Phase::Seeing, "counted as looking round");
        assert_eq!(w.people_seeing(0), 0);
        // Still waiting after a retry or two.
        let t = w.tick + 2 * RETRY + 1;
        w.run_until(t);
        assert_eq!(w.people_seeing(0), 0);
        assert_eq!(visit(&w, id).spent_p, 0);
        // The way opens again: they go home without calling at the pub.
        w.graph.edges[e].removed = false;
        w.network_changed();
        let t = w.tick + TICKS_PER_DAY;
        w.run_until(t);
        let v = visit(&w, id);
        assert_eq!(v.phase, Phase::Gone, "{v:?}");
        assert_eq!((v.paid_p, v.spent_p), (0, 0));
        assert!(
            w.check_invariants().is_empty(),
            "{:?}",
            w.check_invariants()
        );
    }
}
