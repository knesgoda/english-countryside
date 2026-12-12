//! Section 42 report: watching a distant resident (T-16).
//!
//! Brookside and Thornley (the Section 37 region) run for two days from
//! the start of their second villager year, twice from the same start. In
//! one, nobody is watched. In the other, a Thornley villager is watched
//! from the first minute to the last, and every 20 minutes someone else is
//! picked to be watched (and the longest watched let go), choosing in turn
//! people at home, at work, at school, in the towns beyond the map,
//! walking, driving, on the bus and elsewhere. At each change the person
//! is compared before, after and in the twin.

use crate::acceptance::Check;
use crate::fidelity::*;
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::codec::Enc;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use std::collections::BTreeMap;

pub const FIDELITY_NAME: &str = "t16-watch";
pub const FIDELITY_VERSION: u32 = 1;
pub const SEED: u64 = 0xEC37_0001;
pub const FIRST_DAY: u64 = 29;
/// Two days.
pub const DAYS: u64 = 2;
/// Someone else is picked this often.
pub const EVERY: Tick = 20 * TICKS_PER_MINUTE;
/// Besides the pinned villager, at most this many are watched at once.
pub const ROTATING: usize = 4;
/// The whole worlds are compared this often.
pub const COMPARE_EVERY: Tick = 2 * TICKS_PER_HOUR;
/// The save is made at this moment.
pub const SAVE_AT: Tick = 30 * 86_400 - 86_400 + 12 * TICKS_PER_HOUR;

/// States to watch people in, in turn.
pub const KINDS: [&str; 9] = [
    "walking",
    "driving",
    "in the towns, beyond the map",
    "at work",
    "on the bus",
    "at school",
    "at home",
    "driving beyond the map",
    "elsewhere in the village",
];

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// What a person is doing, in a word, for choosing and counting.
pub fn kind(w: &World, r: ResidentId) -> &'static str {
    let res = w.resident(r);
    match &res.state {
        ResState::At(p) if w.is_region(*p) => "in the towns, beyond the map",
        ResState::At(p) if *p == res.home => "at home",
        ResState::At(p) if res.job.is_some_and(|j| w.jobs[j.index()].place == *p) => "at work",
        ResState::At(p) if res.school == Some(*p) => "at school",
        ResState::At(_) => "elsewhere in the village",
        ResState::Walking(_) => "walking",
        ResState::Driving(_) => {
            if w.drive_pos(r, w.tick).1 {
                "driving"
            } else {
                "driving beyond the map"
            }
        }
        ResState::Riding { .. } => "on the bus",
        ResState::Train { .. } => "on the train",
        ResState::Line { .. } => "on the metro or a tram",
        ResState::WithCart { .. } => "with a handcart",
        ResState::Care { .. } | ResState::Patient { .. } => "in care",
        ResState::Crew { .. } => "with the fire engine",
        ResState::Gone => "gone",
    }
}

/// Everything about a person that watching must not change: their whole
/// record (schedule, itinerary and what is done of it, family, state and
/// trip), their household (members, cash, larder), where they are and
/// what they are doing.
pub fn snapshot(w: &World, r: ResidentId) -> String {
    let res = w.resident(r);
    let mut e = Enc::new();
    e.put(res);
    e.put(&w.households[res.household.index()]);
    let p = w.resident_pos(r);
    format!("{}|{}|{},{}", e.finish(), w.doing_now(r), p.x, p.y)
}

/// One change of watch, checked.
#[derive(Clone, Debug)]
pub struct Change {
    pub at: Tick,
    pub who: ResidentId,
    pub watch: bool,
    pub kind: &'static str,
    /// The person the same just before, just after, and in the twin.
    pub same_after: bool,
    pub same_twin: bool,
    /// What the watch said.
    pub said: String,
    /// The detail shown while watched (promotions only), and whether it
    /// agrees with the world.
    pub detail: Vec<String>,
    pub detail_true: bool,
}

#[derive(Clone)]
pub struct Run {
    pub a: World,
    pub b: World,
    pub pinned: ResidentId,
    pub changes: Vec<Change>,
    /// (moment, the worlds the same apart from the watch record, the pinned
    /// villager still watched and shown in detail).
    pub compares: Vec<(Tick, bool, bool)>,
    pub mid_save: String,
    pub mid_next: usize,
    pub start_tick: Tick,
}

/// The Thornley villager to watch throughout: the first adult there with
/// a job, preferring one whose work is in Brookside or the towns.
pub fn pinned_villager(w: &World) -> Option<ResidentId> {
    let in_thornley = |r: &Resident| w.village_of_household(r.household).0 == 1;
    let away = |r: &Resident| {
        r.job.is_some_and(|j| {
            let p = w.jobs[j.index()].place;
            w.is_region(p) || w.village_of_place(p).0 != 1
        })
    };
    let alive = |r: &Resident| r.state != ResState::Gone && r.age >= 18;
    w.residents
        .iter()
        .find(|r| alive(r) && in_thornley(r) && away(r))
        .or_else(|| {
            w.residents
                .iter()
                .find(|r| alive(r) && in_thornley(r) && r.job.is_some())
        })
        .map(|r| r.id)
}

pub fn start() -> World {
    let mut w = crate::soak::region(SEED, false).w;
    w.run_until(at(FIRST_DAY, 6, 0));
    w
}

fn moments(from: Tick) -> Vec<Tick> {
    let end = from + DAYS * 86_400;
    (0..)
        .map(|i| from + i * EVERY)
        .take_while(|t| *t < end)
        .collect()
}

/// Whether the detail shown agrees with the world.
fn detail_true(w: &World, r: ResidentId, d: &[String]) -> bool {
    let res = w.resident(r);
    let now_ok = d
        .iter()
        .any(|l| *l == format!("Now: {}", w.doing_now(r).replace("\n  ", "; ")));
    let p = w.resident_pos(r);
    let pos_line = format!(
        "Position: {:.3} m east, {:.3} m north",
        p.x as f64 / 1000.0,
        p.y as f64 / 1000.0
    );
    let beyond = d.iter().any(|l| l.starts_with("Position: beyond the map"));
    // Beyond the map by the position queries themselves: a vehicle with no
    // place on the map, or a place in the towns.
    let on_map = match &res.state {
        ResState::At(pl) => !w.is_region(*pl),
        ResState::Driving(_) => w.drive_pos(r, w.tick).1,
        ResState::Riding { bus, .. } => w.bus_pos_at(*bus, w.tick).is_some(),
        ResState::Train { run, .. } => w.train_pos_at(*run, w.tick).is_some(),
        ResState::Care { .. } => w.care_pos_at(r, w.tick).is_some(),
        ResState::Patient { .. } => w.patient_pos_at(r, w.tick).is_some(),
        ResState::Crew { .. } => w.crew_pos_at(r, w.tick).is_some(),
        _ => true,
    };
    let pos_ok = if on_map {
        d.contains(&pos_line)
    } else {
        beyond
    };
    // A walker's distance along the way puts them where they are drawn.
    let way_ok = match (&res.state, w.way_along(r)) {
        (ResState::Walking(t), Some((done, total, _))) => {
            done <= total && w.graph.pos_along_route(&t.route, done) == p
        }
        _ => true,
    };
    let steps = d.iter().filter(|l| l.starts_with("  ")).count();
    now_ok && pos_ok && way_ok && steps == res.itinerary.len()
}

/// The changes at moment `t` in the watched world `b`, checked against the
/// twin `a` when there is one.
fn changes_at(
    b: &mut World,
    mut a: Option<&mut World>,
    i: usize,
    pinned: ResidentId,
    out: &mut Vec<Change>,
) {
    // Let the longest watched go.
    let rotating: Vec<ResidentId> = b
        .fidelity
        .watched
        .iter()
        .copied()
        .filter(|r| *r != pinned)
        .collect();
    let mut cmds = Vec::new();
    if rotating.len() >= ROTATING {
        cmds.push((rotating[0], false));
    }
    // Pick someone in this turn's state, else in any state not watched.
    let want = KINDS[i % KINDS.len()];
    let free = |w: &World, r: &Resident| r.state != ResState::Gone && !w.is_watched(r.id);
    let pick = b
        .residents
        .iter()
        .filter(|r| free(b, r))
        .find(|r| kind(b, r.id) == want)
        .or_else(|| {
            let n = b.residents.len().max(1);
            (0..n)
                .map(|k| &b.residents[(i * 7 + k) % n])
                .find(|r| free(b, r))
        })
        .map(|r| r.id);
    if let Some(r) = pick {
        cmds.push((r, true));
    }
    for (who, watch) in cmds {
        let before = snapshot(b, who);
        let twin = a.as_deref_mut().map(|a| snapshot(a, who));
        let k = kind(b, who);
        let cmd = if watch {
            Command::Watch { resident: who }
        } else {
            Command::Unwatch { resident: who }
        };
        let said = match b.submit(cmd) {
            Ok(s) => s,
            Err(e) => format!("REFUSED {e}"),
        };
        let after = snapshot(b, who);
        let detail = if watch { b.watch_detail(who) } else { vec![] };
        let ok = !watch || detail_true(b, who, &detail);
        out.push(Change {
            at: b.tick,
            who,
            watch,
            kind: k,
            same_after: before == after,
            same_twin: twin.is_none_or(|t| t == before),
            said,
            detail,
            detail_true: ok,
        });
    }
}

const SKIP: [&str; 2] = ["journal", "fidelity"];

pub fn two_days() -> Run {
    let mut a = start();
    let mut b = a.clone();
    let start_tick = b.tick;
    let pinned = pinned_villager(&b).expect("a Thornley villager with a job");
    let mut changes = Vec::new();
    // The pinned villager, from the first minute.
    {
        let before = snapshot(&b, pinned);
        let k = kind(&b, pinned);
        let said = match b.submit(Command::Watch { resident: pinned }) {
            Ok(s) => s,
            Err(e) => format!("REFUSED {e}"),
        };
        let detail = b.watch_detail(pinned);
        changes.push(Change {
            at: b.tick,
            who: pinned,
            watch: true,
            kind: k,
            same_after: before == snapshot(&b, pinned),
            same_twin: before == snapshot(&a, pinned),
            said,
            detail_true: detail_true(&b, pinned, &detail),
            detail,
        });
    }
    let mut compares = Vec::new();
    let mut mid_save = String::new();
    let mut mid_next = 0;
    let ms = moments(start_tick + EVERY);
    for (i, &t) in ms.iter().enumerate() {
        a.run_until(t);
        b.run_until(t);
        if (t - start_tick).is_multiple_of(COMPARE_EVERY) {
            let same = a.hash_without(&SKIP) == b.hash_without(&SKIP);
            let pinned_ok = b.tier_of(pinned) == Tier::Micro
                && detail_true(&b, pinned, &b.watch_detail(pinned));
            compares.push((t, same, pinned_ok));
        }
        changes_at(&mut b, Some(&mut a), i, pinned, &mut changes);
        if t == SAVE_AT {
            mid_save = b.save_string();
            mid_next = i + 1;
        }
    }
    let end = start_tick + DAYS * 86_400;
    a.run_until(end);
    b.run_until(end);
    // Let everyone go at the end.
    for who in b.fidelity.watched.clone() {
        let before = snapshot(&b, who);
        let k = kind(&b, who);
        let said = match b.submit(Command::Unwatch { resident: who }) {
            Ok(s) => s,
            Err(e) => format!("REFUSED {e}"),
        };
        changes.push(Change {
            at: b.tick,
            who,
            watch: false,
            kind: k,
            same_after: before == snapshot(&b, who),
            same_twin: before == snapshot(&a, who),
            said,
            detail: vec![],
            detail_true: true,
        });
    }
    Run {
        a,
        b,
        pinned,
        changes,
        compares,
        mid_save,
        mid_next,
        start_tick,
    }
}

/// Loads the save made at `SAVE_AT` and does the rest as [`two_days`] did.
pub fn replay_from_mid(r: &Run) -> Result<World, String> {
    let mut w = World::load_string(&r.mid_save).map_err(|e| format!("{e:?}"))?;
    let ms = moments(r.start_tick + EVERY);
    let mut sink = Vec::new();
    for (i, &t) in ms.iter().enumerate().skip(r.mid_next) {
        w.run_until(t);
        changes_at(&mut w, None, i, r.pinned, &mut sink);
    }
    w.run_until(r.start_tick + DAYS * 86_400);
    for who in w.fidelity.watched.clone() {
        w.submit(Command::Unwatch { resident: who })?;
    }
    Ok(w)
}

#[derive(Clone, Debug, Default)]
pub struct FidelityReport {
    pub checks: Vec<Check>,
    pub kinds: Vec<(String, u32, u32)>,
    pub changes: Vec<String>,
    pub details: Vec<(String, Vec<String>)>,
    pub pinned_detail: Vec<String>,
    pub panel: Vec<String>,
    pub save: String,
}

impl FidelityReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> FidelityReport {
    let mut rep = FidelityReport::default();
    let r = two_days();
    let b = &r.b;
    let name = |who: ResidentId| b.resident(who).name.clone();
    // 1. Nothing about the person changes.
    let n = r.changes.len();
    let after = r.changes.iter().filter(|c| c.same_after).count();
    let twin = r.changes.iter().filter(|c| c.same_twin).count();
    let refused: Vec<&Change> = r
        .changes
        .iter()
        .filter(|c| c.said.starts_with("REFUSED"))
        .collect();
    let promotions = r.changes.iter().filter(|c| c.watch).count();
    rep.checks.push(check(
        "watching and unwatching a person changes nothing about them",
        n > 100 && after == n && twin == n && refused.is_empty(),
        format!(
            "{n} changes ({promotions} watched, {} let go) over two days: the person's whole record (schedule, itinerary and what is done of it, family, where they are, their trip), their household (members, cash, larder), their position and what they are doing were the same just before and just after in {after} of {n}, and the same as in the twin nobody watched in {twin} of {n}; {} refused",
            n - promotions,
            refused.len()
        ),
    ));
    // 2. In every state.
    let mut kinds: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for c in &r.changes {
        let e = kinds.entry(c.kind).or_default();
        if c.watch {
            e.0 += 1;
        } else {
            e.1 += 1;
        }
    }
    rep.kinds = kinds
        .iter()
        .map(|(k, (p, d))| (k.to_string(), *p, *d))
        .collect();
    let needed = [
        "walking",
        "driving",
        "in the towns, beyond the map",
        "at work",
        "at home",
        "at school",
    ];
    let missing: Vec<&str> = needed
        .iter()
        .copied()
        .filter(|k| !kinds.get(k).is_some_and(|x| x.0 > 0 && x.1 > 0))
        .collect();
    rep.checks.push(check(
        "people are watched and let go in every state they pass through",
        missing.is_empty() && kinds.len() >= 7,
        format!(
            "{} states: {}; both watched and let go in each of {}{}",
            kinds.len(),
            kinds
                .iter()
                .map(|(k, (p, d))| format!("{k} ({p} watched, {d} let go)"))
                .collect::<Vec<_>>()
                .join(", "),
            needed.join(", "),
            if missing.is_empty() {
                String::new()
            } else {
                format!("; missing {}", missing.join(", "))
            }
        ),
    ));
    // 3. The detail is true.
    let promoted: Vec<&Change> = r.changes.iter().filter(|c| c.watch).collect();
    let true_detail = promoted.iter().filter(|c| c.detail_true).count();
    let beyond = promoted
        .iter()
        .filter(|c| {
            c.detail
                .iter()
                .any(|l| l.starts_with("Position: beyond the map"))
        })
        .count();
    let along = promoted
        .iter()
        .filter(|c| {
            c.detail
                .iter()
                .any(|l| l.starts_with("On ") && l.contains(" m done"))
        })
        .count();
    rep.checks.push(check(
        "a watched person is shown in full detail, and the detail is true",
        true_detail == promoted.len() && beyond > 0 && along > 0,
        format!(
            "{true_detail} of {} shown as they are: what they are doing, where they are to the millimetre (or beyond the map, {beyond} times), how far along their road or path ({along} times, each walker exactly where their distance puts them), and every step of their day",
            promoted.len()
        ),
    ));
    // 4. The pinned villager.
    let pinned_ok = r.compares.iter().all(|c| c.2);
    let pinned_kinds: Vec<&str> = {
        let mut v: Vec<&str> = r
            .changes
            .iter()
            .filter(|c| c.who == r.pinned)
            .map(|c| c.kind)
            .collect();
        v.dedup();
        v
    };
    rep.checks.push(check(
        "a villager watched for two days stays watched and in full detail",
        pinned_ok && !r.compares.is_empty(),
        format!(
            "{} ({}) of Thornley, watched from {} to the end, checked every two hours ({} times): always watched and shown in detail; watched at the start {} and let go at the end {}",
            name(r.pinned),
            r.pinned,
            fmt_tick(r.start_tick),
            r.compares.len(),
            pinned_kinds.first().copied().unwrap_or("-"),
            pinned_kinds.last().copied().unwrap_or("-")
        ),
    ));
    // 5. The worlds are the same.
    let all_same = r.compares.iter().all(|c| c.1);
    let end_same = r.a.hash_without(&SKIP) == r.b.hash_without(&SKIP);
    rep.checks.push(check(
        "the world watched runs exactly as the world nobody watched",
        all_same && end_same && r.a.fidelity == Fidelity::default(),
        format!(
            "compared every two hours ({} times) and at the end, leaving out only the journal and the watch record: the same every time ({:016x} at the end); the twin has no watch record at all",
            r.compares.len(),
            r.b.hash_without(&SKIP)
        ),
    ));
    // 6. Save and replay.
    let ok = match replay_from_mid(&r) {
        Ok(l) => (
            l.state_hash() == r.b.state_hash() && r.mid_save.contains("\nfidelity"),
            format!(
                "saved at {} with {} watched, loaded and carried on with the same changes: {:016x} = {:016x}",
                fmt_tick(SAVE_AT),
                World::load_string(&r.mid_save)
                    .map(|w| w.fidelity.watched.len())
                    .unwrap_or(0),
                l.state_hash(),
                r.b.state_hash()
            ),
        ),
        Err(e) => (false, format!("replay failed: {e}")),
    };
    rep.checks.push(check(
        "a save made while people are watched carries on the same",
        ok.0,
        ok.1,
    ));
    // 7. Refusals.
    rep.checks.push(refusals());
    // 8. Invariants.
    let va = r.a.check_invariants();
    let vb = r.b.check_invariants();
    rep.checks.push(check(
        "invariants hold in both worlds",
        va.is_empty() && vb.is_empty(),
        format!("as it comes {va:?}; watched {vb:?}"),
    ));
    // Evidence.
    rep.changes = r
        .changes
        .iter()
        .take(40)
        .map(|c| {
            format!(
                "| {} | {} | {} | {} | {} | {} |",
                fmt_tick(c.at),
                name(c.who),
                if c.watch { "watch" } else { "let go" },
                c.kind,
                if c.same_after && c.same_twin {
                    "same"
                } else {
                    "CHANGED"
                },
                c.said.replace('\n', " ").replace('|', "/")
            )
        })
        .collect();
    let mut shown: Vec<&str> = Vec::new();
    for c in r.changes.iter().filter(|c| c.watch) {
        if !shown.contains(&c.kind) {
            shown.push(c.kind);
            rep.details.push((
                format!("{} ({}, {})", name(c.who), c.kind, fmt_tick(c.at)),
                c.detail.clone(),
            ));
        }
    }
    rep.pinned_detail = r
        .changes
        .iter()
        .find(|c| c.who == r.pinned)
        .map(|c| c.detail.clone())
        .unwrap_or_default();
    rep.save = r.mid_save.clone();
    if let Ok(w) = World::load_string(&r.mid_save) {
        rep.panel = w.watch_lines();
    }
    rep
}

fn refusals() -> Check {
    let mut w = start();
    let gone = w
        .residents
        .iter()
        .find(|r| r.state != ResState::Gone && r.age >= 70)
        .or_else(|| w.residents.iter().find(|r| r.state != ResState::Gone))
        .map(|r| r.id)
        .expect("someone");
    w.pass_away_now(gone, "old age");
    let said_gone = w.submit(Command::Watch { resident: gone });
    let unknown = w.submit(Command::Watch {
        resident: ResidentId(w.residents.len() as u32 + 5),
    });
    let alive: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .map(|r| r.id)
        .take(MAX_WATCHED + 1)
        .collect();
    let mut ninth = Ok(String::new());
    for (k, r) in alive.iter().enumerate() {
        let s = w.submit(Command::Watch { resident: *r });
        if k == MAX_WATCHED {
            ninth = s;
        }
    }
    let not = w.submit(Command::Unwatch {
        resident: alive[MAX_WATCHED],
    });
    let again = w.submit(Command::Watch { resident: alive[0] });
    let pass = said_gone
        .as_ref()
        .is_err_and(|e| e.contains("is no longer here") && e.contains("died"))
        && unknown.is_err()
        && ninth
            .as_ref()
            .is_err_and(|e| e.contains("at most 8 people"))
        && not
            .as_ref()
            .is_err_and(|e| e.contains("is not being watched"))
        && again
            .as_ref()
            .is_ok_and(|s| s.starts_with("already watching"))
        && w.fidelity.watched.len() == MAX_WATCHED;
    let f = |r: &Result<String, String>| match r {
        Ok(s) => s.clone(),
        Err(e) => format!("REFUSED {e}"),
    };
    check(
        "watching someone who has gone, someone who never was, or a ninth person is refused",
        pass,
        format!(
            "someone who died: {}; number {}: {}; a ninth: {}; letting go of someone not watched: {}; watching someone twice: {}",
            f(&said_gone),
            w.residents.len() + 5,
            f(&unknown),
            f(&ninth),
            f(&not),
            f(&again)
        ),
    )
}

pub fn markdown(rep: &FidelityReport, build: &str, wall: &str) -> String {
    let mut md = format!(
        "# Section 42: watching a distant resident ({FIDELITY_NAME} v{FIDELITY_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    );
    md.push_str("T-16 (G2): \"Watch and unwatch distant resident; promotion/demotion doesn't change actual schedule, family or completed actions.\" Brookside and Thornley run for two days from the start of their second villager year, twice from the same start. In one nobody is watched. In the other a Thornley villager is watched throughout, and every 20 minutes someone else is watched (and the longest watched let go), picked in turn at home, at work, at school, in the towns beyond the map, walking, driving, on the bus and elsewhere. Run it: `cargo run --release -p ec_headless -- watch`.\n\n");
    md.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## States people were watched and let go in\n\n| State | Watched | Let go |\n|---|---|---|\n");
    for (k, p, d) in &rep.kinds {
        md.push_str(&format!("| {k} | {p} | {d} |\n"));
    }
    md.push_str("\n## The Thornley villager as first watched\n\n");
    for l in &rep.pinned_detail {
        md.push_str(&format!("    {l}\n"));
    }
    md.push_str("\n## What watching shows, one person in each state\n");
    for (who, d) in &rep.details {
        md.push_str(&format!("\n### {who}\n\n"));
        for l in d {
            md.push_str(&format!("    {l}\n"));
        }
    }
    md.push_str("\n## The first 40 changes\n\n| When | Who | Change | Doing | Person | Said |\n|---|---|---|---|---|---|\n");
    for l in &rep.changes {
        md.push_str(l);
        md.push('\n');
    }
    md.push_str("\n## The watch list in the save\n\n");
    for l in &rep.panel {
        md.push_str(&format!("- {}\n", l.trim()));
    }
    md
}
