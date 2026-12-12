//! Section 26 report: funerals and the churchyard (heritage part 1, G1
//! decision 6).
//!
//! The lifecycle town (150 homes, seed 0xEC11FE, the `life` report's) is
//! built with a parish church beside its spine street and funerals on, and
//! runs ten villager years, checked every hour. Every death is followed by
//! a funeral about three weeks later; the family go; one in five is buried,
//! in the churchyard; the estate pays. The same town without a church holds
//! its funerals in the towns, where only family with a car or the bus can
//! go. A small world checks that nothing happens with funerals off.

use crate::acceptance::Check;
use crate::funerals::*;
use crate::model::*;
use crate::regional_report::{village, REGIONAL_SEED};
use crate::town::{build_town_with, Mix};
use crate::works::pounds;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::{year_of, Departure, YEAR_DAYS};

pub const FUNERALS_SEED: u64 = 0x00EC_11FE;
pub const FUNERALS_NAME: &str = "s26-funerals";
pub const FUNERALS_VERSION: u32 = 1;
pub const HOMES: usize = 150;
pub const YEARS: u64 = 10;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// The parish church, east of the spine street, facing it.
pub fn church() -> Command {
    Command::PlaceBuilding {
        def: "ec.church".into(),
        front: PosMm::new(284_000, -30_000, 0),
        rot: 3,
    }
}

/// The lifecycle town, with or without its church, funerals on.
pub fn town(with_church: bool) -> World {
    let (mut w, _) = build_town_with(FUNERALS_SEED, HOMES, Mix::Village, 10, |w| {
        if with_church {
            w.submit(church()).expect("church");
        }
        w.submit(Command::SetFunerals { on: true })
            .expect("funerals");
    });
    // The `life` report's bus stop beside the spine street.
    w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: PosMm::new(284_000, 12_000, 0),
        rot: 3,
    })
    .expect("bus stop");
    w
}

#[derive(Clone, Debug, Default)]
pub struct Watch {
    pub care_checks: u64,
    pub care_bad: u64,
    pub inv_checks: u64,
    pub swept_day: u64,
    pub invariants_bad: u64,
    pub end: Tick,
    /// The first funeral in church, ten minutes in: a save.
    pub snap: Option<String>,
}

/// Run `w` to the end of `YEARS` villager years after it filled, checking
/// every hour.
pub fn run_town(mut w: World, snap: bool) -> (World, Watch) {
    let start_day = w.tick / TICKS_PER_DAY + 1;
    let end_day = (year_of(start_day) + YEARS - 1) * YEAR_DAYS + 1;
    let end = at(end_day, 0, 0);
    let mut watch = Watch {
        end,
        ..Default::default()
    };
    while w.tick < end {
        let mut next = w.tick + TICKS_PER_HOUR;
        // Stop ten minutes into the first funeral in church with a family
        // of three or more, for the save.
        let mut snap_at = None;
        if snap && watch.snap.is_none() {
            if let Some(f) = w
                .funerals
                .open
                .iter()
                .filter(|f| !w.is_region(f.place) && f.mourners.len() >= 3)
                .min_by_key(|f| f.slot)
            {
                let t = f.slot + 10 * 60;
                if t > w.tick && t <= next {
                    next = t;
                    snap_at = Some(t);
                }
            }
        }
        w.run_until(next.min(end));
        watch.care_checks += 1;
        watch.care_bad += w.care_violations().len() as u64;
        // The full invariant sweep is slow; once a day.
        let day = w.tick / TICKS_PER_DAY;
        if day != watch.swept_day {
            watch.swept_day = day;
            watch.inv_checks += 1;
            if !w.check_invariants().is_empty() {
                watch.invariants_bad += 1;
            }
        }
        if snap_at == Some(w.tick) {
            watch.snap = Some(w.save_string());
        }
    }
    (w, watch)
}

#[derive(Debug, Default)]
pub struct FuneralsReport {
    pub checks: Vec<Check>,
    /// (slug, what, save)
    pub snaps: Vec<(String, String, String)>,
    /// Funerals in the church town: (name, age, died, funeral, place, rest, came/expected, paid)
    pub rows: Vec<[String; 7]>,
    pub graves: Vec<String>,
    pub hash: u64,
}

impl FuneralsReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn when(t: Tick) -> String {
    crate::health::fmt_slot(t)
}

pub fn run() -> FuneralsReport {
    let mut rep = FuneralsReport::default();

    // Off: a death and no funeral, no `funerals` chunk.
    {
        let mut w = World::blank(REGIONAL_SEED);
        w.run_until(at(1, 8, 0));
        for c in village() {
            w.submit(c).expect("village");
        }
        w.submit(Command::SetRegionalEconomy { on: true })
            .expect("regional");
        w.run_until(at(1, 20, 0));
        let who = w
            .residents
            .iter()
            .find(|r| matches!(r.state, ResState::At(p) if p == r.home))
            .map(|r| r.id)
            .expect("someone at home");
        let died = w.pass_away(who, "test");
        w.run_until(at(5, 0, 0));
        rep.checks.push(check(
            "Off by default: nothing changes in older worlds",
            died && w.funerals == Funerals::default()
                && !w.save_string().contains("\nfunerals"),
            "a death in the Section 25 village with funerals off: no funeral arranged, no `funerals` chunk in the save",
        ));
    }

    // The church town.
    let w0 = town(true);
    let church = w0
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Church)
        .map(|p| p.id);
    let on_at = w0.tick;
    let (w, watch) = run_town(w0.clone(), true);
    rep.hash = w.state_hash();
    let deaths: Vec<&ec_sim_folk::life::Archived> = w
        .life
        .archive
        .iter()
        .filter(|a| a.how == Departure::Died)
        .collect();
    let all: Vec<&Funeral> = w
        .funerals
        .done
        .iter()
        .chain(w.funerals.open.iter())
        .collect();
    let s = &w.funerals.stats;
    let open_late = w.funerals.open.iter().filter(|f| f.slot <= w.tick).count();
    rep.checks.push(check(
        "A church can be built, and it is the parish church for the town",
        church.is_some()
            && all.iter().all(|f| Some(f.place) == church),
        format!(
            "one `ec.church` placed by an ordinary command beside the spine street; {} of {} funerals held there",
            all.iter().filter(|f| Some(f.place) == church).count(),
            all.len()
        ),
    ));
    rep.checks.push(check(
        "Everyone who dies has a funeral",
        !deaths.is_empty()
            && deaths.len() == s.arranged as usize
            && deaths.iter().all(|a| all.iter().any(|f| f.who == a.who))
            && open_late == 0
            && s.held as usize + w.funerals.open.len() == s.arranged as usize,
        format!(
            "{} deaths in {YEARS} villager years, {} funerals arranged, {} held, {} still to come at the end; none overdue",
            deaths.len(),
            s.arranged,
            s.held,
            w.funerals.open.len()
        ),
    ));
    let timing_bad: Vec<&&Funeral> = all
        .iter()
        .filter(|f| f.slot != first_slot(f.died + FUNERAL_GAP))
        .collect();
    let gaps: Vec<Tick> = all.iter().map(|f| f.slot - f.died).collect();
    rep.checks.push(check(
        "About three weeks after the death, on a weekday at 11:00 or 13:30",
        timing_bad.is_empty() && !gaps.is_empty(),
        format!(
            "every funeral at the first weekday 11:00 or 13:30 at least {} h {} min after the death (three weeks at a villager year every 28 days); waits {} h to {} h",
            FUNERAL_GAP / 3600,
            FUNERAL_GAP % 3600 / 60,
            gaps.iter().min().copied().unwrap_or(0) / 3600,
            gaps.iter().max().copied().unwrap_or(0) / 3600
        ),
    ));
    // Mourners: family only, adults and teenagers; who came, and why not.
    let held: Vec<&Funeral> = w.funerals.done.iter().collect();
    let mut not_family = 0;
    let mut young = 0;
    let mut missed_no_reason = 0;
    let mut took_off = 0;
    let mut teens_school = 0;
    let mut reasons: std::collections::BTreeMap<String, u32> = Default::default();
    for f in &held {
        let dead = w.resident(f.who);
        let FuneralState::Held { came, missed, .. } = &f.state else {
            continue;
        };
        for m in &f.mourners {
            let r = w.resident(*m);
            let family = dead.kin_of(*m).is_some()
                || r.kin_of(f.who).is_some()
                || deaths
                    .iter()
                    .any(|a| a.who == f.who && r.household == a.household);
            if !family {
                not_family += 1;
            }
            if needs_escort(r.age) {
                young += 1;
            }
        }
        let day = f.slot / TICKS_PER_DAY + 1;
        let wd = crate::daily::weekday(day);
        for m in came {
            let r = w.resident(*m);
            if let Some(j) = r.job {
                let j = &w.jobs[j.index()];
                let tod = f.slot % TICKS_PER_DAY;
                if j.holder == Some(*m) && j.works_on(wd) && j.start_tod <= tod && tod < j.end_tod {
                    took_off += 1;
                }
            }
            if !is_adult(r.age) && r.school.is_some() {
                teens_school += 1;
            }
        }
        for (_, why) in missed {
            if why.is_empty() {
                missed_no_reason += 1;
            }
            *reasons.entry(why.clone()).or_default() += 1;
        }
    }
    let top: Vec<String> = reasons
        .iter()
        .map(|(k, v)| format!("{v}: \"{k}\""))
        .collect();
    rep.checks.push(check(
        "The family go: the household and relatives, adults and teenagers",
        s.expected > 0 && s.came * 10 >= s.expected * 7 && not_family == 0 && young == 0 && missed_no_reason == 0,
        format!(
            "{} of {} family expected were in church when the service began ({}%); every one a relative or of the household, none a young child; those who were not there, and why: {}",
            s.came,
            s.expected,
            (s.came * 100).checked_div(s.expected).unwrap_or(0),
            if top.is_empty() { "none".into() } else { top.join("; ") }
        ),
    ));
    rep.checks.push(check(
        "Mourners take the time off work, and teenagers miss school for it",
        took_off > 0,
        format!(
            "{took_off} mourner(s) were in church during their working hours (a day off), {teens_school} teenager(s) on a school day"
        ),
    ));
    // Burial or cremation.
    let n = 20_000u32;
    let drawn = (0..n)
        .filter(|i| buried(FUNERALS_SEED ^ 0x5A5A, ResidentId(*i)))
        .count() as u32;
    let rate = drawn as f64 * 100.0 / n as f64;
    let buried_n = all.iter().filter(|f| f.burial).count();
    rep.checks.push(check(
        "One in five is buried; the rest are cremated in the towns",
        (rate - 19.75).abs() <= 1.0 && s.cremated + s.buried_churchyard + s.buried_towns == s.held,
        format!(
            "{drawn} of {n} draws buried ({rate:.2}%; 19.75% expected from a cremation rate of 80.25%); in the town {} of {} funerals were burials: {} in the churchyard, {} in the towns' cemetery; {} cremated",
            buried_n,
            all.len(),
            s.buried_churchyard,
            s.buried_towns,
            s.cremated
        ),
    ));
    // Graves.
    let mut graves_ok = true;
    for f in &held {
        if let Some(Rest::Churchyard { church, grave }) = f.rest {
            let g = w
                .funerals
                .graves
                .iter()
                .find(|g| g.church == church && g.number == grave);
            graves_ok &= g.is_some_and(|g| {
                g.buried.iter().any(|b| {
                    b.who == f.who && b.name == f.name && b.age == f.age && b.died == f.died
                })
            });
        }
    }
    let numbers: Vec<u32> = w.funerals.graves.iter().map(|g| g.number).collect();
    let numbered = numbers.iter().enumerate().all(|(i, n)| *n == i as u32 + 1);
    rep.checks.push(check(
        "Each burial in the churchyard has a grave with their name, age and date",
        graves_ok && numbered && (s.buried_churchyard == 0 || !w.funerals.graves.is_empty()),
        format!(
            "{} grave(s) dug, numbered 1 to {}, of room for about {} ({} m², {} graves a hectare); every churchyard burial found in its grave by resident ID",
            w.funerals.graves.len(),
            w.funerals.graves.len(),
            churchyard_graves(),
            CHURCHYARD_M2,
            GRAVES_PER_HA
        ),
    ));
    for g in &w.funerals.graves {
        let names: Vec<String> = g
            .buried
            .iter()
            .map(|b| {
                format!(
                    "{} ({}, {}, died year {})",
                    b.name,
                    b.age,
                    b.who,
                    year_of(b.died / TICKS_PER_DAY + 1)
                )
            })
            .collect();
        rep.graves
            .push(format!("Grave {}: {}", g.number, names.join("; ")));
    }
    // Paying.
    let ledger: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "funeral (from the estate)")
        .map(|e| e.amount)
        .sum();
    let priced = all.iter().all(|f| {
        let yard =
            matches!(f.rest, Some(Rest::Churchyard { .. })) || (f.rest.is_none() && f.burial);
        let base = if f.burial { BURIAL_P } else { CREMATION_P };
        let church_fee = if w.is_region(f.place) {
            0
        } else {
            CHURCH_SERVICE_P
        };
        let want = base + church_fee + if yard { CHURCHYARD_BURIAL_P } else { 0 };
        f.cost_p == want && f.estate_p + f.others_p == f.cost_p
    });
    let paid_full = all.iter().filter(|f| f.others_p == 0).count();
    rep.checks.push(check(
        "The estate pays for the funeral, and the ledger agrees",
        ledger == s.paid_p && priced && s.paid_p > 0,
        format!(
            "{} paid from estates (ledger {}), {} met by family beyond the village or a Funeral Expenses Payment; {} of {} estates paid in full; each bill a simple cremation (£3,518) or burial (£4,758), plus £244 for the service in church and £390 for a churchyard burial",
            pounds(s.paid_p),
            pounds(ledger),
            pounds(s.others_p),
            paid_full,
            all.len()
        ),
    ));
    rep.checks.push(check(
        "Nobody is left alone or lost on the way, all ten years",
        watch.care_bad == 0 && watch.invariants_bad == 0,
        format!(
            "{} hourly checks: {} children found without an adult; {} daily invariant sweeps: {} broken",
            watch.care_checks, watch.care_bad, watch.inv_checks, watch.invariants_bad
        ),
    ));
    for f in &held {
        let FuneralState::Held { came, .. } = &f.state else {
            continue;
        };
        rep.rows.push([
            format!("{} ({})", f.name, f.age),
            when(f.died),
            when(f.slot),
            w.place(f.place).name.clone(),
            f.rest.map(|r| w.rest_text(r)).unwrap_or_default(),
            format!("{} of {}", came.len(), f.mourners.len()),
            pounds(f.estate_p),
        ]);
    }
    if let Some(save) = &watch.snap {
        rep.snaps.push((
            "service".into(),
            "ten minutes into the first funeral in church with a family of three or more".into(),
            save.clone(),
        ));
    }
    // Deterministic, and the same through a save.
    {
        let (again, _) = run_town(w0.clone(), false);
        let mut a = w0.clone();
        let half = on_at + YEARS * YEAR_DAYS * TICKS_PER_DAY / 2;
        a.run_until(half);
        let mut b = World::load_string(&a.save_string()).expect("load");
        b.run_until(watch.end);
        a.run_until(watch.end);
        rep.checks.push(check(
            "Deterministic, and the same through a save half way",
            again.state_hash() == rep.hash
                && a.state_hash() == b.state_hash()
                && a.state_hash() == rep.hash,
            format!(
                "two runs: {:016x} = {:016x}; saved half way and loaded: {:016x} = {:016x}",
                rep.hash,
                again.state_hash(),
                a.state_hash(),
                b.state_hash()
            ),
        ));
    }

    // The same town with no church: funerals in the towns.
    {
        let (w, watch) = run_town(town(false), false);
        let s = &w.funerals.stats;
        let all: Vec<&Funeral> = w.funerals.done.iter().collect();
        let mut no_way = 0;
        let mut no_way_wrong = 0;
        let mut reasons: std::collections::BTreeMap<String, u32> = Default::default();
        for f in &all {
            if let FuneralState::Held { missed, .. } = &f.state {
                for (m, why) in missed {
                    *reasons.entry(why.clone()).or_default() += 1;
                    if why.starts_with("no way to the towns") {
                        no_way += 1;
                        if w.towns_reachable(*m) {
                            no_way_wrong += 1;
                        }
                    }
                }
            }
        }
        rep.checks.push(check(
            "With no church, the funeral is in the towns, and only family with a car or the bus can go",
            s.held > 0
                && s.in_towns == s.held
                && s.buried_churchyard == 0
                && s.came > 0
                && no_way_wrong == 0
                && watch.care_bad == 0,
            format!(
                "the same town without its church: {} funerals, all in the towns ({} cremated, {} buried in the towns' cemetery); {} of {} family there; {} could not go (no car, no bus); the rest who were not there, and why: {}; {} children found without an adult",
                s.held,
                s.cremated,
                s.buried_towns,
                s.came,
                s.expected,
                no_way,
                reasons
                    .iter()
                    .filter(|(k, _)| !k.starts_with("no way to the towns"))
                    .map(|(k, v)| format!("{v}: \"{k}\""))
                    .collect::<Vec<_>>()
                    .join("; "),
                watch.care_bad
            ),
        ));
    }
    rep
}

pub fn markdown(rep: &FuneralsReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# Section 26: funerals and the churchyard (heritage part 1, G1 decision 6)\n\n- Fixture: {FUNERALS_NAME} v{FUNERALS_VERSION}: the lifecycle town ({HOMES} homes, seed 0x{FUNERALS_SEED:X}) with a parish church, funerals on, {YEARS} villager years checked every hour; the same town without a church; the Section 25 village with funerals off\n- Build: {build}\n- Wall time: {wall}\n- Final state hash (church town): {:016x}\n- Checks: {pass} of {} pass\n\n",
        rep.hash,
        rep.checks.len()
    );
    md.push_str("With funerals on, everyone who dies has a funeral about three weeks later, at the parish church or, with none, in the towns. Their family go, taking the time off work; one in five is buried, in the churchyard where there is room, with a grave that keeps their name; the estate pays. Sources are in `docs/sections/sys14_funerals.md`.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## Funerals in the church town\n\n| Who | Died | Funeral | Where | Laid to rest | Family there | From the estate |\n|---|---|---|---|---|---|---|\n");
    for r in &rep.rows {
        md.push_str(&format!("| {} |\n", r.join(" | ")));
    }
    md.push_str("\n## The churchyard\n\n");
    if rep.graves.is_empty() {
        md.push_str("No graves yet.\n");
    }
    for g in &rep.graves {
        md.push_str(&format!("- {g}\n"));
    }
    if !rep.snaps.is_empty() {
        md.push_str("\n## Saves\n\n");
        for (slug, what, save) in &rep.snaps {
            md.push_str(&format!(
                "- `funerals_{slug}.ecsave` ({} KB, written by the run; not kept in the repository): {what}\n",
                save.len() / 1024
            ));
        }
    }
    md
}
