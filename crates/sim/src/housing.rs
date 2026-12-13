//! Housing support: benefits, arrears, possession and the homelessness duty
//! (GP-044 "Housing policies", part 2; SYS-08, SYS-09, SYS-16).
//!
//! With housing support on (`SetHousingSupport`, journal tag
//! "housingsupport"; needs tenure; on in a new game) and public works in
//! Management, the flat "state support" top-up of earlier sections gives
//! way to the benefits a household in England would claim, and a household
//! that cannot pay its rent or mortgage can lose its home, with the council
//! owing it the homelessness duties. In Creative (and in every world made
//! before this section) nothing changes: the PRD asks not to force legal
//! paperwork on creative play, so there state support still meets housing
//! costs in full.
//!
//! **Benefits** (DWP benefit and pension rates 2026 to 2027), worked out
//! each payday for every benefit unit in a household (a single adult or a
//! couple, with the children they bring up), monthly amounts as a 52nd of
//! twelve months a week:
//! - **Universal Credit** for working age: standard allowance £338.58 a
//!   month single under 25, £424.90 from 25, £528.34 a couple both under 25,
//!   £666.97 otherwise; £303.94 a month for each child (no two-child limit
//!   since April 2026); a housing element for the household's own unit;
//!   less 55% of earnings above the work allowance (£427 with a housing
//!   element, £710 without, only with children), all of any pension, and
//!   £4.35 a month for each £250 of savings over £6,000 (none above
//!   £16,000). The benefit cap outside London (£1,835 a month for couples
//!   and families, £1,229.42 for single people) applies unless the unit
//!   earns £881 a month.
//! - The **housing element**: a council home's rent, less 14% for one spare
//!   bedroom and 25% for two or more; a private let's rent up to the Local
//!   Housing Allowance for the bedrooms the household needs (single people
//!   under 35 with nobody else at home: the shared accommodation rate). The
//!   LHA is the median of England's 152 areas, 2026 to 2027 (rents and
//!   prices are England's averages too): £404.56 a month shared, £585 one
//!   bedroom, £725 two, £850 three, £1,200 four. Each other adult of 21 or
//!   over and under pension age in the home takes £96.55 a month off it.
//! - **Pension Credit** when every adult in the unit is of pension age:
//!   up to £238.00 a week single, £363.25 a couple, less income and £1 a
//!   week for each £500 of savings over £10,000; with **Housing Benefit**
//!   for the rent, less 65% of income above the same amount.
//! - **Support for Mortgage Interest**: a loan, after three monthly
//!   assessment periods on Universal Credit, earning or not (the rules
//!   since 3 April 2023; thirteen paydays here, like three months'
//!   arrears), and from the start on Pension Credit, of 3.66% a year on
//!   what is owed up to
//!   £200,000 (£100,000 on Pension Credit), paid to the lender and repaid
//!   when the home is sold.
//! - **Council tax reduction**: council tax schemes are local. Pensioners
//!   (the national scheme): the tax less 20% of income above the Pension
//!   Credit amount; working age on Universal Credit: 80% off (a design
//!   call: most schemes ask the poorest for something).
//!
//! **Time.** Money is counted in weeks, as before: a payday is a week's
//! rent, pay and benefits, so three months' arrears are thirteen missed
//! weeks. Limits in law run on the villager year: a real year is a
//! villager year (28 days), as the regional economy's 24-day gap between
//! tenants takes about 44 hours. So four weeks' notice is about two days.
//!
//! **Possession.**
//! - A private landlord serves notice on Ground 8 once three months' rent
//!   is owed (Renters' Rights Act 2025, in force 1 May 2026: four weeks'
//!   notice), goes to court when it runs out if as much is still owed, and
//!   the hearing comes eight weeks after the claim (CPR 55.5(3)). If three
//!   months are still owed then, possession is ordered and the bailiffs come
//!   25.9 weeks after the claim (MoJ, landlord claims, July to September
//!   2026, median).
//! - A lender claims once three months' payments are owed (a design call;
//!   lenders follow the pre-action protocol first). The hearing makes an
//!   outright order: repossession
//!   49.0 weeks after the claim (MoJ, outright orders, median), and not
//!   within a year of the first missed payment (the Mortgage Charter). The
//!   home is sold; the mortgage, arrears and any SMI loan come out of the
//!   price. A household that pays a payday in full before the repossession
//!   date gets the order suspended (courts look for about four weeks kept
//!   up, less than a payday in villager time); missing a payday after that
//!   brings the bailiffs eight weeks later (a design call).
//! - Paid up in full before the bailiffs come, the landlord or lender
//!   stops. Councils do not seek possession of their own homes for arrears
//!   (a design call: secure tenancies, and the courts suspend most social
//!   landlords' orders).
//!
//! **The homelessness duty** (Housing Act 1996 Part 7 as amended by the
//! Homelessness Reduction Act 2017). A household under notice or a claim is
//! threatened with homelessness, and its council owes it the prevention
//! duty. A council can run a **prevention service** (`SetPrevention`): a
//! housing options officer one day a week (NJC spinal point 25, £37,563 a
//! year) and a fund that clears arrears of up to £6,000 where the household
//! can keep up from now on (about eight of 2025-26's average Discretionary
//! Housing Payment, £760; a design call), or else helps it move to a home
//! it can take before the bailiffs come. On the day, the council looks for
//! a home the household can take (a council home if it is in housing need,
//! or a market home it can buy or rent). Failing that:
//! - a household in **priority need** (a child at home or a baby on the
//!   way) goes into **temporary accommodation**: the council takes an empty
//!   home in the village nightly, paying £415.60 a week (councils' £2.93bn
//!   on temporary accommodation in 2025-26 over the 135,580 households in
//!   it in March 2026), and charges the household the LHA rate, which
//!   Universal Credit meets. The next council home that fits is theirs;
//!   while any household waits in temporary accommodation, council homes
//!   that would fit it are kept for it. With no empty home at all, the
//!   household is placed **out of area**, in the towns: it leaves the
//!   village together, and the council pays for two years (a design call:
//!   families' commonest stay is two to five years, H-CLIC April to June
//!   2026; a private rented sector offer there ends the duty).
//! - anyone else **stays with family** in the village if they have any, or
//!   leaves the village.
//!
//! Arrears come from what a household could not pay, never from choosing
//! not to, so nobody is found intentionally homeless.
//!
//! **Rent rules** (`SetRentRule`): a council lets its homes at social rent
//! (the game's figure, as before) or at Affordable Rent, 80% of the market
//! rent for the home (the Affordable Rent model), on new lets only: a
//! tenancy keeps the rent it started on.
//!
//! **Limits.** Benefits are worked out on contracted pay, not the week's
//! wages; there is no five-week wait for a first payment, no sanctions,
//! disability or carer elements, child benefit, childcare or the higher
//! first-child rate; savings are counted for the household's own unit
//! only; the non-dependant deduction is not applied to Housing Benefit;
//! arrears owed to a landlord are written off when the tenancy ends;
//! households placed in the towns do not come back; there is no rough
//! sleeping, intentionality, local connection, or social landlords other
//! than councils.

use crate::model::*;
use crate::tenure::{Hold, Offer};
use crate::works::WorksMode;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

// ---------------------------------------------------------------- figures

/// Universal Credit standard allowance, a month (pence), 2026 to 2027.
pub const UC_SINGLE_U25_PM: i64 = 33_858;
pub const UC_SINGLE_PM: i64 = 42_490;
pub const UC_COUPLE_U25_PM: i64 = 52_834;
pub const UC_COUPLE_PM: i64 = 66_697;
/// The child element, a month, each child.
pub const UC_CHILD_PM: i64 = 30_394;
/// Work allowances, a month: with a housing element, and without.
pub const WORK_ALLOWANCE_HOUSING_PM: i64 = 42_700;
pub const WORK_ALLOWANCE_PM: i64 = 71_000;
/// The earnings taper.
pub const TAPER_PCT: i64 = 55;
/// The non-dependant housing cost contribution, a month.
pub const NON_DEP_PM: i64 = 9_655;
/// Savings: ignored below, and no Universal Credit above.
pub const CAPITAL_LOWER_P: i64 = 600_000;
pub const CAPITAL_UPPER_P: i64 = 1_600_000;
/// Tariff income: a month, for each £250 (or part) over the lower limit.
pub const TARIFF_PM: i64 = 435;
pub const TARIFF_STEP_P: i64 = 25_000;
/// The benefit cap outside London, a month: couples and families, and
/// single people; and the earnings, a month, that lift it.
pub const CAP_FAMILY_PM: i64 = 183_500;
pub const CAP_SINGLE_PM: i64 = 122_942;
pub const CAP_EARNINGS_PM: i64 = 88_100;
/// Pension Credit standard minimum guarantee, a week.
pub const PC_SINGLE_P: i64 = 23_800;
pub const PC_COUPLE_P: i64 = 36_325;
/// Pension Credit: savings over this count £1 a week for each £500.
pub const PC_CAPITAL_FREE_P: i64 = 1_000_000;
pub const PC_STEP_P: i64 = 50_000;
/// Housing Benefit (pension age): the taper on income above the
/// applicable amount.
pub const HB_TAPER_PCT: i64 = 65;
/// Local Housing Allowance, a month: the median of England's 152 broad
/// rental market areas, 2026 to 2027. Shared accommodation, then one to
/// four bedrooms.
pub const LHA_PM: [i64; 5] = [40_456, 58_500, 72_500, 85_000, 120_000];
/// The shared accommodation rate applies to single people under this age.
pub const SHARED_UNDER: u32 = 35;
/// Removal of the spare room subsidy: one spare bedroom, two or more.
pub const SPARE_ONE_PCT: i64 = 14;
pub const SPARE_TWO_PCT: i64 = 25;
/// Council tax reduction: working age on Universal Credit (a design call),
/// and the pensioners' taper.
pub const CTR_WORKING_PCT: i64 = 80;
pub const CTR_PENSION_TAPER_PCT: i64 = 20;
/// Support for Mortgage Interest: weeks on Universal Credit first (three
/// monthly assessment periods), the standard rate, and the most of a loan
/// it covers.
pub const SMI_WAIT_WEEKS: u32 = 13;
pub const SMI_RATE_BP: i64 = 366;
pub const SMI_CAP_P: i64 = 20_000_000;
pub const SMI_CAP_PC_P: i64 = 10_000_000;
/// Weeks of rent (or mortgage payments) owed before a landlord can serve
/// notice on Ground 8 (or a lender claims).
pub const ARREARS_WEEKS: i64 = 13;
/// Real days: Ground 8 notice; claim to hearing; claim to the bailiffs for
/// landlords; claim to repossession on an outright mortgage order; the
/// Mortgage Charter's year; a broken suspended order to the bailiffs.
pub const NOTICE_DAYS: u64 = 28;
pub const HEARING_DAYS: u64 = 56;
pub const LANDLORD_DAYS: u64 = 181;
pub const OUTRIGHT_DAYS: u64 = 343;
pub const CHARTER_DAYS: u64 = 365;
pub const WARRANT_DAYS: u64 = 56;
/// Paydays paid in full that earn a suspended mortgage order. Courts look
/// for about four weeks of the payments kept up; four real weeks is less
/// than one payday in villager time, so the last payday paid in full counts.
pub const KEPT_UP_PAYDAYS: u32 = 1;
/// Temporary accommodation: the council's cost a week, and how long it
/// pays for a household placed in the towns (real days).
pub const TA_WEEK_P: i64 = 41_560;
pub const AWAY_DAYS: u64 = 728;
/// The prevention service: a day a week of a housing options officer, and
/// the most its fund pays toward one household's arrears.
pub const OFFICER_WEEK_P: i64 = 14_447;
pub const PREVENTION_CAP_P: i64 = 600_000;
/// Affordable Rent: this share of the market rent.
pub const AFFORDABLE_PCT: i64 = 80;
/// Pension age (as the rest of the sim: `is_retired`).
pub const PENSION_AGE: u32 = 67;

/// A month's amount, a week.
pub fn wk(pm: i64) -> i64 {
    (pm * 12 + 26) / 52
}

/// Ticks for `days` real days: a real year is a villager year.
pub fn real_days(days: u64) -> Tick {
    days * crate::condition::YEAR as Tick / 365
}

/// The weekly LHA for `bedrooms` (1 to 4), or the shared rate.
pub fn lha_week(bedrooms: usize, shared: bool) -> i64 {
    if shared {
        wk(LHA_PM[0])
    } else {
        wk(LHA_PM[bedrooms.clamp(1, 4)])
    }
}

/// Bedrooms a household needs (the size criteria): one for the household's
/// own couple or single adult, one for each other person of 16 or over,
/// and one for each two children under 16 (the sim has no sex, so any two
/// share), at most four.
pub fn bedrooms_needed(ages: &[u32], couples: usize) -> usize {
    let grown = ages.iter().filter(|a| **a >= 16).count();
    let young = ages.iter().filter(|a| **a < 16).count();
    let rooms = grown.saturating_sub(couples) + young.div_ceil(2);
    rooms.clamp(1, 4)
}

/// Bedrooms in a home of `capacity` people (a design call: two to a room,
/// at least one).
pub fn home_bedrooms(capacity: u32) -> usize {
    (capacity as usize).div_ceil(2).clamp(1, 4)
}

/// A benefit unit's circumstances, a week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UcIn {
    pub couple: bool,
    /// Every adult in the unit is under 25.
    pub under_25: bool,
    pub children: u32,
    /// Eligible housing costs after deductions (the housing element).
    pub housing_p: i64,
    pub earned_p: i64,
    /// Pensions and other income taken off in full.
    pub unearned_p: i64,
    pub capital_p: i64,
}

/// How a Universal Credit award is made up, a week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UcOut {
    pub standard_p: i64,
    pub children_p: i64,
    pub housing_p: i64,
    pub earnings_off_p: i64,
    pub unearned_off_p: i64,
    pub tariff_p: i64,
    /// Taken off by the benefit cap.
    pub capped_p: i64,
    pub award_p: i64,
}

/// Universal Credit for one benefit unit, a week.
pub fn universal_credit(u: &UcIn) -> UcOut {
    let mut o = UcOut::default();
    if u.capital_p > CAPITAL_UPPER_P {
        return o;
    }
    o.standard_p = wk(match (u.couple, u.under_25) {
        (false, true) => UC_SINGLE_U25_PM,
        (false, false) => UC_SINGLE_PM,
        (true, true) => UC_COUPLE_U25_PM,
        (true, false) => UC_COUPLE_PM,
    });
    o.children_p = wk(UC_CHILD_PM * u.children as i64);
    o.housing_p = u.housing_p.max(0);
    let allowance = if u.children == 0 {
        0
    } else if o.housing_p > 0 {
        wk(WORK_ALLOWANCE_HOUSING_PM)
    } else {
        wk(WORK_ALLOWANCE_PM)
    };
    o.earnings_off_p = (u.earned_p - allowance).max(0) * TAPER_PCT / 100;
    o.unearned_off_p = u.unearned_p.max(0);
    if u.capital_p > CAPITAL_LOWER_P {
        let steps = (u.capital_p - CAPITAL_LOWER_P + TARIFF_STEP_P - 1) / TARIFF_STEP_P;
        o.tariff_p = wk(steps * TARIFF_PM);
    }
    let max = o.standard_p + o.children_p + o.housing_p;
    let award = (max - o.earnings_off_p - o.unearned_off_p - o.tariff_p).max(0);
    // The benefit cap, unless the unit earns enough to lift it.
    let cap = if u.earned_p * 52 >= CAP_EARNINGS_PM * 12 {
        i64::MAX
    } else if u.couple || u.children > 0 {
        wk(CAP_FAMILY_PM)
    } else {
        wk(CAP_SINGLE_PM)
    };
    o.award_p = award.min(cap);
    o.capped_p = award - o.award_p;
    o
}

/// Pension Credit for a unit, a week: the award and the income its savings
/// are taken to bring.
pub fn pension_credit(couple: bool, income_p: i64, capital_p: i64) -> (i64, i64) {
    let deemed = if capital_p > PC_CAPITAL_FREE_P {
        (capital_p - PC_CAPITAL_FREE_P + PC_STEP_P - 1) / PC_STEP_P * 100
    } else {
        0
    };
    let g = if couple { PC_COUPLE_P } else { PC_SINGLE_P };
    ((g - income_p - deemed).max(0), deemed)
}

/// Housing Benefit at pension age, a week: the eligible rent less 65% of
/// income (with Pension Credit and savings' income) above the applicable
/// amount. None above £16,000 of savings unless on Pension Credit.
pub fn housing_benefit(
    couple: bool,
    eligible_p: i64,
    income_p: i64,
    pc_p: i64,
    deemed_p: i64,
    capital_p: i64,
) -> i64 {
    if pc_p > 0 {
        return eligible_p.max(0);
    }
    if capital_p > CAPITAL_UPPER_P {
        return 0;
    }
    let g = if couple { PC_COUPLE_P } else { PC_SINGLE_P };
    let excess = (income_p + deemed_p + pc_p - g).max(0);
    (eligible_p - excess * HB_TAPER_PCT / 100).max(0)
}

// ---------------------------------------------------------------- records

/// What a household was paid last payday, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub household: HouseholdId,
    pub uc_p: i64,
    pub pc_p: i64,
    pub hb_p: i64,
    /// Council tax taken off.
    pub ctr_p: i64,
    /// Support for Mortgage Interest paid to the lender (a loan).
    pub smi_p: i64,
    /// The housing element (or Housing Benefit's eligible rent).
    pub housing_p: i64,
    /// The rent it was worked out against.
    pub rent_p: i64,
    /// Taken off by the benefit cap.
    pub capped_p: i64,
    /// Paydays in a row on Universal Credit (for SMI).
    pub weeks: u32,
}
persist_struct!(Claim {
    household,
    uc_p,
    pc_p,
    hb_p,
    ctr_p,
    smi_p,
    housing_p,
    rent_p,
    capped_p,
    weeks
});

impl Claim {
    pub fn new(household: HouseholdId) -> Self {
        Claim {
            household,
            uc_p: 0,
            pc_p: 0,
            hb_p: 0,
            ctr_p: 0,
            smi_p: 0,
            housing_p: 0,
            rent_p: 0,
            capped_p: 0,
            weeks: 0,
        }
    }

    pub fn total_p(&self) -> i64 {
        self.uc_p + self.pc_p + self.hb_p
    }
}

/// Rent to a landlord, or a mortgage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum CaseKind {
    #[default]
    Rent,
    Mortgage,
}
persist_unit_enum!(CaseKind { Rent = 0, Mortgage = 1 });

/// Where a possession case has got to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Notice served (landlords), running out at `next`.
    #[default]
    Notice,
    /// Claim issued; the hearing at `next`.
    Claim,
    /// Possession ordered; the bailiffs at `next`.
    Order,
    /// Suspended while the payments are kept up.
    Suspended,
    /// A suspended order broken; the bailiffs at `next`.
    Warrant,
    /// Out of the home: waiting to go (everyone home, the road open).
    Out,
}
persist_unit_enum!(Stage {
    Notice = 0,
    Claim = 1,
    Order = 2,
    Suspended = 3,
    Warrant = 4,
    Out = 5
});

/// A household that may lose its home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub household: HouseholdId,
    pub home: PlaceId,
    pub kind: CaseKind,
    pub stage: Stage,
    /// Notice served, or (lenders) the claim issued.
    pub opened: Tick,
    /// The claim issued (0 before).
    pub claimed: Tick,
    /// The next step falls due (0: none).
    pub next: Tick,
    /// Three months' rent or payments.
    pub threshold_p: i64,
    /// Owed at the last payday.
    pub owed_p: i64,
    /// Paydays in a row paid in full.
    pub kept: u32,
    /// The day the prevention service last looked.
    pub tried: u64,
}
persist_struct!(Case {
    household,
    home,
    kind,
    stage,
    opened,
    claimed,
    next,
    threshold_p,
    owed_p,
    kept,
    tried
});

/// A household in temporary accommodation in the village.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub household: HouseholdId,
    pub home: PlaceId,
    pub council: Account,
    pub since: Tick,
    /// What the council charges it a week (the LHA rate).
    pub charge_p: i64,
}
persist_struct!(Placement {
    household,
    home,
    council,
    since,
    charge_p
});

/// A household placed in the towns, paid for until `until`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Away {
    pub household: HouseholdId,
    pub council: Account,
    pub since: Tick,
    pub until: Tick,
}
persist_struct!(Away {
    household,
    council,
    since,
    until
});

/// A council's housing policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub council: Account,
    /// New lets at Affordable Rent.
    pub affordable: bool,
    /// The homelessness prevention service.
    pub prevention: bool,
}
persist_struct!(Policy {
    council,
    affordable,
    prevention
});

/// Counts and money since housing support was switched on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HousingBook {
    pub uc_p: i64,
    pub pc_p: i64,
    pub hb_p: i64,
    pub ctr_p: i64,
    pub capped_p: i64,
    pub smi_lent_p: i64,
    pub smi_repaid_p: i64,
    pub notices: u32,
    pub claims: u32,
    pub orders: u32,
    pub suspended: u32,
    pub dropped: u32,
    pub evicted: u32,
    pub repossessed: u32,
    pub saved: u32,
    pub moved_early: u32,
    pub rehoused: u32,
    pub placed: u32,
    pub away: u32,
    pub with_family: u32,
    pub left: u32,
    pub from_ta: u32,
    pub fund_p: i64,
    pub officer_p: i64,
    pub ta_p: i64,
    pub short_p: i64,
}
persist_struct!(HousingBook {
    uc_p,
    pc_p,
    hb_p,
    ctr_p,
    capped_p,
    smi_lent_p,
    smi_repaid_p,
    notices,
    claims,
    orders,
    suspended,
    dropped,
    evicted,
    repossessed,
    saved,
    moved_early,
    rehoused,
    placed,
    away,
    with_family,
    left,
    from_ta,
    fund_p,
    officer_p,
    ta_p,
    short_p
});

/// Housing support. Off, with nothing recorded (no `housing` chunk), in
/// every world made before this section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Housing {
    pub on: bool,
    /// Councils' policies, in council order (only those set).
    pub policies: Vec<Policy>,
    /// Last payday's claims, in household order.
    pub claims: Vec<Claim>,
    /// Possession cases, in household order.
    pub cases: Vec<Case>,
    /// Temporary accommodation in the village, in household order.
    pub placed: Vec<Placement>,
    /// Households placed in the towns.
    pub away: Vec<Away>,
    /// SMI loans: (home, owed), in home order.
    pub smi: Vec<(PlaceId, i64)>,
    /// When owners first missed a mortgage payment, in household order.
    pub missed: Vec<(HouseholdId, Tick)>,
    /// Council homes let at Affordable Rent, in home order.
    pub affordable: Vec<PlaceId>,
    pub book: HousingBook,
    /// The latest events, newest last (at most `LOG`).
    pub log: Vec<(Tick, String)>,
}
persist_struct!(Housing {
    on,
    policies,
    claims,
    cases,
    placed,
    away,
    smi,
    missed,
    affordable,
    book,
    log
});

const LOG: usize = 16;

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.housing);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Housing, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.housing != Housing::default()
}

/// A benefit unit: one adult or a couple, and the children they bring up.
#[derive(Clone, Debug, Default)]
pub struct Unit {
    pub adults: Vec<ResidentId>,
    pub children: Vec<ResidentId>,
}

/// How a household could be housed when it must move.
enum Rehome {
    /// A home it can take.
    Take(PlaceId, Offer, crate::tenure::Means),
    /// Temporary accommodation in this empty home.
    Placed(PlaceId),
    /// In with relatives' household.
    Family(HouseholdId),
    /// Out of the village: (placed in the towns by the council).
    Leave(bool),
}

impl World {
    /// Housing support acts: on, with tenure, in Management.
    pub fn housing_active(&self) -> bool {
        self.housing.on && self.tenure.on && self.works.mode == WorksMode::Management
    }

    /// `SetHousingSupport`.
    pub(crate) fn cmd_set_housing_support(&mut self, on: bool) -> Result<String, String> {
        if self.housing.on == on {
            return Ok(if on {
                "housing support is already on".into()
            } else {
                "housing support is already off".into()
            });
        }
        if on {
            if !self.tenure.on {
                return Err(
                    "benefits for rent and mortgages need homes with owners (tenure is off)".into(),
                );
            }
            self.housing.on = true;
            return Ok(if self.works.mode == WorksMode::Management {
                "housing support on: Universal Credit and Pension Credit, possession for arrears, and the councils' homelessness duty".into()
            } else {
                "housing support on; it acts in Management (in Creative state support meets housing costs in full)".into()
            });
        }
        let open = self.housing.cases.len() + self.housing.placed.len() + self.housing.away.len();
        if open > 0 {
            return Err(format!(
                "{open} possession case(s) or temporary accommodation placement(s) are still running"
            ));
        }
        self.housing.on = false;
        self.housing.claims.clear();
        let loans = self.housing.smi.len();
        Ok(if loans > 0 {
            format!("housing support off: state support meets housing costs in full; {loans} mortgage interest loan(s) stay on their homes until sold")
        } else {
            "housing support off: state support meets housing costs in full".into()
        })
    }

    fn village_council(&self, v: VillageId) -> Result<(Account, String), String> {
        if v.index() >= self.region.villages.len().max(1) {
            return Err(format!("there is no village {}", v.0));
        }
        Ok((self.council_of(v), self.council_name(v)))
    }

    fn policy_mut(&mut self, council: Account) -> &mut Policy {
        let i = match self
            .housing
            .policies
            .binary_search_by_key(&council, |p| p.council)
        {
            Ok(i) => i,
            Err(i) => {
                self.housing.policies.insert(
                    i,
                    Policy {
                        council,
                        affordable: false,
                        prevention: false,
                    },
                );
                i
            }
        };
        &mut self.housing.policies[i]
    }

    /// A council's policy (the defaults if it set none).
    pub fn housing_policy(&self, council: Account) -> Policy {
        match self
            .housing
            .policies
            .binary_search_by_key(&council, |p| p.council)
        {
            Ok(i) => self.housing.policies[i].clone(),
            Err(_) => Policy {
                council,
                affordable: false,
                prevention: false,
            },
        }
    }

    /// `SetRentRule`.
    pub(crate) fn cmd_set_rent_rule(
        &mut self,
        v: VillageId,
        affordable: bool,
    ) -> Result<String, String> {
        if !self.housing.on {
            return Err("rent rules need housing support on".into());
        }
        let (council, name) = self.village_council(v)?;
        self.policy_mut(council).affordable = affordable;
        Ok(if affordable {
            format!("{name} lets its homes at Affordable Rent (80% of the market rent) from the next new let; tenancies keep their rent")
        } else {
            format!("{name} lets its homes at social rent from the next new let; tenancies keep their rent")
        })
    }

    /// `SetPrevention`.
    pub(crate) fn cmd_set_prevention(&mut self, v: VillageId, on: bool) -> Result<String, String> {
        if !self.housing.on {
            return Err("a prevention service needs housing support on".into());
        }
        let (council, name) = self.village_council(v)?;
        self.policy_mut(council).prevention = on;
        Ok(if on {
            format!(
                "{name} runs a homelessness prevention service: an officer a day a week ({} a week) and a fund for arrears",
                self.money_of_day(OFFICER_WEEK_P)
            )
        } else {
            format!("{name} closes its prevention service: it meets only the statutory duties")
        })
    }

    // ------------------------------------------------------------ rents

    /// A council home's rent a week: social rent, or Affordable Rent if it
    /// was let at that.
    pub fn council_rent_p(&self, home: PlaceId) -> i64 {
        if self.housing.affordable.binary_search(&home).is_ok() {
            self.home_type(home).rent_pm() * 12 * AFFORDABLE_PCT / 100 / 52
        } else {
            crate::content::rent_p(self.dwelling_capacity(home))
        }
    }

    /// A council home is let: on the council's current rent rule.
    pub(crate) fn housing_council_let(&mut self, home: PlaceId) {
        if !self.housing.on {
            return;
        }
        let affordable = self.housing_policy(self.council_of_place(home)).affordable;
        match (self.housing.affordable.binary_search(&home), affordable) {
            (Err(i), true) => self.housing.affordable.insert(i, home),
            (Ok(i), false) => {
                self.housing.affordable.remove(i);
            }
            _ => {}
        }
    }

    /// A household in temporary accommodation: what it is charged a week,
    /// and by which council.
    pub(crate) fn ta_charge(&self, h: HouseholdId) -> Option<(i64, Account)> {
        if !self.housing_active() {
            return None;
        }
        let i = self
            .housing
            .placed
            .binary_search_by_key(&h, |p| p.household)
            .ok()?;
        let p = &self.housing.placed[i];
        Some((p.charge_p, p.council))
    }

    pub fn placement_of(&self, h: HouseholdId) -> Option<&Placement> {
        let i = self
            .housing
            .placed
            .binary_search_by_key(&h, |p| p.household)
            .ok()?;
        Some(&self.housing.placed[i])
    }

    pub fn claim_of(&self, h: HouseholdId) -> Option<&Claim> {
        let i = self
            .housing
            .claims
            .binary_search_by_key(&h, |c| c.household)
            .ok()?;
        Some(&self.housing.claims[i])
    }

    pub fn case_of(&self, h: HouseholdId) -> Option<&Case> {
        let i = self
            .housing
            .cases
            .binary_search_by_key(&h, |c| c.household)
            .ok()?;
        Some(&self.housing.cases[i])
    }

    /// Council tax due from `h` this week, after any reduction.
    pub fn council_tax_due(&self, h: HouseholdId) -> i64 {
        let full = crate::economy::COUNCIL_TAX_P;
        if !self.housing_active() {
            return full;
        }
        full - self.claim_of(h).map_or(0, |c| c.ctr_p).min(full)
    }

    /// Support for Mortgage Interest paid to `h`'s lender this week.
    pub(crate) fn smi_week(&self, h: HouseholdId) -> i64 {
        if !self.housing_active() {
            return 0;
        }
        self.claim_of(h).map_or(0, |c| c.smi_p)
    }

    /// What is owed on `home` for Support for Mortgage Interest.
    pub fn smi_owed(&self, home: PlaceId) -> i64 {
        match self.housing.smi.binary_search_by_key(&home, |s| s.0) {
            Ok(i) => self.housing.smi[i].1,
            Err(_) => 0,
        }
    }

    /// The home is sold: the SMI loan on it is repaid from the price.
    pub(crate) fn smi_repaid(&mut self, home: PlaceId, from_sale: i64) {
        if let Ok(i) = self.housing.smi.binary_search_by_key(&home, |s| s.0) {
            let (_, owed) = self.housing.smi.remove(i);
            self.housing.book.smi_repaid_p += owed.min(from_sale.max(0));
        }
    }

    // ------------------------------------------------------------ benefits

    /// The benefit units of household `h`: the first adult's (the
    /// household's own, which pays the rent) first.
    pub fn benefit_units(&self, h: HouseholdId) -> Vec<Unit> {
        let members: Vec<ResidentId> = self.households[h.index()]
            .members
            .iter()
            .copied()
            .filter(|m| !self.is_gone(*m))
            .collect();
        let mut units: Vec<Unit> = Vec::new();
        for &m in &members {
            let r = self.resident(m);
            if !is_adult(r.age) || units.iter().any(|u| u.adults.contains(&m)) {
                continue;
            }
            let mut adults = vec![m];
            if let Some(p) = r
                .kin
                .iter()
                .find(|k| k.rel == Rel::Partner && members.contains(&k.who))
                .map(|k| k.who)
            {
                if is_adult(self.resident(p).age) {
                    adults.push(p);
                }
            }
            units.push(Unit {
                adults,
                children: vec![],
            });
        }
        if units.is_empty() {
            return units;
        }
        for &m in &members {
            let r = self.resident(m);
            if is_adult(r.age) {
                continue;
            }
            let carer = r
                .kin
                .iter()
                .filter(|k| matches!(k.rel, Rel::Child | Rel::Ward))
                .find_map(|k| units.iter().position(|u| u.adults.contains(&k.who)))
                .unwrap_or(0);
            units[carer].children.push(m);
        }
        units
    }

    /// Weekly pay and pensions of `people`.
    fn unit_income(&self, people: &[ResidentId]) -> (i64, i64) {
        let m = self.means_of(people, 0);
        (m.work_p, m.income_p - m.work_p)
    }

    /// The rent the household's own unit is liable for, and the eligible
    /// housing costs before deductions (working age, then pension age).
    fn eligible_rent(&self, h: HouseholdId, units: &[Unit]) -> (i64, i64, i64) {
        let home = self.households[h.index()].home;
        let ages: Vec<u32> = units
            .iter()
            .flat_map(|u| u.adults.iter().chain(u.children.iter()))
            .map(|r| self.resident(*r).age)
            .collect();
        let couples = units.iter().filter(|u| u.adults.len() == 2).count();
        let need = bedrooms_needed(&ages, couples);
        if let Some((charge, _)) = self.ta_charge(h) {
            return (charge, charge, charge);
        }
        if let Some(x) = self.holding_of(h) {
            return match x.kind {
                Hold::Owned => (0, 0, 0),
                Hold::Let => {
                    let alone = units.len() == 1
                        && units[0].adults.len() == 1
                        && units[0].children.is_empty();
                    let young = units[0]
                        .adults
                        .iter()
                        .all(|a| self.resident(*a).age < SHARED_UNDER);
                    let lha = lha_week(need, alone && young);
                    (x.pay_p, x.pay_p.min(lha), x.pay_p.min(lha))
                }
            };
        }
        if !self.is_dwelling(home) {
            return (0, 0, 0);
        }
        let rent = self.council_rent_p(home);
        let spare = home_bedrooms(self.dwelling_capacity(home)).saturating_sub(need);
        let cut = match spare {
            0 => 0,
            1 => SPARE_ONE_PCT,
            _ => SPARE_TWO_PCT,
        };
        (rent, rent - rent * cut / 100, rent)
    }

    /// Payday: benefits in place of state support (housing support active).
    pub(crate) fn housing_benefits(&mut self) {
        let old: Vec<Claim> = std::mem::take(&mut self.housing.claims);
        let mut claims = Vec::new();
        for i in 0..self.households.len() {
            let h = HouseholdId(i as u32);
            if self.households[i].members.is_empty() {
                continue;
            }
            let units = self.benefit_units(h);
            if units.is_empty() {
                continue;
            }
            let weeks_before = old
                .binary_search_by_key(&h, |c| c.household)
                .map_or(0, |j| old[j].weeks);
            let c = self.claim_for(h, &units, weeks_before);
            let hh = Account::Household(h);
            let mut paid = 0;
            for (amount, why) in [
                (c.uc_p, "Universal Credit"),
                (c.pc_p, "Pension Credit"),
                (c.hb_p, "Housing Benefit"),
            ] {
                if amount > 0 {
                    paid += self.move_money(Account::External, hh, amount, why, None);
                }
            }
            self.budget_mut(h).week.support_p += paid;
            let b = &mut self.housing.book;
            b.uc_p += c.uc_p;
            b.pc_p += c.pc_p;
            b.hb_p += c.hb_p;
            b.ctr_p += c.ctr_p;
            b.capped_p += c.capped_p;
            if c.smi_p > 0 {
                let home = self.households[i].home;
                b.smi_lent_p += c.smi_p;
                match self.housing.smi.binary_search_by_key(&home, |s| s.0) {
                    Ok(j) => self.housing.smi[j].1 += c.smi_p,
                    Err(j) => self.housing.smi.insert(j, (home, c.smi_p)),
                }
            }
            if c != Claim::new(h) {
                claims.push(c);
            }
        }
        self.housing.claims = claims;
    }

    /// What household `h` is entitled to this week.
    fn claim_for(&self, h: HouseholdId, units: &[Unit], weeks_before: u32) -> Claim {
        let mut c = Claim::new(h);
        let cash = self.households[h.index()].cash_p.max(0);
        let (rent, eligible, eligible_pension) = self.eligible_rent(h, units);
        c.rent_p = rent;
        // Other adults in the home (21 to pension age) pay toward the rent.
        let non_deps = units[1..]
            .iter()
            .flat_map(|u| u.adults.iter())
            .filter(|a| (21..PENSION_AGE).contains(&self.resident(**a).age))
            .count() as i64;
        let mut on_uc = false;
        let mut pension_head = false;
        let mut head_pc = 0;
        for (k, u) in units.iter().enumerate() {
            let head = k == 0;
            let capital = if head { cash } else { 0 };
            let (earned, unearned) = self.unit_income(&u.adults);
            let couple = u.adults.len() == 2;
            let pension = u
                .adults
                .iter()
                .all(|a| self.resident(*a).age >= PENSION_AGE);
            if pension {
                let income = earned + unearned;
                let (pc, deemed) = pension_credit(couple, income, capital);
                c.pc_p += pc;
                if head {
                    pension_head = true;
                    head_pc = pc;
                    c.housing_p = eligible_pension;
                    c.hb_p = housing_benefit(couple, eligible_pension, income, pc, deemed, capital);
                    let g = if couple { PC_COUPLE_P } else { PC_SINGLE_P };
                    let excess = (income + deemed + pc - g).max(0);
                    let full = crate::economy::COUNCIL_TAX_P;
                    c.ctr_p = if capital > CAPITAL_UPPER_P && pc == 0 {
                        0
                    } else {
                        (full - excess * CTR_PENSION_TAPER_PCT / 100).clamp(0, full)
                    };
                }
                continue;
            }
            let housing = if head {
                (eligible - wk(NON_DEP_PM) * non_deps).max(0)
            } else {
                0
            };
            let o = universal_credit(&UcIn {
                couple,
                under_25: u.adults.iter().all(|a| self.resident(*a).age < 25),
                children: u.children.len() as u32,
                housing_p: housing,
                earned_p: earned,
                unearned_p: unearned,
                capital_p: capital,
            });
            c.uc_p += o.award_p;
            c.capped_p += o.capped_p;
            if head {
                c.housing_p = o.housing_p;
                on_uc = o.award_p > 0;
                if on_uc {
                    c.ctr_p = crate::economy::COUNCIL_TAX_P * CTR_WORKING_PCT / 100;
                }
            }
        }
        // Support for Mortgage Interest on the household's own home.
        // Since 3 April 2023 work does not stop it, and the wait is three
        // assessment periods (DWP).
        c.weeks = if on_uc { weeks_before + 1 } else { 0 };
        if let Some(x) = self.holding_of(h).filter(|x| x.kind == Hold::Owned) {
            let left = self.mortgage_left_p(x);
            let due = (on_uc && c.weeks > SMI_WAIT_WEEKS) || (pension_head && head_pc > 0);
            if left > 0 && due {
                let cap = if pension_head {
                    SMI_CAP_PC_P
                } else {
                    SMI_CAP_P
                };
                c.smi_p = (left.min(cap) as i128 * SMI_RATE_BP as i128 / 10_000 / 52) as i64;
                c.smi_p = c.smi_p.min(x.pay_p);
            }
        }
        c
    }

    // ------------------------------------------------------------ the week

    /// Payday, after rents: arrears are watched, notices served and claims
    /// issued; the councils pay for temporary accommodation and their
    /// prevention services.
    pub(crate) fn housing_week(&mut self) {
        let now = self.tick;
        // Owners' first missed payment (the Mortgage Charter's year).
        let owned: Vec<(HouseholdId, i64)> = self
            .tenure
            .holdings
            .iter()
            .filter(|x| x.kind == Hold::Owned)
            .map(|x| (x.household, x.owed_p))
            .collect();
        self.housing
            .missed
            .retain(|(h, _)| owned.iter().any(|(o, owed)| o == h && *owed > 0));
        for (h, owed) in &owned {
            if *owed > 0 {
                if let Err(i) = self.housing.missed.binary_search_by_key(h, |m| m.0) {
                    self.housing.missed.insert(i, (*h, now));
                }
            }
        }
        // Cases already open: kept up, cleared, or broken.
        let mut cleared = Vec::new();
        for i in 0..self.housing.cases.len() {
            let c = self.housing.cases[i].clone();
            let owed = self.holding_at(c.home).map_or(0, |x| x.owed_p);
            let kept_up = owed <= c.owed_p;
            let k = &mut self.housing.cases[i];
            k.kept = if kept_up { k.kept + 1 } else { 0 };
            k.owed_p = owed;
            if c.kind == CaseKind::Mortgage
                && c.stage == Stage::Order
                && owed > 0
                && k.kept >= KEPT_UP_PAYDAYS
            {
                // Back on the payments before the repossession: the court
                // suspends the order on the household's application.
                k.stage = Stage::Suspended;
                k.next = 0;
                self.housing.book.suspended += 1;
                let line = format!(
                    "Possession of {} suspended: {} are keeping up the payments again, and may stay while they do",
                    self.place(c.home).name,
                    self.households[c.household.index()].name
                );
                self.housing_log(line);
                continue;
            }
            if c.stage == Stage::Suspended && owed <= 0 {
                // Arrears cleared: the order has nothing left to enforce.
                self.housing.book.dropped += 1;
                let line = format!(
                    "{} cleared the arrears on {}: the suspended order has nothing left to enforce, and the case is closed",
                    self.households[c.household.index()].name,
                    self.place(c.home).name
                );
                self.housing_log(line);
                cleared.push(c.household);
                continue;
            }
            if c.stage == Stage::Suspended && !kept_up {
                k.stage = Stage::Warrant;
                k.next = now + real_days(WARRANT_DAYS);
                let line = format!(
                    "{} missed a payment under a suspended order: the bailiffs are booked for {}",
                    self.households[c.household.index()].name,
                    ec_sim_core::time::fmt_hm(now + real_days(WARRANT_DAYS))
                );
                self.housing_log(line);
            }
        }
        for h in cleared {
            self.close_case(h);
        }
        // New cases: three months owed.
        let holdings = self.tenure.holdings.clone();
        for x in holdings {
            if x.pay_p <= 0
                || x.owed_p < ARREARS_WEEKS * x.pay_p
                || self.case_of(x.household).is_some()
                || self.households[x.household.index()].members.is_empty()
            {
                continue;
            }
            let family = self.households[x.household.index()].name.clone();
            let name = self.place(x.home).name.clone();
            let (kind, stage, next, line) = match x.kind {
                Hold::Let => {
                    self.housing.book.notices += 1;
                    (
                        CaseKind::Rent,
                        Stage::Notice,
                        now + real_days(NOTICE_DAYS),
                        format!(
                            "{family}'s landlord served notice on {name}: {} of rent owed, three months or more (Ground 8; four weeks)",
                            self.pounds_of_day(x.owed_p)
                        ),
                    )
                }
                Hold::Owned => {
                    self.housing.book.claims += 1;
                    (
                        CaseKind::Mortgage,
                        Stage::Claim,
                        now + real_days(HEARING_DAYS),
                        format!(
                            "{family}'s lender went to court for {name}: {} of payments owed",
                            self.pounds_of_day(x.owed_p)
                        ),
                    )
                }
            };
            let case = Case {
                household: x.household,
                home: x.home,
                kind,
                stage,
                opened: now,
                claimed: if kind == CaseKind::Mortgage { now } else { 0 },
                next,
                threshold_p: ARREARS_WEEKS * x.pay_p,
                owed_p: x.owed_p,
                kept: 0,
                tried: 0,
            };
            let i = self
                .housing
                .cases
                .binary_search_by_key(&x.household, |c| c.household)
                .unwrap_or_else(|i| i);
            self.housing.cases.insert(i, case);
            self.housing_log(line);
        }
        // Temporary accommodation in the village.
        for i in 0..self.housing.placed.len() {
            let council = self.housing.placed[i].council;
            self.housing_pays(council, TA_WEEK_P, "temporary accommodation (nightly paid)");
        }
        // Households placed in the towns.
        self.housing.away.retain(|a| a.until > now);
        for i in 0..self.housing.away.len() {
            let council = self.housing.away[i].council;
            self.housing_pays(
                council,
                TA_WEEK_P,
                "temporary accommodation in the towns (out of area)",
            );
        }
        // Prevention services.
        let services: Vec<Account> = self
            .housing
            .policies
            .iter()
            .filter(|p| p.prevention)
            .map(|p| p.council)
            .collect();
        for council in services {
            let paid = self.move_money(
                council,
                Account::External,
                OFFICER_WEEK_P,
                "homelessness prevention: housing options officer",
                None,
            );
            self.housing.book.officer_p += paid;
            self.housing.book.short_p += OFFICER_WEEK_P - paid;
        }
    }

    fn housing_pays(&mut self, council: Account, amount: i64, why: &str) {
        let paid = self.move_money(council, Account::External, amount, why, None);
        self.housing.book.ta_p += paid;
        self.housing.book.short_p += amount - paid;
    }

    fn housing_log(&mut self, line: String) {
        self.log(line.clone());
        self.housing.log.push((self.tick, line));
        if self.housing.log.len() > LOG {
            self.housing.log.remove(0);
        }
    }

    // ------------------------------------------------------------ the night

    /// The night's round: court dates, the bailiffs, the prevention
    /// service, and council homes for those in temporary accommodation.
    pub(crate) fn housing_night(&mut self, day: u64) {
        if !self.housing_active() {
            return;
        }
        let now = self.tick;
        // Cases whose household has gone, or no longer holds the home.
        let cases = self.housing.cases.clone();
        for c in &cases {
            let gone = self.households[c.household.index()].members.is_empty()
                || self
                    .holding_at(c.home)
                    .is_none_or(|x| x.household != c.household);
            if gone && c.stage != Stage::Out {
                self.close_case(c.household);
            }
        }
        // Court dates and the bailiffs.
        let due: Vec<Case> = self
            .housing
            .cases
            .iter()
            .filter(|c| c.next > 0 && c.next <= now || c.stage == Stage::Out)
            .cloned()
            .collect();
        for c in due {
            self.case_step(&c);
        }
        // The prevention service, once a night for each case.
        let open: Vec<Case> = self
            .housing
            .cases
            .iter()
            .filter(|c| c.stage != Stage::Out && c.tried != day)
            .cloned()
            .collect();
        for c in open {
            let council = self.council_of_place(c.home);
            if !self.housing_policy(council).prevention {
                continue;
            }
            if let Ok(i) = self
                .housing
                .cases
                .binary_search_by_key(&c.household, |k| k.household)
            {
                self.housing.cases[i].tried = day;
            }
            self.prevent(&c, council);
        }
        // A council home (or any home they can take) for those placed.
        let placed: Vec<Placement> = self.housing.placed.clone();
        for p in placed {
            if self.households[p.household.index()].members.is_empty() {
                self.end_placement(p.household);
                continue;
            }
            if !self.all_home(p.household) {
                continue;
            }
            if let Some((home, offer, m)) = self.home_to_take(p.household) {
                let family = self.households[p.household.index()].name.clone();
                let name = self.place(home).name.clone();
                self.end_placement(p.household);
                let nh =
                    self.move_household(p.household, home, "moved on from temporary accommodation");
                self.tenure_take(nh, home, offer, m, false);
                self.housing.book.from_ta += 1;
                self.housing_log(format!(
                    "{family} moved from temporary accommodation to {name}: the council's duty ends"
                ));
            } else if self.households[p.household.index()].cash_p > CAPITAL_UPPER_P {
                // No longer in housing need, and nothing here they can rent
                // or buy: the council ends its duty with a private let in
                // the towns.
                let family = self.households[p.household.index()].name.clone();
                if self.household_moves_away(p.household, "a private let in the towns") {
                    self.end_placement(p.household);
                    self.housing.book.left += 1;
                    self.housing_log(format!(
                        "{family} left temporary accommodation for a private let in the towns: with over {} saved they are no longer in housing need",
                        self.pounds_of_day(CAPITAL_UPPER_P)
                    ));
                }
            }
        }
    }

    fn close_case(&mut self, h: HouseholdId) {
        if let Ok(i) = self.housing.cases.binary_search_by_key(&h, |c| c.household) {
            self.housing.cases.remove(i);
        }
    }

    fn set_case(&mut self, h: HouseholdId, stage: Stage, next: Tick) {
        if let Ok(i) = self.housing.cases.binary_search_by_key(&h, |c| c.household) {
            let c = &mut self.housing.cases[i];
            c.stage = stage;
            c.next = next;
        }
    }

    /// A case's next step falls due.
    fn case_step(&mut self, c: &Case) {
        let now = self.tick;
        let owed = self.holding_at(c.home).map_or(0, |x| x.owed_p);
        let family = self.households[c.household.index()].name.clone();
        let name = self.place(c.home).name.clone();
        match c.stage {
            Stage::Notice => {
                if owed >= c.threshold_p {
                    self.housing.book.claims += 1;
                    if let Ok(i) = self
                        .housing
                        .cases
                        .binary_search_by_key(&c.household, |k| k.household)
                    {
                        self.housing.cases[i].claimed = now;
                    }
                    self.set_case(c.household, Stage::Claim, now + real_days(HEARING_DAYS));
                    self.housing_log(format!(
                        "{family}'s landlord went to court for {name}: the hearing in eight weeks"
                    ));
                } else {
                    self.housing.book.dropped += 1;
                    self.close_case(c.household);
                    self.housing_log(format!(
                        "{family} brought the arrears on {name} under three months: the notice lapsed"
                    ));
                }
            }
            Stage::Claim => match c.kind {
                CaseKind::Rent if owed >= c.threshold_p => {
                    self.housing.book.orders += 1;
                    let at = c.claimed + real_days(LANDLORD_DAYS);
                    self.set_case(c.household, Stage::Order, at.max(now));
                    self.housing_log(format!(
                        "Possession of {name} ordered against {family} (Ground 8): the bailiffs {}",
                        ec_sim_core::time::fmt_hm(at.max(now))
                    ));
                }
                CaseKind::Rent => {
                    self.housing.book.dropped += 1;
                    self.close_case(c.household);
                    self.housing_log(format!(
                        "The court dismissed the claim for {name}: {family} owed under three months on the day"
                    ));
                }
                CaseKind::Mortgage if owed == 0 => {
                    self.housing.book.dropped += 1;
                    self.close_case(c.household);
                    self.housing_log(format!(
                        "{family} paid off the arrears on {name}: the lender's claim was dismissed"
                    ));
                }
                CaseKind::Mortgage => {
                    self.housing.book.orders += 1;
                    let first = self
                        .housing
                        .missed
                        .binary_search_by_key(&c.household, |m| m.0)
                        .map_or(c.opened, |i| self.housing.missed[i].1);
                    let at = (c.claimed + real_days(OUTRIGHT_DAYS))
                        .max(first + real_days(CHARTER_DAYS))
                        .max(now);
                    self.set_case(c.household, Stage::Order, at);
                    self.housing_log(format!(
                        "Possession of {name} ordered against {family}: repossession {}",
                        ec_sim_core::time::fmt_hm(at)
                    ));
                }
            },
            Stage::Order | Stage::Warrant => {
                if owed == 0 {
                    self.housing.book.dropped += 1;
                    self.close_case(c.household);
                    self.housing_log(format!(
                        "{family} paid the arrears on {name} in full: the bailiffs were stood down"
                    ));
                    return;
                }
                self.housing.book.evicted += 1;
                if c.kind == CaseKind::Mortgage {
                    self.housing.book.repossessed += 1;
                }
                self.set_case(c.household, Stage::Out, 0);
                self.housing_log(format!(
                    "The bailiffs came to {name}: {family} must leave{}",
                    if c.kind == CaseKind::Mortgage {
                        " (repossessed; the home is to be sold)"
                    } else {
                        ""
                    }
                ));
                self.rehouse(c.household, true);
            }
            Stage::Out => self.rehouse(c.household, false),
            Stage::Suspended => {}
        }
    }

    /// Whether everyone in `h` is at home (the night: so they move together).
    fn all_home(&self, h: HouseholdId) -> bool {
        let home = self.households[h.index()].home;
        self.households[h.index()]
            .members
            .iter()
            .all(|m| self.resident(*m).state == ResState::At(home) && !self.life.is_leaving(*m))
    }

    /// The first empty home within reach that household `h` can take, as
    /// it is (selling a home it owns).
    fn home_to_take(&self, h: HouseholdId) -> Option<(PlaceId, Offer, crate::tenure::Means)> {
        let members = self.households[h.index()].members.clone();
        let home = self.households[h.index()].home;
        let reach = self.walk_reach(self.place(home).node);
        let mut m = self.means_of(&members, self.households[h.index()].cash_p.max(0));
        m.equity_p = self.sale_value_p(h);
        let held = self.homes_kept(Some(h));
        self.vacant_homes().into_iter().find_map(|p| {
            if p == home
                || !reach[self.place(p).node.index()]
                || (self.dwelling_capacity(p) as usize) < members.len()
                || held.contains(&p)
            {
                return None;
            }
            self.tenure_offer(p, &m).map(|o| (p, o, m))
        })
    }

    /// Council homes kept for households in temporary accommodation (other
    /// than `but`): for each, the first empty council home it could take,
    /// so at most one each.
    fn homes_kept(&self, but: Option<HouseholdId>) -> Vec<PlaceId> {
        if self.housing.placed.is_empty() {
            return vec![];
        }
        let vacant: Vec<PlaceId> = self
            .vacant_homes()
            .into_iter()
            .filter(|p| self.is_council_home(*p))
            .collect();
        let mut kept: Vec<PlaceId> = Vec::new();
        for p in &self.housing.placed {
            let hh = &self.households[p.household.index()];
            if Some(p.household) == but || hh.members.is_empty() {
                continue;
            }
            let m = self.means_of(&hh.members, hh.cash_p.max(0));
            let reach = self.walk_reach(self.place(hh.home).node);
            let fits = vacant.iter().copied().find(|v| {
                !kept.contains(v)
                    && reach[self.place(*v).node.index()]
                    && self.dwelling_capacity(*v) as usize >= hh.members.len()
                    && self.tenure_offer(*v, &m).is_some()
            });
            kept.extend(fits);
        }
        kept
    }

    /// Settlement: of the empty homes `open`, those not kept for households
    /// in temporary accommodation.
    pub(crate) fn housing_hold(&self, open: Vec<PlaceId>) -> Vec<PlaceId> {
        if !self.housing_active() || self.housing.placed.is_empty() {
            return open;
        }
        let kept = self.homes_kept(None);
        open.into_iter().filter(|p| !kept.contains(p)).collect()
    }

    /// The prevention service looks at a case.
    fn prevent(&mut self, c: &Case, council: Account) {
        let Some(owed) = self.holding_at(c.home).map(|x| x.owed_p) else {
            return;
        };
        // Paid up: nothing to clear, and the court or the notice will end
        // the case; no reason to move them.
        if owed <= 0 {
            return;
        }
        let family = self.households[c.household.index()].name.clone();
        let name = self.place(c.home).name.clone();
        // Clear the arrears where the household can keep up from now on.
        if owed > 0
            && owed <= PREVENTION_CAP_P
            && self.balance(council) >= owed
            && self.can_keep_up(c.household)
        {
            let paid = self.move_money(
                council,
                Account::External,
                owed,
                &format!("homelessness prevention fund: arrears on {name}"),
                None,
            );
            if let Ok(i) = self
                .tenure
                .holdings
                .binary_search_by_key(&c.home, |x| x.home)
            {
                self.tenure.holdings[i].owed_p -= paid;
            }
            self.housing.book.fund_p += paid;
            self.housing.book.saved += 1;
            self.close_case(c.household);
            self.housing_log(format!(
                "The prevention service cleared {}'s arrears on {name} ({}): they keep their home",
                family,
                self.pounds_of_day(paid)
            ));
            return;
        }
        // Otherwise a move, before the bailiffs come (none are coming
        // while a suspended order is kept).
        if c.stage == Stage::Suspended || !self.all_home(c.household) {
            return;
        }
        if let Some((home, offer, m)) = self.home_to_take(c.household) {
            let to = self.place(home).name.clone();
            self.close_case(c.household);
            let nh = self.move_household(c.household, home, "moved before the bailiffs came");
            self.tenure_take(nh, home, offer, m, false);
            self.housing.book.moved_early += 1;
            self.housing_log(format!(
                "The prevention service helped {family} move from {name} to {to} before the bailiffs came"
            ));
        } else if c.tried == 0 {
            // Said once, the first night the officer looks at the case.
            let (have, need) = self.keep_up(c.household);
            let why = if owed > PREVENTION_CAP_P {
                format!(
                    "the arrears are more than the fund's {} limit",
                    self.pounds_of_day(PREVENTION_CAP_P)
                )
            } else if have < need {
                format!(
                    "{} a week coming in against {} going out, so clearing the arrears would not last",
                    self.money_of_day(have),
                    self.money_of_day(need)
                )
            } else {
                "the council cannot afford the arrears".to_string()
            };
            self.housing_log(format!(
                "The prevention service could not save {family}'s tenancy at {name}: {why}, and no home they can take is free"
            ));
        }
    }

    /// Can household `h` meet its rent, council tax, food and bills from
    /// its pay, pensions and benefits?
    fn can_keep_up(&self, h: HouseholdId) -> bool {
        let (have, need) = self.keep_up(h);
        have >= need
    }

    /// What household `h` has coming in each week (pay, pensions and
    /// benefits) and what it must pay out (rent, council tax, food, bills).
    fn keep_up(&self, h: HouseholdId) -> (i64, i64) {
        let members = self.households[h.index()].members.clone();
        let m = self.means_of(&members, 0);
        let benefits = self.claim_of(h).map_or(0, |c| c.total_p());
        let bills: i64 = if self.utilities.on {
            crate::utilities::weekly_bills(members.len()).iter().sum()
        } else {
            0
        };
        let need = self.housing_due(h).0
            + self.council_tax_due(h)
            + members.len() as i64 * 7 * self.food_price_p()
            + bills;
        (m.income_p + benefits, need)
    }

    /// Household `h` is out of its home (`first`: the bailiffs have just
    /// come): somewhere it can take, temporary accommodation, family, or
    /// away from the village. Tried again each night until it can go.
    fn rehouse(&mut self, h: HouseholdId, first: bool) {
        if self.households[h.index()].members.is_empty() {
            self.close_case(h);
            return;
        }
        if !self.all_home(h) {
            if first {
                let family = self.households[h.index()].name.clone();
                self.housing_log(format!("{family} will go once they are all home"));
            }
            return;
        }
        let family = self.households[h.index()].name.clone();
        let old = self.households[h.index()].home;
        let council = self.council_of_place(old);
        let plan = self.rehome_plan(h);
        match plan {
            Rehome::Take(home, offer, m) => {
                let to = self.place(home).name.clone();
                self.close_case(h);
                let nh = self.move_household(h, home, "rehoused after losing their home");
                self.tenure_take(nh, home, offer, m, false);
                self.housing.book.rehoused += 1;
                self.housing_log(format!("{family} were rehoused at {to}"));
            }
            Rehome::Placed(home) => {
                let to = self.place(home).name.clone();
                self.close_case(h);
                let members = self.households[h.index()].members.clone();
                let ages: Vec<u32> = members.iter().map(|m| self.resident(*m).age).collect();
                let units = self.benefit_units(h);
                let couples = units.iter().filter(|u| u.adults.len() == 2).count();
                let charge = lha_week(bedrooms_needed(&ages, couples), false);
                let nh = self.move_household(h, home, "placed in temporary accommodation");
                let p = Placement {
                    household: nh,
                    home,
                    council,
                    since: self.tick,
                    charge_p: charge,
                };
                let i = self
                    .housing
                    .placed
                    .binary_search_by_key(&nh, |p| p.household)
                    .unwrap_or_else(|i| i);
                self.housing.placed.insert(i, p);
                self.housing.book.placed += 1;
                self.housing_log(format!(
                    "{family} were placed in temporary accommodation at {to}: the council pays {} a week, and keeps the next council home that fits for them",
                    self.money_of_day(TA_WEEK_P)
                ));
            }
            Rehome::Family(kin) => {
                let with = self.households[kin.index()].name.clone();
                let at = self.place(self.households[kin.index()].home).name.clone();
                self.close_case(h);
                let members = self.households[h.index()].members.clone();
                self.move_unit_as(
                    &members,
                    kin,
                    "moved in with family after losing their home",
                );
                self.housing.book.with_family += 1;
                self.housing_log(format!(
                    "{family} moved in with their relatives, {with}, at {at}: no priority need, so no temporary accommodation"
                ));
            }
            Rehome::Leave(placed) => {
                let why = if placed {
                    "placed in temporary accommodation in the towns"
                } else {
                    "lost their home and found no other in the village"
                };
                if !self.household_moves_away(h, why) {
                    if first {
                        self.housing_log(format!(
                            "{family} cannot set off yet (the way out is shut or someone is away)"
                        ));
                    }
                    return;
                }
                self.close_case(h);
                if placed {
                    self.housing.away.push(Away {
                        household: h,
                        council,
                        since: self.tick,
                        until: self.tick + real_days(AWAY_DAYS),
                    });
                    self.housing.book.away += 1;
                    self.housing_log(format!(
                        "{family} were placed in temporary accommodation in the towns: no empty home in the village; the council pays {} a week",
                        self.money_of_day(TA_WEEK_P)
                    ));
                } else {
                    self.housing.book.left += 1;
                    self.housing_log(format!(
                        "{family} left the village: no home they could take and no family to stay with"
                    ));
                }
            }
        }
    }

    /// Priority need: a child at home, or a baby on the way.
    pub fn priority_need(&self, h: HouseholdId) -> bool {
        self.households[h.index()]
            .members
            .iter()
            .any(|m| !is_adult(self.resident(*m).age))
            || self.life.expecting.iter().any(|e| e.household == h)
    }

    fn rehome_plan(&self, h: HouseholdId) -> Rehome {
        if let Some((home, offer, m)) = self.home_to_take(h) {
            return Rehome::Take(home, offer, m);
        }
        let n = self.households[h.index()].members.len();
        let old = self.households[h.index()].home;
        let reach = self.walk_reach(self.place(old).node);
        if self.priority_need(h) {
            // In the council's own area: anywhere else is out of area.
            let council = self.council_of_place(old);
            let held = self.homes_kept(None);
            let empty = self.vacant_homes().into_iter().find(|p| {
                *p != old
                    && reach[self.place(*p).node.index()]
                    && self.council_of_place(*p) == council
                    && self.dwelling_capacity(*p) as usize >= n
                    && !held.contains(p)
                    && !self.is_council_home(*p)
            });
            return match empty {
                Some(p) => Rehome::Placed(p),
                None => Rehome::Leave(true),
            };
        }
        match self.family_of(h) {
            Some(k) => Rehome::Family(k),
            None => Rehome::Leave(false),
        }
    }

    /// Relatives' household in the village for `h` to stay with: a parent's
    /// or grown-up child's first, then any other relative's.
    fn family_of(&self, h: HouseholdId) -> Option<HouseholdId> {
        let n = self.households[h.index()].members.len();
        let mut found: Vec<(u8, HouseholdId)> = Vec::new();
        for m in &self.households[h.index()].members {
            for k in &self.resident(*m).kin {
                let o = self.resident(k.who);
                let kin = &self.households[o.household.index()];
                if o.state == ResState::Gone
                    || o.household == h
                    || self.life.is_leaving(o.id)
                    || kin.members.is_empty()
                    || self.place(kin.home).kind != PlaceKind::Home
                    || self.case_of(o.household).is_some()
                    || self.placement_of(o.household).is_some()
                    // Only with room for them (as when relatives take
                    // anyone else in).
                    || kin.members.len() + n > self.dwelling_capacity(kin.home) as usize
                {
                    continue;
                }
                let rank = match k.rel {
                    Rel::Child | Rel::Parent => 0,
                    Rel::Sibling => 1,
                    _ => 2,
                };
                found.push((rank, o.household));
            }
        }
        found.sort();
        found.first().map(|f| f.1)
    }

    fn end_placement(&mut self, h: HouseholdId) {
        if let Ok(i) = self
            .housing
            .placed
            .binary_search_by_key(&h, |p| p.household)
        {
            self.housing.placed.remove(i);
        }
    }

    /// The whole of household `h` moves to the empty `home` (as a new
    /// household there); the old one is wound up into it.
    pub(crate) fn move_household(
        &mut self,
        h: HouseholdId,
        home: PlaceId,
        why: &str,
    ) -> HouseholdId {
        let surname = self.surname_of(h);
        let mut members = self.households[h.index()].members.clone();
        // An adult leads.
        members.sort_by_key(|m| (!is_adult(self.resident(*m).age), *m));
        let nh = self.new_household(home, &surname);
        self.move_unit_as(&members, nh, why);
        nh
    }

    // ------------------------------------------------------------ reading

    /// The village panel's lines.
    pub fn housing_lines(&self) -> Vec<String> {
        if !self.housing.on {
            return vec![];
        }
        if !self.housing_active() {
            return vec!["Housing support: acts in Management only (state support meets housing costs in full)".into()];
        }
        let mut v = Vec::new();
        let uc = self.housing.claims.iter().filter(|c| c.uc_p > 0).count();
        let pc = self
            .housing
            .claims
            .iter()
            .filter(|c| c.pc_p + c.hb_p > 0)
            .count();
        let sum = |f: fn(&Claim) -> i64| self.housing.claims.iter().map(f).sum::<i64>();
        v.push(format!(
            "Benefits last week: Universal Credit to {uc} household(s) ({}), Pension Credit or Housing Benefit to {pc} ({}), council tax reduction {}",
            self.money_of_day(sum(|c| c.uc_p)),
            self.money_of_day(sum(|c| c.pc_p + c.hb_p)),
            self.money_of_day(sum(|c| c.ctr_p)),
        ));
        let short: Vec<&Claim> = self
            .housing
            .claims
            .iter()
            .filter(|c| c.uc_p + c.hb_p > 0 && c.housing_p > 0 && c.housing_p < c.rent_p)
            .collect();
        if !short.is_empty() {
            v.push(format!(
                "{} household(s) get less for rent than they pay: {} a week short in all (the LHA cap, spare bedrooms, other adults at home)",
                short.len(),
                self.money_of_day(short.iter().map(|c| c.rent_p - c.housing_p).sum())
            ));
        }
        let b = &self.housing.book;
        if b.notices + b.claims > 0 || !self.housing.cases.is_empty() {
            v.push(format!(
                "Possession: {} open; so far {} notice(s), {} claim(s), {} order(s), {} suspended, {} dropped; {} evicted ({} repossessed)",
                self.housing.cases.len(),
                b.notices,
                b.claims,
                b.orders,
                b.suspended,
                b.dropped,
                b.evicted,
                b.repossessed
            ));
        }
        if b.evicted + b.saved + b.moved_early > 0 {
            v.push(format!(
                "Homelessness: {} kept their home (prevention fund), {} moved before the bailiffs, {} rehoused on the day, {} placed in temporary accommodation here, {} in the towns, {} with family, {} left the village",
                b.saved, b.moved_early, b.rehoused, b.placed, b.away, b.with_family, b.left
            ));
        }
        if !self.housing.placed.is_empty() || !self.housing.away.is_empty() {
            v.push(format!(
                "Temporary accommodation: {} household(s) here, {} in the towns, {} a week to the councils",
                self.housing.placed.len(),
                self.housing.away.len(),
                self.money_of_day(
                    TA_WEEK_P * (self.housing.placed.len() + self.housing.away.len()) as i64
                )
            ));
        }
        let mut councils: Vec<VillageId> = Vec::new();
        for (i, _) in self.region.villages.iter().enumerate() {
            let vid = VillageId(i as u32);
            if !councils
                .iter()
                .any(|c| self.council_of(*c) == self.council_of(vid))
            {
                councils.push(vid);
            }
        }
        if councils.is_empty() {
            councils.push(VillageId(0));
        }
        for vid in councils {
            let p = self.housing_policy(self.council_of(vid));
            v.push(format!(
                "{}: {} on new lets; {}",
                self.council_name(vid),
                if p.affordable {
                    "Affordable Rent (80% of market)"
                } else {
                    "social rent"
                },
                if p.prevention {
                    format!(
                        "prevention service ({} a week)",
                        self.money_of_day(OFFICER_WEEK_P)
                    )
                } else {
                    "statutory duties only".into()
                }
            ));
        }
        for (t, line) in self.housing.log.iter().rev().take(3) {
            v.push(format!("{}: {line}", ec_sim_core::time::fmt_hm(*t)));
        }
        v
    }

    /// A household's benefits, case or placement, for its panel.
    pub fn housing_household_lines(&self, h: HouseholdId) -> Vec<String> {
        if !self.housing_active() {
            return vec![];
        }
        let mut v = Vec::new();
        if let Some(c) = self.claim_of(h) {
            let mut parts = Vec::new();
            if c.uc_p > 0 {
                parts.push(format!("Universal Credit {}", self.money_of_day(c.uc_p)));
            }
            if c.pc_p > 0 {
                parts.push(format!("Pension Credit {}", self.money_of_day(c.pc_p)));
            }
            if c.hb_p > 0 {
                parts.push(format!("Housing Benefit {}", self.money_of_day(c.hb_p)));
            }
            if c.smi_p > 0 {
                parts.push(format!(
                    "mortgage interest {} (a loan, paid to the lender)",
                    self.money_of_day(c.smi_p)
                ));
            }
            if c.ctr_p > 0 {
                parts.push(format!("{} off council tax", self.money_of_day(c.ctr_p)));
            }
            if !parts.is_empty() {
                v.push(format!("Benefits a week: {}", parts.join(", ")));
            }
            if c.uc_p + c.hb_p > 0 && c.housing_p > 0 && c.housing_p < c.rent_p {
                v.push(format!(
                    "Help with rent {} of {}: {} a week to find",
                    self.money_of_day(c.housing_p),
                    self.money_of_day(c.rent_p),
                    self.money_of_day(c.rent_p - c.housing_p)
                ));
            }
            if c.capped_p > 0 {
                v.push(format!(
                    "The benefit cap takes {} a week",
                    self.money_of_day(c.capped_p)
                ));
            }
        }
        if let Some(c) = self.case_of(h) {
            let what = match (c.kind, c.stage) {
                (_, Stage::Notice) => "notice served (Ground 8): runs out".to_string(),
                (_, Stage::Claim) => "court hearing".into(),
                (CaseKind::Rent, Stage::Order) => "possession ordered: the bailiffs".into(),
                (CaseKind::Mortgage, Stage::Order) => "possession ordered: repossession".into(),
                (_, Stage::Warrant) => "suspended order broken: the bailiffs".into(),
                (_, Stage::Suspended) => "possession suspended while payments are kept up".into(),
                (_, Stage::Out) => "out of their home: leaving tonight".into(),
            };
            let when = if c.next > 0 {
                format!(" {}", ec_sim_core::time::fmt_hm(c.next))
            } else {
                String::new()
            };
            v.push(format!(
                "Arrears {} ({} is three months): {what}{when}",
                self.pounds_of_day(c.owed_p),
                self.pounds_of_day(c.threshold_p)
            ));
        }
        if let Some(p) = self.placement_of(h) {
            v.push(format!(
                "In temporary accommodation since {} (charged {} a week; the council pays {}), waiting for a council home",
                ec_sim_core::time::fmt_hm(p.since),
                self.money_of_day(p.charge_p),
                self.money_of_day(TA_WEEK_P)
            ));
        }
        let smi = self.smi_owed(self.households[h.index()].home);
        if smi > 0 && self.holding_of(h).is_some() {
            v.push(format!(
                "Owes {} for mortgage interest support, repaid when the home is sold",
                self.pounds_of_day(smi)
            ));
        }
        v
    }

    // ------------------------------------------------------------ checks

    /// Rules the records keep (`check_invariants`).
    pub(crate) fn housing_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let hs = &self.housing;
        // Mortgage interest loans stay on their homes, with support on or
        // off, until the home is sold.
        for (home, owed) in &hs.smi {
            if *owed <= 0 {
                v.push(format!("an SMI loan on {home} owes nothing"));
            }
            if self.holding_at(*home).is_none_or(|x| x.kind != Hold::Owned) {
                v.push(format!("an SMI loan on {home}, which nobody owns"));
            }
        }
        if !hs.on {
            if hs.cases.len() + hs.placed.len() + hs.away.len() > 0 {
                v.push("records open with housing support off".into());
            }
            return v;
        }
        for w in hs.cases.windows(2) {
            if w[0].household >= w[1].household {
                v.push(format!("cases out of order at {}", w[1].household));
            }
        }
        for c in &hs.cases {
            let hh = &self.households[c.household.index()];
            if hh.members.is_empty() {
                continue;
            }
            if c.stage != Stage::Out
                && self
                    .holding_at(c.home)
                    .is_none_or(|x| x.household != c.household)
            {
                v.push(format!(
                    "{} has a case on {} it does not hold",
                    hh.name, c.home
                ));
            }
            if c.stage != Stage::Out && self.placement_of(c.household).is_some() {
                v.push(format!("{} is both under a case and placed", hh.name));
            }
        }
        for p in &hs.placed {
            let hh = &self.households[p.household.index()];
            if hh.members.is_empty() {
                continue;
            }
            if hh.home != p.home {
                v.push(format!(
                    "{} is placed at {} but lives elsewhere",
                    hh.name, p.home
                ));
            }
            if self.holding_at(p.home).is_some() || self.is_council_home(p.home) {
                v.push(format!("temporary accommodation {} is also let", p.home));
            }
        }
        for a in &hs.away {
            if self.households[a.household.index()]
                .members
                .iter()
                .any(|m| !self.is_gone(*m) && !self.life.is_leaving(*m))
            {
                v.push(format!(
                    "{} is placed in the towns but still lives here",
                    self.households[a.household.index()].name
                ));
            }
        }
        for c in &hs.claims {
            if c.uc_p < 0 || c.pc_p < 0 || c.hb_p < 0 || c.ctr_p < 0 || c.smi_p < 0 {
                v.push(format!("a negative benefit for {}", c.household));
            }
        }
        v
    }
}

impl World {
    /// Reports and tests: these people (adults) lose any work and do not
    /// look for more until let go (run each night, after the carers' round
    /// and before households plan their day, so a case runs its course).
    pub fn keep_out_of_work(&mut self, people: &[ResidentId]) {
        let tick = self.tick;
        for &m in people {
            if self.is_gone(m) || !is_adult(self.resident(m).age) {
                continue;
            }
            if self.resident(m).job.is_some() {
                self.give_up_job(m);
                self.residents[m.index()].exception(tick, "out of work".to_string());
            }
            self.residents[m.index()].seeking_work = false;
        }
    }
}
