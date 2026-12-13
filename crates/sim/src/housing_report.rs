//! Section 48: help with housing costs, possession and homelessness
//! (GP-044 part 2; SYS-08, SYS-09, SYS-16).
//!
//! The tenure village of Section 39 (six cottages, two terrace pairs and a
//! block of flats, households buying and renting) with housing support on.
//! Each story picks a household, holds its adults out of work and follows
//! what happens: benefits, arrears, notice, court, the bailiffs, and where
//! the household goes. Some stories start the household three and a half
//! months behind (set directly, to save ninety game days); the first one
//! falls behind on its own.

use crate::acceptance::Check;
use crate::housing::*;
use crate::model::*;
use crate::tenure::Hold;
use crate::tenure_report::{blank, build, building};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_hm, TICKS_PER_DAY};
use ec_sim_core::Tick;

pub const HOUSING_NAME: &str = "gp044-housing-support";
pub const HOUSING_VERSION: u32 = 1;
/// Free plots: east of Church Lane beyond the terraces, west of it beyond
/// the flats (front, metres, rotation).
pub const EAST: (i64, i64, u32) = (206, 90, 3);
pub const WEST: (i64, i64, u32) = (194, 60, 1);

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

fn said(r: &Result<String, String>) -> String {
    match r {
        Ok(s) => s.clone(),
        Err(e) => format!("REFUSED {e}"),
    }
}

/// Money entries with this exact reason since tick `after`.
fn entries(w: &World, reason: &str, after: Tick) -> Vec<(Tick, i64)> {
    w.ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason == reason && e.tick > after)
        .map(|e| (e.tick, e.amount))
        .collect()
}

/// The village, built, with housing support on and newcomers stopped, on
/// day 8 at 06:00.
pub fn village() -> World {
    let mut w = blank(true);
    build(&mut w);
    w.submit(Command::SetHousingSupport { on: true })
        .expect("housing support");
    w.run_until(at(8, 6, 0));
    let n = w.live_households() as u32;
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: n,
    })
    .expect("settlement");
    w
}

/// Kinds of household the stories follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Renting from a landlord, with a child.
    Family,
    /// Renting from a landlord, alone.
    Single,
    /// Alone, renting, in work for a wage (not their own business).
    Earner,
    /// Buying with a mortgage.
    Owner,
    /// Buying with a mortgage, no children.
    Couple,
}

/// The first household of the kind with under £16,000 saved.
pub fn pick(w: &World, kind: Pick) -> HouseholdId {
    (0..w.households.len())
        .map(|i| HouseholdId(i as u32))
        .find(|h| {
            let hh = &w.households[h.index()];
            let Some(x) = w.holding_of(*h) else {
                return false;
            };
            let kids = hh.members.iter().any(|m| !is_adult(w.resident(*m).age));
            let wage = hh.members.iter().all(|m| {
                w.resident(*m)
                    .job
                    .is_some_and(|j| !w.is_proprietor_job(j) && w.weekly_wage_p(j) > 0)
            });
            hh.cash_p < 1_600_000
                && match kind {
                    Pick::Family => x.kind == Hold::Let && kids,
                    Pick::Single => x.kind == Hold::Let && hh.members.len() == 1,
                    Pick::Earner => x.kind == Hold::Let && hh.members.len() == 1 && wage,
                    Pick::Owner => x.kind == Hold::Owned && x.loan_p > 0,
                    Pick::Couple => x.kind == Hold::Owned && x.loan_p > 0 && !kids,
                }
        })
        .unwrap_or_else(|| panic!("no {kind:?} household"))
}

/// Start `h` three and a half months behind, beyond what its savings can
/// make up. Returns what it owes.
pub fn fall_behind(w: &mut World, h: HouseholdId) -> i64 {
    let i = w
        .tenure
        .holdings
        .iter()
        .position(|x| x.household == h)
        .expect("holding");
    let pay = w.tenure.holdings[i].pay_p;
    let owed = ARREARS_WEEKS * pay + pay / 2 + w.households[h.index()].cash_p;
    w.tenure.holdings[i].owed_p = owed;
    owed
}

/// One household followed day by day.
pub struct Story {
    pub title: String,
    /// What happened, in time order.
    pub lines: Vec<(Tick, String)>,
    /// Followed through moves by its first member.
    pub lead: ResidentId,
    pub people: Vec<ResidentId>,
    /// Held out of work each night while true.
    pub out: bool,
    seen: Vec<(Tick, String)>,
    /// The case each time its stage or date changed.
    pub cases: Vec<Case>,
    pub violations: Vec<String>,
}

impl Story {
    pub fn new(title: &str, w: &World, h: HouseholdId) -> Self {
        let people = w.households[h.index()].members.clone();
        let hh = &w.households[h.index()];
        let ages: Vec<String> = people
            .iter()
            .map(|m| w.resident(*m).age.to_string())
            .collect();
        let mut s = Story {
            title: title.into(),
            lines: vec![],
            lead: people[0],
            people: people.clone(),
            out: true,
            seen: w.housing.log.clone(),
            cases: vec![],
            violations: vec![],
        };
        s.lines.push((
            w.tick,
            format!(
                "{} (ages {}), {} saved; {}",
                hh.name,
                ages.join(", "),
                money(hh.cash_p),
                w.tenure_line(h).unwrap_or_default()
            ),
        ));
        s
    }

    pub fn household(&self, w: &World) -> HouseholdId {
        w.resident(self.lead).household
    }

    pub fn note(&mut self, w: &World, line: impl Into<String>) {
        self.lines.push((w.tick, line.into()));
    }

    /// The household's panel, as a line.
    pub fn panel(&mut self, w: &World) {
        let h = self.household(w);
        let mut parts: Vec<String> = w.tenure_line(h).into_iter().collect();
        parts.extend(w.housing_household_lines(h));
        if !parts.is_empty() {
            self.note(w, format!("panel: {}", parts.join("; ")));
        }
    }

    /// Run days `from..=to`, holding the household out of work after the
    /// carers' round each night, with `each` before the day's planning.
    pub fn days(
        &mut self,
        w: &mut World,
        from: u64,
        to: u64,
        mut each: impl FnMut(&mut World, &mut Story, u64),
    ) {
        for d in from..=to {
            w.run_until(at(d, 3, 0));
            if self.out {
                w.keep_out_of_work(&self.people);
            }
            each(w, self, d);
            w.run_until(at(d, 23, 59));
            for e in w.housing.log.clone() {
                if !self.seen.contains(&e) {
                    self.lines.push(e.clone());
                    self.seen.push(e);
                }
            }
            let h = self.household(w);
            if let Some(c) = w.case_of(h) {
                let changed = self
                    .cases
                    .last()
                    .is_none_or(|l| l.stage != c.stage || l.next != c.next);
                if changed {
                    self.cases.push(c.clone());
                }
            }
            if self.violations.is_empty() {
                let v = w.check_invariants();
                if !v.is_empty() {
                    self.violations = v.into_iter().take(3).collect();
                    self.lines
                        .push((w.tick, format!("INVARIANTS {}", self.violations.join("; "))));
                }
            }
        }
    }

    pub fn stage(&self, s: Stage) -> Option<&Case> {
        self.cases.iter().find(|c| c.stage == s)
    }

    /// When a line starting with `text` was logged.
    pub fn logged(&self, text: &str) -> Option<Tick> {
        self.seen
            .iter()
            .find(|(_, l)| l.starts_with(text) || l.contains(text))
            .map(|e| e.0)
    }

    pub fn gone(&self, w: &World) -> usize {
        self.people.iter().filter(|m| w.is_gone(**m)).count()
    }
}

#[derive(Default)]
pub struct HousingReport {
    pub checks: Vec<Check>,
    pub stories: Vec<(String, Vec<String>)>,
    pub panel: Vec<String>,
    pub sums: Vec<String>,
    pub hash: u64,
    /// The family's village on day 40, the family in temporary
    /// accommodation (for the game: `EC_LOAD`).
    pub save: String,
}

impl HousingReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }

    fn push(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(check(name, pass, detail));
    }

    fn story(&mut self, mut s: Story) {
        self.push(
            &format!("{}: invariants hold", s.title),
            s.violations.is_empty(),
            if s.violations.is_empty() {
                "none broken, checked every day".to_string()
            } else {
                s.violations.join("; ")
            },
        );
        s.lines.sort_by_key(|l| l.0);
        let lines = s
            .lines
            .iter()
            .map(|(t, l)| format!("{}: {l}", fmt_hm(*t)))
            .collect();
        self.stories.push((s.title, lines));
    }
}

pub fn run() -> HousingReport {
    let mut rep = HousingReport::default();
    maths_checks(&mut rep);
    single_story(&mut rep);
    family_story(&mut rep);
    duty_end_story(&mut rep);
    away_story(&mut rep);
    fund_story(&mut rep);
    early_move_story(&mut rep);
    mortgage_story(&mut rep);
    sale_story(&mut rep);
    suspended_story(&mut rep);
    kin_story(&mut rep);
    switch_checks(&mut rep);
    creative_checks(&mut rep);
    rep
}

fn near(a: i64, b: f64, pence: f64) -> bool {
    (a as f64 - b).abs() <= pence
}

fn maths_checks(rep: &mut HousingReport) {
    let w = |pm: f64| pm * 12.0 / 52.0;
    // A single jobless council tenant in a two-bedroom home: the standard
    // allowance and the rent less 14% for the spare room.
    let a = universal_credit(&UcIn {
        couple: false,
        under_25: false,
        children: 0,
        housing_p: 9_000 * (100 - SPARE_ONE_PCT) / 100,
        ..Default::default()
    });
    rep.push(
        "Universal Credit: single, one spare bedroom",
        a.standard_p == 9_805 && a.housing_p == 7_740 && a.award_p == 17_545,
        format!(
            "standard {} (£424.90 a month), housing {} (£90 less 14%), award {}",
            money(a.standard_p),
            money(a.housing_p),
            money(a.award_p)
        ),
    );
    // A couple with two children earning £300 a week renting privately:
    // the two-bedroom LHA, the work allowance with housing, the 55% taper.
    let b = universal_credit(&UcIn {
        couple: true,
        under_25: false,
        children: 2,
        housing_p: lha_week(2, false),
        earned_p: 30_000,
        ..Default::default()
    });
    let fb = w(666.97 + 2.0 * 303.94 + 725.0 - (1300.0 - 427.0) * 0.55) * 100.0;
    rep.push(
        "Universal Credit: couple, two children, £300 a week earned",
        near(b.award_p, fb, 3.0),
        format!(
            "award {} against {} worked monthly by hand (earnings take {})",
            money(b.award_p),
            money(fb.round() as i64),
            money(b.earnings_off_p)
        ),
    );
    // Four children, no work: the cap outside London.
    let c = universal_credit(&UcIn {
        couple: true,
        under_25: false,
        children: 4,
        housing_p: lha_week(3, false),
        ..Default::default()
    });
    let fc = w(666.97 + 4.0 * 303.94 + 850.0 - 1835.0) * 100.0;
    rep.push(
        "Benefit cap: couple, four children",
        c.award_p == wk(CAP_FAMILY_PM) && near(c.capped_p, fc, 3.0),
        format!(
            "award {} (the cap, £1,835 a month), {} taken off",
            money(c.award_p),
            money(c.capped_p)
        ),
    );
    // Earning £881 a month lifts the cap.
    let c2 = universal_credit(&UcIn {
        couple: true,
        children: 4,
        housing_p: lha_week(3, false),
        earned_p: 20_400,
        ..Default::default()
    });
    rep.push(
        "Benefit cap: lifted by earnings of £881 a month",
        c2.capped_p == 0 && c2.award_p > c.award_p,
        format!(
            "earning £204 a week: award {}, none capped",
            money(c2.award_p)
        ),
    );
    // Savings: tariff income over £6,000, nothing over £16,000.
    let d = universal_credit(&UcIn {
        capital_p: 1_000_000,
        ..Default::default()
    });
    let d2 = universal_credit(&UcIn {
        capital_p: 1_600_001,
        ..Default::default()
    });
    rep.push(
        "Universal Credit: savings",
        d.tariff_p == 1_606 && d2.award_p == 0,
        format!(
            "£10,000 saved: {} a week off (16 × £4.35 a month); £16,000.01: award {}",
            money(d.tariff_p),
            money(d2.award_p)
        ),
    );
    // Pension age: Pension Credit and Housing Benefit.
    let (pc, deemed) = pension_credit(true, 46_000, 0);
    let hb = housing_benefit(true, 9_000, 46_000, pc, deemed, 0);
    let (pc1, d1) = pension_credit(false, 23_000, 0);
    let hb1 = housing_benefit(false, 9_000, 23_000, pc1, d1, 0);
    let (_, deemed2) = pension_credit(false, 0, 1_100_000);
    rep.push(
        "Pension Credit and Housing Benefit",
        pc == 0 && near(hb, 9_000.0 - 9_675.0 * 0.65, 1.0) && pc1 == 800 && hb1 == 9_000 && deemed2 == 200,
        format!(
            "couple on £460: no Pension Credit, Housing Benefit {} on £90 rent (65% of the £96.75 over £363.25 off); single on £230: Pension Credit {}, rent met in full ({}); £11,000 saved counts as {} a week",
            money(hb),
            money(pc1),
            money(hb1),
            money(deemed2)
        ),
    );
    // Local Housing Allowance and the size criteria.
    let ok = lha_week(1, true) == 9_336
        && lha_week(2, false) == 16_731
        && bedrooms_needed(&[38, 37, 3, 5], 1) == 2
        && bedrooms_needed(&[38, 37, 3, 5, 8], 1) == 3
        && bedrooms_needed(&[50], 0) == 1
        && bedrooms_needed(&[45, 43, 19], 1) == 2
        && home_bedrooms(4) == 2;
    rep.push(
        "Local Housing Allowance and bedrooms",
        ok,
        format!(
            "shared rate {} a week (£404.56 a month), two bedrooms {} (£725); a couple with two young children need two bedrooms, with three need three",
            money(lha_week(1, true)),
            money(lha_week(2, false))
        ),
    );
    // Time: a real year is a villager year.
    rep.push(
        "Court time runs on the villager year",
        real_days(365) == crate::condition::YEAR as Tick
            && real_days(NOTICE_DAYS) == 28 * crate::condition::YEAR as Tick / 365,
        format!(
            "four weeks' notice is {} of game time; a year is {} days",
            span(real_days(NOTICE_DAYS)),
            crate::condition::YEAR as Tick / TICKS_PER_DAY
        ),
    );
}

/// A span of game time, in days and hours.
pub fn span(t: Tick) -> String {
    let d = t / TICKS_PER_DAY;
    let h = (t % TICKS_PER_DAY) / 3_600;
    format!("{d} d {h} h")
}

/// The court dates of a landlord's case, checked against the law.
fn rent_timings(rep: &mut HousingReport, s: &Story, label: &str) {
    let notice = s.stage(Stage::Notice);
    let claim = s.stage(Stage::Claim);
    let order = s.stage(Stage::Order);
    let out = s.logged("The bailiffs came");
    let ok = match (notice, claim, order, out) {
        (Some(n), Some(c), Some(o), Some(b)) => {
            n.next == n.opened + real_days(NOTICE_DAYS)
                && c.claimed >= n.next
                && c.claimed < n.next + TICKS_PER_DAY
                && c.next == c.claimed + real_days(HEARING_DAYS)
                && o.next == c.claimed + real_days(LANDLORD_DAYS)
                && b >= o.next
                && b < o.next + TICKS_PER_DAY
        }
        _ => false,
    };
    let detail = match (notice, claim, order, out) {
        (Some(n), Some(c), Some(o), Some(b)) => format!(
            "notice {} owing {} (three months is {}), runs out {}; claim {}, hearing {}; bailiffs booked {} (claim + 25.9 weeks), came {}",
            fmt_hm(n.opened),
            money(n.owed_p),
            money(n.threshold_p),
            fmt_hm(n.next),
            fmt_hm(c.claimed),
            fmt_hm(c.next),
            fmt_hm(o.next),
            fmt_hm(b)
        ),
        _ => format!("stages seen: {:?}", s.cases.iter().map(|c| c.stage).collect::<Vec<_>>()),
    };
    rep.push(label, ok, detail);
}

/// A single tenant out of work from day 8: Universal Credit, savings run
/// down, arrears build; with no priority need and no family they leave.
fn single_story(rep: &mut HousingReport) {
    let mut w = village();
    let h = pick(&w, Pick::Single);
    let rent = w.holding_of(h).map_or(0, |x| x.pay_p);
    let mut s = Story::new("A single tenant out of work", &w, h);
    let mut uc_seen = 0;
    let mut pension = None;
    let mut broke = None;
    s.days(&mut w, 8, 275, |w, s, d| {
        let h = s.household(w);
        if d == 15 {
            s.panel(w);
            uc_seen = w.claim_of(h).map_or(0, |c| c.uc_p);
        }
        if broke.is_none() && w.holding_of(h).is_some_and(|x| x.owed_p > 0) {
            broke = Some(d);
            s.note(w, "savings gone: the rent is no longer paid in full");
            s.panel(w);
        }
        if pension.is_none() && w.claim_of(h).is_some_and(|c| c.pc_p + c.hb_p > 0) {
            pension = w.claim_of(h).cloned();
            s.note(w, "reached 67: Pension Credit and Housing Benefit");
            s.panel(w);
        }
    });
    // Three months' arrears at this rate would come only after 67, when
    // the state pension and Pension Credit close most of the gap.
    let hh = s.household(&w);
    let before = w.holding_of(hh).map_or(0, |x| x.owed_p);
    let owed = fall_behind(&mut w, hh);
    s.note(
        &w,
        format!(
            "{} behind; now {} behind (set directly: at this rate three months would take until about day 480)",
            money(before),
            money(owed)
        ),
    );
    s.days(&mut w, 276, 320, |_, _, _| {});
    let n = s.stage(Stage::Notice).cloned();
    rep.push(
        "Single tenant: Universal Credit while out of work; savings run down first",
        uc_seen > 0 && broke.is_some_and(|d| d > 100) && pension.is_none(),
        format!(
            "Universal Credit {} a week on day 15 (the one-bedroom LHA toward the rent); savings gone on day {}",
            money(uc_seen),
            broke.unwrap_or(0)
        ),
    );
    rep.push(
        "Single tenant: notice once three months' rent is owed",
        n.as_ref().is_some_and(|c| {
            c.owed_p >= ARREARS_WEEKS * rent && c.threshold_p == ARREARS_WEEKS * rent
        }),
        n.as_ref().map_or("no notice".into(), |c| {
            format!(
                "notice {} owing {} on {} a week",
                fmt_hm(c.opened),
                money(c.owed_p),
                money(rent)
            )
        }),
    );
    rent_timings(rep, &s, "Single tenant: notice, court and bailiffs on time");
    let b = &w.housing.book;
    rep.push(
        "Single tenant: no priority need and no family, so they leave",
        b.left == 1 && s.gone(&w) == s.people.len() && w.holding_of(s.household(&w)).is_none(),
        format!(
            "{} of {} gone; left the village {}",
            s.gone(&w),
            s.people.len(),
            s.logged("left the village").map_or("never".into(), fmt_hm)
        ),
    );
    rep.story(s);
}

/// A family evicted into temporary accommodation in an empty market home,
/// then rehoused in the first council home built; Affordable Rent on that
/// new let.
fn family_story(rep: &mut HousingReport) {
    let mut w = village();
    w.submit(building("ec.terrace_pair", EAST))
        .expect("east terrace");
    let east = w.buildings.last().map(|b| b.id).expect("terrace");
    let east_homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.building == east)
        .map(|p| p.id)
        .collect();
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("A family into temporary accommodation", &w, h);
    let owed = fall_behind(&mut w, h);
    s.note(&w, format!("starts {} behind (set directly)", money(owed)));
    let council = w.council_of(VillageId(0));
    let start = w.tick;
    let mut twin: Option<World> = None;
    let mut refuse_off = None;
    let mut save = String::new();
    s.days(&mut w, 8, 59, |w, s, d| {
        if d == 14 {
            twin = World::load_string(&w.save_string()).ok();
        }
        if d == 40 {
            save = w.save_string();
            s.panel(w);
            refuse_off = Some(w.submit(Command::SetHousingSupport { on: false }));
        }
        if d == 50 {
            let r = w.submit(Command::SetRentRule {
                village: VillageId(0),
                affordable: true,
            });
            s.note(w, said(&r));
        }
    });
    let p = w.placement_of(s.household(&w)).cloned();
    let ages: Vec<u32> = s.people.iter().map(|m| w.resident(*m).age).collect();
    let charge = lha_week(bedrooms_needed(&ages, 1), false);
    let ta_paid = entries(&w, "temporary accommodation (nightly paid)", start);
    let charged = entries(&w, "temporary accommodation charge", start);
    let claim = w.claim_of(s.household(&w)).cloned();
    rent_timings(rep, &s, "Family: notice, court and bailiffs on time");
    rep.push(
        "Family: priority need, so temporary accommodation in an empty home here",
        p.as_ref()
            .is_some_and(|p| east_homes.contains(&p.home) && p.council == council)
            && w.housing.book.placed == 1,
        p.as_ref().map_or("not placed".into(), |p| {
            format!("placed at {} {}", w.place(p.home).name, fmt_hm(p.since))
        }),
    );
    rep.push(
        "Family: the council pays £415.60 a week and charges the LHA rate, which Universal Credit meets",
        !ta_paid.is_empty()
            && ta_paid.iter().all(|e| e.1 == TA_WEEK_P)
            && p.as_ref().is_some_and(|p| p.charge_p == charge)
            && !charged.is_empty()
            && charged.iter().all(|e| e.1 == charge)
            && claim.as_ref().is_some_and(|c| c.housing_p == charge && c.uc_p > 0),
        format!(
            "{} payments of {} by the parish; charged {} a week ({} times); Universal Credit housing element {}",
            ta_paid.len(),
            money(TA_WEEK_P),
            money(charge),
            charged.len(),
            claim.as_ref().map_or("none".into(), |c| money(c.housing_p))
        ),
    );
    rep.push(
        "Housing support cannot be switched off while a household is placed",
        refuse_off.as_ref().is_some_and(|r| r.is_err()),
        refuse_off.as_ref().map_or("not tried".into(), said),
    );
    // The parish builds a terrace pair and buys it: the family's.
    w.run_until(at(60, 3, 0));
    w.keep_out_of_work(&s.people);
    w.submit(building("ec.terrace_pair", WEST))
        .expect("west terrace");
    let west = w.buildings.last().map(|b| b.id).expect("terrace");
    let r = w.submit(Command::BuyCouncilHomes { building: west });
    s.note(&w, said(&r));
    let west_homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.building == west)
        .map(|p| p.id)
        .collect();
    let held = Some(w.housing_hold(west_homes.clone()));
    s.days(&mut w, 60, 64, |w, s, d| {
        if d == 62 {
            let r = w.submit(Command::SetRentRule {
                village: VillageId(0),
                affordable: false,
            });
            s.note(w, said(&r));
            s.panel(w);
        }
    });
    let hh = s.household(&w);
    let home = w.households[hh.index()].home;
    rep.push(
        "Family: council homes are kept for households in temporary accommodation",
        held.as_ref().is_some_and(|h| h.len() + 1 == west_homes.len()),
        format!(
            "{} of the {} new council homes left for anyone else while the family waited (one kept for them)",
            held.as_ref().map_or(0, |h| h.len()),
            west_homes.len()
        ),
    );
    let market = w.home_type(home).rent_pm() * 12 * AFFORDABLE_PCT / 100 / 52;
    rep.push(
        "Family: rehoused in the first council home, at Affordable Rent on a new let",
        west_homes.contains(&home)
            && w.is_council_home(home)
            && w.placement_of(hh).is_none()
            && w.housing.book.from_ta == 1
            && w.council_rent_p(home) == market,
        format!(
            "now at {}: rent {} (80% of {} a week), kept after the rule went back to social rent; the other new home's rent {}",
            w.place(home).name,
            money(w.council_rent_p(home)),
            money(w.home_type(home).rent_pm() * 12 / 52),
            west_homes
                .iter()
                .find(|p| **p != home)
                .map_or("-".into(), |p| money(w.council_rent_p(*p)))
        ),
    );
    // The twin, loaded on day 14 with the case open, runs the same.
    if let Some(mut t) = twin {
        let mut ts = Story::new("twin", &t, h);
        ts.people = s.people.clone();
        ts.lead = s.lead;
        ts.days(&mut t, 14, 59, |_, _, _| {});
        let mut w2 = World::load_string(&w.save_string()).expect("reload");
        w2.run_until(w.tick + TICKS_PER_DAY);
        w.run_until(w.tick + TICKS_PER_DAY);
        rep.push(
            "Saves: a world saved mid-case runs on the same, and reloads exactly",
            ts.cases.iter().map(|c| (c.stage, c.next)).collect::<Vec<_>>()
                == s.cases.iter().filter(|c| c.opened > 0).map(|c| (c.stage, c.next)).collect::<Vec<_>>()
                && w2.state_hash() == w.state_hash(),
            format!(
                "twin from day 14 saw the same {} stages; reloaded on day 64 and ran a day: hashes {:016x} / {:016x}",
                ts.cases.len(),
                w.state_hash(),
                w2.state_hash()
            ),
        );
    }
    rep.save = save;
    rep.panel = w.housing_lines();
    rep.hash = w.state_hash();
    rep.story(s);
}

/// A family in temporary accommodation who come into money (set
/// directly): no longer in housing need, the council ends its duty with a
/// private let in the towns.
fn duty_end_story(rep: &mut HousingReport) {
    let mut w = village();
    w.submit(building("ec.terrace_pair", EAST))
        .expect("east terrace");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("A family no longer in need", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 35, |w, s, d| {
        if d == 33 {
            let hh = s.household(w);
            w.move_money(
                Account::External,
                Account::Household(hh),
                2_000_000,
                "an inheritance",
                None,
            );
            s.note(w, "they inherit £20,000 (set directly)");
        }
    });
    let ta = s
        .seen
        .iter()
        .find(|e| e.1.contains("placed in temporary accommodation at"))
        .map(|e| e.0);
    rep.push(
        "Temporary accommodation: the duty ends when a household is no longer in need",
        ta.is_some()
            && w.housing.placed.is_empty()
            && w.housing.book.left == 1
            && s.gone(&w) == s.people.len(),
        s.seen
            .iter()
            .find(|e| e.1.contains("no longer in housing need"))
            .map_or("still placed".into(), |e| {
                format!("{}: {}", fmt_hm(e.0), e.1)
            }),
    );
    rep.story(s);
}

/// A family evicted with no empty home in the village: placed in the
/// towns, the whole household walks out together; the council pays two
/// years. The prevention service could not have saved the tenancy.
fn away_story(rep: &mut HousingReport) {
    let mut w = village();
    let r = w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    });
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("A family placed in the towns", &w, h);
    s.note(&w, said(&r));
    let owed = fall_behind(&mut w, h);
    s.note(&w, format!("starts {} behind (set directly)", money(owed)));
    let start = w.tick;
    let mut home_left = Vec::new();
    s.days(&mut w, 8, 100, |w, s, _| {
        home_left.push(s.people.len() - s.gone(w));
    });
    let away = w.housing.away.clone();
    let paid = entries(
        &w,
        "temporary accommodation in the towns (out of area)",
        start,
    );
    let since = s.logged("placed in temporary accommodation in the towns");
    let together = home_left
        .windows(2)
        .all(|p| p[1] == p[0] || (p[0] == s.people.len() && p[1] == 0));
    rep.push(
        "Away: no empty home, so the towns; everyone leaves together",
        w.housing.book.away == 1 && s.gone(&w) == s.people.len() && together,
        format!(
            "placed {}; {} of {} gone, all on the same night",
            since.map_or("never".into(), fmt_hm),
            s.gone(&w),
            s.people.len()
        ),
    );
    let until = since.map(|t| t + real_days(AWAY_DAYS));
    let last = paid.last().map(|e| e.0);
    rep.push(
        "Away: the council pays £415.60 a week for two years, then stops",
        away.is_empty()
            && !paid.is_empty()
            && paid.iter().all(|e| e.1 == TA_WEEK_P)
            && until.is_some_and(|u| last.is_some_and(|l| l < u && l + 7 * TICKS_PER_DAY >= u)),
        format!(
            "{} payments of {}, the last {}; two years end {}",
            paid.len(),
            money(TA_WEEK_P),
            last.map_or("-".into(), fmt_hm),
            until.map_or("-".into(), fmt_hm)
        ),
    );
    let msg = s.logged("The prevention service could not save");
    rep.push(
        "Prevention: says once why it could not help",
        msg.is_some()
            && s.seen
                .iter()
                .filter(|e| e.1.contains("could not save"))
                .count()
                == 1,
        s.seen
            .iter()
            .find(|e| e.1.contains("could not save"))
            .map_or("no message".into(), |e| e.1.clone()),
    );
    rep.story(s);
}

/// A tenant back in work but behind on the rent from a spell without it:
/// the prevention fund clears the arrears and they keep their home.
fn fund_story(rep: &mut HousingReport) {
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    let h = pick(&w, Pick::Earner);
    let mut s = Story::new("A tenant saved by the prevention fund", &w, h);
    s.out = false;
    let lead = w.resident(s.lead);
    let wage = lead.job.map_or(0, |j| w.weekly_wage_p(j));
    let owed = fall_behind(&mut w, h) + wage;
    if let Some(x) = w.tenure.holdings.iter_mut().find(|x| x.household == h) {
        x.owed_p = owed;
    }
    s.note(
        &w,
        format!(
            "in work at {} a week; starts {} behind from a spell out of work (set directly)",
            money(wage),
            money(owed)
        ),
    );
    let start = w.tick;
    let council = w.council_of(VillageId(0));
    s.days(&mut w, 8, 40, |_, _, _| {});
    let hh = s.household(&w);
    let fund: i64 = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money
                && e.tick > start
                && e.from == council
                && e.reason.starts_with("homelessness prevention fund")
        })
        .map(|e| e.amount)
        .sum();
    let officer = entries(
        &w,
        "homelessness prevention: housing options officer",
        start,
    );
    let notice = s.stage(Stage::Notice).cloned();
    rep.push(
        "Prevention fund: clears the arrears of a household that can keep up",
        w.housing.book.saved == 1
            && notice.as_ref().is_some_and(|n| fund == n.owed_p)
            && fund == w.housing.book.fund_p
            && w.case_of(hh).is_none()
            && s.gone(&w) == 0
            && s.logged("cleared").is_some(),
        format!(
            "{} owed at notice; the fund paid {}; {}",
            notice.as_ref().map_or("-".into(), |n| money(n.owed_p)),
            money(fund),
            w.tenure_line(hh).unwrap_or_default()
        ),
    );
    rep.push(
        "Prevention service: an officer one day a week",
        !officer.is_empty() && officer.iter().all(|e| e.1 == OFFICER_WEEK_P),
        format!(
            "{} weeks at {} (NJC spinal point 25, a day a week)",
            officer.len(),
            money(OFFICER_WEEK_P)
        ),
    );
    rep.story(s);
}

/// A family that cannot keep up, with an empty council home: the
/// prevention service moves them before the bailiffs.
fn early_move_story(rep: &mut HousingReport) {
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    w.submit(building("ec.terrace_pair", WEST))
        .expect("west terrace");
    let west = w.buildings.last().map(|b| b.id).expect("terrace");
    w.submit(Command::BuyCouncilHomes { building: west })
        .expect("council homes");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("A family moved before the bailiffs", &w, h);
    let owed = fall_behind(&mut w, h);
    s.note(&w, format!("starts {} behind (set directly)", money(owed)));
    s.days(&mut w, 8, 30, |_, _, _| {});
    let hh = s.household(&w);
    let home = w.households[hh.index()].home;
    rep.push(
        "Prevention: moves a household that cannot keep up to a home it can take",
        w.housing.book.moved_early == 1
            && w.housing.book.evicted == 0
            && w.place(home).building == west
            && w.is_council_home(home)
            && w.case_of(hh).is_none(),
        format!(
            "{}; {}",
            s.seen
                .iter()
                .find(|e| e.1.contains("move from"))
                .map_or("no move".into(), |e| e.1.clone()),
            w.tenure_line(hh).unwrap_or_default()
        ),
    );
    rep.story(s);
}

/// An owner out of work: Support for Mortgage Interest after thirteen
/// paydays on Universal Credit, then (set directly) three and a half
/// months behind: the lender's claim and an outright order bound by the
/// Mortgage Charter's year; with the interest met the household keeps up
/// the payments, so the court suspends the order.
fn mortgage_story(rep: &mut HousingReport) {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("An owner kept in their home", &w, h);
    let mut first_smi = None;
    s.days(&mut w, 8, 120, |w, s, _| {
        let h = s.household(w);
        if first_smi.is_none() && w.claim_of(h).is_some_and(|c| c.smi_p > 0) {
            first_smi = w.claim_of(h).cloned();
            s.panel(w);
        }
    });
    let hh = s.household(&w);
    let x = w.holding_of(hh).cloned().expect("holding");
    let left = w.mortgage_left_p(&x);
    rep.push(
        "Mortgage interest: a loan after thirteen paydays on Universal Credit",
        first_smi
            .as_ref()
            .is_some_and(|c| c.weeks == SMI_WAIT_WEEKS + 1 && c.smi_p > 0 && c.smi_p < x.pay_p),
        first_smi.as_ref().map_or("never paid".into(), |c| {
            format!(
                "from payday {} on Universal Credit: {} a week (3.66% on up to £200,000)",
                c.weeks,
                money(c.smi_p)
            )
        }),
    );
    let smi = w.smi_owed(x.home);
    let rate = (left.min(SMI_CAP_P) as f64 * 0.0366 / 52.0).floor() as i64;
    rep.push(
        "Mortgage interest: 3.66% a year on what is owed up to £200,000",
        w.claim_of(hh).is_some_and(|c| c.smi_p == rate.min(x.pay_p)) && smi > 0,
        format!(
            "{} still owed: {} a week; the loan stands at {}",
            money(left),
            money(rate),
            money(smi)
        ),
    );
    let owed = fall_behind(&mut w, hh);
    s.note(&w, format!("now {} behind (set directly)", money(owed)));
    s.days(&mut w, 121, 160, |_, _, _| {});
    let claim = s.stage(Stage::Claim).cloned();
    let order = s.stage(Stage::Order).cloned();
    let first = s.cases.iter().find_map(|_| {
        s.seen
            .iter()
            .find(|e| e.1.contains("went to court"))
            .map(|e| e.0)
    });
    let ok = match (&claim, &order, first) {
        (Some(c), Some(o), Some(f)) => {
            c.kind == CaseKind::Mortgage
                && c.owed_p >= c.threshold_p
                && c.next == c.claimed + real_days(HEARING_DAYS)
                && o.next == (c.claimed + real_days(OUTRIGHT_DAYS)).max(f + real_days(CHARTER_DAYS))
        }
        _ => false,
    };
    rep.push(
        "Mortgage: claim at three months owed; repossession not before claim + 49 weeks or the Charter's year",
        ok,
        match (&claim, &order) {
            (Some(c), Some(o)) => format!(
                "claim {} owing {}; hearing {}; repossession booked {} (claim + 49 weeks is {}; a year from the first missed payment is {})",
                fmt_hm(c.claimed),
                money(c.owed_p),
                fmt_hm(c.next),
                fmt_hm(o.next),
                fmt_hm(c.claimed + real_days(OUTRIGHT_DAYS)),
                first.map_or("-".into(), |f| fmt_hm(f + real_days(CHARTER_DAYS)))
            ),
            _ => format!("stages {:?}", s.cases.iter().map(|c| c.stage).collect::<Vec<_>>()),
        },
    );
    rep.push(
        "Mortgage: with the interest met they keep up, so the order is suspended",
        s.stage(Stage::Suspended).is_some()
            && w.housing.book.repossessed == 0
            && s.gone(&w) == 0
            && w.case_of(hh).is_some_and(|c| c.stage == Stage::Suspended),
        s.seen
            .iter()
            .find(|e| e.1.contains("suspended"))
            .map_or("not suspended".into(), |e| {
                format!("{}: {}", fmt_hm(e.0), e.1)
            }),
    );
    rep.story(s);
}

/// An owner couple out of work with interest support who then move away
/// (set directly): the sale of the home repays the interest loan.
fn sale_story(rep: &mut HousingReport) {
    let mut w = village();
    let h = pick(&w, Pick::Couple);
    let mut s = Story::new("An owner who sells up", &w, h);
    s.days(&mut w, 8, 120, |_, _, _| {});
    let hh = s.household(&w);
    let home = w.households[hh.index()].home;
    s.panel(&w);
    let lent = w.smi_owed(home);
    let mut went = false;
    s.days(&mut w, 121, 124, |w, s, d| {
        if d == 121 {
            let hh = s.household(w);
            went = w.household_moves_away(hh, "moving for work");
            s.note(
                w,
                format!("they decide to move away for work (set directly): {went}"),
            );
        }
    });
    let sold: Vec<(Tick, i64)> = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money && e.reason == format!("sale of {}", w.place(home).name)
        })
        .map(|e| (e.tick, e.amount))
        .collect();
    let b = &w.housing.book;
    rep.push(
        "Selling up repays the mortgage interest loan",
        went && lent > 0
            && b.smi_repaid_p == b.smi_lent_p
            && b.smi_repaid_p >= lent
            && w.smi_owed(home) == 0
            && w.holding_at(home).is_none()
            && s.gone(&w) == s.people.len(),
        format!(
            "loan {} when they left; repaid {} from the sale of {} ({} sale entries)",
            money(lent),
            money(b.smi_repaid_p),
            w.place(home).name,
            sold.len()
        ),
    );
    rep.story(s);
}

/// An owner back in work after an outright order: the order is suspended;
/// out of work again, a missed payment brings the bailiffs.
fn suspended_story(rep: &mut HousingReport) {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("An owner on a suspended order", &w, h);
    let owed = fall_behind(&mut w, h);
    s.note(&w, format!("starts {} behind (set directly)", money(owed)));
    let mut back = false;
    let mut again = None;
    s.days(&mut w, 8, 120, |w, s, d| {
        let h = s.household(w);
        let stage = w.case_of(h).map(|c| c.stage);
        if !back && stage == Some(Stage::Order) {
            back = true;
            s.out = false;
            for m in s.people.clone() {
                w.residents[m.index()].seeking_work = true;
            }
            let r = w.submit(building("ec.workshop", EAST));
            s.note(w, format!("back looking for work; {}", said(&r)));
        }
        if back && again.is_none() && stage == Some(Stage::Suspended) && d % 7 == 0 {
            again = Some(d);
            s.out = true;
            s.note(w, "out of work again");
        }
    });
    let susp = s.stage(Stage::Suspended).cloned();
    let warrant = s.stage(Stage::Warrant).cloned();
    rep.push(
        "Suspended order: back on the payments before the repossession date",
        susp.is_some() && w.housing.book.suspended == 1,
        s.seen
            .iter()
            .find(|e| e.1.contains("suspended"))
            .map_or("never suspended".into(), |e| {
                format!("{}: {}", fmt_hm(e.0), e.1)
            }),
    );
    let broke = s.logged("missed a payment under a suspended order");
    rep.push(
        "Suspended order: a missed payment brings the bailiffs eight weeks later",
        warrant
            .as_ref()
            .zip(broke)
            .is_some_and(|(c, t)| c.next == t + real_days(WARRANT_DAYS))
            && s.logged("repossessed")
                .is_some_and(|b| warrant.as_ref().is_some_and(|c| b >= c.next)),
        format!(
            "missed {}; bailiffs booked {}; came {}",
            broke.map_or("never".into(), fmt_hm),
            warrant.as_ref().map_or("-".into(), |c| fmt_hm(c.next)),
            s.logged("repossessed").map_or("never".into(), fmt_hm)
        ),
    );
    rep.story(s);
}

/// A single tenant evicted with relatives in the village: with no
/// priority need, they move in with them.
fn kin_story(rep: &mut HousingReport) {
    // The Ashby tenant of 57 alone in a flat is made the parent of an adult
    // in another household (set directly: the village's founders came
    // unrelated). First the other Ashby household, a family of four in a
    // home for four: no room. Then a family with room.
    let alone = |w: &World| {
        (0..w.households.len())
            .map(|i| HouseholdId(i as u32))
            .find(|h| {
                w.households[h.index()].name == "The Ashby household"
                    && w.households[h.index()].members.len() == 1
            })
    };
    let relate = |w: &mut World, parent: ResidentId, child: ResidentId| {
        w.residents[parent.index()].kin.push(Kin {
            who: child,
            rel: Rel::Parent,
        });
        w.residents[child.index()].kin.push(Kin {
            who: parent,
            rel: Rel::Child,
        });
    };
    // No room.
    let mut w = village();
    let full = (0..w.households.len())
        .map(|i| HouseholdId(i as u32))
        .find(|f| {
            let hh = &w.households[f.index()];
            hh.name == "The Ashby household"
                && hh.members.len() > 1
                && hh.members.len() >= w.dwelling_capacity(hh.home) as usize
        });
    let (Some(h), Some(f)) = (alone(&w), full) else {
        rep.push(
            "Family: relatives take them in only with room",
            false,
            "no Ashby households",
        );
        return;
    };
    let parent = w.households[h.index()].members[0];
    let child = w.households[f.index()].members[0];
    relate(&mut w, parent, child);
    fall_behind(&mut w, h);
    let mut s = Story::new("no room", &w, h);
    s.days(&mut w, 8, 40, |_, _, _| {});
    let hh = &w.households[f.index()];
    rep.push(
        "Family: relatives take them in only with room",
        w.housing.book.with_family == 0 && w.housing.book.left == 1 && w.is_gone(parent),
        format!(
            "the other Ashby household is {} in a home for {}: {}",
            hh.members.len(),
            w.dwelling_capacity(hh.home),
            s.seen
                .iter()
                .find(|e| e.1.contains("left the village"))
                .map_or("did not leave".into(), |e| e.1.clone())
        ),
    );
    // Room.
    let mut w = village();
    let Some(h) = alone(&w) else {
        return;
    };
    let room = (0..w.households.len())
        .map(|i| HouseholdId(i as u32))
        .find(|f| {
            let hh = &w.households[f.index()];
            *f != h
                && hh.members.len() > 1
                && is_adult(w.resident(hh.members[0]).age)
                && hh.members.len() < w.dwelling_capacity(hh.home) as usize
        });
    let Some(f) = room else {
        rep.push(
            "Family: a single person with nowhere else moves in with relatives",
            false,
            "no family with room",
        );
        return;
    };
    let parent = w.households[h.index()].members[0];
    let child = w.households[f.index()].members[0];
    relate(&mut w, parent, child);
    let mut s = Story::new("A tenant who moves in with family", &w, h);
    s.note(
        &w,
        format!(
            "parent of the {}-year-old at {}, {} in a home for {} (set directly)",
            w.resident(child).age,
            w.place(w.households[f.index()].home).name,
            w.households[f.index()].members.len(),
            w.dwelling_capacity(w.households[f.index()].home)
        ),
    );
    let owed = fall_behind(&mut w, h);
    s.note(&w, format!("starts {} behind (set directly)", money(owed)));
    s.days(&mut w, 8, 40, |_, _, _| {});
    let now = w.resident(parent).household;
    rep.push(
        "Family: a single person with nowhere else moves in with relatives",
        w.housing.book.with_family == 1 && now == f && !w.is_gone(parent),
        format!(
            "{}; now one of {} at {}",
            s.seen
                .iter()
                .find(|e| e.1.contains("moved in with"))
                .map_or("no move".into(), |e| e.1.clone()),
            w.households[now.index()].members.len(),
            w.place(w.households[now.index()].home).name
        ),
    );
    rep.story(s);
}

fn switch_checks(rep: &mut HousingReport) {
    let mut w = blank(false);
    let r = w.submit(Command::SetHousingSupport { on: true });
    rep.push(
        "Housing support needs homes with owners",
        r.is_err(),
        said(&r),
    );
    let mut w = blank(true);
    let r1 = w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    });
    let r2 = w.submit(Command::SetRentRule {
        village: VillageId(0),
        affordable: true,
    });
    let save = w.save_string();
    let loaded = World::load_string(&save).map(|l| l.housing.on);
    rep.push(
        "Rent rules and prevention need housing support; worlds without it save as before",
        r1.is_err() && r2.is_err() && !save.contains("\nhousing") && loaded == Ok(false),
        format!("{}; {}; no housing chunk saved", said(&r1), said(&r2)),
    );
    // Council tax reduction: what the parish takes from a claimant.
    let mut w = village();
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("ctr", &w, h);
    let start = w.tick;
    s.days(&mut w, 8, 20, |_, _, _| {});
    let council = w.council_of(VillageId(0));
    let paid: Vec<i64> = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money
                && e.tick > start + 7 * TICKS_PER_DAY
                && e.reason == "council tax"
                && e.from == Account::Household(h)
                && e.to == council
        })
        .map(|e| e.amount)
        .collect();
    let ctr = w.claim_of(h).map_or(0, |c| c.ctr_p);
    let full = crate::economy::COUNCIL_TAX_P;
    rep.push(
        "Council tax reduction: 80% off for working-age claimants",
        ctr == full * CTR_WORKING_PCT / 100
            && !paid.is_empty()
            && paid.iter().all(|p| *p == full - ctr),
        format!(
            "council tax {} a week; reduction {}; the family paid {:?}",
            money(full),
            money(ctr),
            paid.iter().map(|p| money(*p)).collect::<Vec<_>>()
        ),
    );
    let total = w.housing.book.uc_p + w.housing.book.pc_p + w.housing.book.hb_p;
    rep.sums.push(format!(
        "In the village over 12 days with one family out of work: Universal Credit {}, Pension Credit {}, Housing Benefit {}, council tax reduction {}; {} in all.",
        money(w.housing.book.uc_p),
        money(w.housing.book.pc_p),
        money(w.housing.book.hb_p),
        money(w.housing.book.ctr_p),
        money(total)
    ));
}

/// In Creative the old state support stays: switching housing support on
/// changes nothing the households see.
fn creative_checks(rep: &mut HousingReport) {
    let run = |on: bool| {
        let mut w = blank(true);
        w.submit(Command::SetPublicWorks {
            mode: crate::works::WorksMode::Creative,
            grant_p: 0,
        })
        .expect("creative");
        build(&mut w);
        let r = if on {
            w.submit(Command::SetHousingSupport { on: true })
        } else {
            Ok(String::new())
        };
        w.run_until(at(8, 6, 0));
        let h = pick(&w, Pick::Family);
        let mut s = Story::new("creative", &w, h);
        s.days(&mut w, 8, 40, |_, _, _| {});
        let cash: Vec<i64> = w.households.iter().map(|h| h.cash_p).collect();
        let lines = w.housing_lines();
        (cash, w.ledger.len(), r, lines)
    };
    let (a, la, _, _) = run(false);
    let (b, lb, r, lines) = run(true);
    rep.push(
        "Creative: no benefits paperwork; households fare exactly as before",
        a == b && la == lb && r.is_ok(),
        format!(
            "{}; panel: {}",
            said(&r),
            lines.first().cloned().unwrap_or_default()
        ),
    );
}

pub fn markdown(rep: &HousingReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 48: help with housing costs, possession and homelessness ({HOUSING_NAME} v{HOUSING_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("GP-044 \"Housing policies\" (part 2): households out of work get Universal Credit or Pension Credit with help toward rent (Local Housing Allowance, the bedroom rules, the benefit cap), and owners a mortgage interest loan. What they still cannot pay builds arrears: landlords serve notice and go to court, lenders repossess, and the councils' homelessness duty takes over: a prevention service, temporary accommodation, a council home. Councils choose social or Affordable Rent for new lets. Run it: `cargo run --release -p ec_headless -- housing`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    for l in &rep.sums {
        s.push_str(&format!("\n{l}\n"));
    }
    for (title, lines) in &rep.stories {
        s.push_str(&format!("\n## {title}\n\n"));
        for l in lines {
            s.push_str(&format!("- {l}\n"));
        }
    }
    s.push_str("\n## Village panel (the family's village, day 64)\n\n");
    for l in &rep.panel {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str(&format!(
        "\nState hash (the family's village, day 64): {:016x}\n",
        rep.hash
    ));
    s
}
