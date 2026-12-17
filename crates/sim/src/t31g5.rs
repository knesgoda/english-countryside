//! Section 70 report: harm across fidelity tiers over long runs (T-31 at
//! G5; SYS-27 G5 "performance, long-run safety rates, settings, persistence
//! and acceptance").
//!
//! Two fixtures, both new games with harm on: seed 52's rural region (two
//! villages and lanes) and the dense T-15 town of 3,000. Each lives a
//! fortnight four times from the same start: with lapses off, at the new
//! game rate, with one gap wait in five a lapse, and with every gap wait a
//! lapse. Real lapses are too rare to count in a fortnight, so the rate per
//! mile walked is measured with every gap wait a lapse and scaled back
//! (the one-in-five runs check that it scales). Then, on the region:
//! watching people and areas against a twin, a save made while a car
//! stands against the person it hit, the same hours run a second at a time,
//! a minute, five minutes and in one jump, harm off with lapses on, and
//! lapses turned off part way.

use crate::acceptance::Check;
use crate::emergency::{Hurt, NeedState, Service};
use crate::safety::{odds, LAPSE_MAX, LAPSE_PER_MILLION};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use ec_sim_logistics::contact::{Actor, Incident};
use ec_sim_logistics::traffic::MoverId;
use std::collections::BTreeMap;
use std::time::Instant;

/// Each run lives this many days.
pub const DAYS: u64 = 14;
/// The calibration runs live this long (two villager years, all seasons).
pub const CAL_DAYS: u64 = 56;
/// One gap wait in twenty a lapse: the calibration rate (few scenes at
/// once, so the traffic is hardly disturbed by them).
pub const ONE_IN_20: u32 = 50_000;
/// One gap wait in five a lapse.
pub const FIFTH: u32 = 200_000;
/// GB pedestrian casualties per billion miles walked (DfT, Reported road
/// casualties GB, pedestrian factsheet 2024): all, killed or seriously
/// injured, killed.
pub const GB_ALL: f64 = 1262.0;
pub const GB_KSI: f64 = 410.0;
pub const GB_KILLED: f64 = 27.0;
const KM_PER_MILE: f64 = 1.609_344;
/// The game's fastest speed runs 300 game seconds a second, so a game hour
/// must take under 12 s to keep up.
pub const HOUR_BUDGET_S: f64 = 12.0;
/// The tiers, save and time-step checks look at this long around the
/// region's first harmful contact.
const BEFORE: Tick = TICKS_PER_HOUR;
const AFTER: Tick = 2 * TICKS_PER_HOUR;
/// How many people are watched in the twin (the most allowed).
const WATCHED: usize = crate::fidelity::MAX_WATCHED;
/// Calls made this close to the end of a run may still be open.
const LATE: Tick = 6 * TICKS_PER_HOUR;

/// One fixture living `DAYS` at one lapse rate.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub fixture: String,
    pub per_million: u32,
    pub start: Tick,
    pub end: Tick,
    pub people: usize,
    pub wall_s: f64,
    /// The slowest game hour, seconds of wall time, and when it began.
    pub worst_hour: (f64, Tick),
    pub walked_km: u64,
    pub chances: u64,
    pub lapses: u64,
    pub bodies: u64,
    pub incidents: usize,
    pub harmful: usize,
    /// People and dogs hit: [unhurt, minor, serious, killed].
    pub people_hurt: [u64; 4],
    pub dogs_hurt: [u64; 4],
    /// Someone struck by more than one vehicle in the same second.
    pub struck_together: usize,
    /// A vehicle and someone with a second harmful incident between them
    /// within the hour.
    pub repeated: usize,
    pub cases: usize,
    pub most_open: usize,
    /// Most people and dogs in the road at once (sampled each minute).
    pub most_in_road: usize,
    /// Pair-ticks checked by the contact sweep, day by day.
    pub pair_ticks: Vec<u64>,
    /// 999 call to the first ambulance at the scene, each case (ticks).
    pub ambulance: Vec<Tick>,
    /// Help sent by the next county.
    pub aid: usize,
    /// Needs asked for before the last `LATE` hours that never arrived.
    pub unreached: usize,
    /// Cases still open that began before the last `LATE` hours.
    pub stuck: usize,
    pub first_harm: Option<Incident>,
}

impl Tally {
    pub fn casualties(&self) -> u64 {
        self.people_hurt[1] + self.people_hurt[2] + self.people_hurt[3]
    }
    pub fn ksi(&self) -> u64 {
        self.people_hurt[2] + self.people_hurt[3]
    }
}

#[derive(Clone, Debug, Default)]
pub struct T31G5Report {
    pub checks: Vec<Check>,
    pub tallies: Vec<Tally>,
    pub lines: Vec<String>,
}

impl T31G5Report {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
    fn check(&mut self, name: &str, pass: bool, detail: String) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail,
        });
    }
    fn tally(&self, fixture: &str, pm: u32) -> &Tally {
        self.tallies
            .iter()
            .find(|t| t.fixture == fixture && t.per_million == pm)
            .expect("run made")
    }
}

pub const RURAL: &str = "Seed 52's region";
pub const DENSE: &str = "The town (3,000)";

/// People still living here.
fn alive(w: &World) -> usize {
    w.residents
        .iter()
        .filter(|r| r.state != crate::model::ResState::Gone)
        .count()
}

/// `base` living `DAYS` days with lapses at `pm`, a minute at a time.
pub fn live(fixture: &str, base: &World, pm: u32, days: u64) -> (Tally, World) {
    let mut w = base.clone();
    if w.safety.per_million != pm {
        w.submit(Command::SetLapses { per_million: pm })
            .expect("a lapse rate in range");
    }
    let start = w.tick;
    let end = start + days * TICKS_PER_DAY;
    let (c0, k0) = (w.contact.incidents.len(), w.emergency.cases.len());
    let s0 = w.safety.stats.clone();
    let mut t = Tally {
        fixture: fixture.into(),
        per_million: pm,
        start,
        end,
        people: alive(&w),
        ..Default::default()
    };
    let began = Instant::now();
    let mut hour = (Instant::now(), start);
    let mut day_pairs = w.contact.stats.pair_ticks;
    while w.tick < end {
        w.run_until((w.tick + TICKS_PER_MINUTE).min(end));
        t.most_in_road = t.most_in_road.max(w.contact.exposures.len());
        let open = w.emergency.cases.iter().filter(|c| c.open()).count();
        t.most_open = t.most_open.max(open);
        if (w.tick - start).is_multiple_of(TICKS_PER_HOUR) {
            let s = hour.0.elapsed().as_secs_f64();
            if s > t.worst_hour.0 {
                t.worst_hour = (s, hour.1);
            }
            hour = (Instant::now(), w.tick);
        }
        if (w.tick - start).is_multiple_of(TICKS_PER_DAY) {
            t.pair_ticks.push(w.contact.stats.pair_ticks - day_pairs);
            day_pairs = w.contact.stats.pair_ticks;
        }
    }
    t.wall_s = began.elapsed().as_secs_f64();
    let s = &w.safety.stats;
    t.walked_km = (s.walked_m - s0.walked_m) / 1000;
    t.chances = s.chances - s0.chances;
    t.lapses = s.lapses - s0.lapses;
    t.bodies = s.bodies - s0.bodies;
    let inc = &w.contact.incidents[c0..];
    t.incidents = inc.len();
    t.harmful = inc.iter().filter(|i| !i.harmless).count();
    t.first_harm = inc.iter().find(|i| !i.harmless).cloned();
    let mut pairs: BTreeMap<(MoverId, Actor), Tick> = BTreeMap::new();
    let mut seconds: BTreeMap<(Actor, Tick), usize> = BTreeMap::new();
    for i in inc.iter().filter(|i| !i.harmless) {
        // The same vehicle and person again within the hour: a continuing
        // contact counted twice (the same car on another day is another
        // contact).
        if let Some(last) = pairs.insert((i.vehicle, i.actor), i.at) {
            if i.at < last + TICKS_PER_HOUR {
                t.repeated += 1;
            }
        }
        *seconds.entry((i.actor, i.at)).or_default() += 1;
    }
    t.struck_together = seconds.values().filter(|n| **n > 1).count();
    let cases = &w.emergency.cases[k0..];
    t.cases = cases.len();
    for c in cases {
        for x in c.casualties.iter().filter(|x| x.incident.is_some()) {
            let k = match x.hurt {
                Hurt::Unhurt => 0,
                Hurt::Minor => 1,
                Hurt::Serious => 2,
                Hurt::Fatal => 3,
            };
            match x.actor {
                Actor::Resident(_) => t.people_hurt[k] += 1,
                Actor::Dog(_) => t.dogs_hurt[k] += 1,
            }
        }
        let call = c.reported.unwrap_or(c.at);
        if let Some(a) = c
            .needs
            .iter()
            .filter(|n| matches!(n.service, Service::Ambulance | Service::Medical))
            .filter_map(|n| n.arrived)
            .min()
        {
            t.ambulance.push(a.saturating_sub(call));
        }
        for n in &c.needs {
            if n.unit.is_some_and(|u| w.is_aid(u)) {
                t.aid += 1;
            }
            if n.asked + LATE <= end && n.arrived.is_none() && n.state != NeedState::Done {
                t.unreached += 1;
            }
        }
        if c.open() && c.at + LATE <= end {
            t.stuck += 1;
        }
    }
    (t, w)
}

fn pct(n: u64, of: u64) -> String {
    if of == 0 {
        return "-".into();
    }
    format!("{:.1}%", n as f64 * 100.0 / of as f64)
}

fn mins(t: Tick) -> String {
    format!("{:.0} min", t as f64 / TICKS_PER_MINUTE as f64)
}

/// Casualties per billion miles walked at lapse rate `to`, scaled from a
/// run at rate `at` (`n` hurt over `km` walked).
pub fn per_bn_miles(n: u64, km: u64, at: u32, to: u32) -> f64 {
    if km == 0 || at == 0 {
        return 0.0;
    }
    n as f64 / km as f64 * KM_PER_MILE * 1e9 * to as f64 / at as f64
}

/// The journal entries `w` has had since `base`, given again to `base`
/// at their ticks, up to `end`: the state hash.
pub fn replay(base: &World, w: &World, end: Tick) -> u64 {
    let mut r = base.clone();
    for e in &w.journal[base.journal.len()..] {
        r.run_until(e.tick);
        let _ = r.submit(e.command.clone());
    }
    r.run_until(end);
    r.state_hash()
}

/// Everything that says what happened to people, for twins.
fn outcome(w: &World) -> String {
    format!(
        "{:?}|{:?}|{:?}|{:?}",
        w.contact.incidents, w.emergency.cases, w.emergency.stats, w.safety.stats
    )
}

pub fn run() -> T31G5Report {
    let mut r = T31G5Report::default();
    let region = crate::t30g5::settled_region();
    let town = crate::t30g5::settled_town(crate::t30g5::TOWN_SIZE);
    let days = |pm: u32| if pm == ONE_IN_20 { CAL_DAYS } else { DAYS };
    // The town's runs four at a time (the long one alone), the region's
    // after.
    let lanes: [&[u32]; 4] = [
        &[ONE_IN_20],
        &[LAPSE_MAX],
        &[FIFTH],
        &[0, LAPSE_PER_MILLION],
    ];
    let towns: Vec<Tally> = std::thread::scope(|s| {
        let hs: Vec<_> = lanes
            .iter()
            .map(|pms| {
                let town = &town;
                s.spawn(move || {
                    pms.iter()
                        .map(|pm| live(DENSE, town, *pm, days(*pm)).0)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter()
            .flat_map(|h| h.join().expect("town run"))
            .collect()
    });
    let mut every_gap_region = None;
    for pm in [0, LAPSE_PER_MILLION, ONE_IN_20, FIFTH, LAPSE_MAX] {
        let (t, w) = live(RURAL, &region, pm, days(pm));
        if pm == LAPSE_MAX {
            every_gap_region = Some(w);
        }
        r.tallies.push(t);
    }
    r.tallies.extend(towns);
    report(
        &mut r,
        &region,
        &town,
        every_gap_region.as_ref().expect("run"),
    );
    r
}

fn report(r: &mut T31G5Report, region: &World, town: &World, region_all: &World) {
    // 1. The fixtures.
    let fx = |w: &World| {
        format!(
            "{} people, {} roads, harm {}, lapses {} kerbs",
            alive(w),
            w.roads.len(),
            if w.emergency.harm { "on" } else { "off" },
            odds(w.safety.per_million)
        )
    };
    r.check(
        "A rural and a dense fixture, both new games: harm on and lapses at the new-game rate",
        [region, town]
            .iter()
            .all(|w| w.emergency.harm && w.safety.per_million == LAPSE_PER_MILLION)
            && crate::scale::new_game_systems().contains(&Command::SetLapses {
                per_million: LAPSE_PER_MILLION,
            }),
        format!(
            "{RURAL} from {}: {}. {DENSE} from {}: {}. New games: SetLapses {LAPSE_PER_MILLION} (lapses {} kerbs where people wait for a gap)",
            fmt_tick(region.tick),
            fx(region),
            fmt_tick(town.tick),
            fx(town),
            odds(LAPSE_PER_MILLION)
        ),
    );

    // 2. Nobody hurt without a lapse.
    let off: Vec<Tally> = [RURAL, DENSE]
        .iter()
        .map(|f| r.tally(f, 0).clone())
        .collect();
    r.check(
        "With lapses off, a fortnight of ordinary traffic hurts nobody in either fixture (people wait for gaps, drivers give way)",
        off.iter()
            .all(|t| t.harmful == 0 && t.chances == 0 && t.lapses == 0),
        off.iter()
            .map(|t| {
                format!(
                    "{}: {} contacts, {} harmful, no lapse drawn ({} chances)",
                    t.fixture, t.incidents, t.harmful, t.chances
                )
            })
            .collect::<Vec<_>>()
            .join(". "),
    );

    // 3. Calibrated per mile walked.
    let cal: Vec<Tally> = [RURAL, DENSE]
        .iter()
        .map(|f| r.tally(f, ONE_IN_20).clone())
        .collect();
    let (n, km) = cal
        .iter()
        .fold((0, 0), |a, t| (a.0 + t.casualties(), a.1 + t.walked_km));
    let (ksi, killed) = cal
        .iter()
        .fold((0, 0), |a, t| (a.0 + t.ksi(), a.1 + t.people_hurt[3]));
    let rate = per_bn_miles(n, km, ONE_IN_20, LAPSE_PER_MILLION);
    let each = cal
        .iter()
        .map(|t| {
            format!(
                "{}: {} km walked, {} of {} gap waits a lapse, {} hurt ({} per lapse), {:.0} per billion miles",
                t.fixture,
                t.walked_km,
                t.lapses,
                t.chances,
                t.casualties(),
                pct(t.casualties(), t.lapses),
                per_bn_miles(t.casualties(), t.walked_km, ONE_IN_20, LAPSE_PER_MILLION)
            )
        })
        .collect::<Vec<_>>()
        .join(". ");
    r.check(
        "At the new-game rate, people on foot are hurt about as often per mile walked as in Great Britain (DfT 2024: 1,262 per billion miles)",
        (rate / GB_ALL - 1.0).abs() <= 0.25,
        format!(
            "{CAL_DAYS} days with one gap wait in 20 a lapse, scaled to {} kerbs: {rate:.0} per billion miles over both fixtures ({n} hurt over {km} km). {each}",
            odds(LAPSE_PER_MILLION)
        ),
    );

    // 4. How it scales: the harm per lapse falls as more people lapse
    // (scenes hold the traffic that would have hit the next), so the rate
    // is set from the fewest lapses that can be counted.
    let per = |pm: u32| -> (u64, u64, u64) {
        [RURAL, DENSE].iter().fold((0, 0, 0), |a, f| {
            let t = r.tally(f, pm);
            (a.0 + t.lapses, a.1 + t.chances, a.2 + t.casualties())
        })
    };
    let mut ok = true;
    let mut parts = Vec::new();
    let mut prev: Option<(f64, f64)> = None;
    for pm in [ONE_IN_20, FIFTH, LAPSE_MAX] {
        let (l, c, h) = per(pm);
        let share = l as f64 / c.max(1) as f64;
        let want = pm as f64 / LAPSE_MAX as f64;
        // The share drawn: within four binomial spreads of the chance.
        let spread = (c.max(1) as f64 * want * (1.0 - want)).sqrt() / c.max(1) as f64;
        ok &= (share - want).abs() <= 4.0 * spread + 1e-9;
        let hp = h as f64 / l.max(1) as f64;
        let sd = (hp * (1.0 - hp) / l.max(1) as f64).sqrt();
        // Never more harm per lapse with more lapsing (within three spreads).
        if let Some((p, psd)) = prev {
            ok &= hp <= p + 3.0 * (sd * sd + psd * psd).sqrt();
        }
        prev = Some((hp, sd));
        parts.push(format!(
            "{}: {l} lapses of {c} gap waits ({:.1}%), {h} hurt, {:.1}% per lapse",
            odds(pm),
            share * 100.0,
            hp * 100.0
        ));
    }
    r.check(
        "Lapses are drawn at the chance set; harm per lapse falls as more people lapse (the scenes hold traffic), so the rate is set from the rarest countable",
        ok,
        format!(
            "{}. At the game's own chance the traffic is never held by an earlier lapse, so its harm per lapse may be a little above the one-in-20 figure",
            parts.join(". ")
        ),
    );

    // 5. How badly.
    let ksi_share = ksi as f64 / n.max(1) as f64;
    let gb_ksi = GB_KSI / GB_ALL;
    r.check(
        "How badly: the share killed or seriously hurt is near GB's; the share killed is higher (every impact is at traffic speed)",
        ksi_share >= gb_ksi * 0.5 && ksi_share <= gb_ksi * 2.0,
        format!(
            "One in 20 runs: killed or seriously hurt {} (GB {:.1}%), killed {} (GB {:.1}%); per billion miles at the new-game rate: KSI {:.0} (GB 410), killed {:.0} (GB 27). Impact speeds: the traffic has no slow manoeuvres (no acceleration, creeping or turning slowdowns), where many real low-speed collisions happen",
            pct(ksi, n),
            gb_ksi * 100.0,
            pct(killed, n),
            GB_KILLED / GB_ALL * 100.0,
            per_bn_miles(ksi, km, ONE_IN_20, LAPSE_PER_MILLION),
            per_bn_miles(killed, km, ONE_IN_20, LAPSE_PER_MILLION)
        ),
    );

    // 6. At the new-game rate.
    let game: Vec<Tally> = [RURAL, DENSE]
        .iter()
        .map(|f| r.tally(f, LAPSE_PER_MILLION).clone())
        .collect();
    let mut ok = true;
    let mut parts = Vec::new();
    for t in &game {
        let e = t.chances as f64 * LAPSE_PER_MILLION as f64 / 1e6;
        ok &= (t.lapses as f64) <= e + 4.0 * e.sqrt() + 3.0 && t.unreached == 0 && t.stuck == 0;
        parts.push(format!(
            "{}: {} lapses of {} gap waits ({e:.1} expected), {} hurt, {} km walked",
            t.fixture,
            t.lapses,
            t.chances,
            t.casualties(),
            t.walked_km
        ));
    }
    r.check(
        "At the new-game rate a lapse is rare: a fortnight brings about the lapses the chance says, and nothing is left waiting",
        ok,
        parts.join(". "),
    );

    // 7-9 use the window around the region's first harm.
    let first = r
        .tally(RURAL, LAPSE_MAX)
        .first_harm
        .clone()
        .expect("the region has a harmful contact with every gap a lapse");
    let from = first.at.saturating_sub(BEFORE).max(region.tick);
    let to = first.at + AFTER;
    let mut start = region.clone();
    start
        .submit(Command::SetLapses {
            per_million: LAPSE_MAX,
        })
        .unwrap();
    start.run_until(from);
    let mut twin = start.clone();
    twin.run_until(to);

    // 7. Tiers and the camera.
    let mut eyes = start.clone();
    let mut who: Vec<ResidentId> = Vec::new();
    if let Actor::Resident(x) = first.actor {
        who.push(x);
    }
    for l in region_all.safety.recent.iter() {
        for x in &l.who {
            if !who.contains(x) && eyes.resident(*x).state != crate::model::ResState::Gone {
                who.push(*x);
            }
        }
    }
    who.truncate(WATCHED);
    for x in &who {
        let _ = eyes.submit(Command::Watch { resident: *x });
    }
    eyes.watch_area(first.pos, 150_000);
    eyes.run_until(to);
    let watched = eyes.fidelity.watched.len();
    let same = outcome(&eyes) == outcome(&twin);
    let hit = twin
        .contact
        .incidents
        .iter()
        .filter(|i| i.at >= from && !i.harmless)
        .count();
    r.check(
        "Watching people at full detail and watching an area (as the camera does) change no contact and no outcome",
        same && hit > 0 && watched == WATCHED.min(who.len()) && !who.is_empty(),
        format!(
            "{} to {}: {watched} people watched and 150 m round the first scene checked body by body, against a twin: {hit} harmful contacts in both, {} incidents, cases and casualties {}",
            fmt_tick(from),
            fmt_tick(to),
            twin.contact.incidents.len(),
            if same { "identical" } else { "DIFFERENT" }
        ),
    );

    // 8. One incident per contact, across a save.
    let mut a = start.clone();
    a.run_until(first.at + 1);
    let saved = a.save_string();
    let reopened = World::load_string(&saved);
    let (pass8, d8) = match reopened {
        Err(e) => (false, format!("reopening failed: {e:?}")),
        Ok(mut b) => {
            b.run_until(to);
            let n = |w: &World| {
                w.contact
                    .incidents
                    .iter()
                    .filter(|i| i.vehicle == first.vehicle && i.actor == first.actor)
                    .count()
            };
            let rep: usize = r.tallies.iter().map(|t| t.repeated).sum();
            let together: usize = r.tallies.iter().map(|t| t.struck_together).sum();
            (
                b.state_hash() == twin.state_hash() && n(&b) == 1 && n(&twin) == 1 && rep == 0,
                format!(
                    "Saved at {} with the vehicle against {:?} and reopened: {} incident for the pair (twin {}), hashes {} two hours on. Over every run, {rep} times the same vehicle hurt the same person again within the hour; {together} times someone was struck by two vehicles in one second (bunched traffic)",
                    fmt_tick(first.at + 1),
                    first.actor,
                    n(&b),
                    n(&twin),
                    if b.state_hash() == twin.state_hash() { "equal" } else { "DIFFER" }
                ),
            )
        }
    };
    r.check(
        "A continuing contact is one incident, also when saved and reopened in the middle of it (COL-02)",
        pass8,
        d8,
    );

    // 9. Accelerated time.
    let mut hashes = Vec::new();
    for step in [1, TICKS_PER_MINUTE, 5 * TICKS_PER_MINUTE, to - from] {
        let mut w = start.clone();
        while w.tick < to {
            w.run_until((w.tick + step).min(to));
        }
        hashes.push((step, w.state_hash(), outcome(&w) == outcome(&twin)));
    }
    r.check(
        "The same hours run a second, a minute, five minutes at a time or in one jump give the same world and the same harm",
        hashes
            .iter()
            .all(|h| h.1 == twin.state_hash() && h.2),
        format!(
            "{} to {}: {}",
            fmt_tick(from),
            fmt_tick(to),
            hashes
                .iter()
                .map(|h| format!(
                    "{} s steps {}",
                    h.0,
                    if h.1 == twin.state_hash() && h.2 { "same" } else { "DIFFERENT" }
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );

    // 10. Bounded bodies.
    let mut ok = true;
    let mut parts = Vec::new();
    for t in r.tallies.iter().filter(|t| t.per_million == LAPSE_MAX) {
        let mut p = t.pair_ticks.clone();
        p.sort_unstable();
        let med = p.get(p.len() / 2).copied().unwrap_or(0).max(1);
        let max = p.last().copied().unwrap_or(0);
        let half = t.pair_ticks.len() / 2;
        let early: u64 = t.pair_ticks[..half].iter().sum();
        let late: u64 = t.pair_ticks[half..].iter().sum();
        ok &= max <= 4 * med + 2_000
            && late <= 2 * early + 2_000
            && t.incidents <= 2 * t.harmful + 100;
        parts.push(format!(
            "{}: at most {} people and dogs in the road at once ({} of {} people), sweep {} pair-ticks a day (median {med}, most {max}; second week {late} vs first {early}), {} contacts recorded for {} harmful",
            t.fixture,
            t.most_in_road,
            pct(t.most_in_road as u64, t.people as u64),
            t.people,
            t.pair_ticks.iter().sum::<u64>() / t.pair_ticks.len().max(1) as u64,
            t.incidents,
            t.harmful
        ));
    }
    r.check(
        "With every gap wait a lapse, the bodies in the road, the contact sweep and the incident record stay bounded",
        ok,
        parts.join(". "),
    );

    // 11. Service queues.
    let mut ok = true;
    let mut parts = Vec::new();
    for t in r.tallies.iter().filter(|t| t.per_million == LAPSE_MAX) {
        let mut a = t.ambulance.clone();
        a.sort_unstable();
        let med = a.get(a.len() / 2).copied().unwrap_or(0);
        let max = a.last().copied().unwrap_or(0);
        ok &= t.unreached == 0 && t.stuck == 0;
        parts.push(format!(
            "{}: {} cases, at most {} open at once, ambulance at the scene a median {} and at most {} after the call, {} sent by the next county, {} needs never met, {} cases stuck",
            t.fixture,
            t.cases,
            t.most_open,
            mins(med),
            mins(max),
            t.aid,
            t.unreached,
            t.stuck
        ));
    }
    r.check(
        "Bursts of casualties queue for the county's ambulances and police, the next county helps, and every scene is reached and cleared",
        ok,
        parts.join(". "),
    );

    // 12. Settings.
    let mut harm_off = start.clone();
    harm_off.submit(Command::SetHarm { on: false }).unwrap();
    let c0 = harm_off.contact.incidents.len();
    let k0 = harm_off.emergency.cases.len();
    let l0 = harm_off.safety.stats.lapses;
    harm_off.run_until(from + TICKS_PER_DAY);
    let ho_inc = &harm_off.contact.incidents[c0..];
    // With harm off a contact is still recorded (how hard it was is
    // physics), but nobody is hurt and no case opens.
    let at_speed = ho_inc.iter().filter(|i| !i.harmless).count();
    let ho_ok = harm_off.safety.stats.lapses > l0 && harm_off.emergency.cases.len() == k0;
    let mut part = start.clone();
    part.run_until(first.at + TICKS_PER_HOUR);
    let k1 = part.emergency.cases.len();
    let hurt_then = |w: &World| -> Vec<(Actor, Hurt)> {
        w.emergency.cases[..k1]
            .iter()
            .flat_map(|c| c.casualties.iter().map(|x| (x.actor, x.hurt)))
            .collect()
    };
    let inc_then = part.contact.incidents.clone();
    let cas_then = hurt_then(&part);
    let recent_then = part.safety.recent.clone();
    part.submit(Command::SetLapses { per_million: 0 }).unwrap();
    let lapses_then = part.safety.stats.lapses;
    let chances_then = part.safety.stats.chances;
    part.run_until(from + TICKS_PER_DAY);
    let kept = k1 > 0
        && part.contact.incidents.starts_with(&inc_then)
        && hurt_then(&part) == cas_then
        && part.safety.recent == recent_then
        && part.safety.stats.lapses == lapses_then
        && part.safety.stats.chances == chances_then;
    r.check(
        "Settings: harm off with lapses on hurts nobody; turning lapses off part way stops new ones and keeps what happened (COL-06)",
        ho_ok && kept,
        format!(
            "Harm off, every gap a lapse, a day: {} lapses, {} contacts ({at_speed} at speed), nobody hurt, {} cases. Lapses off an hour after the first harm: the {} cases, their casualties and the lapse record kept as they were; no lapse or draw after ({} lapses, {} chances then and at the end)",
            harm_off.safety.stats.lapses - l0,
            ho_inc.len(),
            harm_off.emergency.cases.len() - k0,
            k1,
            part.safety.stats.lapses,
            part.safety.stats.chances
        ),
    );

    // 13. Saved and replayed.
    let s = twin.save_string();
    let back = World::load_string(&s);
    let (pass13, d13) = match back {
        Err(e) => (false, format!("reopening failed: {e:?}")),
        Ok(b) => {
            let replayed = replay(region, &twin, to);
            let chunk = s.contains("safety");
            (
                b.safety == twin.safety && b.state_hash() == twin.state_hash() && replayed == twin.state_hash() && chunk,
                format!(
                    "Saved at {}: the safety part ({} kerbs, {} lapses, {} km walked) reopens unchanged; the journal from the fixture (\"lapses\" entries included) replays to the same hash",
                    fmt_tick(to),
                    odds(twin.safety.per_million),
                    twin.safety.stats.lapses,
                    twin.safety.stats.walked_m / 1000
                ),
            )
        }
    };
    r.check(
        "The lapse setting and its record are saved and journalled",
        pass13,
        d13,
    );

    // 14. Budgets.
    let mut ok = true;
    let mut parts = Vec::new();
    for t in &r.tallies {
        if t.per_million != LAPSE_PER_MILLION && t.per_million != LAPSE_MAX {
            continue;
        }
        ok &= t.worst_hour.0 < HOUR_BUDGET_S;
        parts.push(format!(
            "{} at {}: {:.1} s a day, slowest hour {:.1} s ({})",
            t.fixture,
            odds(t.per_million),
            t.wall_s / DAYS as f64,
            t.worst_hour.0,
            fmt_tick(t.worst_hour.1)
        ));
    }
    r.check(
        "Fast enough for the fastest game speed here (a game hour in under 12 s); the M5 Mac run is T-15's",
        ok,
        format!(
            "{} (this container, four runs at once; Mac figures to come from the T-15 run)",
            parts.join(". ")
        ),
    );

    // The runs.
    for t in &r.tallies {
        r.lines.push(format!(
            "{} at {:>11}: {:>5.1} s, {:>6} km walked, {:>5} gap waits, {:>5} lapses ({:>5} on foot), {:>4} contacts ({:>3} harmful), people minor/serious/killed {}/{}/{}, dogs {}/{}/{}, {:>3} cases (most open {}), next county {}, most in road {}",
            t.fixture,
            odds(t.per_million),
            t.wall_s,
            t.walked_km,
            t.chances,
            t.lapses,
            t.bodies,
            t.incidents,
            t.harmful,
            t.people_hurt[1],
            t.people_hurt[2],
            t.people_hurt[3],
            t.dogs_hurt[1],
            t.dogs_hurt[2],
            t.dogs_hurt[3],
            t.cases,
            t.most_open,
            t.aid,
            t.most_in_road
        ));
    }
}

pub fn markdown(r: &T31G5Report, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 70: harm across fidelity tiers over long runs (T-31 at G5)\n\nBuild {build}, {wall}. {pass}/{} checks pass. `cargo run --release -p ec_headless -- t31g5`.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str(&format!(
        "\n## The fortnights\n\n```\n{}\n```\n",
        r.lines.join("\n")
    ));
    s
}

#[cfg(test)]
#[path = "t31g5_tests.rs"]
mod tests;
