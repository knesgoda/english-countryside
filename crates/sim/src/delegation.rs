//! Section 49: delegates who run a council within the powers, spending
//! limits and approval rules the player gives them (SYS-16 "Modes and
//! automation"; the authority rules in SYS-16 and T-08; PRD O-05).
//!
//! SYS-16: "Management delegation may be scoped to whole region,
//! municipality or district as well as global subsystem settings ...
//! Inherit regional defaults, expose overrides and conflict resolution,
//! require preview/approval for destructive or expensive actions". And:
//! "Delegates can act within the powers, spending limits and approval
//! rules they were assigned. The player can change those assignments
//! through a preview that shows affected budgets and policies. Use the
//! shared school ... to test authority and conflict handling." T-23 (G3)
//! adds: "an unauthorized delegate receives a clear reason and leaves the
//! project and ledger intact".
//!
//! **Who decides.** Every council is run by the player until the player
//! hands it to a delegate (`SetDelegate`): in law a committee or officer
//! a parish council delegates its functions to (Local Government Act 1972
//! s.101). A council's own assignment overrides the region's defaults
//! (`SetDelegateDefaults`); with none it follows them.
//!
//! **Powers.** Three, each a decision the simulation already has:
//! - **school places**: answer a proposal to add places at a school where
//!   the council keeps places (agree when its children are waiting or its
//!   places are full; otherwise decline), and propose places at a shared
//!   school it runs when children are waiting, a class of 30 at a time;
//! - **council homes**: buy the empty homes in a building when a household
//!   it placed in temporary accommodation has no council home to go to;
//! - **the prevention service**: start it when households in its area face
//!   losing their homes.
//!
//! Rent rules, council tax and anything that removes or clears are never a
//! delegate's (councils may not delegate the precept, s.101(6); rent rules
//! are the player's policy), and a delegate never builds or demolishes.
//!
//! **Limits.** A delegate may spend up to its limit on one decision and up
//! to its budget in a villager year; a decision over the first limit comes
//! to the player as a request to approve or decline. One that the budget
//! or the council's money cannot cover, or that is outside its powers or
//! its council's area, is not done, and the delegate says why. Nothing is
//! paid or changed by a decision that is not done. This follows the
//! National Association of Local Councils' model financial regulations
//! (2025): a duly delegated committee spends "within their delegated
//! budgets" and larger single commitments go to the council. The game's
//! defaults (£100,000 a decision, £500,000 a villager year) are design
//! calls the PRD leaves open (O-05: "Confirm default delegate spending and
//! approval limits").
//!
//! **When.** The delegates meet each payday after the week's books close:
//! four meetings in a villager year, the fewest a parish council may hold
//! (LGA 1972 Sch. 12 para 7 and 8: an annual meeting and "not less than
//! three" others). They act only in Management; Creative's subsidy and
//! automatic provisioning cover the same ground.
//!
//! **Conflicts.** The player's own commands always stand. A delegate never
//! reverses one: after the player sets a council's prevention service, its
//! delegate leaves that service alone for a villager year, and a delegate
//! does not propose places again at a school whose expansion a council
//! declined in the last villager year. A request the player declines is
//! not asked again for a villager year. A request whose reason has gone
//! lapses at the next meeting.
//!
//! **Preview.** `delegate_preview` shows, before a change, who would run
//! the council and under what limits, its money and this year's spending,
//! the policies a delegate could touch, and what the delegate would do at
//! its next meeting under the new assignment, with the reasons.

use crate::model::Account;
use crate::shared::{place_price_p, Outcome, MAX_EXPANSION};
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Persist, Tick};
use std::collections::BTreeMap;

/// Answer and propose school expansions.
pub const SCHOOL: u8 = 1;
/// Buy empty homes for households in temporary accommodation.
pub const HOMES: u8 = 2;
/// Run the homelessness prevention service.
pub const PREVENTION: u8 = 4;
/// The powers a delegate holds unless given others.
pub const ALL_POWERS: u8 = SCHOOL | HOMES | PREVENTION;
/// Authorize, pause, resume and cancel building works on council homes
/// (Section 54). Given only on purpose: not in the default assignment.
pub const REDEVELOP: u8 = 8;
/// Every power there is.
pub const EVERY_POWER: u8 = ALL_POWERS | REDEVELOP;
/// The most a delegate spends on one decision without asking: £100,000
/// (design call, PRD O-05).
pub const ITEM_LIMIT_P: i64 = 10_000_000;
/// The most a delegate spends in a villager year: £500,000 (design call).
pub const YEAR_LIMIT_P: i64 = 50_000_000;
/// Places are proposed a class at a time.
pub const CLASS: u32 = 30;
const LOG: usize = 40;

/// "school places", for one power.
pub fn power_label(p: u8) -> &'static str {
    match p {
        SCHOOL => "school places",
        HOMES => "council homes",
        PREVENTION => "the prevention service",
        REDEVELOP => "building works",
        _ => "nothing",
    }
}

/// "school places, council homes and the prevention service".
pub fn powers_label(powers: u8) -> String {
    let names: Vec<&str> = [SCHOOL, HOMES, PREVENTION, REDEVELOP]
        .iter()
        .filter(|p| powers & **p != 0)
        .map(|p| power_label(*p))
        .collect();
    match names.split_last() {
        None => "no powers".into(),
        Some((last, [])) => (*last).into(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// What a delegate may do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub powers: u8,
    /// The most for one decision before it asks the player.
    pub item_limit_p: i64,
    /// The most in a villager year.
    pub year_limit_p: i64,
}
persist_struct!(Assignment {
    powers,
    item_limit_p,
    year_limit_p
});

impl Default for Assignment {
    fn default() -> Self {
        Assignment {
            powers: ALL_POWERS,
            item_limit_p: ITEM_LIMIT_P,
            year_limit_p: YEAR_LIMIT_P,
        }
    }
}

impl Assignment {
    fn check(&self) -> Result<(), String> {
        if self.powers & !EVERY_POWER != 0 {
            return Err(format!("there is no power {}", self.powers));
        }
        if self.item_limit_p < 0 || self.year_limit_p < 0 {
            return Err("a spending limit cannot be less than nothing".into());
        }
        Ok(())
    }
}

/// One decision a delegate takes, as the command it would run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Propose {
        school: PlaceId,
        seats: u32,
        partner: Option<VillageId>,
        partner_seats: u32,
    },
    Agree {
        expansion: u32,
    },
    Decline {
        expansion: u32,
    },
    BuyHomes {
        building: BuildingId,
    },
    Prevention {
        village: VillageId,
    },
}

impl Act {
    /// What the decision is about, whatever its numbers: requests and
    /// refusals about the same thing are one, even as the waiting list or
    /// the price changes.
    pub fn subject(&self) -> u64 {
        let (kind, id) = match self {
            Act::Propose { school, .. } => (0u64, school.0 as u64),
            Act::Agree { expansion } | Act::Decline { expansion } => (1, *expansion as u64),
            Act::BuyHomes { .. } => (2, 0),
            Act::Prevention { village } => (3, village.0 as u64),
        };
        (kind << 32) | id
    }

    pub fn power(&self) -> u8 {
        match self {
            Act::Propose { .. } | Act::Agree { .. } | Act::Decline { .. } => SCHOOL,
            Act::BuyHomes { .. } => HOMES,
            Act::Prevention { .. } => PREVENTION,
        }
    }

    pub fn command(&self) -> Command {
        match self {
            Act::Propose {
                school,
                seats,
                partner,
                partner_seats,
            } => Command::ProposeSchoolExpansion {
                school: *school,
                seats: *seats,
                partner: *partner,
                partner_seats: *partner_seats,
            },
            Act::Agree { expansion } => Command::DecideSchoolExpansion {
                expansion: *expansion,
                approve: true,
            },
            Act::Decline { expansion } => Command::DecideSchoolExpansion {
                expansion: *expansion,
                approve: false,
            },
            Act::BuyHomes { building } => Command::BuyCouncilHomes {
                building: *building,
            },
            Act::Prevention { village } => Command::SetPrevention {
                village: *village,
                on: true,
            },
        }
    }
}

impl Persist for Act {
    fn save(&self, e: &mut Enc) {
        match self {
            Act::Propose {
                school,
                seats,
                partner,
                partner_seats,
            } => {
                e.u32(0);
                e.put(school);
                e.u32(*seats);
                e.put(partner);
                e.u32(*partner_seats);
            }
            Act::Agree { expansion } => {
                e.u32(1);
                e.u32(*expansion);
            }
            Act::Decline { expansion } => {
                e.u32(2);
                e.u32(*expansion);
            }
            Act::BuyHomes { building } => {
                e.u32(3);
                e.put(building);
            }
            Act::Prevention { village } => {
                e.u32(4);
                e.put(village);
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.u32()? {
            0 => Act::Propose {
                school: d.get()?,
                seats: d.u32()?,
                partner: d.get()?,
                partner_seats: d.u32()?,
            },
            1 => Act::Agree {
                expansion: d.u32()?,
            },
            2 => Act::Decline {
                expansion: d.u32()?,
            },
            3 => Act::BuyHomes { building: d.get()? },
            4 => Act::Prevention { village: d.get()? },
            n => return Err(DecodeError(format!("bad delegate act {n}"))),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReqState {
    Waiting,
    Approved,
    Declined,
    Lapsed,
}

impl Persist for ReqState {
    fn save(&self, e: &mut Enc) {
        e.u32(*self as u32);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.u32()? {
            0 => ReqState::Waiting,
            1 => ReqState::Approved,
            2 => ReqState::Declined,
            3 => ReqState::Lapsed,
            n => return Err(DecodeError(format!("bad request state {n}"))),
        })
    }
}

/// A decision over a delegate's limit, waiting for the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub council: Account,
    pub act: Act,
    pub cost_p: i64,
    pub what: String,
    pub why: String,
    pub made: Tick,
    pub state: ReqState,
    pub decided: Tick,
}
persist_struct!(Request {
    council,
    act,
    cost_p,
    what,
    why,
    made,
    state,
    decided
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub meetings: u32,
    pub acted: u32,
    pub asked: u32,
    pub refused: u32,
    pub approved: u32,
    pub declined: u32,
    pub lapsed: u32,
    /// Spent by delegates on their own authority.
    pub spent_p: i64,
}
persist_struct!(Book {
    meetings,
    acted,
    asked,
    refused,
    approved,
    declined,
    lapsed,
    spent_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delegation {
    /// The region's defaults, for councils with no assignment of their own.
    pub defaults: Assignment,
    /// Councils run by a delegate, sorted: their own assignment, or None
    /// for the region's defaults.
    pub councils: Vec<(Account, Option<Assignment>)>,
    pub requests: Vec<Request>,
    /// Each council's delegate's spending: (villager year, spent).
    pub spent: Vec<(Account, (u64, i64))>,
    /// Proposals a delegate made that wait for the partner council:
    /// (expansion, (council, its share)). Its share counts against the
    /// delegate's budget once built (nothing is paid before).
    pub pending: Vec<(u32, (Account, i64))>,
    /// Refusals given in the last villager year, by council and subject:
    /// each is said once a year.
    pub refusals: Vec<(Account, (u64, Tick))>,
    pub log: Vec<(Tick, String)>,
    pub book: Book,
}
persist_struct!(Delegation {
    defaults,
    councils,
    requests,
    spent,
    pending,
    refusals,
    log,
    book
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.delegation);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Delegation, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.delegation != Delegation::default()
}

/// Something a delegate would do, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    pub act: Act,
    /// What its council would pay (after any grant).
    pub cost_p: i64,
    pub what: String,
    pub why: String,
    /// Outside the council's authority whatever its powers, and why.
    pub barred: Option<String>,
}

/// What becomes of an intent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Act,
    Ask(String),
    Refuse(String),
}

impl World {
    // ------------------------------------------------------------ who

    /// The assignment a council's delegate works under, if it has one.
    pub fn delegate_of(&self, c: Account) -> Option<Assignment> {
        let d = &self.delegation;
        let i = d.councils.binary_search_by_key(&c, |x| x.0).ok()?;
        Some(d.councils[i].1.unwrap_or(d.defaults))
    }

    /// "Netherby Parish Council's delegate"
    pub fn delegate_label(&self, c: Account) -> String {
        format!("{}'s delegate", self.council_label(c))
    }

    fn village_of_council(&self, c: Account) -> VillageId {
        (0..self.region.villages.len().max(1))
            .map(|i| VillageId(i as u32))
            .find(|v| self.council_of(*v) == c)
            .unwrap_or(VillageId(0))
    }

    pub(crate) fn villager_year(&self) -> u64 {
        self.tick / crate::condition::YEAR as u64
    }

    /// What `c`'s delegate has spent this villager year.
    pub fn delegate_spent(&self, c: Account) -> i64 {
        let year = self.villager_year();
        self.delegation
            .spent
            .iter()
            .find(|(a, (y, _))| *a == c && *y == year)
            .map_or(0, |(_, (_, p))| *p)
    }

    pub(crate) fn add_spent(&mut self, c: Account, p: i64) {
        let year = self.villager_year();
        let d = &mut self.delegation;
        match d.spent.binary_search_by_key(&c, |x| x.0) {
            Ok(i) => {
                let e = &mut d.spent[i].1;
                if e.0 != year {
                    *e = (year, 0);
                }
                e.1 += p;
            }
            Err(i) => d.spent.insert(i, (c, (year, p))),
        }
        d.book.spent_p += p;
    }

    /// The player's own decision `c`'s delegate leaves alone, if any:
    /// until when. Read from the journal (the player's own commands, not
    /// the delegates'), so a decision made before the council was handed
    /// over, or before it was taken back, holds as well.
    fn held(&self, c: Account, power: u8) -> Option<Tick> {
        if power != PREVENTION {
            return None;
        }
        let year = crate::condition::YEAR as u64;
        self.journal
            .iter()
            .rev()
            .take_while(|e| e.tick + year > self.tick)
            .find(|e| {
                e.accepted
                    && matches!(e.command, Command::SetPrevention { village, .. }
                        if self.council_of(village) == c)
            })
            .map(|e| e.tick + year)
    }

    // ------------------------------------------------------------ plans

    /// What `c`'s delegate would do at a meeting now, with or without the
    /// powers to do it (`verdict` decides).
    pub fn delegate_plan(&self, c: Account) -> Vec<Intent> {
        let mut out = Vec::new();
        self.plan_school(c, &mut out);
        self.plan_homes(c, &mut out);
        self.plan_prevention(c, &mut out);
        out
    }

    fn waiting_from(&self, s: PlaceId, c: Account) -> usize {
        self.waiting_list(s)
            .iter()
            .filter(|(r, _)| self.council_of_household(self.resident(*r).household) == c)
            .count()
    }

    fn plan_school(&self, c: Account, out: &mut Vec<Intent>) {
        // Answers to proposals where it keeps places.
        for (n, x) in self.shared.expansions.iter().enumerate() {
            if x.outcome != Outcome::Waiting || x.partner != Some(c) {
                continue;
            }
            let Some(side) = self
                .shared
                .agreements
                .iter()
                .position(|a| a.school == x.school && a.partner == c)
            else {
                continue;
            };
            let school = self.place(x.school).name.clone();
            let i = x.shares.iter().position(|s| s.0 == c).unwrap_or(1);
            let share = x.shares.get(i).map_or(0, |s| s.1);
            let cost = share - self.school_places_grant(c, x.share_seats(i), share);
            let waiting = self.waiting_from(x.school, c);
            let pupils = self.side_pupils(x.school, Some(side));
            let seats = self.side_seats(x.school, Some(side));
            if waiting > 0 || pupils >= seats {
                out.push(Intent {
                    act: Act::Agree {
                        expansion: n as u32,
                    },
                    cost_p: cost,
                    what: format!(
                        "agree to {} more places at {school} ({} of them its own; its share {})",
                        x.seats,
                        x.partner_seats,
                        self.pounds_of_day(cost)
                    ),
                    why: if waiting > 0 {
                        format!("{waiting} of its children are waiting for a place")
                    } else {
                        format!("all {seats} of its places are taken")
                    },
                    barred: None,
                });
            } else {
                out.push(Intent {
                    act: Act::Decline {
                        expansion: n as u32,
                    },
                    cost_p: 0,
                    what: format!("decline {} more places at {school}", x.seats),
                    why: format!(
                        "none of its children are waiting and {} of its {seats} places are free",
                        seats - pupils
                    ),
                    barred: None,
                });
            }
        }
        // Proposals: at a shared school it runs, or (refused) one it does not.
        let mut schools: Vec<PlaceId> = self.shared.agreements.iter().map(|a| a.school).collect();
        schools.sort();
        schools.dedup();
        for s in schools {
            if self
                .shared
                .expansions
                .iter()
                .any(|x| x.school == s && x.outcome == Outcome::Waiting)
            {
                continue;
            }
            let list = self.waiting_list(s);
            if list.is_empty() {
                continue;
            }
            let host = self.council_of_place(s);
            let school = self.place(s).name.clone();
            if host == c {
                let recent = self.shared.expansions.iter().any(|x| {
                    x.school == s
                        && x.outcome == Outcome::Declined
                        && x.decided + crate::condition::YEAR as u64 > self.tick
                });
                if recent {
                    continue;
                }
                let mut by: BTreeMap<Account, u32> = BTreeMap::new();
                for (r, _) in &list {
                    let a = self.council_of_household(self.resident(*r).household);
                    if a != c {
                        *by.entry(a).or_default() += 1;
                    }
                }
                let partner = by
                    .iter()
                    .filter(|(a, _)| {
                        self.shared
                            .agreements
                            .iter()
                            .any(|g| g.school == s && g.partner == **a)
                    })
                    .max_by_key(|(a, n)| (**n, std::cmp::Reverse(**a)))
                    .map(|(a, n)| (*a, *n));
                let total = list.len() as u32;
                let seats = (total.div_ceil(CLASS) * CLASS).clamp(CLASS, MAX_EXPANSION);
                let (pv, ps) = match partner {
                    Some((a, n)) => (Some(self.village_of_council(a)), n.min(seats)),
                    None => (None, 0),
                };
                let price = place_price_p() * seats as i64;
                let theirs = price * ps as i64 / seats as i64;
                let mine = price - theirs;
                let cost = mine - self.school_places_grant(c, seats - ps, mine);
                let note = match partner {
                    Some((a, _)) if ps > 0 => format!(
                        " ({ps} of them for {}, which must agree)",
                        self.council_label(a)
                    ),
                    _ => String::new(),
                };
                out.push(Intent {
                    act: Act::Propose {
                        school: s,
                        seats,
                        partner: if ps > 0 { pv } else { None },
                        partner_seats: ps,
                    },
                    cost_p: cost,
                    what: format!(
                        "propose {seats} more places at {school}{note}; its share {}",
                        self.pounds_of_day(cost)
                    ),
                    why: format!("{total} children are waiting for a place there"),
                    barred: None,
                });
            } else {
                let n = self.waiting_from(s, c) as u32;
                if n == 0 {
                    continue;
                }
                out.push(Intent {
                    act: Act::Propose {
                        school: s,
                        seats: (n.div_ceil(CLASS) * CLASS).min(MAX_EXPANSION),
                        partner: None,
                        partner_seats: 0,
                    },
                    cost_p: 0,
                    what: format!("propose more places at {school} for its {n} waiting children"),
                    why: format!("{n} of its children are waiting for a place"),
                    barred: Some(format!(
                        "{school} is run by {}: only that council can propose more places there",
                        self.council_label(host)
                    )),
                });
            }
        }
    }

    fn plan_homes(&self, c: Account, out: &mut Vec<Intent>) {
        if !self.housing_active() {
            return;
        }
        let vacant = self.vacant_homes();
        for p in self.housing.placed.iter().filter(|p| p.council == c) {
            let n = self.households[p.household.index()].members.len();
            if n == 0 {
                continue;
            }
            let fits = vacant.iter().any(|h| {
                self.is_council_home(*h)
                    && self.council_of_place(*h) == c
                    && self.dwelling_capacity(*h) as usize >= n
            });
            if fits {
                continue;
            }
            // The cheapest building in its area with an empty home that fits.
            let mut best: Option<(i64, BuildingId, usize)> = None;
            for b in &self.buildings {
                if self.council_of_building(b.id) != c {
                    continue;
                }
                let Ok(homes) = self.council_can_buy(b.id) else {
                    continue;
                };
                if !homes
                    .iter()
                    .any(|h| self.dwelling_capacity(*h) as usize >= n)
                {
                    continue;
                }
                let cmd = Command::BuyCouncilHomes { building: b.id };
                let Some(q) = self.works_quote(&cmd) else {
                    continue;
                };
                let cost = q.p - q.grant.as_ref().map_or(0, |g| g.p);
                if best.is_none_or(|(p, _, _)| cost < p) {
                    best = Some((cost, b.id, homes.len()));
                }
            }
            let family = self.households[p.household.index()].name.clone();
            let at = self.place(p.home).name.clone();
            if let Some((cost, b, k)) = best {
                out.push(Intent {
                    act: Act::BuyHomes { building: b },
                    cost_p: cost,
                    what: format!(
                        "buy {k} empty home{} at {} for social rent ({})",
                        if k == 1 { "" } else { "s" },
                        self.buildings[b.index()].name,
                        self.pounds_of_day(cost)
                    ),
                    why: format!(
                        "{family} are in temporary accommodation at {at} ({} a week to the council) and no council home fits them",
                        self.money_of_day(crate::housing::TA_WEEK_P)
                    ),
                    barred: None,
                });
                return;
            }
        }
    }

    fn plan_prevention(&self, c: Account, out: &mut Vec<Intent>) {
        if !self.housing_active() || self.housing_policy(c).prevention {
            return;
        }
        let n = self
            .housing
            .cases
            .iter()
            .filter(|k| {
                k.stage != crate::housing::Stage::Out
                    && k.stage != crate::housing::Stage::Suspended
                    && self.council_of_place(k.home) == c
            })
            .count();
        if n == 0 {
            return;
        }
        // The officer, from now to the end of the villager year (the fund's
        // payments are the service's own, case by case).
        let year = crate::condition::YEAR as u64;
        let weeks = (year - self.tick % year).div_ceil(7 * TICKS_PER_DAY).max(1) as i64;
        let cost_p = crate::housing::OFFICER_WEEK_P * weeks;
        out.push(Intent {
            act: Act::Prevention {
                village: self.village_of_council(c),
            },
            cost_p,
            what: format!(
                "start the homelessness prevention service (an officer a day a week, {} a week, {} to the end of the villager year)",
                self.money_of_day(crate::housing::OFFICER_WEEK_P),
                self.pounds_of_day(cost_p)
            ),
            why: if n == 1 {
                "a household in its area faces losing its home".into()
            } else {
                format!("{n} households in its area face losing their homes")
            },
            barred: None,
        });
    }

    /// May `c`'s delegate, under `a`, do it?
    pub fn verdict(&self, c: Account, a: &Assignment, i: &Intent) -> Verdict {
        if let Some(why) = &i.barred {
            return Verdict::Refuse(why.clone());
        }
        let p = i.act.power();
        if a.powers & p == 0 {
            return Verdict::Refuse(format!(
                "{} is not one of its powers (it has {})",
                power_label(p),
                powers_label(a.powers)
            ));
        }
        if let Some(until) = self.held(c, p) {
            return Verdict::Refuse(format!(
                "you made that decision for {} yourself: it leaves {} to you until day {}",
                self.council_label(c),
                power_label(p),
                ec_sim_core::time::day_of(until)
            ));
        }
        if i.cost_p > 0 {
            let has = self.balance(c);
            if i.cost_p > has {
                return Verdict::Refuse(format!(
                    "{} has only {}",
                    self.council_label(c),
                    self.pounds_of_day(has)
                ));
            }
            if i.cost_p > a.item_limit_p {
                return Verdict::Ask(format!(
                    "{} is over its limit of {} for one decision",
                    self.pounds_of_day(i.cost_p),
                    self.pounds_of_day(a.item_limit_p)
                ));
            }
            let left = (a.year_limit_p - self.delegate_spent(c)).max(0);
            if i.cost_p > left {
                return Verdict::Refuse(format!(
                    "{} is more than the {} left of its {} for this villager year",
                    self.pounds_of_day(i.cost_p),
                    self.pounds_of_day(left),
                    self.pounds_of_day(a.year_limit_p)
                ));
            }
        }
        Verdict::Act
    }

    // ------------------------------------------------------------ meeting

    /// The delegates meet (each payday, after the books close).
    pub(crate) fn delegates_meet(&mut self) {
        if self.delegation.councils.is_empty() || self.works.mode != WorksMode::Management {
            return;
        }
        self.delegation.book.meetings += 1;
        self.settle_pending();
        self.lapse_requests();
        let councils: Vec<Account> = self.delegation.councils.iter().map(|x| x.0).collect();
        // Proposals and everything else first, then answers to proposals,
        // so a partner answers at the same meeting whichever council's
        // turn comes first.
        for answers in [false, true] {
            for &c in &councils {
                let Some(a) = self.delegate_of(c) else {
                    continue;
                };
                for i in self.delegate_plan(c) {
                    if matches!(i.act, Act::Agree { .. } | Act::Decline { .. }) != answers {
                        continue;
                    }
                    match self.verdict(c, &a, &i) {
                        Verdict::Act => self.delegate_act(c, &i),
                        Verdict::Ask(why) => self.delegate_ask(c, &i, why),
                        Verdict::Refuse(why) => self.delegate_refuse(c, &i, &why),
                    }
                }
            }
        }
        self.settle_pending();
    }

    /// Delegates' proposals the partner has answered: built, the host's
    /// share counts against its delegate's budget; declined, nothing does.
    fn settle_pending(&mut self) {
        let pending = std::mem::take(&mut self.delegation.pending);
        for (x, (c, p)) in pending {
            match self.shared.expansions.get(x as usize).map(|e| e.outcome) {
                Some(Outcome::Waiting) => self.delegation.pending.push((x, (c, p))),
                Some(Outcome::Built) => self.add_spent(c, p),
                _ => {}
            }
        }
    }

    fn delegate_act(&mut self, c: Account, i: &Intent) {
        match self.act(&i.act.command()) {
            Ok(m) => {
                let waits = matches!(i.act, Act::Propose { .. })
                    && self
                        .shared
                        .expansions
                        .last()
                        .is_some_and(|x| x.outcome == Outcome::Waiting);
                if waits {
                    let x = self.shared.expansions.len() as u32 - 1;
                    self.delegation.pending.push((x, (c, i.cost_p)));
                } else if i.cost_p > 0 {
                    self.add_spent(c, i.cost_p);
                }
                self.delegation.book.acted += 1;
                let line = format!("{} decided: {m} ({})", self.delegate_label(c), i.why);
                self.delegation_log(line);
                // A request about the same thing is no longer needed.
                let subject = i.act.subject();
                let tick = self.tick;
                for n in 0..self.delegation.requests.len() {
                    let r = &mut self.delegation.requests[n];
                    if r.council == c && r.state == ReqState::Waiting && r.act.subject() == subject
                    {
                        r.state = ReqState::Lapsed;
                        r.decided = tick;
                        self.delegation.book.lapsed += 1;
                        let line = format!("Request {n} lapsed: its delegate has decided it");
                        self.delegation_log(line);
                    }
                }
            }
            Err(e) => self.delegate_refuse(c, i, &e),
        }
    }

    fn delegate_ask(&mut self, c: Account, i: &Intent, why: String) {
        let year = crate::condition::YEAR as u64;
        let now = self.tick;
        let subject = i.act.subject();
        let same = |r: &Request| r.council == c && r.act.subject() == subject;
        // Waiting already: brought up to date (the waiting list or the price
        // may have changed), under the same number.
        if let Some(r) = self
            .delegation
            .requests
            .iter_mut()
            .find(|r| same(r) && r.state == ReqState::Waiting)
        {
            r.act = i.act.clone();
            r.cost_p = i.cost_p;
            r.what = i.what.clone();
            r.why = format!("{}; {why}", i.why);
            return;
        }
        if self
            .delegation
            .requests
            .iter()
            .any(|r| same(r) && r.state == ReqState::Declined && r.decided + year > now)
        {
            return;
        }
        let n = self.delegation.requests.len();
        self.delegation.requests.push(Request {
            council: c,
            act: i.act.clone(),
            cost_p: i.cost_p,
            what: i.what.clone(),
            why: format!("{}; {why}", i.why),
            made: now,
            state: ReqState::Waiting,
            decided: 0,
        });
        self.delegation.book.asked += 1;
        let line = format!(
            "{} asks you (request {n}): {} ({}; {why})",
            self.delegate_label(c),
            i.what,
            i.why
        );
        self.delegation_log(line);
    }

    fn delegate_refuse(&mut self, c: Account, i: &Intent, why: &str) {
        let line = format!(
            "{} did not {}: {why}. Nothing was paid or changed",
            self.delegate_label(c),
            i.what
        );
        let year = crate::condition::YEAR as u64;
        let now = self.tick;
        let subject = i.act.subject();
        let said = &mut self.delegation.refusals;
        said.retain(|(_, (_, t))| *t + year > now);
        if said.iter().any(|(a, (s, _))| *a == c && *s == subject) {
            return;
        }
        said.push((c, (subject, now)));
        self.delegation.book.refused += 1;
        self.delegation_log(line);
    }

    fn delegation_log(&mut self, line: String) {
        self.log(line.clone());
        self.delegation.log.push((self.tick, line));
        if self.delegation.log.len() > LOG {
            self.delegation.log.remove(0);
        }
    }

    /// Is a waiting request still wanted? Its council's delegate would
    /// still make it.
    fn request_stands(&self, r: &Request) -> bool {
        self.delegate_of(r.council).is_some()
            && self
                .delegate_plan(r.council)
                .iter()
                .any(|i| i.act.subject() == r.act.subject() && i.barred.is_none())
    }

    fn lapse_requests(&mut self) {
        for n in 0..self.delegation.requests.len() {
            let r = self.delegation.requests[n].clone();
            if r.state != ReqState::Waiting || self.request_stands(&r) {
                continue;
            }
            let tick = self.tick;
            let x = &mut self.delegation.requests[n];
            x.state = ReqState::Lapsed;
            x.decided = tick;
            self.delegation.book.lapsed += 1;
            let line = format!("Request {n} lapsed: {} is no longer needed", r.what);
            self.delegation_log(line);
        }
    }

    // ------------------------------------------------------------ commands

    fn delegation_village(&self, v: VillageId) -> Result<Account, String> {
        if !self.finance.enabled {
            return Err("the village keeps no parish accounts (its economy is off)".into());
        }
        if v.index() >= self.region.villages.len().max(1) {
            return Err(format!("there is no village {}", v.0));
        }
        Ok(self.council_of(v))
    }

    /// `SetDelegate`: hand a village's council to a delegate (with its own
    /// assignment, or the region's defaults), or take it back.
    pub(crate) fn cmd_set_delegate(
        &mut self,
        v: VillageId,
        on: bool,
        assignment: Option<Assignment>,
    ) -> Result<String, String> {
        let c = self.delegation_village(v)?;
        if let Some(a) = &assignment {
            a.check()?;
        }
        let who = self.council_label(c);
        let i = self.delegation.councils.binary_search_by_key(&c, |x| x.0);
        if !on {
            let Ok(i) = i else {
                return Ok(format!("{who} is already run by you"));
            };
            self.delegation.councils.remove(i);
            let tick = self.tick;
            let mut lapsed = 0;
            for r in &mut self.delegation.requests {
                if r.council == c && r.state == ReqState::Waiting {
                    r.state = ReqState::Lapsed;
                    r.decided = tick;
                    lapsed += 1;
                }
            }
            self.delegation.book.lapsed += lapsed;
            return Ok(format!(
                "{who} is run by you again{}",
                if lapsed > 0 {
                    format!("; {lapsed} request(s) from its delegate lapse")
                } else {
                    String::new()
                }
            ));
        }
        match i {
            Ok(i) => self.delegation.councils[i].1 = assignment,
            Err(i) => self.delegation.councils.insert(i, (c, assignment)),
        }
        let a = assignment.unwrap_or(self.delegation.defaults);
        let whose = if assignment.is_some() {
            "its own assignment"
        } else {
            "the region's defaults"
        };
        let mode = if self.works.mode == WorksMode::Management {
            String::new()
        } else {
            "; delegates act in Management (in Creative the subsidy covers it)".into()
        };
        Ok(format!(
            "{who} is run by a delegate under {whose}: {}, up to {} a decision and {} a villager year; it meets each payday{mode}",
            powers_label(a.powers),
            self.pounds_of_day(a.item_limit_p),
            self.pounds_of_day(a.year_limit_p)
        ))
    }

    /// `SetDelegateDefaults`: the region's defaults.
    pub(crate) fn cmd_set_delegate_defaults(&mut self, a: Assignment) -> Result<String, String> {
        if !self.finance.enabled {
            return Err("the village keeps no parish accounts (its economy is off)".into());
        }
        a.check()?;
        self.delegation.defaults = a;
        let following: Vec<String> = self
            .delegation
            .councils
            .iter()
            .filter(|x| x.1.is_none())
            .map(|x| self.council_label(x.0))
            .collect();
        Ok(format!(
            "the region's delegates: {}, up to {} a decision and {} a villager year{}",
            powers_label(a.powers),
            self.pounds_of_day(a.item_limit_p),
            self.pounds_of_day(a.year_limit_p),
            if following.is_empty() {
                String::new()
            } else {
                format!("; followed by {}", following.join(", "))
            }
        ))
    }

    /// `DecideDelegateRequest`: approve (the player's own authority: no
    /// limit) or decline a delegate's request.
    pub(crate) fn cmd_decide_delegate_request(
        &mut self,
        n: u32,
        approve: bool,
    ) -> Result<String, String> {
        let Some(r) = self.delegation.requests.get(n as usize).cloned() else {
            return Err(format!("there is no request {n}"));
        };
        if r.state != ReqState::Waiting {
            return Err(format!("request {n} ({}) has already been settled", r.what));
        }
        let tick = self.tick;
        if !approve {
            // Saying no to agreeing is the council's answer: it declines.
            let answer = match r.act {
                Act::Agree { expansion } => Some(
                    self.act(&Act::Decline { expansion }.command())
                        .map_err(|e| format!("{} cannot be declined now: {e}", r.what))?,
                ),
                _ => None,
            };
            let x = &mut self.delegation.requests[n as usize];
            x.state = ReqState::Declined;
            x.decided = tick;
            self.delegation.book.declined += 1;
            let line = match answer {
                Some(m) => format!("You declined request {n}: {m}"),
                None => format!(
                    "You declined request {n}, to {}: nothing is done or paid, and {} will not ask again this villager year",
                    r.what,
                    self.delegate_label(r.council)
                ),
            };
            self.delegation_log(line.clone());
            return Ok(line);
        }
        let m = self
            .act(&r.act.command())
            .map_err(|e| format!("{} cannot be done now: {e}", r.what))?;
        let x = &mut self.delegation.requests[n as usize];
        x.state = ReqState::Approved;
        x.decided = tick;
        self.delegation.book.approved += 1;
        let line = format!("You approved request {n}: {m}");
        self.delegation_log(line.clone());
        Ok(line)
    }

    // ------------------------------------------------------------ preview

    /// Before `SetDelegate`: what would change for the village's council.
    pub fn delegate_preview(
        &self,
        v: VillageId,
        on: bool,
        assignment: Option<Assignment>,
    ) -> Result<Vec<String>, String> {
        let c = self.delegation_village(v)?;
        if let Some(a) = &assignment {
            a.check()?;
        }
        let who = self.council_label(c);
        let now = match self.delegate_of(c) {
            Some(a) => format!(
                "run by its delegate ({}, up to {} a decision, {} a villager year)",
                powers_label(a.powers),
                self.pounds_of_day(a.item_limit_p),
                self.pounds_of_day(a.year_limit_p)
            ),
            None => "run by you".into(),
        };
        let mut out = vec![format!("{who}: now {now}")];
        let new = on.then(|| assignment.unwrap_or(self.delegation.defaults));
        out.push(match new {
            Some(a) => format!(
                "Would be run by a delegate under {}: {}, up to {} a decision, {} a villager year",
                if assignment.is_some() {
                    "its own assignment"
                } else {
                    "the region's defaults"
                },
                powers_label(a.powers),
                self.pounds_of_day(a.item_limit_p),
                self.pounds_of_day(a.year_limit_p)
            ),
            None => "Would be run by you".into(),
        });
        // Budgets.
        let book = self.council_book(c);
        out.push(format!(
            "Budget: {} in hand; last week {} in, {} out; its delegate has spent {} this villager year",
            self.pounds_of_day(self.balance(c)),
            self.pounds_of_day(book.0),
            self.pounds_of_day(book.1),
            self.pounds_of_day(self.delegate_spent(c))
        ));
        // Policies a delegate could touch, and those it never does.
        if self.housing_active() {
            let p = self.housing_policy(c);
            out.push(format!(
                "Policies: prevention service {} (a delegate with that power may start it); {} on new lets (rent rules stay yours)",
                if p.prevention { "on" } else { "off" },
                if p.affordable {
                    "Affordable Rent"
                } else {
                    "social rent"
                }
            ));
        } else {
            out.push("Policies: rent rules and council tax stay yours".into());
        }
        let waiting: Vec<&Request> = self
            .delegation
            .requests
            .iter()
            .filter(|r| r.council == c && r.state == ReqState::Waiting)
            .collect();
        if !waiting.is_empty() && new.is_none() {
            out.push(format!(
                "{} request(s) waiting for you would lapse",
                waiting.len()
            ));
        }
        // What the delegate would do at its next meeting.
        match new {
            Some(a) if self.works.mode == WorksMode::Management => {
                let plan = self.delegate_plan(c);
                if plan.is_empty() {
                    out.push("At its next meeting: nothing needs deciding now".into());
                }
                for i in plan {
                    out.push(match self.verdict(c, &a, &i) {
                        Verdict::Act => {
                            format!("At its next meeting it would {} ({})", i.what, i.why)
                        }
                        Verdict::Ask(why) => {
                            format!("It would ask you to {} ({}; {why})", i.what, i.why)
                        }
                        Verdict::Refuse(why) => format!("It would not {}: {why}", i.what),
                    });
                }
            }
            Some(_) => {
                out.push("Delegates act in Management; in Creative the subsidy covers it".into())
            }
            None => {}
        }
        Ok(out)
    }

    /// Last week's money in and out of a council's books.
    fn council_book(&self, c: Account) -> (i64, i64) {
        let b = self.book_of(c).1;
        (
            b.rent_p + b.council_tax_p + b.rates_p + b.grant_p,
            b.school_wages_p + b.upkeep_p,
        )
    }

    // ------------------------------------------------------------ panels

    /// The village panel: who runs each council, requests and the latest.
    pub fn delegation_lines(&self) -> Vec<String> {
        let d = &self.delegation;
        if *d == Delegation::default() {
            return vec![];
        }
        let mut v = Vec::new();
        for c in self.council_accounts() {
            v.push(match self.delegate_of(c) {
                Some(a) => format!(
                    "{}: run by its delegate ({}, up to {} a decision; {} of {} spent this villager year)",
                    self.council_label(c),
                    powers_label(a.powers),
                    self.pounds_of_day(a.item_limit_p),
                    self.pounds_of_day(self.delegate_spent(c)),
                    self.pounds_of_day(a.year_limit_p)
                ),
                None => format!("{}: run by you", self.council_label(c)),
            });
        }
        for (n, r) in d.requests.iter().enumerate() {
            if r.state == ReqState::Waiting {
                v.push(format!(
                    "Waiting for you, request {n}: {} ({})",
                    r.what, r.why
                ));
            }
        }
        for (t, l) in d.log.iter().rev().take(3) {
            v.push(format!("{}: {l}", ec_sim_core::time::fmt_hm(*t)));
        }
        v
    }

    /// The oldest request still waiting for the player.
    pub fn waiting_request(&self) -> Option<u32> {
        self.delegation
            .requests
            .iter()
            .position(|r| r.state == ReqState::Waiting)
            .map(|n| n as u32)
    }

    // ------------------------------------------------------------ checks

    /// Rules the records keep (`check_invariants`).
    pub(crate) fn delegation_violations(&self) -> Vec<String> {
        let d = &self.delegation;
        let mut v = Vec::new();
        if d.councils.windows(2).any(|w| w[0].0 >= w[1].0) {
            v.push("delegated councils out of order".into());
        }
        let councils = self.council_accounts();
        for (c, a) in &d.councils {
            if !councils.contains(c) {
                v.push(format!("a delegate for {c:?}, which is no council"));
            }
            if let Some(a) = a {
                if a.check().is_err() {
                    v.push(format!("a bad assignment for {c:?}"));
                }
            }
        }
        for (n, r) in d.requests.iter().enumerate() {
            if r.state == ReqState::Waiting && self.delegate_of(r.council).is_none() {
                v.push(format!("request {n} waits for a council with no delegate"));
            }
            if r.cost_p < 0 {
                v.push(format!("request {n} costs less than nothing"));
            }
        }
        if d.spent.iter().any(|(_, (_, p))| *p < 0) {
            v.push("a delegate spent less than nothing".into());
        }
        if d.spent.windows(2).any(|w| w[0].0 >= w[1].0) {
            v.push("delegate spending out of order".into());
        }
        for (x, (_, p)) in &d.pending {
            if *x as usize >= self.shared.expansions.len() || *p < 0 {
                v.push(format!("a delegate's proposal {x} that does not exist"));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spending_starts_again_each_villager_year() {
        let mut w = World::blank(1);
        let c = Account::Parish;
        w.add_spent(c, 100);
        w.add_spent(c, 50);
        assert_eq!(w.delegate_spent(c), 150);
        w.tick += crate::condition::YEAR as u64;
        assert_eq!(w.delegate_spent(c), 0);
        w.add_spent(c, 70);
        assert_eq!(w.delegate_spent(c), 70);
        assert_eq!(w.delegation.book.spent_p, 220);
    }

    fn propose_intent(w: &World, partner_seats: u32) -> Intent {
        let s = crate::shared_report::brookside_school(w);
        Intent {
            act: Act::Propose {
                school: s,
                seats: 30,
                partner: Some(VillageId(1)),
                partner_seats,
            },
            cost_p: 1_000,
            what: format!("propose 30 places ({partner_seats} for Netherby)"),
            why: "test".into(),
            barred: None,
        }
    }

    /// Review: a request is the same request when the waiting numbers
    /// change: updated while it waits, not asked again once declined.
    #[test]
    fn a_request_is_the_same_request_when_the_numbers_change() {
        let mut w = crate::delegation_report::school_world();
        w.cmd_set_delegate(VillageId(0), true, None)
            .expect("delegate");
        let c = Account::Parish;
        w.delegate_ask(c, &propose_intent(&w, 6), "over".into());
        w.delegate_ask(c, &propose_intent(&w, 7), "over".into());
        assert_eq!(w.delegation.requests.len(), 1);
        assert!(matches!(
            w.delegation.requests[0].act,
            Act::Propose {
                partner_seats: 7,
                ..
            }
        ));
        w.cmd_decide_delegate_request(0, false).expect("decline");
        w.delegate_ask(c, &propose_intent(&w, 8), "over".into());
        assert_eq!(w.delegation.requests.len(), 1, "not asked again");
    }

    /// Review: a refusal is said once a villager year even when its
    /// amounts change.
    #[test]
    fn a_refusal_is_said_once_even_when_its_amounts_change() {
        let mut w = crate::delegation_report::school_world();
        let c = Account::Parish;
        let i = propose_intent(&w, 6);
        w.delegate_refuse(c, &i, "it has only £10");
        w.delegate_refuse(c, &i, "it has only £9");
        assert_eq!(w.delegation.book.refused, 1);
    }
}
