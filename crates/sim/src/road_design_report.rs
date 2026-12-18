//! Section 79: designing a street's cross-section (GP-002).
//! `ec_headless roads`.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::placement::EditHistory;
use crate::replace_report::{lane, lived_lane, m};
use crate::road_design::*;
use crate::world::{Command, World};
use ec_sim_core::ids::RoadId;
use ec_sim_core::time::TICKS_PER_DAY;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct RoadsReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl RoadsReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut RoadsReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// The lane the cottages stand on.
pub fn the_lane(w: &World) -> RoadId {
    let e = w.way_at(m(220, 0), 2_000).expect("the lane");
    w.graph.edge(e).road.expect("a road")
}

/// A village street: setts, a cycle lane each way, parking and a tree-lined
/// verge on the side away from the cottages.
pub fn boulevard() -> Section {
    Section {
        cycle_l: true,
        cycle_r: true,
        park_l: true,
        verge_l: 3_000,
        tree_m: 10,
        surface: SETTS,
        ..Section::default()
    }
}

/// A country lane: single track, no pavements, grass verges, no lines.
pub fn country_lane() -> Section {
    Section {
        lanes: 1,
        lane_mm: 3_000,
        pave_l: 0,
        pave_r: 0,
        verge_l: 1_000,
        verge_r: 1_000,
        marks: NO_LINES,
        ..Section::default()
    }
}

fn design(r: RoadId, s: Section) -> Command {
    Command::DesignRoad {
        road: r,
        section: s,
    }
}

/// The lane with its street designed, for the pictures.
pub fn show_street() -> World {
    let mut w = lane();
    let r = the_lane(&w);
    w.submit(design(r, boulevard())).expect("the boulevard");
    w
}

pub fn run() -> RoadsReport {
    let mut rep = RoadsReport::default();
    let w0 = lane();
    let r = the_lane(&w0);

    let std = Section::default();
    let line = w0.design_line(r).unwrap_or_default();
    check(
        &mut rep,
        "Every street starts as streets were drawn before",
        std.carriageway_half() == crate::bodies::KERB_EDGE_MM && std.width() == 11_000,
        line.clone(),
    );
    rep.samples.push(line);

    let mut w = w0.clone();
    let t = Instant::now();
    let msg = w.submit(design(r, boulevard()));
    let took = t.elapsed();
    let (bays, trees) = w.road_counts(r);
    check(
        &mut rep,
        "A street gets setts, cycle lanes, parking and a tree-lined verge",
        msg.is_ok() && bays > 0 && trees > 0 && w.road_section(r) == boulevard(),
        format!(
            "{}; {:.1} ms",
            msg.clone().unwrap_or_else(|e| e),
            took.as_secs_f64() * 1000.0
        ),
    );
    if let Ok(m) = &msg {
        rep.samples.push(m.clone());
    }

    // The network and life on it are as they were: a lived-in lane run a
    // day with and without the design differs only in the design.
    let lived = lived_lane();
    let mut a = lived.clone();
    let mut b = lived.clone();
    let ok = b.submit(design(r, boulevard())).is_ok();
    let until = a.tick + TICKS_PER_DAY;
    a.run_until(until);
    b.run_until(until);
    let same_graph =
        a.graph.edges.len() == b.graph.edges.len() && a.graph.nodes.len() == b.graph.nodes.len();
    let mut b2 = b.clone();
    b2.road_design = Default::default();
    b2.journal = a.journal.clone();
    check(
        &mut rep,
        "The network regenerates safely: nothing joined to the street changes",
        ok && same_graph && b2.state_hash() == a.state_hash(),
        format!(
            "{} nodes and {} ways before and after; a day of life the same in every other respect",
            a.graph.nodes.len(),
            a.graph.edges.len()
        ),
    );

    let mut w = w0.clone();
    let wider = w.submit(design(
        r,
        Section {
            pave_r: 4_000,
            ..std
        },
    ));
    let too_wide = w.submit(design(
        r,
        Section {
            pave_r: 4_000,
            verge_r: 1_000,
            ..std
        },
    ));
    let narrower = w.submit(design(r, Section { pave_r: 0, ..std }));
    check(
        &mut rep,
        "A wider side may not reach a building it did not; narrowing is always safe",
        wider.is_ok()
            && too_wide
                .as_ref()
                .is_err_and(|e| e.contains("would run into Cottage"))
            && narrower.is_ok(),
        format!(
            "4 m pavement on the cottages' side: fits; with a 1 m verge too: \"{}\"",
            too_wide.clone().err().unwrap_or_default()
        ),
    );
    if let Err(e) = too_wide {
        rep.samples.push(e);
    }

    let mut w = w0.clone();
    let _ = w.submit(Command::BuildRoad {
        a: m(280, -12),
        b: m(140, -12),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    let alongside = w.submit(design(
        r,
        Section {
            verge_l: 2_000,
            ..std
        },
    ));
    check(
        &mut rep,
        "Nor another street alongside",
        alongside
            .as_ref()
            .is_err_and(|e| e.contains("would run into") && !e.contains("Cottage")),
        format!(
            "a street 12 m away; a 2 m verge toward it: \"{}\"",
            alongside.err().unwrap_or_default()
        ),
    );

    let bad = [
        Section {
            lanes: 1,
            median_mm: 2_000,
            ..std
        },
        Section { tree_m: 10, ..std },
        Section {
            park_l: true,
            marks: DOUBLE_YELLOW,
            ..std
        },
        Section {
            lane_mm: 5_000,
            ..std
        },
    ];
    let whys: Vec<String> = bad.iter().filter_map(|s| s.problem()).collect();
    check(
        &mut rep,
        "What cannot be built anywhere is refused, saying why",
        whys.len() == bad.len(),
        whys.join("; "),
    );

    let mut w = w0.clone();
    let lane_msg = w.submit(design(r, country_lane()));
    let l = w.design_line(r).unwrap_or_default();
    check(
        &mut rep,
        "A country lane: single track, verges, no pavements, no lines",
        lane_msg.is_ok()
            && l.contains("single track")
            && l.contains("people walk in the road")
            && w.road_section(r).width() == 5_000,
        l.clone(),
    );
    rep.samples.push(l);

    let mut w = w0.clone();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    let _ = h.submit(&mut w, design(r, boulevard()));
    let after = w.state_hash();
    let loaded = World::load_string(&w.save_string())
        .map(|x| x.state_hash() == after)
        .unwrap_or(false);
    let undone = h.undo(&mut w).is_ok() && w.state_hash() == before;
    let redone = h.redo(&mut w).is_ok() && w.state_hash() == after;
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    let replayed = again.state_hash() == w.state_hash();
    check(
        &mut rep,
        "Undo, redo, a save and the journal all give the same world",
        loaded && undone && redone && replayed,
        format!("loaded {loaded}, replayed {replayed}, undone {undone}, redone {redone}"),
    );

    let mut w = w0.clone();
    let _ = w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let q = w.works_quote(&design(r, boulevard()));
    let paid = q
        .as_ref()
        .is_some_and(|q| q.p == w.design_price(r, &boulevard()) && q.payer == w.council_of_road(r));
    check(
        &mut rep,
        "In Management the street's council pays for what changes",
        paid,
        q.map(|q| format!("{}: {}", q.what, crate::demolition_report::pounds(q.p)))
            .unwrap_or_default(),
    );
    rep
}

pub fn markdown(r: &RoadsReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 79: designing a street's cross-section (GP-002)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
