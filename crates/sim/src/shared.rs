//! A school shared between two villages' councils (SYS-11 shared
//! services; T-08 part 1).
//!
//! SYS-11: "Shared services record participating authorities, agreed costs
//! and seat or dispatch allocation rules. For the Core school fixture, a
//! council can decline a proposed expansion while both towns continue to
//! use and fund the existing service under its agreed terms. Show who can
//! approve the change, what happens to the waiting list and how each town's
//! ledger is charged (T-08)."
//!
//! **The agreement** (`ShareSchool`): the council that runs a school keeps
//! some of its places for another village's children, and that village's
//! council pays for them every week, used or not. The other places are the
//! running council's, for its own villages' children (and any village with
//! no agreement). A pupil already at the school keeps their place whatever
//! the agreement says; the seats decide who gets the next place.
//!
//! **The price of a place** is what a new one costs to build: £22,270 a
//! primary place in June 2025 money (Suffolk County Council's developer
//! guide, August 2025: the Department for Education's school places
//! scorecard cost for expanding a school, plus 10% for its newer
//! sustainability standard), brought to 2026 money by the consumer prices
//! index. The agreed weekly charge is that place's cost spread over the 50
//! years a school's structure is built to last (DfE Generic Design Brief,
//! May 2020, Table 4: structure and frame 50 years), a week at a time:
//! about £8.81 a place a week. It is the default: the councils can agree
//! another figure. This follows inter-authority recoupment (Education Act
//! 2002 s.207): the authority providing a place recovers its cost from the
//! child's home authority.
//!
//! **The waiting list.** At a shared school a child gets a place only when
//! their side has a seat free and nobody on their side has waited longer.
//! A child who cannot get one there joins its list, in the order they asked
//! (then by person id), and stays at home meanwhile.
//!
//! **An expansion** (`ProposeSchoolExpansion`) adds places, some of them
//! for the partner village. Its price is shared in proportion to the places
//! each council gets. The council that runs the school proposes it (and so
//! agrees, if it can afford its share); a partner with a share must agree
//! too (`DecideSchoolExpansion`). A council can decline: then nothing is
//! built or paid, the seats and the waiting list stay as they were and the
//! agreement goes on charging as before. Once both agree, both pay their
//! share as public works, the places open at once and a teacher's post is
//! added for every 60 places. Creative builds it on the subsidy, without a
//! vote; with public works off, it is free.

use crate::daily::SCHOOL_ROLL;
use crate::model::{school_age, Account, Job, PlaceKind, ResState, WEEKDAYS};
use crate::works::{Quote, WorksMode};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_HOUR;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Persist, Tick};

/// A primary school place, built as an expansion: £22,270 in June 2025.
pub const PLACE_PRICE_P: i64 = 2_227_000;
pub const PLACE_PRICE_YEAR: u32 = 2025;
/// Years a school's structure is built to last (DfE GDB 2020, Table 4).
pub const STRUCTURE_LIFE_YEARS: i64 = 50;
/// The game's school has two teachers for its 120 places.
pub const PLACES_PER_TEACHER: u32 = 60;
/// The most places one expansion adds.
pub const MAX_EXPANSION: u32 = 240;

/// What a new place costs in 2026 money.
pub fn place_price_p() -> i64 {
    crate::eras::buys_in_base(PLACE_PRICE_P, PLACE_PRICE_YEAR)
}

/// The usual weekly charge for a place kept under an agreement: its cost
/// over the structure's life, a week at a time.
pub fn default_charge_p() -> i64 {
    let weeks = STRUCTURE_LIFE_YEARS * 52;
    (place_price_p() + weeks / 2) / weeks
}

/// Places kept at a school for another village's children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreement {
    pub school: PlaceId,
    /// The council that runs the school.
    pub host: Account,
    /// The council whose children the places are kept for.
    pub partner: Account,
    pub seats: u32,
    /// What the partner pays for each place, each week.
    pub charge_p: i64,
    pub since: Tick,
    /// Paid so far, and still owed (charges it could not pay).
    pub paid_p: i64,
    pub owed_p: i64,
}
persist_struct!(Agreement {
    school,
    host,
    partner,
    seats,
    charge_p,
    since,
    paid_p,
    owed_p
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Waiting,
    Built,
    Declined,
}

impl Persist for Outcome {
    fn save(&self, e: &mut Enc) {
        e.u32(*self as u32);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.u32()? {
            0 => Outcome::Waiting,
            1 => Outcome::Built,
            2 => Outcome::Declined,
            n => return Err(DecodeError(format!("bad expansion outcome {n}"))),
        })
    }
}

/// A proposal to add places to a school.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expansion {
    pub school: PlaceId,
    pub seats: u32,
    /// Of the new places, those kept for the partner.
    pub partner_seats: u32,
    pub partner: Option<Account>,
    pub price_p: i64,
    pub proposed: Tick,
    /// Who pays what: the school's council first.
    pub shares: Vec<(Account, i64)>,
    /// Each council's answer and when.
    pub votes: Vec<(Account, (bool, Tick))>,
    pub outcome: Outcome,
    pub decided: Tick,
}
persist_struct!(Expansion {
    school,
    seats,
    partner_seats,
    partner,
    price_p,
    proposed,
    shares,
    votes,
    outcome,
    decided
});

impl Expansion {
    /// The new places that share `i` pays for: the school's council's,
    /// then the partner's.
    pub fn share_seats(&self, i: usize) -> u32 {
        if i == 0 {
            self.seats - self.partner_seats
        } else {
            self.partner_seats
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared {
    pub agreements: Vec<Agreement>,
    pub expansions: Vec<Expansion>,
    /// Places added to a school, sorted by school.
    pub extra_seats: Vec<(PlaceId, u32)>,
    /// Children waiting for a place: (school, (since, child)), sorted.
    pub waiting: Vec<(PlaceId, (Tick, ResidentId))>,
}
persist_struct!(Shared {
    agreements,
    expansions,
    extra_seats,
    waiting
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.shared);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Shared, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.shared != Shared::default()
}

impl World {
    // ------------------------------------------------------------ places

    /// Pupils a school can take.
    pub fn school_capacity(&self, s: PlaceId) -> u32 {
        SCHOOL_ROLL
            + self.classroom_places(s)
            + self
                .shared
                .extra_seats
                .iter()
                .find(|(p, _)| *p == s)
                .map_or(0, |(_, n)| *n)
    }

    /// Which agreement a child's places come under at a school: the one
    /// for their council, or none (the school's own council's places).
    fn side_of(&self, s: PlaceId, child: ResidentId) -> Option<usize> {
        let c = self.council_of_household(self.resident(child).household);
        self.shared
            .agreements
            .iter()
            .position(|a| a.school == s && a.partner == c)
    }

    /// Places on one side: an agreement's, or the rest.
    pub fn side_seats(&self, s: PlaceId, side: Option<usize>) -> u32 {
        match side {
            Some(i) => self.shared.agreements[i].seats,
            None => {
                let kept: u32 = self
                    .shared
                    .agreements
                    .iter()
                    .filter(|a| a.school == s)
                    .map(|a| a.seats)
                    .sum();
                self.school_capacity(s).saturating_sub(kept)
            }
        }
    }

    /// Pupils at a school on one side.
    pub fn side_pupils(&self, s: PlaceId, side: Option<usize>) -> u32 {
        self.residents
            .iter()
            .filter(|r| r.school == Some(s) && r.state != ResState::Gone)
            .filter(|r| self.side_of(s, r.id) == side)
            .count() as u32
    }

    fn shared_school(&self, s: PlaceId) -> bool {
        self.shared.agreements.iter().any(|a| a.school == s)
    }

    /// Still waiting: here, of school age, with no place yet.
    fn still_waiting(&self, r: ResidentId) -> bool {
        let x = self.resident(r);
        x.state != ResState::Gone && school_age(x.age) && x.school.is_none()
    }

    /// May `child` take a place at `s` now? Always at a school with no
    /// agreement (its roll is checked elsewhere); at a shared one, when
    /// their side has a place free and nobody on their side has waited
    /// longer.
    pub(crate) fn seat_for(&self, child: ResidentId, s: PlaceId) -> bool {
        if !self.shared_school(s) {
            return true;
        }
        let side = self.side_of(s, child);
        if self.side_pupils(s, side) >= self.side_seats(s, side) {
            return false;
        }
        for (p, (_, r)) in &self.shared.waiting {
            if *p != s {
                continue;
            }
            if *r == child {
                return true;
            }
            if self.still_waiting(*r) && self.side_of(s, *r) == side {
                return false;
            }
        }
        true
    }

    /// A child with no place: on the list of the nearest shared school
    /// they can reach (`near`), or on none. Returns their place in its
    /// line (1 = next), for the note.
    pub(crate) fn wait_for_place(
        &mut self,
        child: ResidentId,
        near: Option<PlaceId>,
    ) -> Option<usize> {
        self.shared
            .waiting
            .retain(|(p, (_, r))| *r != child || Some(*p) == near);
        let s = near.filter(|s| self.shared_school(*s))?;
        if !self
            .shared
            .waiting
            .iter()
            .any(|(p, (_, r))| *p == s && *r == child)
        {
            let e = (s, (self.tick, child));
            let i = self.shared.waiting.partition_point(|x| *x < e);
            self.shared.waiting.insert(i, e);
        }
        let side = self.side_of(s, child);
        let mut n = 0;
        for (p, (_, r)) in &self.shared.waiting {
            if *p != s || !self.still_waiting(*r) || self.side_of(s, *r) != side {
                continue;
            }
            n += 1;
            if *r == child {
                return Some(n);
            }
        }
        Some(n)
    }

    /// A child has a place, or is no longer waiting: off every list.
    pub(crate) fn off_waiting_list(&mut self, child: ResidentId) {
        if !self.shared.waiting.is_empty() {
            self.shared.waiting.retain(|(_, (_, r))| *r != child);
        }
    }

    /// Children on a school's list, in order: (child, waiting since).
    pub fn waiting_list(&self, s: PlaceId) -> Vec<(ResidentId, Tick)> {
        self.shared
            .waiting
            .iter()
            .filter(|(p, (_, r))| *p == s && self.still_waiting(*r))
            .map(|(_, (t, r))| (*r, *t))
            .collect()
    }

    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_share_school(
        &mut self,
        school: PlaceId,
        partner: VillageId,
        seats: u32,
        charge_p: Option<i64>,
    ) -> Result<String, String> {
        if !self.finance.enabled {
            return Err("the villages keep no council accounts (their economy is off)".into());
        }
        if school.index() >= self.places.len() || self.place(school).kind != PlaceKind::School {
            return Err(format!("{school} is not a school"));
        }
        if self.region.villages.get(partner.index()).is_none() {
            return Err(format!("there is no village {partner}"));
        }
        let host = self.council_of_place(school);
        let to = self.council_of(partner);
        let name = self.place(school).name.clone();
        if to == host {
            return Err(format!(
                "{name} is already {}'s own school: an agreement is between two councils",
                self.council_label(host)
            ));
        }
        if self
            .shared
            .agreements
            .iter()
            .any(|a| a.school == school && a.partner == to)
        {
            return Err(format!(
                "{name} already keeps places for {}: add more with an expansion",
                self.council_label(to)
            ));
        }
        let free = self.side_seats(school, None);
        if seats == 0 || seats > free {
            return Err(format!(
                "{name} can keep between 1 and {free} of its places for another council"
            ));
        }
        let charge = charge_p.unwrap_or_else(default_charge_p);
        if charge < 0 {
            return Err("a charge cannot be less than nothing".into());
        }
        self.shared.agreements.push(Agreement {
            school,
            host,
            partner: to,
            seats,
            charge_p: charge,
            since: self.tick,
            paid_p: 0,
            owed_p: 0,
        });
        Ok(format!(
            "{name} keeps {seats} of its {} places for {}'s children; {} pays {} {} a place a week ({} a week)",
            self.school_capacity(school),
            self.village_name(partner),
            self.council_label(to),
            self.council_label(host),
            self.pounds_of_day(charge),
            self.pounds_of_day(charge * seats as i64)
        ))
    }

    pub(crate) fn cmd_propose_expansion(
        &mut self,
        school: PlaceId,
        seats: u32,
        partner: Option<VillageId>,
        partner_seats: u32,
    ) -> Result<String, String> {
        if school.index() >= self.places.len() || self.place(school).kind != PlaceKind::School {
            return Err(format!("{school} is not a school"));
        }
        let name = self.place(school).name.clone();
        if seats == 0 || seats > MAX_EXPANSION {
            return Err(format!(
                "an expansion adds between 1 and {MAX_EXPANSION} places"
            ));
        }
        if self
            .shared
            .expansions
            .iter()
            .any(|x| x.school == school && x.outcome == Outcome::Waiting)
        {
            return Err(format!(
                "an expansion of {name} is already waiting for an answer"
            ));
        }
        let host = self.council_of_place(school);
        let partner = match (partner, partner_seats) {
            (_, 0) => None,
            (None, _) => return Err("places for a partner need the partner village".into()),
            (Some(v), n) => {
                if self.region.villages.get(v.index()).is_none() {
                    return Err(format!("there is no village {v}"));
                }
                let to = self.council_of(v);
                if !self
                    .shared
                    .agreements
                    .iter()
                    .any(|a| a.school == school && a.partner == to)
                {
                    return Err(format!(
                        "{name} keeps no places for {}: agree to share it first",
                        self.council_label(to)
                    ));
                }
                if n > seats {
                    return Err(format!(
                        "{n} of {seats} new places cannot go to {}",
                        self.council_label(to)
                    ));
                }
                Some(to)
            }
        };
        let price = place_price_p() * seats as i64;
        let theirs = price * partner_seats as i64 / seats as i64;
        let mut shares = vec![(host, price - theirs)];
        if let Some(p) = partner {
            shares.push((p, theirs));
        }
        let mode = self.works.mode;
        let mut x = Expansion {
            school,
            seats,
            partner_seats,
            partner,
            price_p: price,
            proposed: self.tick,
            shares,
            votes: vec![(host, (true, self.tick))],
            outcome: Outcome::Waiting,
            decided: 0,
        };
        let what = format!("{name}: {seats} more places");
        if mode == WorksMode::Management {
            // Less the basic need grant for the places it is short.
            let share = x.shares[0].1;
            let grant = self.school_places_grant(host, seats - partner_seats, share);
            let mine = share - grant;
            if mine > self.balance(host) {
                let who = self.council_label(host);
                let less = if grant > 0 {
                    format!(
                        " ({} after a {} of {})",
                        self.pounds_of_day(mine),
                        crate::grants::Scheme::SchoolPlaces.label(),
                        self.pounds_of_day(grant)
                    )
                } else {
                    String::new()
                };
                return Err(format!(
                    "{who} cannot afford its share: {what} costs {}, its share is {}{less} and {who} has {}",
                    self.pounds_of_day(price),
                    self.pounds_of_day(share),
                    self.pounds_of_day(self.balance(host))
                ));
            }
            if let Some(p) = partner {
                self.shared.expansions.push(x);
                return Ok(format!(
                    "{} proposes {what} ({} for {}) for {}: its share {}, {}'s {}; waiting for {} to agree",
                    self.council_label(host),
                    partner_seats,
                    self.council_label(p),
                    self.pounds_of_day(price),
                    self.pounds_of_day(price - theirs),
                    self.council_label(p),
                    self.pounds_of_day(theirs),
                    self.council_label(p)
                ));
            }
        }
        let note = self.expansion_build(&mut x);
        self.shared.expansions.push(x);
        Ok(format!("{what}{note}"))
    }

    pub(crate) fn cmd_decide_expansion(&mut self, n: u32, approve: bool) -> Result<String, String> {
        let Some(x) = self.shared.expansions.get(n as usize).cloned() else {
            return Err(format!("there is no expansion {n}"));
        };
        let name = self.place(x.school).name.clone();
        if x.outcome != Outcome::Waiting {
            return Err(format!("the expansion of {name} has already been decided"));
        }
        let Some(p) = x.partner else {
            return Err(format!("the expansion of {name} needs no other council"));
        };
        let who = self.council_label(p);
        if !approve {
            let tick = self.tick;
            let e = &mut self.shared.expansions[n as usize];
            e.votes.push((p, (false, tick)));
            e.outcome = Outcome::Declined;
            e.decided = tick;
            let w = self.waiting_list(x.school).len();
            return Ok(format!(
                "{who} declines {}: nothing is built or paid; {name} keeps its {} places and its waiting list ({w}), and the agreement goes on as before",
                self.expansion_what(n as usize),
                self.school_capacity(x.school)
            ));
        }
        if self.works.mode == WorksMode::Management {
            for (i, (c, share)) in x.shares.iter().enumerate() {
                let mine = *share - self.school_places_grant(*c, x.share_seats(i), *share);
                if mine > self.balance(*c) {
                    let w = self.council_label(*c);
                    return Err(format!(
                        "{w} cannot afford its share now: {} of {}, and {w} has {}",
                        self.pounds_of_day(mine),
                        self.pounds_of_day(x.price_p),
                        self.pounds_of_day(self.balance(*c))
                    ));
                }
            }
        }
        let mut x = x;
        x.votes.push((p, (true, self.tick)));
        let note = self.expansion_build(&mut x);
        self.shared.expansions[n as usize] = x;
        Ok(format!(
            "{who} agrees: {}{note}",
            self.expansion_what(n as usize)
        ))
    }

    fn expansion_what(&self, i: usize) -> String {
        let x = &self.shared.expansions[i];
        format!("{} more places at {}", x.seats, self.place(x.school).name)
    }

    /// Pay for and open an agreed expansion; returns the message's note.
    fn expansion_build(&mut self, x: &mut Expansion) -> String {
        let name = self.place(x.school).name.clone();
        let mut note = String::new();
        if self.works.mode != WorksMode::Off {
            let building = self.place(x.school).building.index() as u32;
            for (i, (c, share)) in x.shares.clone().into_iter().enumerate() {
                let whose = if x.shares.len() > 1 {
                    format!(" ({}'s share)", self.council_label(c))
                } else {
                    String::new()
                };
                // The basic need grant for the places this council is
                // short (GP-040).
                let seats = x.share_seats(i);
                let g = self.school_places_grant(c, seats, share);
                let grant = (g > 0).then(|| crate::grants::GrantOffer {
                    scheme: crate::grants::Scheme::SchoolPlaces,
                    p: g,
                    object: building,
                    why: self.places_why(c),
                });
                note.push_str(&self.works_pay(Quote {
                    what: format!("{name}: {} more places{whose}", x.seats),
                    p: share,
                    lights: None,
                    crossings: vec![],
                    payer: c,
                    grant,
                }));
            }
        }
        match self
            .shared
            .extra_seats
            .binary_search_by_key(&x.school, |(p, _)| *p)
        {
            Ok(i) => self.shared.extra_seats[i].1 += x.seats,
            Err(i) => self.shared.extra_seats.insert(i, (x.school, x.seats)),
        }
        if let Some(p) = x.partner {
            if let Some(a) = self
                .shared
                .agreements
                .iter_mut()
                .find(|a| a.school == x.school && a.partner == p)
            {
                a.seats += x.partner_seats;
            }
        }
        // A teacher for every 60 places.
        let cap = self.school_capacity(x.school);
        let want = cap.div_ceil(PLACES_PER_TEACHER) as usize;
        let have = self
            .jobs
            .iter()
            .filter(|j| j.place == x.school && j.title == "Teacher")
            .count();
        for _ in have..want {
            let id = JobId(self.jobs.len() as u32);
            self.jobs.push(Job {
                id,
                place: x.school,
                title: "Teacher".into(),
                holder: None,
                start_tod: 8 * TICKS_PER_HOUR,
                end_tod: 16 * TICKS_PER_HOUR,
                days: WEEKDAYS,
            });
        }
        x.outcome = Outcome::Built;
        x.decided = self.tick;
        // The next children on the list get their places at their next
        // day's planning.
        note.push_str(&format!(
            "; {name} now has {cap} places and {} teachers' posts",
            want.max(have)
        ));
        note
    }

    // ------------------------------------------------------------ payday

    /// Each agreement's weekly charge, from the partner council to the
    /// school's, with anything still owed.
    pub(crate) fn shared_payday(&mut self) {
        for i in 0..self.shared.agreements.len() {
            let a = self.shared.agreements[i].clone();
            let due = a.charge_p * a.seats as i64 + a.owed_p;
            if due <= 0 {
                continue;
            }
            let why = format!(
                "{} places kept at {} for {}",
                a.seats,
                self.place(a.school).name,
                self.council_label(a.partner)
            );
            let paid = self.move_money(a.partner, a.host, due, &why, None);
            let a = &mut self.shared.agreements[i];
            a.paid_p += paid;
            a.owed_p = due - paid;
        }
    }

    // ------------------------------------------------------------ panels

    /// A school's agreements, list and any expansion, for its panel.
    pub fn school_share_lines(&self, s: PlaceId) -> Vec<String> {
        let mut v = Vec::new();
        if self.shared == Shared::default() {
            return v;
        }
        let cap = self.school_capacity(s);
        let mine = self.side_seats(s, None);
        let any = self.shared.agreements.iter().any(|a| a.school == s);
        if any || cap != SCHOOL_ROLL {
            v.push(format!(
                "{cap} places: {} of {mine} for {}'s villages taken",
                self.side_pupils(s, None),
                self.council_label(self.council_of_place(s))
            ));
        }
        for (i, a) in self.shared.agreements.iter().enumerate() {
            if a.school != s {
                continue;
            }
            let mut line = format!(
                "{} kept for {} ({} taken), at {} a place a week: paid {}",
                a.seats,
                self.council_label(a.partner),
                self.side_pupils(s, Some(i)),
                self.pounds_of_day(a.charge_p),
                self.pounds_of_day(a.paid_p)
            );
            if a.owed_p > 0 {
                line.push_str(&format!(", owed {}", self.pounds_of_day(a.owed_p)));
            }
            v.push(line);
        }
        let list = self.waiting_list(s);
        if !list.is_empty() {
            let names: Vec<String> = list
                .iter()
                .take(5)
                .map(|(r, _)| self.resident(*r).name.clone())
                .collect();
            v.push(format!(
                "Waiting list: {} ({}{})",
                list.len(),
                names.join(", "),
                if list.len() > 5 { ", ..." } else { "" }
            ));
        }
        for x in self.shared.expansions.iter().filter(|x| x.school == s) {
            let shares: Vec<String> = x
                .shares
                .iter()
                .map(|(c, p)| format!("{} {}", self.council_label(*c), self.pounds_of_day(*p)))
                .collect();
            let state = match x.outcome {
                Outcome::Waiting => {
                    let p = x.partner.map_or(String::new(), |p| self.council_label(p));
                    format!("waiting for {p} to agree")
                }
                Outcome::Built => "built".into(),
                Outcome::Declined => {
                    let p = x.partner.map_or(String::new(), |p| self.council_label(p));
                    format!("declined by {p}")
                }
            };
            v.push(format!(
                "Expansion, {} places ({} for the partner), {}: {} ({state})",
                x.seats,
                x.partner_seats,
                self.pounds_of_day(x.price_p),
                shares.join(", ")
            ));
        }
        v
    }

    pub fn shared_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for a in &self.shared.agreements {
            if a.host == a.partner || a.seats > self.school_capacity(a.school) {
                v.push(format!(
                    "agreement at {} is not between two councils or keeps too many places",
                    a.school
                ));
            }
        }
        for s in self.shared.agreements.iter().map(|a| a.school) {
            if self.side_seats(s, None)
                + self
                    .shared
                    .agreements
                    .iter()
                    .filter(|a| a.school == s)
                    .map(|a| a.seats)
                    .sum::<u32>()
                != self.school_capacity(s)
            {
                v.push(format!("{s} keeps more places than it has"));
            }
        }
        for w in self.shared.waiting.windows(2) {
            if w[0] >= w[1] {
                v.push("waiting list out of order".into());
            }
        }
        for x in &self.shared.expansions {
            let sum: i64 = x.shares.iter().map(|(_, p)| p).sum();
            if sum != x.price_p {
                v.push(format!("expansion of {} shares do not add up", x.school));
            }
        }
        v
    }
}
