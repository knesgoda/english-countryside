//! Who owns the homes (GP-044 "Housing policies", part 1; G1 decision 5,
//! the regional economy's part 2; SYS-08, SYS-09, SYS-16).
//!
//! With tenure on (`SetTenure`, journal tag "tenure"; off in every world
//! made before this section, on in a new game) every home has an owner:
//! - **council homes**, let by the council of their village at social rent
//!   (the rent every home paid before this section). Switching tenure on
//!   makes every home that already stands a council home, so a village
//!   carries on as it was. A council can buy empty homes for social rent
//!   (`BuyCouncilHomes`): in Management it pays the market price, with a
//!   Homes England grant toward each when grants are on.
//! - **homes on the market**: every home built after that, by builders.
//!   An empty one is for sale or to let. A household that can buy it buys
//!   it, with a mortgage or outright; one that cannot buy but can pass a
//!   landlord's checks rents it from a landlord in the towns.
//!
//! Households respond to price and eligibility. A household moving in, or
//! a villager setting up home, takes a market home only if they can buy or
//! rent it, and a council home only if they cannot afford the market (they
//! are in housing need). When a household drawn to move in does not fit,
//! another is drawn, up to eight; if none fits the home stays empty and the
//! village panel says who was priced out of what.
//!
//! **Prices and rents** (sources in `docs/sections/gp044_tenure.md`):
//! - to buy (UK House Price Index, England, August 2026): a cottage is
//!   priced as a detached house, £472,671; a terrace house £247,371; a flat
//!   £218,563. Prices stay at 2026 values (the books are in 2026 money).
//! - to rent (ONS Price Index of Private Rents, October 2026): a terrace
//!   house at England's average, £1,472 a month; a cottage at the UK
//!   detached average and a flat at the UK flats average, each raised by
//!   England's lead over the UK (£1,472 against £1,411): £1,672.30 and
//!   £1,436.53.
//! - council rent: as before (`content::rent_p`, a game figure below the
//!   2026 council average of £107.11 a week). A council home is let to a
//!   household in housing need: one that can neither buy nor rent on the
//!   market and has less than £16,000 in savings and equity (the Universal
//!   Credit capital limit, used by many allocation schemes).
//!
//! **Buying.** Stamp duty at the rates from 1 April 2025 (first-time
//! buyers' relief to £300,000 on homes up to £500,000). A buyer keeps
//! £2,000 back for the move and the first weeks and puts in the rest of
//! their savings and any equity from a home sold elsewhere. Whatever is
//! still needed is borrowed if they have work, it is no more than 4.5 times
//! their household's yearly income (the Bank of England's limit for most
//! lending) and their own money pays at least 10% of the price. The
//! mortgage runs 25 villager years at 4.70% (the Bank of England's
//! effective rate on new secured lending, October 2026): the weekly payment
//! is a 52nd of a real year's, and each villager year takes a year off the
//! loan (the time compression of Section 28's repairs).
//! **Renting** needs a household income of at least 30 times the monthly
//! rent (the usual referencing rule).
//! **Selling.** When the last of an owning household leaves, dies or moves
//! in with someone else, the home is sold at its price: the household (or
//! its estate) gets the price less what is still owed on the mortgage.
//!
//! **Who moves in** (English Housing Survey 2024-25, age cohorts; UK
//! Finance, England, 2026 Q3): of households whose oldest adult is 16 to
//! 34, 42% own a home they sell to move; 35 to 64, 64%; 65 and over, 79%.
//! Working-age owners bring the average home mover's deposit, £154,818
//! (loans of £305,949 at 66.4% of value); retired ones, who mostly own
//! outright, the average English home, £293,525.
//!
//! **Pay in the towns.** Under tenure the towns pay what jobs pay: each
//! villager who works there falls in a tenth of the pay spread for good,
//! from a lognormal fitted to ASHE 2026 (full-time median £20.81 an hour
//! excluding overtime; 28.0% of full-time jobs paid £28.50 or more, 1.5
//! times the all-jobs median), at least the National Living Wage. The job
//! titles only illustrate each tenth.
//!
//! **Limits.** No repossessions or evictions (missed payments are owed and
//! taken from the sale); state support meets housing costs in full; owners
//! and landlords' repairs are paid outside the village; no selling costs,
//! shared ownership, Right to Buy, housing associations or homelessness
//! duty yet (GP-044 part 2); prices do not move.

use crate::model::*;
use crate::works::WorksMode;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, SimRng, Tick};

/// To buy (pence): UK HPI, England, August 2026.
pub const DETACHED_P: i64 = 47_267_100;
pub const TERRACED_P: i64 = 24_737_100;
pub const FLAT_P: i64 = 21_856_300;
pub const ENGLAND_AVERAGE_P: i64 = 29_352_500;
/// To rent (pence a month): ONS PIPR, October 2026 (see the module notes).
pub const RENT_DETACHED_PM: i64 = 167_230;
pub const RENT_TERRACED_PM: i64 = 147_200;
pub const RENT_FLAT_PM: i64 = 143_653;
/// Mortgages: rate in hundredths of a percent, term in villager years.
pub const MORTGAGE_RATE_BP: i64 = 470;
pub const MORTGAGE_YEARS: i64 = 25;
/// Most a household may borrow, in tenths of its yearly income.
pub const MAX_LTI_TENTHS: i64 = 45;
/// The least a buyer's own money must pay of the price (percent).
pub const MIN_DEPOSIT_PCT: i64 = 10;
/// A tenant's yearly income must be this many times the monthly rent.
pub const RENT_INCOME_MULTIPLE: i64 = 30;
/// What a buyer keeps back for the move and the first weeks.
pub const KEEP_P: i64 = 200_000;
/// The average home mover's deposit (UK Finance, England, 2026 Q3).
pub const MOVER_EQUITY_P: i64 = 15_481_800;
/// Households owning a home they sell to move, by the oldest adult's age.
pub const OWNERS_16_34_PCT: u64 = 42;
pub const OWNERS_35_64_PCT: u64 = 64;
pub const OWNERS_65_PCT: u64 = 79;
/// Homes England's grant for a home let at social rent: the Social and
/// Affordable Homes Programme's £39bn over about 300,000 homes.
pub const SOCIAL_RENT_GRANT_P: i64 = 13_000_000;
/// A council home is for a household in housing need: one that cannot buy
/// or rent on the market and has less than this in savings and equity (the
/// Universal Credit capital limit, which many English allocation schemes
/// use to judge whether a household can meet its own housing need).
pub const COUNCIL_ASSETS_P: i64 = 1_600_000;
/// Households drawn for a home before it is left empty for now.
pub const TRIES: u32 = 8;

/// Work in the towns under tenure, by tenth of pay: (title, start hour,
/// end hour, days, pence an hour).
pub const TOWNS_TRADES: [(&str, u64, u64, u32, i64); 10] = [
    ("Shop worker", 10, 18, 0b011_1110, 1_271),
    ("Care assistant", 8, 16, 0b011_1110, 1_271),
    ("Delivery driver", 7, 15, 0b001_1111, 1_446),
    ("Administrator", 9, 17, 0b001_1111, 1_690),
    ("Electrician", 8, 16, 0b001_1111, 1_945),
    ("Nurse", 7, 15, 0b001_1111, 2_227),
    ("Engineer", 9, 17, 0b001_1111, 2_562),
    ("Accountant", 9, 17, 0b001_1111, 2_994),
    ("Software developer", 9, 17, 0b001_1111, 3_640),
    ("Senior manager", 9, 17, 0b001_1111, 5_055),
];

/// The pay of a towns trade, if `title` is one.
pub fn trade_rate_p(title: &str) -> Option<i64> {
    TOWNS_TRADES.iter().find(|t| t.0 == title).map(|t| t.4)
}

/// A full week's pay in a towns trade.
pub fn trade_week_p(tenth: u8) -> i64 {
    let (_, s, e, days, rate) = TOWNS_TRADES[tenth as usize % 10];
    (e - s) as i64 * days.count_ones() as i64 * rate
}

/// A home's kind, for its price and rent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeType {
    Detached,
    Terraced,
    Flat,
}

impl HomeType {
    pub fn label(self) -> &'static str {
        match self {
            HomeType::Detached => "detached",
            HomeType::Terraced => "terrace house",
            HomeType::Flat => "flat",
        }
    }
    pub fn price_p(self) -> i64 {
        match self {
            HomeType::Detached => DETACHED_P,
            HomeType::Terraced => TERRACED_P,
            HomeType::Flat => FLAT_P,
        }
    }
    pub fn rent_pm(self) -> i64 {
        match self {
            HomeType::Detached => RENT_DETACHED_PM,
            HomeType::Terraced => RENT_TERRACED_PM,
            HomeType::Flat => RENT_FLAT_PM,
        }
    }
}

/// Stamp duty land tax on a home (rates from 1 April 2025).
pub fn sdlt_p(price: i64, first_time: bool) -> i64 {
    let bands: &[(i64, i64)] = if first_time && price <= 50_000_000 {
        &[(30_000_000, 0), (50_000_000, 5)]
    } else {
        &[
            (12_500_000, 0),
            (25_000_000, 2),
            (92_500_000, 5),
            (150_000_000, 10),
            (i64::MAX, 12),
        ]
    };
    let mut tax = 0;
    let mut lo = 0;
    for (hi, pct) in bands {
        if price > lo {
            tax += (price.min(*hi) - lo) * pct / 100;
        }
        lo = *hi;
    }
    tax
}

const FP: i128 = 1_000_000_000_000;

/// (1 + rate)^years in fixed point.
fn growth(years: i64) -> i128 {
    let f = FP + MORTGAGE_RATE_BP as i128 * FP / 10_000;
    let mut x = FP;
    for _ in 0..years {
        x = x * f / FP;
    }
    x
}

/// A year's repayments on `loan` over the full term.
pub fn annual_payment_p(loan: i64) -> i64 {
    if loan <= 0 {
        return 0;
    }
    let f = growth(MORTGAGE_YEARS);
    let a = loan as i128 * MORTGAGE_RATE_BP as i128 * f / (10_000 * (f - FP));
    a as i64
}

/// What is still owed on `loan` after `years` of repayments.
pub fn balance_p(loan: i64, years: i64) -> i64 {
    if loan <= 0 || years >= MORTGAGE_YEARS {
        return 0;
    }
    // An annuity's balance: loan x (F(n) - F(k)) / (F(n) - 1).
    let fall = growth(MORTGAGE_YEARS);
    let fk = growth(years.max(0));
    let b = loan as i128 * (fall - fk) / (fall - FP);
    (b as i64).max(0)
}

/// Owned by the household living there, or let to it by a landlord.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hold {
    #[default]
    Owned,
    Let,
}
persist_unit_enum!(Hold { Owned = 0, Let = 1 });

/// A market home lived in: who holds it, and on what terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holding {
    pub home: PlaceId,
    pub household: HouseholdId,
    pub kind: Hold,
    /// What it was bought for (owned).
    pub price_p: i64,
    /// Borrowed to buy it (owned).
    pub loan_p: i64,
    /// The weekly mortgage payment, or the weekly rent.
    pub pay_p: i64,
    pub since: Tick,
    /// Payments missed, to be made up.
    pub owed_p: i64,
}
persist_struct!(Holding {
    home,
    household,
    kind,
    price_p,
    loan_p,
    pay_p,
    since,
    owed_p
});

/// How a household took a home, and what it had (the latest `TAKEN`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub at: Tick,
    pub home: PlaceId,
    pub household: HouseholdId,
    /// 0 council, 1 bought, 2 rented.
    pub how: u8,
    /// Household income a week, and of it from work.
    pub income_p: i64,
    pub work_p: i64,
    pub cash_p: i64,
    pub equity_p: i64,
    pub price_p: i64,
    pub sdlt_p: i64,
    pub loan_p: i64,
    /// Rent a week (rented).
    pub rent_p: i64,
}
persist_struct!(Taken {
    at,
    home,
    household,
    how,
    income_p,
    work_p,
    cash_p,
    equity_p,
    price_p,
    sdlt_p,
    loan_p,
    rent_p
});

const TAKEN: usize = 64;

/// Counts and money since tenure was switched on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TenureBook {
    pub bought: u32,
    pub outright: u32,
    pub let_privately: u32,
    pub council_lets: u32,
    pub sold: u32,
    pub tenancies_ended: u32,
    pub priced_out: u32,
    pub redraws: u32,
    pub council_bought: u32,
    pub mortgage_p: i64,
    pub private_rent_p: i64,
    pub sdlt_p: i64,
    pub equity_in_p: i64,
    pub sale_p: i64,
    pub short_p: i64,
}
persist_struct!(TenureBook {
    bought,
    outright,
    let_privately,
    council_lets,
    sold,
    tenancies_ended,
    priced_out,
    redraws,
    council_bought,
    mortgage_p,
    private_rent_p,
    sdlt_p,
    equity_in_p,
    sale_p,
    short_p
});

/// Who owns the homes. Off, with nothing recorded (no `tenure` chunk), in
/// every world made before this section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tenure {
    pub on: bool,
    /// Council homes, in ID order.
    pub council: Vec<PlaceId>,
    /// Market homes lived in, in home order.
    pub holdings: Vec<Holding>,
    /// The tenth of the towns' pay each villager falls in, in ID order.
    pub pay: Vec<(ResidentId, u8)>,
    /// Households drawn again for a home (a key for each new draw).
    pub tries: u64,
    pub book: TenureBook,
    /// The latest moves, newest last (at most `LOG`).
    pub log: Vec<(Tick, String)>,
    /// Who was last priced out of what.
    pub note: Option<String>,
    /// How the latest households took their homes.
    pub taken: Vec<Taken>,
    /// Homes nobody drawn could take, in home order, and when they are
    /// offered again.
    pub unsold: Vec<(PlaceId, Tick)>,
}
persist_struct!(Tenure {
    on,
    council,
    holdings,
    pay,
    tries,
    book,
    log,
    note,
    taken,
    unsold
});

const LOG: usize = 12;

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.tenure);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Tenure, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.tenure != Tenure::default()
}

/// What a household moving can put toward a home.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Means {
    /// Household income a week: pay before tax and pensions.
    pub income_p: i64,
    /// Of that, from work.
    pub work_p: i64,
    pub cash_p: i64,
    /// From a home sold elsewhere.
    pub equity_p: i64,
}

/// How a household can take a home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// A council home, for a household that cannot afford the market.
    Council,
    /// Bought: stamp duty, the loan, and the equity and savings put in.
    Buy {
        price: i64,
        sdlt: i64,
        loan: i64,
        equity: i64,
        cash: i64,
    },
    /// Rented from a landlord, a week.
    Rent { rent: i64 },
}

/// In housing need: the market has nothing for them, and they have little
/// put by.
pub fn in_need(market: Option<Offer>, m: &Means) -> bool {
    market.is_none() && m.cash_p + m.equity_p < COUNCIL_ASSETS_P
}

/// How a household can take a market home at `price` and `rent_pm`.
pub fn market_offer(price: i64, rent_pm: i64, m: &Means) -> Option<Offer> {
    let first_time = m.equity_p == 0;
    let sdlt = sdlt_p(price, first_time);
    let need = price + sdlt;
    let spare = (m.cash_p - KEEP_P).max(0);
    if m.equity_p >= need {
        return Some(Offer::Buy {
            price,
            sdlt,
            loan: 0,
            equity: m.equity_p,
            cash: 0,
        });
    }
    let have = m.equity_p + spare;
    if have >= need {
        return Some(Offer::Buy {
            price,
            sdlt,
            loan: 0,
            equity: m.equity_p,
            cash: need - m.equity_p,
        });
    }
    let loan = need - have;
    if m.work_p > 0
        && loan * 10 <= m.income_p * 52 * MAX_LTI_TENTHS
        && (have - sdlt) * 100 >= price * MIN_DEPOSIT_PCT
    {
        return Some(Offer::Buy {
            price,
            sdlt,
            loan,
            equity: m.equity_p,
            cash: spare,
        });
    }
    if m.income_p * 52 >= RENT_INCOME_MULTIPLE * rent_pm {
        return Some(Offer::Rent {
            rent: rent_pm * 12 / 52,
        });
    }
    None
}

impl World {
    /// `SetTenure`.
    pub(crate) fn cmd_set_tenure(&mut self, on: bool) -> Result<String, String> {
        if self.tenure.on == on {
            return Ok(if on {
                "homes already have owners".into()
            } else {
                "homes have no owners".into()
            });
        }
        if on {
            if !self.regional.on {
                return Err("homes need owners only once households bring their own savings and work (the regional economy is off)".into());
            }
            let mut council: Vec<PlaceId> = self
                .places
                .iter()
                .filter(|p| self.is_dwelling(p.id))
                .map(|p| p.id)
                .filter(|p| self.holding_at(*p).is_none())
                .collect();
            council.sort();
            council.dedup();
            let n = council.len();
            self.tenure.council = council;
            self.tenure.on = true;
            Ok(format!(
                "homes have owners: the {n} standing now are council homes; homes built from now are sold or let by their builders"
            ))
        } else {
            if !self.tenure.holdings.is_empty() {
                return Err(format!(
                    "{} homes are owned or let privately: their owners cannot be undone",
                    self.tenure.holdings.len()
                ));
            }
            self.tenure.on = false;
            Ok("homes have no owners: every home is let by its council again".into())
        }
    }

    pub fn is_dwelling(&self, p: PlaceId) -> bool {
        let pl = self.place(p);
        pl.kind == PlaceKind::Home && self.units[pl.unit.index()].usage == UnitUse::Dwelling
    }

    /// The holding of the market home `home`, if lived in.
    pub fn holding_at(&self, home: PlaceId) -> Option<&Holding> {
        let i = self
            .tenure
            .holdings
            .binary_search_by_key(&home, |h| h.home)
            .ok()?;
        Some(&self.tenure.holdings[i])
    }

    /// The holding of household `h`'s home, if it holds one.
    pub fn holding_of(&self, h: HouseholdId) -> Option<&Holding> {
        let home = self.households.get(h.index())?.home;
        self.holding_at(home).filter(|x| x.household == h)
    }

    pub fn is_council_home(&self, home: PlaceId) -> bool {
        self.tenure.council.binary_search(&home).is_ok()
    }

    /// What kind of home `home` is, for its price and rent.
    pub fn home_type(&self, home: PlaceId) -> HomeType {
        let b = self.place(home).building;
        match self.building_defs.get(b.index()).map(String::as_str) {
            Some("ec.cottage") => HomeType::Detached,
            Some("ec.terrace_pair") => HomeType::Terraced,
            Some(d) if self.packs.def(d).is_some() => {
                // A pack's home: by how its homes stand. One home on the
                // ground is a house; several side by side are terraced;
                // any above the ground are flats.
                let homes: Vec<u32> = self.packs.def(d).map_or(vec![], |p| {
                    p.def
                        .units
                        .iter()
                        .filter(|u| u.usage == UnitUse::Dwelling)
                        .map(|u| u.floor)
                        .collect()
                });
                if homes.iter().any(|f| *f > 0) {
                    HomeType::Flat
                } else if homes.len() > 1 {
                    HomeType::Terraced
                } else {
                    HomeType::Detached
                }
            }
            Some(_) => HomeType::Flat,
            None => match self.dwelling_capacity(home) {
                5.. => HomeType::Detached,
                4 => HomeType::Terraced,
                _ => HomeType::Flat,
            },
        }
    }

    /// How a household with `m` can take `home` now.
    pub fn tenure_offer(&self, home: PlaceId, m: &Means) -> Option<Offer> {
        let t = self.home_type(home);
        let market = market_offer(t.price_p(), t.rent_pm(), m);
        if self.is_council_home(home) {
            return in_need(market, m).then_some(Offer::Council);
        }
        market
    }

    /// The tenth of the towns' pay `rid` falls in, drawn the first time.
    pub(crate) fn pay_tenth(&mut self, rid: ResidentId) -> u8 {
        match self.tenure.pay.binary_search_by_key(&rid, |p| p.0) {
            Ok(i) => self.tenure.pay[i].1,
            Err(i) => {
                let mut rng = SimRng::stream(self.seed, "towns_pay", rid.0 as u64);
                let t = rng.below(10) as u8;
                self.tenure.pay.insert(i, (rid, t));
                t
            }
        }
    }

    pub(crate) fn set_pay_tenth(&mut self, rid: ResidentId, t: u8) {
        match self.tenure.pay.binary_search_by_key(&rid, |p| p.0) {
            Ok(i) => self.tenure.pay[i].1 = t,
            Err(i) => self.tenure.pay.insert(i, (rid, t)),
        }
    }

    /// The towns trade `rid` takes up under tenure.
    pub(crate) fn towns_trade(&mut self, rid: ResidentId) -> (&'static str, u64, u64, u32) {
        let t = self.pay_tenth(rid) as usize;
        let (title, s, e, days, _) = TOWNS_TRADES[t];
        (title, s, e, days)
    }

    /// The weekly income of a group of villagers: pay and pensions.
    pub(crate) fn means_of(&self, people: &[ResidentId], cash_p: i64) -> Means {
        let mut m = Means {
            cash_p,
            ..Default::default()
        };
        for r in people {
            let res = self.resident(*r);
            if is_retired(res.age) {
                m.income_p += crate::economy::PENSION_P;
            }
            if let Some(j) = res.job {
                if !self.is_proprietor_job(j) {
                    let w = self.weekly_wage_p(j);
                    m.income_p += w;
                    m.work_p += w;
                }
            }
        }
        m
    }

    /// The savings that go with `unit` if it leaves its household.
    pub(crate) fn unit_cash(&self, unit: &[ResidentId]) -> i64 {
        let h = self.resident(unit[0]).household;
        let hh = &self.households[h.index()];
        let size = hh.members.len().max(1) as i64;
        let n = (unit.len() as i64).min(size);
        hh.cash_p * n / size
    }

    /// What household `h` would have from selling the home it owns: its
    /// price less what is still owed on it (nothing if it owns none).
    pub fn sale_value_p(&self, h: HouseholdId) -> i64 {
        match self.holding_of(h) {
            Some(x) if x.kind == Hold::Owned => (self.home_type(x.home).price_p()
                - self.mortgage_left_p(x)
                - x.owed_p
                - self.smi_owed(x.home))
            .max(0),
            _ => 0,
        }
    }

    /// What `unit` brings from a home sold when it moves: if it is the
    /// whole of a household that owns its home, the home is sold as they
    /// go (`wind_up_into`), and the sale goes toward the next one.
    pub(crate) fn released_p(&self, unit: &[ResidentId]) -> i64 {
        let h = self.resident(unit[0]).household;
        if self.households[h.index()].members.len() <= unit.len() {
            self.sale_value_p(h)
        } else {
            0
        }
    }

    /// Household `h` takes `home` on `offer` (it lives there now), with
    /// means `m`. `outside`: it has come from beyond the village, so the
    /// money from a home it sold there (`m.equity_p`) arrives with it,
    /// whether it buys or rents here. A household moving within the
    /// village has already had the sale of its old home.
    pub(crate) fn tenure_take(
        &mut self,
        h: HouseholdId,
        home: PlaceId,
        offer: Offer,
        m: Means,
        outside: bool,
    ) {
        let mut t = Taken {
            at: self.tick,
            home,
            household: h,
            how: 0,
            income_p: m.income_p,
            work_p: m.work_p,
            cash_p: m.cash_p,
            equity_p: m.equity_p,
            price_p: 0,
            sdlt_p: 0,
            loan_p: 0,
            rent_p: 0,
        };
        match offer {
            Offer::Council => {}
            Offer::Buy {
                price, sdlt, loan, ..
            } => {
                t.how = 1;
                t.price_p = price;
                t.sdlt_p = sdlt;
                t.loan_p = loan;
            }
            Offer::Rent { rent } => {
                t.how = 2;
                t.rent_p = rent;
            }
        }
        self.tenure.taken.push(t);
        if self.tenure.taken.len() > TAKEN {
            self.tenure.taken.remove(0);
        }
        let hh = Account::Household(h);
        if outside && m.equity_p > 0 {
            let got = self.move_money(
                Account::External,
                hh,
                m.equity_p,
                "proceeds of their home sold elsewhere",
                None,
            );
            self.tenure.book.equity_in_p += got;
        }
        let name = self.place(home).name.clone();
        let family = self.households[h.index()].name.clone();
        let now = self.tick;
        let (line, holding) = match offer {
            Offer::Council => {
                self.tenure.book.council_lets += 1;
                // Let on the council's rent rule (Section 48).
                self.housing_council_let(home);
                (
                    format!(
                        "{family} took a council home, {name}, at {} a week",
                        self.money_of_day(self.council_rent_p(home))
                    ),
                    None,
                )
            }
            Offer::Rent { rent } => {
                self.tenure.book.let_privately += 1;
                (
                    format!(
                        "{family} rented {name} from a landlord at {} a week",
                        self.money_of_day(rent)
                    ),
                    Some(Holding {
                        home,
                        household: h,
                        kind: Hold::Let,
                        price_p: 0,
                        loan_p: 0,
                        pay_p: rent,
                        since: now,
                        owed_p: 0,
                    }),
                )
            }
            Offer::Buy {
                price, sdlt, loan, ..
            } => {
                if loan > 0 {
                    self.move_money(Account::External, hh, loan, "mortgage advance", None);
                }
                self.move_money(
                    hh,
                    Account::External,
                    price,
                    &format!("bought {name}"),
                    None,
                );
                if sdlt > 0 {
                    let t =
                        self.move_money(hh, Account::External, sdlt, "stamp duty land tax", None);
                    self.tenure.book.sdlt_p += t;
                }
                self.tenure.book.bought += 1;
                self.tenure.book.outright += u32::from(loan == 0);
                let pay = (annual_payment_p(loan) + 26) / 52;
                let how = if loan == 0 {
                    "outright".to_string()
                } else {
                    format!(
                        "with a mortgage of {} ({} a week)",
                        self.pounds_of_day(loan),
                        self.money_of_day(pay)
                    )
                };
                (
                    format!(
                        "{family} bought {name} for {} {how}",
                        self.pounds_of_day(price)
                    ),
                    Some(Holding {
                        home,
                        household: h,
                        kind: Hold::Owned,
                        price_p: price,
                        loan_p: loan,
                        pay_p: pay,
                        since: now,
                        owed_p: 0,
                    }),
                )
            }
        };
        if let Some(x) = holding {
            match self.tenure.holdings.binary_search_by_key(&home, |y| y.home) {
                Ok(i) => self.tenure.holdings[i] = x,
                Err(i) => self.tenure.holdings.insert(i, x),
            }
        }
        self.tenure_log(line);
    }

    fn tenure_log(&mut self, line: String) {
        self.log(line.clone());
        self.tenure.log.push((self.tick, line));
        if self.tenure.log.len() > LOG {
            self.tenure.log.remove(0);
        }
    }

    /// Household `h` leaves the home it holds for good (the last of it
    /// left, died or moved in with others): an owned home is sold and the
    /// household gets the price less what it still owes; a tenancy ends.
    pub(crate) fn tenure_release(&mut self, h: HouseholdId) {
        if !self.tenure.on {
            return;
        }
        let home = self.households[h.index()].home;
        let Ok(i) = self.tenure.holdings.binary_search_by_key(&home, |x| x.home) else {
            return;
        };
        if self.tenure.holdings[i].household != h {
            return;
        }
        let x = self.tenure.holdings.remove(i);
        let name = self.place(home).name.clone();
        let family = self.households[h.index()].name.clone();
        match x.kind {
            Hold::Owned => {
                let price = self.home_type(home).price_p();
                // With any Support for Mortgage Interest loan (Section 48).
                let smi = self.smi_owed(home);
                let owed = self.mortgage_left_p(&x) + x.owed_p;
                let net = (price - owed - smi).max(0);
                self.smi_repaid(home, price - owed);
                let got = self.move_money(
                    Account::External,
                    Account::Household(h),
                    net,
                    &format!("sale of {name}"),
                    None,
                );
                self.tenure.book.sold += 1;
                self.tenure.book.sale_p += got;
                self.tenure_log(format!(
                    "{name} sold for {}: {family} got {} after the mortgage",
                    self.pounds_of_day(price),
                    self.pounds_of_day(got)
                ));
            }
            Hold::Let => {
                self.tenure.book.tenancies_ended += 1;
                self.tenure.book.short_p += x.owed_p;
                self.tenure_log(format!("{family}'s tenancy of {name} ended"));
            }
        }
    }

    /// Whole villager years since a holding began.
    fn years_held(&self, x: &Holding) -> i64 {
        (self.tick.saturating_sub(x.since) / crate::condition::YEAR as Tick) as i64
    }

    /// What is still owed on an owned home's mortgage.
    pub fn mortgage_left_p(&self, x: &Holding) -> i64 {
        balance_p(x.loan_p, self.years_held(x))
    }

    /// A household's housing payment this week, to whom and why: council
    /// rent, a landlord's rent, or a mortgage payment.
    pub(crate) fn housing_due(&self, h: HouseholdId) -> (i64, Account, &'static str) {
        let home = self.households[h.index()].home;
        if self.tenure.on {
            if let Some(x) = self.holding_of(h) {
                return match x.kind {
                    Hold::Let => (x.pay_p, Account::External, "rent to the landlord"),
                    Hold::Owned if self.years_held(x) >= MORTGAGE_YEARS || x.loan_p == 0 => {
                        (0, Account::External, "mortgage")
                    }
                    // Less any Support for Mortgage Interest paid to the
                    // lender this week (Section 48).
                    Hold::Owned => (
                        (x.pay_p - self.smi_week(h)).max(0),
                        Account::External,
                        "mortgage",
                    ),
                };
            }
            // Temporary accommodation (Section 48): the council's charge.
            if let Some((charge, council)) = self.ta_charge(h) {
                return (charge, council, "temporary accommodation charge");
            }
        }
        (
            self.council_rent_p(home),
            self.council_of_place(home),
            "rent",
        )
    }

    /// Payday: a market home's payment was made (`paid` of `due`), and
    /// anything owed from earlier weeks is made up from `spare`. Returns
    /// what was made up.
    pub(crate) fn tenure_paid(&mut self, h: HouseholdId, due: i64, paid: i64, spare: i64) -> i64 {
        let home = self.households[h.index()].home;
        let Ok(i) = self.tenure.holdings.binary_search_by_key(&home, |x| x.home) else {
            return 0;
        };
        match self.tenure.holdings[i].kind {
            Hold::Owned => self.tenure.book.mortgage_p += paid,
            Hold::Let => self.tenure.book.private_rent_p += paid,
        }
        let owed = self.tenure.holdings[i].owed_p;
        let back = owed.min(spare).max(0);
        let back = if back > 0 {
            self.move_money(
                Account::Household(h),
                Account::External,
                back,
                "housing arrears",
                None,
            )
        } else {
            0
        };
        self.tenure.holdings[i].owed_p += due - paid - back;
        back
    }

    /// `BuyCouncilHomes`: the council buys the empty market homes in a
    /// building to let at social rent (the works settle pays).
    pub(crate) fn cmd_buy_council_homes(&mut self, b: BuildingId) -> Result<String, String> {
        if !self.tenure.on {
            return Err("homes have no owners yet (tenure is off)".into());
        }
        let homes = self.council_can_buy(b)?;
        for h in &homes {
            if let Err(i) = self.tenure.council.binary_search(h) {
                self.tenure.council.insert(i, *h);
            }
        }
        self.tenure.book.council_bought += homes.len() as u32;
        let name = self.buildings[b.index()].name.clone();
        let council = self.council_of_building(b);
        Ok(format!(
            "{} bought {} home{} at {name} to let at social rent",
            self.council_label(council),
            homes.len(),
            if homes.len() == 1 { "" } else { "s" }
        ))
    }

    /// The empty market homes in building `b` a council could buy.
    pub(crate) fn council_can_buy(&self, b: BuildingId) -> Result<Vec<PlaceId>, String> {
        let bld = self.buildings.get(b.index()).ok_or("no such building")?;
        let mut taken = vec![false; self.places.len()];
        for h in &self.households {
            if !h.members.is_empty() {
                taken[h.home.index()] = true;
            }
        }
        let all: Vec<PlaceId> = self
            .places
            .iter()
            .filter(|p| p.building == bld.id && self.is_dwelling(p.id))
            .map(|p| p.id)
            .collect();
        if all.is_empty() {
            return Err(format!("{} has no homes", bld.name));
        }
        let homes: Vec<PlaceId> = all
            .iter()
            .copied()
            .filter(|p| !self.is_council_home(*p) && !taken[p.index()])
            .collect();
        if homes.is_empty() {
            return Err(if all.iter().all(|p| self.is_council_home(*p)) {
                format!("{} is council homes already", bld.name)
            } else {
                format!(
                    "{} has no empty homes for sale: its homes are lived in",
                    bld.name
                )
            });
        }
        Ok(homes)
    }

    /// The market price of the homes a council would buy in `b`.
    pub(crate) fn council_homes_price(&self, b: BuildingId) -> Option<(usize, i64)> {
        if !self.tenure.on || self.works.mode == WorksMode::Off {
            return None;
        }
        let homes = self.council_can_buy(b).ok()?;
        let p = homes.iter().map(|h| self.home_type(*h).price_p()).sum();
        Some((homes.len(), p))
    }

    /// A household moving in was priced out of `home`.
    pub(crate) fn tenure_priced_out(&mut self, home: PlaceId) {
        self.tenure.book.priced_out += 1;
        // On the market a while before it is offered again.
        let again = self.tick + crate::regional::REGIONAL_VOID;
        match self.tenure.unsold.binary_search_by_key(&home, |u| u.0) {
            Ok(i) => self.tenure.unsold[i].1 = again,
            Err(i) => self.tenure.unsold.insert(i, (home, again)),
        }
        let t = self.home_type(home);
        let name = self.place(home).name.clone();
        let note = if self.is_council_home(home) {
            format!(
                "Nobody drawn to move in to {name} was in housing need: a council home goes to those who cannot buy or rent on the market"
            )
        } else {
            format!(
                "Priced out: nobody drawn to move in could buy {name} ({}, {}) or rent it ({} a month)",
                t.label(),
                self.pounds_of_day(t.price_p()),
                self.pounds_of_day(t.rent_pm())
            )
        };
        self.tenure.note = Some(note.clone());
        self.settlement.last_block = Some(note);
    }

    /// Of the empty homes `open`, those on the market now: a home nobody
    /// could take waits before it is offered again. Also how many wait.
    pub(crate) fn tenure_open(&mut self, open: Vec<PlaceId>) -> (Vec<PlaceId>, usize) {
        let now = self.tick;
        self.tenure.unsold.retain(|u| u.1 > now);
        let mut waiting = 0;
        let open = open
            .into_iter()
            .filter(|h| {
                let w = self.tenure.unsold.binary_search_by_key(h, |u| u.0).is_ok();
                waiting += usize::from(w);
                !w
            })
            .collect();
        (open, waiting)
    }

    /// A household's home and what it pays, for its panel.
    pub fn tenure_line(&self, h: HouseholdId) -> Option<String> {
        if !self.tenure.on {
            return None;
        }
        let hh = self.households.get(h.index())?;
        let home = hh.home;
        if hh.members.is_empty() || !self.is_dwelling(home) {
            return None;
        }
        let name = self.place(home).name.clone();
        Some(match self.holding_of(h) {
            Some(x) if x.kind == Hold::Let => format!(
                "Rents {name} from a landlord: {} a week{}",
                self.money_of_day(x.pay_p),
                owed_note(self, x.owed_p)
            ),
            Some(x) if x.loan_p == 0 || self.mortgage_left_p(x) == 0 => {
                format!(
                    "Owns {name} outright (worth {})",
                    self.pounds_of_day(self.home_type(home).price_p())
                )
            }
            Some(x) => format!(
                "Owns {name} with a mortgage: {} a week, {} still owed of {}{}",
                self.money_of_day(x.pay_p),
                self.pounds_of_day(self.mortgage_left_p(x)),
                self.pounds_of_day(x.loan_p),
                owed_note(self, x.owed_p)
            ),
            None => match self.placement_of(h) {
                Some(p) => format!(
                    "In temporary accommodation at {name}: {} a week to {}",
                    self.money_of_day(p.charge_p),
                    self.council_label(p.council)
                ),
                None => format!(
                    "Council tenant at {name}: {} a week to {}",
                    self.money_of_day(self.council_rent_p(home)),
                    self.council_label(self.council_of_place(home))
                ),
            },
        })
    }

    /// Who owns the homes, for the village panel.
    pub fn tenure_lines(&self) -> Vec<String> {
        if !self.tenure.on {
            return vec![];
        }
        let mut lived = vec![false; self.places.len()];
        for h in &self.households {
            if !h.members.is_empty() {
                lived[h.home.index()] = true;
            }
        }
        let homes: Vec<PlaceId> = self
            .places
            .iter()
            .filter(|p| self.is_dwelling(p.id))
            .map(|p| p.id)
            .collect();
        let council = homes.iter().filter(|h| self.is_council_home(**h)).count();
        let council_empty = homes
            .iter()
            .filter(|h| self.is_council_home(**h) && !lived[h.index()])
            .count();
        let owned = self
            .tenure
            .holdings
            .iter()
            .filter(|x| x.kind == Hold::Owned)
            .count();
        let mortgaged = self
            .tenure
            .holdings
            .iter()
            .filter(|x| x.kind == Hold::Owned && self.mortgage_left_p(x) > 0)
            .count();
        let let_ = self.tenure.holdings.len() - owned;
        let market_empty = homes
            .iter()
            .filter(|h| !self.is_council_home(**h) && !lived[h.index()])
            .count();
        let mut out = vec![format!(
            "Homes: {owned} owned ({mortgaged} with a mortgage), {let_} let privately, {council} council homes ({council_empty} empty), {market_empty} for sale or to let"
        )];
        out.push(format!(
            "To buy: a cottage {}, a terrace house {}, a flat {}; to rent: {}, {}, {} a month; council rent from {} a week",
            self.pounds_of_day(DETACHED_P),
            self.pounds_of_day(TERRACED_P),
            self.pounds_of_day(FLAT_P),
            self.pounds_of_day(RENT_DETACHED_PM),
            self.pounds_of_day(RENT_TERRACED_PM),
            self.pounds_of_day(RENT_FLAT_PM),
            self.money_of_day(crate::content::rent_p(3))
        ));
        let b = &self.tenure.book;
        out.push(format!(
            "Since homes had owners: {} bought ({} outright), {} let privately, {} council lets, {} sold, {} priced out; mortgages paid {}, private rent {}, stamp duty {}",
            b.bought,
            b.outright,
            b.let_privately,
            b.council_lets,
            b.sold,
            b.priced_out,
            self.pounds_of_day(b.mortgage_p),
            self.pounds_of_day(b.private_rent_p),
            self.pounds_of_day(b.sdlt_p)
        ));
        if let Some(n) = &self.tenure.note {
            out.push(n.clone());
        }
        if let Some((_, l)) = self.tenure.log.last() {
            out.push(format!("Latest: {l}"));
        }
        out
    }

    /// Tenure's invariants: a holding is for a lived-in market home and its
    /// own household; every lived-in home has an owner.
    pub(crate) fn tenure_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if !self.tenure.on {
            return v;
        }
        let mut last: Option<PlaceId> = None;
        for x in &self.tenure.holdings {
            if last.is_some_and(|l| l >= x.home) {
                v.push(format!("tenure: holdings out of order at {}", x.home));
            }
            last = Some(x.home);
            if self.is_council_home(x.home) {
                v.push(format!("tenure: council home {} is also held", x.home));
            }
            let hh = self.households.get(x.household.index());
            if hh.is_none_or(|h| h.home != x.home || h.members.is_empty()) {
                v.push(format!(
                    "tenure: {} held by {} who does not live there",
                    x.home, x.household
                ));
            }
        }
        for h in &self.households {
            if h.members.is_empty() || !self.is_dwelling(h.home) {
                continue;
            }
            if !self.is_council_home(h.home)
                && self.holding_of(h.id).is_none()
                && self.placement_of(h.id).is_none()
            {
                v.push(format!(
                    "tenure: {} lives in market home {} with no owner or tenancy",
                    h.id, h.home
                ));
            }
        }
        v
    }
}

fn owed_note(w: &World, owed: i64) -> String {
    if owed > 0 {
        format!(" ({} behind)", w.money_of_day(owed))
    } else {
        String::new()
    }
}
