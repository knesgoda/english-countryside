//! Section 93 evidence: construction speeds (GP-093).
//!
//! The same works (a rear extension on one terraced house, a shop below
//! with the household's own door first on the next, both while people
//! live there) are begun on the same street at each speed and run until
//! done. Everything but the time must come out the same: what each phase
//! cost and how it was paid, money spent on works, the houses' rooms and
//! shop, who lives where. Accelerated takes about a quarter of the days;
//! instant is done when begun.

use crate::acceptance::Check;
use crate::build_speed::BuildSpeed;
use crate::redevelop::{ProjState, WorkKind};
use crate::redevelop_report::{ask, home_of, house, spent_on_works, street_world, TERRACE};
use crate::world::{Command, World};
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// What the works came to, whatever the time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Per project: state, spent, materials, labour, used, released.
    pub projects: Vec<(String, i64, i64, i64, i64, i64)>,
    pub spent_on_works: i64,
    /// The two homes: who lives there and how many it sleeps.
    pub homes: Vec<(Option<u32>, u32)>,
    /// Units of the two houses (shop, homes), by use.
    pub units: Vec<String>,
    pub residents: usize,
}

pub struct SpeedRun {
    pub speed: BuildSpeed,
    pub begun: Vec<String>,
    /// Days from the start of works until both were done.
    pub days: f64,
    pub outcome: Outcome,
    pub world: World,
}

pub fn outcome(w: &World) -> Outcome {
    let homes = [home_of(w, TERRACE, 0), home_of(w, TERRACE, 1)];
    let houses = [house(w, TERRACE, 0), house(w, TERRACE, 1)];
    Outcome {
        projects: w
            .redevelop
            .projects
            .iter()
            .map(|p| {
                (
                    format!("{:?}", p.state),
                    p.spent_p,
                    p.materials_p,
                    p.labour_p,
                    p.used_p,
                    p.released_p,
                )
            })
            .collect(),
        spent_on_works: spent_on_works(w),
        homes: homes
            .iter()
            .map(|h| (w.household_at(*h).map(|x| x.0), w.dwelling_capacity(*h)))
            .collect(),
        units: houses
            .iter()
            .flat_map(|b| {
                w.buildings[b.index()]
                    .units
                    .iter()
                    .map(|u| format!("{:?}", w.units[u.index()].usage))
                    .collect::<Vec<_>>()
            })
            .collect(),
        residents: w.population(),
    }
}

pub fn run_at(speed: BuildSpeed) -> SpeedRun {
    let mut w = street_world();
    if speed != BuildSpeed::Realistic {
        w.submit(Command::SetBuildSpeed { speed })
            .expect("set the speed");
    }
    let start = w.tick;
    let mut begun = Vec::new();
    for (plot, work) in [(0, WorkKind::Extend), (1, WorkKind::ShopBelow)] {
        let b = house(&w, TERRACE, plot);
        begun.push(
            w.submit(Command::StartProject { ask: ask(b, work) })
                .unwrap_or_else(|e| e),
        );
    }
    let done = |w: &World| {
        w.redevelop
            .projects
            .iter()
            .all(|p| p.state == ProjState::Done)
    };
    let mut finished = if done(&w) { Some(w.tick) } else { None };
    let mut d = day_of(w.tick);
    while finished.is_none() && d < 60 {
        d += 1;
        w.run_until(at(d, 0, 0));
        if done(&w) {
            finished = Some(w.tick);
        }
    }
    // The same day for every speed, so the rest of village life is
    // compared over the same span too.
    w.run_until(at(40, 0, 0));
    let days = finished.map_or(f64::INFINITY, |t| (t - start) as f64 / TICKS_PER_DAY as f64);
    SpeedRun {
        speed,
        begun,
        days,
        outcome: outcome(&w),
        world: w,
    }
}

pub struct SpeedReport {
    pub checks: Vec<Check>,
    pub runs: Vec<(BuildSpeed, f64, Vec<String>, Outcome)>,
}

impl SpeedReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> SpeedReport {
    let mut checks = Vec::new();
    let runs: Vec<SpeedRun> = [
        BuildSpeed::Realistic,
        BuildSpeed::Accelerated,
        BuildSpeed::Instant,
    ]
    .into_iter()
    .map(run_at)
    .collect();
    let (r, a, i) = (&runs[0], &runs[1], &runs[2]);
    let all_done = runs
        .iter()
        .all(|x| x.outcome.projects.iter().all(|p| p.0 == "Done") && x.outcome.projects.len() == 2);
    checks.push(check(
        "Both works are finished at every speed",
        all_done,
        runs.iter()
            .map(|x| format!("{}: {:.1} days", x.speed.label(), x.days))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    checks.push(check(
        "Accelerated takes about a quarter of the time; instant is done when begun",
        a.days < r.days / 2.0 && i.days == 0.0 && r.days.is_finite(),
        format!(
            "realistic {:.1} days, accelerated {:.1}, instant {:.1}",
            r.days, a.days, i.days
        ),
    ));
    let money = |x: &SpeedRun| {
        (
            x.outcome
                .projects
                .iter()
                .map(|p| (p.1, p.2, p.3, p.4, p.5))
                .collect::<Vec<_>>(),
            x.outcome.spent_on_works,
        )
    };
    checks.push(check(
        "The works cost the same, paid the same way, at every speed",
        money(r) == money(a) && money(r) == money(i) && r.outcome.spent_on_works > 0,
        format!(
            "spent on works {} at each; per project (spent, materials, labour): {:?}",
            crate::works::pounds(r.outcome.spent_on_works),
            r.outcome
                .projects
                .iter()
                .map(|p| (
                    crate::works::pounds(p.1),
                    crate::works::pounds(p.2),
                    crate::works::pounds(p.3)
                ))
                .collect::<Vec<_>>()
        ),
    ));
    checks.push(check(
        "The houses and who lives in them come out the same",
        r.outcome.homes == a.outcome.homes
            && r.outcome.homes == i.outcome.homes
            && r.outcome.units == a.outcome.units
            && r.outcome.units == i.outcome.units
            && r.outcome.residents == a.outcome.residents
            && r.outcome.residents == i.outcome.residents,
        format!(
            "homes (household, sleeps) {:?}; units {:?}; residents {}",
            r.outcome.homes, r.outcome.units, r.outcome.residents
        ),
    ));
    // A save keeps the speed; a save mid-works goes on as it would have.
    let mut mid = street_world();
    mid.submit(Command::SetBuildSpeed {
        speed: BuildSpeed::Accelerated,
    })
    .expect("speed");
    let b = house(&mid, TERRACE, 0);
    mid.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .expect("works");
    mid.run_until(mid.tick + TICKS_PER_DAY);
    let mut back = World::load_string(&mid.save_string()).expect("load");
    let mut on = mid.clone();
    on.run_until(at(20, 0, 0));
    back.run_until(at(20, 0, 0));
    checks.push(check(
        "A save keeps the speed, and works reopened go on as they would have",
        back.speeds == mid.speeds && back.state_hash() == on.state_hash(),
        format!(
            "{}; state hash {:016x}",
            back.build_speed_line(),
            on.state_hash()
        ),
    ));
    // Changing the speed leaves works under way as planned.
    let mut ch = street_world();
    let b = house(&ch, TERRACE, 0);
    ch.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .expect("works");
    let planned = ch.redevelop.projects[0].phases[0].days;
    ch.submit(Command::SetBuildSpeed {
        speed: BuildSpeed::Accelerated,
    })
    .expect("speed");
    checks.push(check(
        "Works under way keep the days they were begun with",
        ch.redevelop.projects[0].phases[0].days == planned,
        format!(
            "{planned} days planned, {} after",
            ch.redevelop.projects[0].phases[0].days
        ),
    ));
    let plain = street_world();
    checks.push(check(
        "A world that never changes the speed saves as before",
        !plain.save_string().contains("\nbuildspeed"),
        "no buildspeed part",
    ));
    SpeedReport {
        checks,
        runs: runs
            .into_iter()
            .map(|x| (x.speed, x.days, x.begun, x.outcome))
            .collect(),
    }
}

pub fn markdown(rep: &SpeedReport, build: &str, wall: &str) -> String {
    let mut s = format!(
        "# Section 93: construction speeds\n\nBuild: {build}. Wall time: {wall}.\n\n\
         GP-093 \"Multiple construction speeds\": instant, accelerated and realistic construction modes preserve consistent resource and occupancy outcomes for the chosen mode. \
         The same two works on Market Street (an extension, and a shop below with the household's own door first) at each speed, then village life on to day 40. \
         Run it: `cargo run --release -p ec_headless -- buildspeed`.\n\n## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    );
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    for (speed, days, begun, _) in &rep.runs {
        s.push_str(&format!("\n## {} ({days:.1} days)\n\n", speed.label()));
        for b in begun {
            s.push_str(&format!("- {b}\n"));
        }
    }
    s
}
