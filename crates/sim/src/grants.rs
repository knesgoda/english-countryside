//! Government grants for public works (GP-040: "Offer eligible project
//! funding for restoration, transport, housing or environment with tracked
//! conditions and transfers"; SYS-09, SYS-14, SYS-16).
//!
//! With grants on (`SetGrants`, journal tag "grants"; off in every world
//! made before this section, on in a new game) and public works in
//! Management, a public work that a scheme covers is offered its grant when
//! it is priced: the preview says how much, from whom and why, and a council
//! that can afford the rest can build it even if it could not afford the
//! whole. When the work goes ahead the grant is paid into the council's
//! account (a capital grant, one-off money) and the council pays the full
//! price. Creative needs no grants: its subsidy pays already.
//!
//! **The schemes** (sources in `docs/sections/gp040_grants.md`):
//! - **School places** (the Department for Education's basic need grant,
//!   paid to the council that must find a school place for every child): a
//!   new school, or an expansion, is paid for the places the council is
//!   short, at what a new place costs (£22,270 in 2025, the DfE scorecard
//!   figure used for shared schools). Short = the children it must place
//!   (those of school age living in its villages, or the pupils its homes
//!   are expected to yield, 0.38 a home: 0.25 primary and 0.13 secondary,
//!   the national average; whichever is more) less the places it has (its schools'
//!   places, less those kept for partners, plus those it keeps at
//!   partners').
//! - **Flood defence** (Defra's flood and coastal erosion grant, under its
//!   2026 funding policy: 100% of the first £3m of a new defence, 90% above):
//!   paid for a wall or bank that better protects homes and businesses
//!   (ground floors behind it, low enough for water at the level it holds
//!   to be over their floor, and not already held back as high). Defra
//!   funds the schemes that give it the best return; the game stands in for
//!   that ranking with a ceiling at the national programme's average cost a
//!   property (£7.9bn for 840,000 properties over 2026-2036: £9,405 each).
//! - **Property flood resilience** (Defra, the same grant): flood guards
//!   for a building at risk (its ground floor below the top of a brook's
//!   valley, and no defence holding the brook as high), in full.
//! - **Bus shelter** (the county's grant to parishes, up to £15,000 a site,
//!   the parish to own and look after it): a new bus stop.
//!
//! **Conditions.** Each grant holds for its asset's life: the council keeps
//! what it paid for in use until then (in villager years: a school's
//! structure 50, a flood defence 50, flood guards 20, a shelter 15; design
//! calls). Taking a flood defence down before then repays the grant for the
//! years it still had to run, or is refused if the council cannot repay.
//! Once the time is up the conditions are met and the grant is the
//! council's for good.
//!
//! Restoration grants wait for listed buildings (heritage part 2, G4) and
//! housing grants for council and housing association homes (home
//! ownership, next).

use crate::daily::SCHOOL_ROLL;
use crate::model::{school_age, Account, PlaceKind};
use crate::works::{pounds, Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

/// Pupils expected from every 100 homes (New homes fact sheet 5, "New
/// homes and school places", November 2023: on average 0.25 primary and
/// 0.13 secondary pupils a home).
pub const PUPILS_PER_100_HOMES: u32 = 38;
/// Defra pays all of the first £3m of a new defence, and 90% above
/// (Flood and coastal erosion risk management funding policy, 2026).
pub const DEFRA_FULL_P: i64 = 300_000_000;
pub const DEFRA_ABOVE_PCT: i64 = 90;
/// The national programme's cost for each property better protected:
/// £7.9bn for 840,000 properties, 2026 to 2036 (written statement, 17
/// March 2026), in pence.
pub const DEFRA_PER_PROPERTY_P: i64 = 940_500;
/// The county's bus shelter grant, the most for one site (Hampshire County
/// Council, 2026), in pence.
pub const BUS_SHELTER_GRANT_P: i64 = 1_500_000;

/// A grant scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scheme {
    #[default]
    SchoolPlaces,
    FloodDefence,
    FloodResilience,
    BusShelter,
    /// Homes England, for homes a council lets at social rent (Section 39).
    SocialRent,
}
persist_unit_enum!(Scheme {
    SchoolPlaces = 0,
    FloodDefence = 1,
    FloodResilience = 2,
    BusShelter = 3,
    SocialRent = 4
});

impl Scheme {
    /// Who pays it.
    pub fn funder(self) -> &'static str {
        match self {
            Scheme::SchoolPlaces => "the Department for Education",
            Scheme::FloodDefence | Scheme::FloodResilience => "Defra",
            Scheme::BusShelter => "the county",
            Scheme::SocialRent => "Homes England",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Scheme::SchoolPlaces => "basic need grant for school places",
            Scheme::FloodDefence => "flood defence grant",
            Scheme::FloodResilience => "property flood resilience grant",
            Scheme::BusShelter => "bus shelter grant",
            Scheme::SocialRent => "social rent grant",
        }
    }

    /// How long its conditions hold, in villager years.
    pub fn life_years(self) -> i64 {
        match self {
            Scheme::SchoolPlaces => 50,
            Scheme::FloodDefence => 50,
            Scheme::FloodResilience => 20,
            Scheme::BusShelter => 15,
            Scheme::SocialRent => 30,
        }
    }
}

/// What a grant's conditions stand at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum AwardState {
    /// Paid; the council keeps what it paid for in use until `until`.
    #[default]
    Held,
    /// The time is up: the money is the council's for good.
    Met,
    /// Paid back (in part) when what it paid for was taken away early.
    Repaid,
}
persist_unit_enum!(AwardState {
    Held = 0,
    Met = 1,
    Repaid = 2
});

/// A grant offered with a priced public work (not saved: the quote's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantOffer {
    pub scheme: Scheme,
    pub p: i64,
    /// What it pays for: the building (a school, a bus stop, flood guards)
    /// or the flood defence's number.
    pub object: u32,
    /// Why this much: "10 places short: 16 children, ...".
    pub why: String,
}

/// A grant paid, and its conditions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Award {
    pub scheme: Scheme,
    pub what: String,
    pub why: String,
    pub council: Account,
    pub p: i64,
    pub at: Tick,
    /// The conditions hold until then.
    pub until: Tick,
    pub object: u32,
    pub state: AwardState,
    /// When it was met or repaid.
    pub ended: Tick,
    pub repaid_p: i64,
}
persist_struct!(Award {
    scheme,
    what,
    why,
    council,
    p,
    at,
    until,
    object,
    state,
    ended,
    repaid_p
});

/// All grants. Off, with none (no `grants` chunk), until a world turns
/// them on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grants {
    pub on: bool,
    pub awards: Vec<Award>,
}
persist_struct!(Grants { on, awards });

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.grants);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Grants, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.grants != Grants::default()
}

/// Defra's share of a new defence's price: all of the first £3m, 90% above.
pub fn defra_share_p(price_p: i64) -> i64 {
    if price_p <= DEFRA_FULL_P {
        price_p
    } else {
        DEFRA_FULL_P + (price_p - DEFRA_FULL_P) * DEFRA_ABOVE_PCT / 100
    }
}

/// The school places a council must find, and has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlacesNeed {
    /// Homes in its villages, and the pupils they are expected to yield.
    pub homes: u32,
    pub forecast: u32,
    /// Children of school age living in its villages now.
    pub children: u32,
    /// School places it has for them.
    pub have: u32,
}

impl PlacesNeed {
    pub fn need(&self) -> u32 {
        self.forecast.max(self.children)
    }

    pub fn short(&self) -> u32 {
        self.need().saturating_sub(self.have)
    }
}

impl World {
    /// `SetGrants`.
    pub(crate) fn cmd_set_grants(&mut self, on: bool) -> Result<String, String> {
        if self.grants.on == on {
            return Ok(if on {
                "government grants are already offered".into()
            } else {
                "government grants are already off".into()
            });
        }
        self.grants.on = on;
        Ok(if on {
            let mut s = "government grants: on; the Department for Education, Defra and the county pay toward school places, flood defences, flood guards and bus shelters".to_string();
            if self.works.mode != WorksMode::Management {
                s.push_str(" (once public works are in Management)");
            }
            s
        } else {
            "government grants: off; no new grants, and those held keep their conditions".into()
        })
    }

    /// The school places council `c` must find and has (basic need).
    pub fn places_need(&self, c: Account) -> PlacesNeed {
        let mut n = PlacesNeed::default();
        for p in self.places.iter().filter(|p| p.kind == PlaceKind::Home) {
            if self.council_of_place(p.id) == c {
                n.homes += 1;
            }
        }
        n.forecast = (n.homes * PUPILS_PER_100_HOMES).div_ceil(100);
        for h in self.households.iter().filter(|h| !h.members.is_empty()) {
            if self.council_of_household(h.id) == c {
                n.children += h
                    .members
                    .iter()
                    .filter(|m| school_age(self.resident(**m).age))
                    .count() as u32;
            }
        }
        let mut have: i64 = 0;
        for s in self.places.iter().filter(|p| p.kind == PlaceKind::School) {
            if self.council_of_place(s.id) == c {
                have += self.school_capacity(s.id) as i64;
            }
        }
        for a in &self.shared.agreements {
            if a.partner == c {
                have += a.seats as i64;
            } else if self.council_of_place(a.school) == c {
                have -= a.seats as i64;
            }
        }
        n.have = have.max(0) as u32;
        n
    }

    /// The basic need grant toward `seats` new places for council `c`,
    /// no more than `price_p` (0 with grants off, or nothing short).
    pub(crate) fn school_places_grant(&self, c: Account, seats: u32, price_p: i64) -> i64 {
        if !self.grants.on || self.works.mode != WorksMode::Management {
            return 0;
        }
        let short = self.places_need(c).short().min(seats);
        (short as i64 * crate::shared::place_price_p()).min(price_p)
    }

    /// "10 places short: 16 children, 10 expected from 26 homes, for 6
    /// places".
    pub(crate) fn places_why(&self, c: Account) -> String {
        let n = self.places_need(c);
        format!(
            "{} places short: {} children, {} expected from {} homes, for {} places",
            n.short(),
            n.children,
            n.forecast,
            n.homes,
            n.have
        )
    }

    /// The grant a priced public work is offered, if any.
    pub(crate) fn grant_offer(&self, c: &Command, q: &Quote) -> Option<GrantOffer> {
        if !self.grants.on || self.works.mode != WorksMode::Management {
            return None;
        }
        let (scheme, p, object, why) = match c {
            Command::PlaceBuilding { def, .. }
            | Command::PlaceBuildingAt { def, .. }
            | Command::PlaceBuildingFree { def, .. } => {
                let d = self.find_def(def)?;
                let has = |k: PlaceKind| d.units.iter().any(|u| u.place == k);
                let object = self.buildings.len() as u32;
                if has(PlaceKind::School) {
                    let p = self.school_places_grant(q.payer, SCHOOL_ROLL, q.p);
                    (Scheme::SchoolPlaces, p, object, self.places_why(q.payer))
                } else if has(PlaceKind::BusStop) {
                    (
                        Scheme::BusShelter,
                        BUS_SHELTER_GRANT_P,
                        object,
                        "a new shelter".to_string(),
                    )
                } else {
                    return None;
                }
            }
            Command::BuildFloodDefence {
                kind,
                points,
                crest_mm,
            } => {
                let d = self.plan_defence(*kind, points, *crest_mm).ok()?;
                let saved = self.defence_protects(&d).len() as i64;
                (
                    Scheme::FloodDefence,
                    defra_share_p(q.p).min(saved * DEFRA_PER_PROPERTY_P),
                    self.defences.list.len() as u32,
                    format!(
                        "{saved} propert{} better protected, at most {} each",
                        if saved == 1 { "y" } else { "ies" },
                        self.pounds_of_day(DEFRA_PER_PROPERTY_P)
                    ),
                )
            }
            Command::FitFloodGuards { building } => {
                if !self.at_flood_risk(*building) {
                    return None;
                }
                (
                    Scheme::FloodResilience,
                    q.p,
                    building.index() as u32,
                    "its ground floor is at risk of flooding".to_string(),
                )
            }
            Command::BuyCouncilHomes { building } => {
                let n = self.council_can_buy(*building).ok()?.len() as i64;
                (
                    Scheme::SocialRent,
                    n * crate::tenure::SOCIAL_RENT_GRANT_P,
                    building.index() as u32,
                    format!(
                        "{n} home{} let at social rent, {} each",
                        if n == 1 { "" } else { "s" },
                        self.pounds_of_day(crate::tenure::SOCIAL_RENT_GRANT_P)
                    ),
                )
            }
            _ => return None,
        };
        let p = p.min(q.p);
        (p > 0).then_some(GrantOffer {
            scheme,
            p,
            object,
            why,
        })
    }

    /// Pay a grant offered with a work that is going ahead, and record its
    /// conditions. Returns the message's note.
    pub(crate) fn grant_pay(&mut self, g: &GrantOffer, what: &str, council: Account) -> String {
        let got = self.move_money(
            Account::External,
            council,
            g.p,
            &format!("capital grant: {}: {what}", g.scheme.funder()),
            None,
        );
        let life = g.scheme.life_years() * crate::condition::YEAR;
        self.grants.awards.push(Award {
            scheme: g.scheme,
            what: what.to_string(),
            why: g.why.clone(),
            council,
            p: got,
            at: self.tick,
            until: self.tick + life as Tick,
            object: g.object,
            state: AwardState::Held,
            ended: 0,
            repaid_p: 0,
        });
        format!(
            "; {} {} from {} ({})",
            g.scheme.label(),
            self.pounds_of_day(got),
            g.scheme.funder(),
            g.why
        )
    }

    /// The grant still held on flood defence `defence`, and what taking it
    /// down now would repay.
    pub(crate) fn defence_clawback(&self, defence: u32) -> Option<(usize, i64)> {
        let (i, a) = self.grants.awards.iter().enumerate().find(|(_, a)| {
            a.scheme == Scheme::FloodDefence && a.object == defence && a.state == AwardState::Held
        })?;
        let left = a.until.saturating_sub(self.tick) as i128;
        let life = (a.until - a.at).max(1) as i128;
        Some((i, (a.p as i128 * left / life) as i64))
    }

    /// Repay award `i`'s `p` (checked affordable); returns the note.
    pub(crate) fn grant_repay(&mut self, i: usize, p: i64) -> String {
        let a = self.grants.awards[i].clone();
        let paid = self.move_money(
            a.council,
            Account::External,
            p,
            &format!(
                "capital grant repaid: {}: {} (taken down before {})",
                a.scheme.funder(),
                a.what,
                self.year_label(a.until)
            ),
            None,
        );
        let t = self.tick;
        let x = &mut self.grants.awards[i];
        x.state = AwardState::Repaid;
        x.ended = t;
        x.repaid_p = paid;
        format!(
            "; {} repaid {} of its {} to {} (it was to stand until {})",
            self.council_label(a.council),
            self.pounds_of_day(paid),
            a.scheme.label(),
            a.scheme.funder(),
            self.year_label(a.until)
        )
    }

    /// Grants whose time is up have met their conditions (each week).
    pub(crate) fn grants_roll_week(&mut self) {
        let t = self.tick;
        for a in self.grants.awards.iter_mut() {
            if a.state == AwardState::Held && a.until <= t {
                a.state = AwardState::Met;
                a.ended = t;
            }
        }
    }

    /// Grants lines for the village panel.
    pub fn grant_lines(&self) -> Vec<String> {
        let g = &self.grants;
        if !g.on && g.awards.is_empty() {
            return vec![];
        }
        let mut out = Vec::new();
        let got: i64 = g.awards.iter().map(|a| a.p).sum();
        let held: i64 = g
            .awards
            .iter()
            .filter(|a| a.state == AwardState::Held)
            .map(|a| a.p)
            .sum();
        let repaid: i64 = g.awards.iter().map(|a| a.repaid_p).sum();
        let mut head = format!(
            "Government grants{}: {} on {} job(s), {} still under conditions",
            if g.on { "" } else { " (no new grants)" },
            self.pounds_of_day(got),
            g.awards.len(),
            self.pounds_of_day(held)
        );
        if repaid > 0 {
            head.push_str(&format!(", {} repaid", self.pounds_of_day(repaid)));
        }
        out.push(head);
        if g.on && self.works.mode == WorksMode::Management {
            for c in self.council_accounts() {
                let n = self.places_need(c);
                if n.homes == 0 {
                    continue;
                }
                let who = self.council_label(c);
                let short = n.short();
                out.push(format!(
                    "School places for {who}: {} for {} children ({} living there, {} expected from {} homes): {}",
                    n.have,
                    n.need(),
                    n.children,
                    n.forecast,
                    n.homes,
                    if short == 0 {
                        "none short".to_string()
                    } else {
                        format!(
                            "{short} short; the Department for Education would pay {} toward a new school",
                            self.pounds_of_day(
                                short.min(SCHOOL_ROLL) as i64 * crate::shared::place_price_p()
                            )
                        )
                    }
                ));
            }
        }
        if let Some(a) = g.awards.last() {
            out.push(format!(
                "Last grant: {} from {} for {} ({}): {}",
                // Paid then: in the money of that year.
                self.pounds_at(a.p, a.at),
                a.scheme.funder(),
                a.what,
                a.why,
                self.award_state(a)
            ));
        }
        out
    }

    /// "conditions until 2076", "conditions met", "repaid £X".
    pub fn award_state(&self, a: &Award) -> String {
        match a.state {
            AwardState::Held => format!("conditions until {}", self.year_label(a.until)),
            AwardState::Met => "conditions met".into(),
            AwardState::Repaid => format!(
                "repaid {} when taken down early",
                self.pounds_at(a.repaid_p, a.ended)
            ),
        }
    }

    /// Grant records that do not add up.
    pub(crate) fn grants_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, a) in self.grants.awards.iter().enumerate() {
            if a.p <= 0 || a.until <= a.at {
                v.push(format!("grant {i} ({}) has no money or no term", a.what));
            }
            if a.repaid_p < 0 || a.repaid_p > a.p {
                v.push(format!(
                    "grant {i} ({}) repaid {} of {}",
                    a.what,
                    pounds(a.repaid_p),
                    pounds(a.p)
                ));
            }
            if a.scheme == Scheme::FloodDefence {
                let gone = self
                    .defences
                    .list
                    .get(a.object as usize)
                    .is_none_or(|d| d.removed);
                if gone && a.state == AwardState::Held {
                    v.push(format!(
                        "grant {i} ({}) is held on a flood defence that is gone",
                        a.what
                    ));
                }
            }
        }
        v
    }
}
