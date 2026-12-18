//! Watching building works (register L1: GP-010 construction observation;
//! Section 84).
//!
//! PRD: "Show appropriate equipment, scaffolding and workers for staged
//! projects; instant mode reaches same valid final state."
//!
//! A staged project (Section 54: a rear extension, a door and stair of the
//! household's own, a shop fitted out below) now has a site the view can
//! draw, worked out from the project as it stands, so it is the same on
//! every machine and needs nothing saved:
//!
//! - the stage in words ("rear extension, 2 of 8 days done") and how far on;
//! - an extension's new walls rising day by day inside scaffolding (a
//!   scaffold also goes up at the front for a new door and stair);
//! - a skip in the front garden once the works begin, a pallet of
//!   materials when they are ordered, a mixer while walls go up, the
//!   builders' van at the kerb while they are on site;
//! - the builders themselves (three for an extension or a whole
//!   conversion, two otherwise) at their work between 08:00 and 16:00,
//!   moving from one job to the next each hour; none while the works are
//!   paused or the crew is at another job.
//!
//! `FinishProject` ("finishnow", Creative, like a castle's works "at
//! once") does the rest of a project now, by the same steps the days would
//! take: materials, each phase begun, each day worked and paid, each phase
//! finished. The building, its household and the bill end as they would
//! have, only sooner.

use crate::geo::EdgeKind;
use crate::redevelop::{ProjState, Step};
use crate::works::WorksMode;
use crate::world::World;
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

/// A storey's walls, mm (an extension's shell rises to this).
pub const STOREY_MM: i64 = 2_800;
/// Builders are on site from 08:00 to 16:00.
pub const ON_SITE_HOURS: (u64, u64) = (8, 16);
/// Scaffolding stands this far out from the wall, mm.
pub const SCAFFOLD_OUT_MM: i64 = 1_000;

/// Plant and materials on a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kit {
    Skip,
    Pallet,
    Mixer,
    Van,
}

impl Kit {
    pub fn label(self) -> &'static str {
        match self {
            Kit::Skip => "skip",
            Kit::Pallet => "pallet of materials",
            Kit::Mixer => "mixer",
            Kit::Van => "builders' van",
        }
    }
}

/// What a site looks like now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub building: BuildingId,
    pub project: u32,
    /// "rear extension, 2 of 8 days done".
    pub stage: String,
    /// Through the whole project, thousandths.
    pub progress_pm: u32,
    /// An extension's walls as they stand: its outline and their height.
    pub shell: Option<([PosMm; 4], i64)>,
    /// Scaffolding: runs of it along the ground, and its height.
    pub scaffold: Vec<(PosMm, PosMm)>,
    pub scaffold_mm: i64,
    /// Plant and materials, where.
    pub kit: Vec<(Kit, PosMm)>,
    /// Builders at work now.
    pub workers: Vec<PosMm>,
    pub paused: bool,
}

fn lerp(a: PosMm, b: PosMm, num: i64, den: i64) -> PosMm {
    PosMm::new(
        a.x + (b.x - a.x) * num / den,
        a.y + (b.y - a.y) * num / den,
        0,
    )
}

/// `p` moved `d` mm along the direction a→b.
fn toward(p: PosMm, a: PosMm, b: PosMm, d: i64) -> PosMm {
    let len = a.dist_mm(b).max(1);
    PosMm::new(p.x + (b.x - a.x) * d / len, p.y + (b.y - a.y) * d / len, 0)
}

impl World {
    /// Every site with works not finished or called off.
    pub fn sites(&self) -> Vec<Site> {
        self.redevelop
            .projects
            .iter()
            .filter(|p| matches!(p.state, ProjState::Running | ProjState::Paused))
            .filter_map(|p| self.works_site(p.ask.building))
            .collect()
    }

    /// The site at building `b`, if works are under way there.
    pub fn works_site(&self, b: BuildingId) -> Option<Site> {
        let p = self.redevelop.projects.iter().rev().find(|p| {
            p.ask.building == b && matches!(p.state, ProjState::Running | ProjState::Paused)
        })?;
        let q = self.house_quad(b)?;
        let ph = p.current()?;
        let all_days: u32 = p.phases.iter().map(|x| x.days).sum::<u32>().max(1);
        let done_days: u32 = p.phases[..p.phase as usize]
            .iter()
            .map(|x| x.days)
            .sum::<u32>()
            + p.days_done;
        let progress_pm = done_days * 1000 / all_days;
        let paused = p.state == ProjState::Paused;
        let stage = format!(
            "{}, {}",
            ph.name(),
            if !p.begun {
                if p.due.is_some() {
                    "materials on order".to_string()
                } else {
                    "not begun".to_string()
                }
            } else if paused {
                format!("paused after day {} of {}", p.days_done, ph.days)
            } else {
                // As the works' own panel line counts: days finished.
                format!("{} of {} days done", p.days_done, ph.days)
            }
        );
        let (fl, fr, br, bl) = (q[0], q[1], q[2], q[3]);
        let front_mid = lerp(fl, fr, 1, 2);
        // Out of the front, toward the street.
        let out_front = |p: PosMm, d: i64| toward(p, bl, fl, d);
        let mut site = Site {
            building: b,
            project: p.id,
            stage,
            progress_pm,
            shell: None,
            scaffold: vec![],
            scaffold_mm: 0,
            kit: vec![],
            workers: vec![],
            paused,
        };
        let mut spots: Vec<PosMm> = Vec::new();
        let walls = matches!(ph.step, Step::Extend);
        if p.begun && walls {
            if let Ok(n) = self.extended_quad(b, p.ask.size_mm) {
                let h = (STOREY_MM * p.days_done as i64 / ph.days.max(1) as i64).max(300);
                let shell = [bl, br, n[2], n[3]];
                site.shell = Some((shell, h));
                // Round its three outer sides, a metre out.
                let out = SCAFFOLD_OUT_MM;
                let c2 = toward(toward(n[2], bl, br, out), fl, bl, out);
                let c3 = toward(toward(n[3], br, bl, out), fl, bl, out);
                let a2 = toward(br, bl, br, out);
                let a3 = toward(bl, br, bl, out);
                site.scaffold = vec![(a2, c2), (c2, c3), (c3, a3)];
                site.scaffold_mm = (h + 1_000).min(STOREY_MM + 1_000);
                spots.extend([
                    lerp(a2, c2, 1, 2),
                    lerp(c2, c3, 1, 3),
                    lerp(c2, c3, 2, 3),
                    lerp(c3, a3, 1, 2),
                ]);
                site.kit
                    .push((Kit::Mixer, toward(toward(bl, br, bl, 2_500), fl, bl, 1_500)));
                spots.push(toward(toward(bl, br, bl, 1_800), fl, bl, 1_500));
            }
        }
        if p.begun && matches!(ph.step, Step::Door | Step::Whole) {
            // A scaffold at the front where the new door and stair go.
            let d = lerp(fl, fr, 15, 100);
            let a = out_front(toward(d, fr, fl, 1_500), SCAFFOLD_OUT_MM);
            let c = out_front(toward(d, fl, fr, 1_500), SCAFFOLD_OUT_MM);
            site.scaffold.push((a, c));
            site.scaffold_mm = site.scaffold_mm.max(STOREY_MM + 1_000);
            spots.push(lerp(a, c, 1, 2));
        }
        if p.begun && matches!(ph.step, Step::FitOut | Step::Whole) {
            // Inside, at the shop front.
            spots
                .extend([lerp(fl, fr, 1, 3), lerp(fl, fr, 2, 3)].map(|x| toward(x, fl, bl, 1_500)));
        }
        if p.begun {
            site.kit
                .push((Kit::Skip, out_front(lerp(fl, fr, 3, 4), 2_000)));
        }
        if p.due.is_some() && !(p.begun && p.days_done + 1 >= ph.days) {
            site.kit
                .push((Kit::Pallet, out_front(lerp(fl, fr, 1, 4), 1_500)));
        }
        // The builders: on site, working hours, not paused.
        let hour = (self.tick % TICKS_PER_DAY) / 3_600;
        let working =
            p.begun && p.on_site && !paused && (ON_SITE_HOURS.0..ON_SITE_HOURS.1).contains(&hour);
        if working {
            if let Some(v) = self.kerb_for(front_mid) {
                site.kit.push((Kit::Van, v));
            }
            let crew = match ph.step {
                Step::Extend | Step::Whole => 3,
                Step::Door | Step::FitOut => 2,
            };
            if spots.is_empty() {
                spots.push(out_front(front_mid, 1_000));
            }
            for i in 0..crew {
                let at = spots[(i + hour as usize) % spots.len()];
                // Side by side where two share a job.
                site.workers
                    .push(toward(at, fl, fr, (i as i64) * 600 - 600));
            }
        }
        Some(site)
    }

    /// Where a van stops at the kerb nearest `p`: in the street, its near
    /// side a little off the kerb.
    fn kerb_for(&self, p: PosMm) -> Option<PosMm> {
        let mut best: Option<(i64, PosMm, PosMm, i64)> = None;
        for e in &self.graph.edges {
            if e.removed || e.kind != EdgeKind::Street {
                continue;
            }
            let (a, b) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if a.z != 0 || b.z != 0 {
                continue;
            }
            let d = crate::props::pt_seg(p, a, b);
            if best.as_ref().is_none_or(|x| d < x.0) {
                let half = e
                    .road
                    .map(|r| self.road_section(r).carriageway_half())
                    .unwrap_or(crate::bodies::KERB_EDGE_MM);
                // The nearest point on the line.
                let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
                let len2 = (dx * dx + dy * dy).max(1);
                let t = ((p.x - a.x) as i128 * dx + (p.y - a.y) as i128 * dy).clamp(0, len2);
                let on = PosMm::new(
                    a.x + (dx * t / len2) as i64,
                    a.y + (dy * t / len2) as i64,
                    0,
                );
                best = Some((d, on, p, half));
            }
        }
        let (d, on, p, half) = best?;
        if d > 40_000 {
            return None;
        }
        Some(toward(on, on, p, (half - 1_200).max(0)))
    }

    /// `FinishProject`: the rest of project `project` now (Creative).
    pub(crate) fn cmd_finish_project(&mut self, project: u32) -> Result<String, String> {
        if self.works.mode != WorksMode::Creative {
            return Err("only in Creative can works be finished at once".into());
        }
        let pi = self
            .redevelop
            .projects
            .iter()
            .position(|p| p.id == project)
            .ok_or("no such works")?;
        self.finish_at_once(pi)
    }

    /// The rest of project `pi` now, its days worked and paid with no time
    /// passing (Creative's "finish now"; instant building works, Section
    /// 93). Nothing changes if it cannot finish.
    pub(crate) fn finish_at_once(&mut self, pi: usize) -> Result<String, String> {
        let name = self.buildings[self.redevelop.projects[pi].ask.building.index()]
            .name
            .clone();
        match self.redevelop.projects[pi].state {
            ProjState::Done => return Err(format!("the works at {name} are finished already")),
            ProjState::Cancelled => return Err(format!("the works at {name} were called off")),
            ProjState::Paused => {
                return Err(format!(
                    "the works at {name} are paused: resume them first (9)"
                ))
            }
            ProjState::Running => {}
        }
        // Done on a copy, so works that cannot finish change nothing.
        let mut w = self.clone();
        // At once, the council's builders are lent from any other site of
        // theirs and are back there after, as if never away.
        let council = w.redevelop.projects[pi].council;
        let lent: Vec<usize> = (0..w.redevelop.projects.len())
            .filter(|&i| {
                let q = &w.redevelop.projects[i];
                i != pi && q.council == council && q.on_site
            })
            .collect();
        for &i in &lent {
            w.redevelop.projects[i].on_site = false;
        }
        let mut guard = 0;
        loop {
            guard += 1;
            let before = {
                let p = &w.redevelop.projects[pi];
                (p.phase, p.begun, p.on_site, p.days_done, p.due, p.state)
            };
            if before.5 != ProjState::Running {
                break;
            }
            if guard > 10_000 {
                return Err(format!("the works at {name} would not finish"));
            }
            w.project_step_now(pi);
            let after = {
                let p = &w.redevelop.projects[pi];
                (p.phase, p.begun, p.on_site, p.days_done, p.due, p.state)
            };
            if after == before {
                let why = w.redevelop.projects[pi].wait.clone();
                return Err(format!(
                    "the works at {name} cannot be finished now: {}",
                    if why.is_empty() {
                        "they are held up".into()
                    } else {
                        why
                    }
                ));
            }
        }
        for &i in &lent {
            w.redevelop.projects[i].on_site = true;
        }
        let p = &w.redevelop.projects[pi];
        let msg = format!(
            "the works at {name} finished at once: {} in all",
            crate::works::pounds(p.spent_p)
        );
        *self = w;
        Ok(msg)
    }
}

#[cfg(test)]
#[path = "site_tests.rs"]
mod tests;
