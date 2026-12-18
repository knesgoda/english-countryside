//! Section 84: watching building works (GP-010). `ec_headless site`.

use crate::acceptance::Check;
use crate::redevelop::{ProjState, WorkKind};
use crate::redevelop_report::{ask, house, street_world, TERRACE};
use crate::site::Kit;
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::at;

#[derive(Clone, Debug, Default)]
pub struct SiteReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl SiteReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut SiteReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// Market Street with a rear extension and a shop conversion under way,
/// at 10:00 on day 5 (builders at work): for pictures.
pub fn mid_works() -> World {
    let mut w = street_world();
    for (i, work) in [(1, WorkKind::Extend), (3, WorkKind::ShopBelow)] {
        let b = house(&w, TERRACE, i);
        let _ = w.submit(Command::StartProject { ask: ask(b, work) });
    }
    w.run_until(at(5, 10, 0));
    w
}

fn kit_words(s: &crate::site::Site) -> String {
    s.kit
        .iter()
        .map(|(k, _)| k.label())
        .collect::<Vec<_>>()
        .join(", ")
}

fn ended(at_once: bool) -> World {
    let mut w = street_world();
    let _ = w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    });
    let b = house(&w, TERRACE, 2);
    let _ = w.submit(Command::StartProject {
        ask: ask(b, WorkKind::ShopBelow),
    });
    if at_once {
        if let Some(id) = w.redevelop.projects.last().map(|p| p.id) {
            let _ = w.submit(Command::FinishProject { project: id });
        }
    } else {
        w.run_until(at(30, 17, 0));
    }
    w
}

pub fn run() -> SiteReport {
    let mut rep = SiteReport::default();
    let mut w = street_world();
    let b = house(&w, TERRACE, 1);
    let _ = w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    });
    w.run_until(at(1, 17, 0));
    let ordered = w.works_site(b);
    let pallet = ordered
        .as_ref()
        .is_some_and(|s| s.kit.iter().any(|(k, _)| *k == Kit::Pallet) && s.workers.is_empty());
    check(
        &mut rep,
        "Materials on order: a pallet in the front garden, nobody yet",
        pallet,
        ordered
            .map(|s| format!("{}: {}", s.stage, kit_words(&s)))
            .unwrap_or_default(),
    );

    let mut days = vec![];
    for d in 3..9 {
        w.run_until(at(d, 10, 0));
        if let Some(s) = w.works_site(b) {
            if let Some((_, h)) = s.shell {
                days.push((
                    s.stage.clone(),
                    h,
                    s.workers.len(),
                    s.scaffold.len(),
                    kit_words(&s),
                ));
            }
        }
    }
    let rising = days.windows(2).all(|x| x[0].1 <= x[1].1)
        && days.first().map(|x| x.1) < days.last().map(|x| x.1);
    let crewed = days.iter().all(|x| x.2 == 3 && x.3 == 3);
    check(
        &mut rep,
        "An extension's walls rise in scaffolding, three builders on it",
        days.len() >= 3 && rising && crewed,
        days.iter()
            .map(|x| format!("{} at 10:00: walls {:.1} m", x.0, x.1 as f64 / 1000.0))
            .collect::<Vec<_>>()
            .join("; "),
    );
    let saved = mid_works();
    for s in saved.sites() {
        let at = saved
            .house_quad(s.building)
            .map(|q| q[0])
            .unwrap_or_default();
        rep.samples.push(format!(
            "In site_street.ecsave (day 5, 10:00): building {} at ({}, {}) m: {}",
            s.building.0,
            at.x / 1000,
            at.y / 1000,
            s.stage
        ));
    }
    if let Some(x) = days.first() {
        rep.samples.push(format!("{}: {}", x.0, x.4));
    }

    w.run_until(at(8, 20, 0));
    let evening = w.works_site(b);
    check(
        &mut rep,
        "In the evening the site stands empty",
        evening
            .as_ref()
            .is_some_and(|s| s.workers.is_empty() && !s.kit.iter().any(|(k, _)| *k == Kit::Van)),
        evening
            .map(|s| format!("20:00: {}; {}", s.stage, kit_words(&s)))
            .unwrap_or_default(),
    );

    let inside = w.sites().iter().any(|s| {
        s.workers
            .iter()
            .chain(s.kit.iter().map(|(_, p)| p))
            .any(|p| w.graph.footprints.iter().any(|f| f.contains(*p)))
    });
    let mut x = mid_works();
    let ss = x.sites();
    let crews: Vec<String> = ss
        .iter()
        .map(|s| {
            format!(
                "{}: {} ({} builders)",
                x.buildings[s.building.index()].name,
                s.stage,
                s.workers.len()
            )
        })
        .collect();
    let id = ss.first().map(|s| s.project).unwrap_or(0);
    let _ = x.submit(Command::PauseProject {
        project: id,
        on: true,
        delegate: false,
    });
    let paused = x
        .sites()
        .iter()
        .find(|s| s.project == id)
        .is_some_and(|s| s.paused && s.workers.is_empty());
    check(
        &mut rep,
        "One crew: it works one site at a time; paused works send it home",
        !inside && ss.iter().filter(|s| !s.workers.is_empty()).count() == 1 && paused,
        crews.join("; "),
    );

    let mut door = false;
    let mut fit = false;
    let mut w = street_world();
    let c = house(&w, TERRACE, 2);
    let _ = w.submit(Command::StartProject {
        ask: ask(c, WorkKind::ShopBelow),
    });
    let mut seen = vec![];
    for d in 2..20 {
        w.run_until(at(d, 10, 0));
        let Some(s) = w.works_site(c) else {
            break;
        };
        if s.workers.len() == 2 && !seen.contains(&s.stage) {
            seen.push(s.stage.clone());
        }
        door |= s.stage.starts_with("own door") && s.scaffold.len() == 1 && s.workers.len() == 2;
        fit |= s.stage.starts_with("shop fit-out") && s.scaffold.is_empty() && s.workers.len() == 2;
    }
    check(
        &mut rep,
        "A new door gets a scaffold at the front, a fit-out works inside",
        door && fit,
        seen.join("; "),
    );

    let (slow, fast) = (ended(false), ended(true));
    let same = match (
        slow.redevelop.projects.last(),
        fast.redevelop.projects.last(),
    ) {
        (Some(p), Some(q)) => {
            p.state == ProjState::Done
                && q.state == ProjState::Done
                && p.spent_p == q.spent_p
                && p.crew_days == q.crew_days
                && slow.house_quad(p.ask.building) == fast.house_quad(q.ask.building)
                && slow.places_of(p.ask.building).len() == fast.places_of(q.ask.building).len()
        }
        _ => false,
    };
    let said = fast
        .journal
        .iter()
        .rev()
        .find(|j| j.accepted && j.message.contains("at once"))
        .map(|j| j.message.clone())
        .unwrap_or_default();
    check(
        &mut rep,
        "Finished at once (Creative), the works end as the days would",
        same && fast.check_invariants().is_empty(),
        format!(
            "{said}; by days, done {}; same bill, crew days, shape and rooms: {same}",
            slow.redevelop
                .projects
                .last()
                .and_then(|p| p.ended_at)
                .map(|t| slow.when(t))
                .unwrap_or_default()
        ),
    );
    rep.samples.push(said);

    let w = mid_works();
    let loaded = World::load_string(&w.save_string())
        .map(|y| y.sites() == w.sites())
        .unwrap_or(false);
    check(
        &mut rep,
        "A loaded save shows the same sites (nothing extra saved)",
        loaded && !w.sites().is_empty(),
        format!(
            "{} sites; the same after loading: {loaded}",
            w.sites().len()
        ),
    );
    rep
}

/// The building with works in `mid_works` (for pictures).
pub fn extended_house(w: &World) -> BuildingId {
    house(w, TERRACE, 1)
}

pub fn markdown(r: &SiteReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 84: watching building works (GP-010)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    s.push_str("\n## What the game says\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_check_passes() {
        let r = super::run();
        for c in &r.checks {
            assert!(c.pass, "{}: {}", c.name, c.detail);
        }
    }
}
