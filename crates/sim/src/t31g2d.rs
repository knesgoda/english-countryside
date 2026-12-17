//! T-31 G2 part 4: traffic controls as evidence (SYS-27 COL-04 with
//! SYS-02/10). The busy crossroads of T-30 with people on foot, harm on:
//! the same timetable of drivers and walkers, under four kinds of
//! crossing. In each, one driver ignores the controls on their drive (a
//! fixture hook, like Section 15's "not looking"): the first in the
//! timetable whose drive ends in hitting someone on a crossing after going
//! through that kind of control. The police must find them at fault on
//! that alone, with the outcome the rules give; the same driver obeying
//! waits and nobody is hurt.

use crate::acceptance::Check;
use crate::controls::Broke;
use crate::emergency::Hurt;
use crate::model::*;
use crate::police::{Finding, Outcome};
use crate::t30::{self, Control, Fixture};
use crate::t31g2::{check, timeline, G2Report};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// The T-30 seed (the same crossroads, drivers and walkers).
pub const SEED: u64 = t30::T30_SEED;
/// A scenario runs this long after the peak starts (the police have
/// decided and the scene is clear well before).
const RUN_FOR: Tick = 4 * HOUR;
/// Second by second this long after the peak starts.
const FINE_FOR: Tick = 90 * MIN;
/// How many drivers to try when looking for one whose drive ends that way.
const TRIES: usize = 200;

/// How a run is split up.
#[derive(Clone, Debug)]
pub enum Split {
    /// A second at a time for the peak (checks every second), then a
    /// minute at a time.
    Seconds,
    /// Jumps from one departure to the next.
    Jump,
    /// Jumps, saved and loaded at each of these ticks.
    Saves(Vec<Tick>),
}

/// One scenario.
#[derive(Clone, Debug)]
pub struct Scn {
    pub control: Control,
    /// The timetable driver watched (and, with `ignore`, ignoring the
    /// controls on their drive).
    pub driver: ResidentId,
    /// The watched driver sets off this much after their timetable time.
    pub delay: Tick,
    pub ignore: bool,
    pub scripted: Vec<Hurt>,
    pub end: Tick,
}

pub struct Run {
    pub w: World,
    /// The watched driver's car on this drive, and when they set off.
    pub car: Option<VehicleId>,
    pub set_off: Option<Tick>,
    /// What the watched car waited for, in order (second by second only).
    pub why: Vec<String>,
    pub violations: Vec<String>,
    pub hash: u64,
}

/// The fixture at 03:30 with `control` set up and harm on.
pub fn prepared(f: &Fixture, control: Control) -> World {
    let mut w = f.w.clone();
    w.run_until(at(1, 3, 30));
    t30::apply_control(&mut w, f.j, control);
    w.submit(Command::SetHarm { on: true }).expect("harm on");
    w
}

pub fn play(f: &Fixture, base: &World, s: &Scn, split: &Split) -> Run {
    let mut w = base.clone();
    w.emergency.scripted = s.scripted.clone();
    let saves = match split {
        Split::Saves(v) => v.clone(),
        _ => vec![],
    };
    let peak = at(1, t30::PEAK.0, t30::PEAK.1);
    let mut run = Run {
        w: World::blank(0),
        car: None,
        set_off: None,
        why: vec![],
        violations: vec![],
        hash: 0,
    };
    let mut tt = f.timetable.clone();
    if s.delay > 0 {
        for t in tt.iter_mut().filter(|t| t.rid == s.driver) {
            t.depart += s.delay;
        }
        tt.sort_by_key(|t| t.depart);
    }
    let (mut next, mut next_walk, mut sv) = (0usize, 0usize, 0usize);
    loop {
        let now = w.tick;
        while sv < saves.len() && saves[sv] <= now {
            w = World::load_string(&w.save_string()).expect("reload");
            sv += 1;
        }
        while next < tt.len() && tt[next].depart <= now {
            let t = &tt[next];
            next += 1;
            let dest = if t.inbound {
                w.resident(t.rid).home
            } else {
                f.region
            };
            if w.drive_now(t.rid, dest).is_ok() && t.rid == s.driver {
                let car = w.transport.driven_by(t.rid);
                run.car = car;
                run.set_off = Some(now);
                if let (true, Some(v)) = (s.ignore, car) {
                    w.ignore_controls(v);
                }
            }
        }
        while next_walk < f.walks.len() && f.walks[next_walk].depart <= now {
            let x = &f.walks[next_walk];
            next_walk += 1;
            let _ = w.walk_now(x.rid, x.dest, &[]);
        }
        if now >= s.end {
            break;
        }
        let mut to = s.end;
        if let Some(t) = tt.get(next) {
            to = to.min(t.depart);
        }
        if let Some(x) = f.walks.get(next_walk) {
            to = to.min(x.depart);
        }
        if let Some(t) = saves.get(sv) {
            to = to.min(*t);
        }
        match split {
            Split::Jump | Split::Saves(_) => w.run_until(to),
            Split::Seconds => {
                while w.tick < to {
                    let fine = w.tick < peak + FINE_FOR;
                    let step = if fine { 1 } else { MIN };
                    w.run_until((w.tick + step).min(to));
                    if fine {
                        watch(&mut run, &w);
                    }
                    if run.violations.is_empty() && (fine || w.tick.is_multiple_of(MIN)) {
                        run.violations = w
                            .check_invariants()
                            .into_iter()
                            .map(|x| format!("{}: {x}", fmt_tick(w.tick)))
                            .collect();
                    }
                }
            }
        }
    }
    run.hash = w.state_hash();
    if run.violations.is_empty() {
        run.violations = w.check_invariants();
    }
    run.w = w;
    run
}

fn watch(run: &mut Run, w: &World) {
    let Some(v) = run.car else {
        return;
    };
    if let Some(m) = w.traffic.mover(MoverId::Car(v)) {
        if !m.why.is_empty() && run.why.last() != Some(&m.why) {
            run.why.push(m.why.clone());
        }
    }
}

/// The breaches by the watched car, and the impacts that followed.
fn breaches(run: &Run) -> Vec<&crate::controls::Breach> {
    let Some(v) = run.car else {
        return vec![];
    };
    run.w
        .controls
        .breaches
        .iter()
        .filter(|b| b.vehicle == MoverId::Car(v))
        .collect()
}

fn linked_to(run: &Run, broke: Broke) -> Option<(IncidentId, crate::controls::Breach)> {
    let v = run.car?;
    run.w
        .controls
        .linked
        .iter()
        .map(|(i, k)| (*i, run.w.controls.breaches[*k as usize].clone()))
        .find(|(_, b)| b.vehicle == MoverId::Car(v) && b.broke == broke)
}

fn incidents_with(run: &Run) -> usize {
    let Some(v) = run.car else {
        return 0;
    };
    run.w
        .contact
        .incidents
        .iter()
        .filter(|i| i.vehicle == MoverId::Car(v))
        .count()
}

/// Setting off later than the timetable, tried when nobody on time will
/// do (up to this many seconds late).
const LATE: Tick = 12;

/// The first driver in the timetable (setting off while people are on
/// foot) whose drive, ignoring the controls under `control`, ends in an
/// impact that followed from a `broke` breach (`people`: with someone on
/// the crossing; otherwise a breach with nobody there and no impact). On
/// time first; if nobody will do, drivers who went through that kind of
/// control at all, each setting off up to `LATE` s later.
pub(crate) fn find_driver(
    f: &Fixture,
    base: &World,
    control: Control,
    broke: Broke,
    people: bool,
) -> Option<(ResidentId, Tick)> {
    let first = f.walks.first()?.depart.saturating_sub(2 * MIN);
    let last = f.walks.last()?.depart + 3 * MIN;
    let try_one = |rid: ResidentId, depart: Tick, delay: Tick| {
        let s = Scn {
            control,
            driver: rid,
            delay,
            ignore: true,
            scripted: vec![Hurt::Minor; 4],
            end: depart + delay + 6 * MIN,
        };
        play(f, base, &s, &Split::Jump)
    };
    let ok = |r: &Run| {
        if people {
            linked_to(r, broke).is_some()
        } else {
            let b = breaches(r);
            !b.is_empty()
                && b.iter().all(|x| x.broke == broke && x.people.is_empty())
                && incidents_with(r) == 0
        }
    };
    let candidates: Vec<(ResidentId, Tick)> = f
        .timetable
        .iter()
        .filter(|t| t.depart >= first && t.depart <= last)
        .take(TRIES)
        .map(|t| (t.rid, t.depart))
        .collect();
    let mut broke_at_all: Vec<(ResidentId, Tick)> = Vec::new();
    for (rid, depart) in &candidates {
        let r = try_one(*rid, *depart, 0);
        if ok(&r) {
            return Some((*rid, 0));
        }
        if breaches(&r).iter().any(|b| b.broke == broke) {
            broke_at_all.push((*rid, *depart));
        }
    }
    for (rid, depart) in broke_at_all {
        for delay in 1..=LATE {
            if ok(&try_one(rid, depart, delay)) {
                return Some((rid, delay));
            }
        }
    }
    None
}

/// The case for the watched car, its investigation.
fn decided(run: &Run) -> Option<crate::police::Investigation> {
    let v = run.car?;
    let c = run
        .w
        .emergency
        .cases
        .iter()
        .find(|c| c.vehicle == MoverId::Car(v))?;
    let k = run.w.investigation_of(c.id)?;
    Some(run.w.police.investigations[k].clone())
}

fn slug(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn report(seed: u64) -> G2Report {
    let f = t30::crossroads_on_foot(seed);
    let mut rep = G2Report {
        seed,
        ..Default::default()
    };
    let mut bad: Vec<String> = Vec::new();
    let peak = at(1, t30::PEAK.0, t30::PEAK.1);
    rep.notes.push(format!(
        "The T-30 busy crossroads with people on foot ({} drivers, {} walking through the junction from {}), harm on. In each scenario one driver ignores the controls on their drive; the driver is the first in the timetable whose drive, that way, ends in hitting someone on a crossing after going through that kind of control. Harm is scripted (each scenario says how badly). A collision follows from a breach if it is within {} s of it and the person hit was on, or stepping onto, that crossing then.",
        f.timetable.len(),
        f.walks.len(),
        fmt_tick(f.walks.first().map_or(peak, |x| x.depart)),
        crate::controls::LINK_WINDOW,
    ));

    struct Want {
        name: &'static str,
        what: &'static str,
        control: Control,
        broke: Broke,
        hurt: Hurt,
        finding: Finding,
        outcome: Outcome,
        offence: &'static str,
    }
    let wants = [
        Want {
            name: "Through a red light",
            what: "traffic lights with a green-man stage; the driver goes on at red while people cross on the green man, and someone is killed",
            control: Control::OnFootLights,
            broke: Broke::RedLight,
            hurt: Hurt::Fatal,
            finding: Finding::RedLight,
            outcome: Outcome::Arrested,
            offence: "causing death by dangerous driving",
        },
        Want {
            name: "Through the crossing lights",
            what: "pedestrian lights on every arm; the driver goes on while they show red to traffic, and someone crossing is badly hurt",
            control: Control::OnFootSignals,
            broke: Broke::PedLights,
            hurt: Hurt::Serious,
            finding: Finding::RedLight,
            outcome: Outcome::Reported,
            offence: "causing serious injury by dangerous driving",
        },
        Want {
            name: "Over a zebra",
            what: "a zebra on every arm; the driver does not stop for someone on it, who is badly hurt",
            control: Control::OnFootZebras,
            broke: Broke::Zebra,
            hurt: Hurt::Serious,
            finding: Finding::Zebra,
            outcome: Outcome::Reported,
            offence: "causing serious injury by careless driving",
        },
        Want {
            name: "Past someone crossing",
            what: "unmarked crossings; the driver does not give way to someone already crossing, who is badly hurt",
            control: Control::OnFootUnmarked,
            broke: Broke::Crossing,
            hurt: Hurt::Serious,
            finding: Finding::Crossing,
            outcome: Outcome::Reported,
            offence: "causing serious injury by careless driving",
        },
    ];
    let mut red_light: Option<(Fixture, World, Scn, Run)> = None;
    for want in &wants {
        let base = prepared(&f, want.control);
        let Some((driver, delay)) = find_driver(&f, &base, want.control, want.broke, true) else {
            rep.checks.push(check(
                &format!(
                    "{}: a driver ignoring the controls hits someone there",
                    want.name
                ),
                false,
                format!("no driver in the first {TRIES} hit anyone after that kind of breach"),
            ));
            continue;
        };
        let s = Scn {
            control: want.control,
            driver,
            delay,
            ignore: true,
            scripted: vec![want.hurt],
            end: peak + RUN_FOR,
        };
        let run = play(&f, &base, &s, &Split::Seconds);
        let name = run.w.resident(driver).name.clone();
        let link = linked_to(&run, want.broke);
        let inv = decided(&run);
        let hit = link
            .as_ref()
            .map(|(i, _)| run.w.actor_name(run.w.contact.incidents[i.index()].actor))
            .unwrap_or_default();
        // Seized only on arrest.
        let seized = run
            .car
            .is_some_and(|v| run.w.police.seizures.iter().any(|z| z.vehicle == v));
        let cleared = run
            .w
            .emergency
            .cases
            .iter()
            .all(|c| c.scene.cleared.is_some());
        let ok = link.is_some()
            && inv.as_ref().is_some_and(|v| {
                v.finding == want.finding && v.outcome == want.outcome && v.offence == want.offence
            })
            && cleared
            && seized == (want.outcome == Outcome::Arrested)
            && run.violations.is_empty();
        let b = link.as_ref().map(|(_, b)| b.clone());
        rep.checks.push(check(
            &format!(
                "{}: the driver {} and hits someone there; the police find {} and the outcome is \"{}\"",
                want.name,
                want.broke.label(),
                match want.finding {
                    Finding::RedLight => "the red light",
                    Finding::Zebra => "the zebra",
                    _ => "the crossing",
                },
                want.offence
            ),
            ok,
            format!(
                "{name} set off {}{}; {} {} at {} ({} on foot there); hit {hit}; the police: {}; car seized: {}; scene cleared: {}; invariants: {}",
                run.set_off.map(fmt_tick).unwrap_or_default(),
                if delay > 0 {
                    format!(" ({delay} s later than the timetable)")
                } else {
                    String::new()
                },
                want.broke.label(),
                b.as_ref().map(|b| b.place.clone()).unwrap_or_default(),
                b.as_ref().map(|b| fmt_tick(b.at)).unwrap_or_default(),
                b.as_ref().map(|b| b.people.len()).unwrap_or(0),
                inv.as_ref()
                    .map(|v| format!("{:?}, {}, {}", v.finding, v.outcome.label(), v.reason))
                    .unwrap_or_else(|| "no case".into()),
                if seized { "yes" } else { "no" },
                if cleared { "yes" } else { "no" },
                if run.violations.is_empty() {
                    "none".to_string()
                } else {
                    run.violations[..run.violations.len().min(3)].join("; ")
                }
            ),
        ));
        if !run.violations.is_empty() {
            bad.push(format!("{}: {}", want.name, run.violations[0]));
        }
        rep.timelines.push((
            want.name.to_string(),
            want.what.to_string(),
            timeline(&run.w),
        ));
        if let Some(b) = &b {
            let t = b.at + 30;
            let mut snap = play(
                &f,
                &base,
                &Scn {
                    end: t,
                    ..s.clone()
                },
                &Split::Jump,
            );
            rep.snaps.push((
                slug(want.name),
                t,
                std::mem::replace(&mut snap.w, World::blank(0)).save_string(),
            ));
        }
        if want.broke == Broke::RedLight {
            red_light = Some((f.clone(), base.clone(), s.clone(), run));
        }
    }

    // ------------------------------------------------ the same driver obeying
    if let Some((f, base, s, red)) = &red_light {
        let obey = play(
            f,
            base,
            &Scn {
                ignore: false,
                ..s.clone()
            },
            &Split::Seconds,
        );
        let name = obey.w.resident(s.driver).name.clone();
        let waited = obey.why.iter().any(|w| {
            w.starts_with("waiting at the lights") || w.starts_with(crate::crossings::FOR_PEOPLE)
        });
        let arrived = matches!(obey.w.resident(s.driver).state, ResState::At(_));
        let none = incidents_with(&obey) == 0 && obey.w.emergency.cases.is_empty();
        rep.checks.push(check(
            "The same driver obeying: waits at the line, nobody is hurt, and they get where they were going",
            waited && arrived && none && obey.violations.is_empty() && breaches(&obey).is_empty(),
            format!(
                "{name} waited for: {}; collisions: {}; arrived: {}; invariants: {}",
                obey.why.join(", then "),
                incidents_with(&obey),
                if arrived { "yes" } else { "no" },
                if obey.violations.is_empty() { "none".to_string() } else { obey.violations[0].clone() }
            ),
        ));

        // -------------------------------------------- splits and saves
        let b = breaches(red).first().map(|b| b.at).unwrap_or(peak);
        let decided_at = decided(red).and_then(|v| v.decided).unwrap_or(peak + HOUR);
        let jump = play(f, base, s, &Split::Jump);
        let saved = play(
            f,
            base,
            s,
            &Split::Saves(vec![b, b + 1, decided_at - 10 * MIN, decided_at + MIN]),
        );
        rep.checks.push(check(
            "Through a red light: the same result a second at a time, in jumps, and through saves just as the driver goes through and while the police are at the scene",
            red.hash == jump.hash && jump.hash == saved.hash && saved.violations.is_empty(),
            format!(
                "{:016x} / {:016x} / {:016x} (saved at {}, {}, {} and {})",
                red.hash,
                jump.hash,
                saved.hash,
                fmt_tick(b),
                fmt_tick(b + 1),
                fmt_tick(decided_at - 10 * MIN),
                fmt_tick(decided_at + MIN)
            ),
        ));
    }

    // ------------------------------------------------ nobody there
    let base = prepared(&f, Control::OnFootLights);
    match find_driver(&f, &base, Control::OnFootLights, Broke::RedLight, false) {
        Some((driver, delay)) => {
            let run = play(
                &f,
                &base,
                &Scn {
                    control: Control::OnFootLights,
                    driver,
                    delay,
                    ignore: true,
                    scripted: vec![],
                    end: peak + RUN_FOR,
                },
                &Split::Jump,
            );
            let b = breaches(&run);
            let name = run.w.resident(driver).name.clone();
            let cases = run
                .w
                .emergency
                .cases
                .iter()
                .filter(|c| Some(c.vehicle) == run.car.map(MoverId::Car))
                .count();
            rep.checks.push(check(
                "Through a red light with nobody crossing: it is recorded, nobody is hurt and there is no case",
                !b.is_empty() && cases == 0 && incidents_with(&run) == 0 && run.violations.is_empty(),
                format!(
                    "{name}: {} breach(es) ({}); collisions {}; cases {cases}; panel: {}",
                    b.len(),
                    b.iter()
                        .map(|x| format!("{} {} at {}", x.broke.label(), x.place, fmt_tick(x.at)))
                        .collect::<Vec<_>>()
                        .join("; "),
                    incidents_with(&run),
                    run.w.controls_line().unwrap_or_default()
                ),
            ));
        }
        None => rep.checks.push(check(
            "Through a red light with nobody crossing: it is recorded, nobody is hurt and there is no case",
            false,
            format!("no driver in the first {TRIES} went through a red light with nobody there"),
        )),
    }

    rep.checks.push(check(
        "No broken invariant in any run (people on a crossing with a vehicle over it only on a recorded breach)",
        bad.is_empty(),
        if bad.is_empty() {
            "none".into()
        } else {
            bad.join("; ")
        },
    ));
    rep
}

pub fn markdown(rep: &G2Report, build: &str, wall: &str) -> String {
    let md = crate::t31g2::markdown_titled(
        rep,
        build,
        wall,
        "T-31 G2 part 4: traffic controls as evidence",
        "a driver who goes through a red light, a zebra or someone crossing is at fault on that alone",
    );
    // Not the T-31 street: the T-30 crossroads.
    let street = md
        .lines()
        .find(|l| l.starts_with("- Fixture: "))
        .unwrap_or_default()
        .to_string();
    md.replacen(
        &street,
        &format!(
            "- Fixture: the T-30 busy crossroads with people on foot ({}), every arm with homes, and a back lane",
            t30::T30_NAME
        ),
        1,
    )
}

/// The checks, for tests.
pub fn checks(seed: u64) -> Vec<Check> {
    report(seed).checks
}
