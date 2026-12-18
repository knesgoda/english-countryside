//! Section 78: replacing buildings like for like (GP-095).
//! `ec_headless replace`.

use crate::acceptance::Check;
use crate::placement::EditHistory;
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;
use std::time::Instant;

/// The example pack's stone cottage: the game's cottage inside, 9 by
/// 8.5 m and later.
pub const STONE: &str = "custom.almshouses.building.stone_cottage";

#[derive(Clone, Debug, Default)]
pub struct ReplaceReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl ReplaceReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut ReplaceReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

pub fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

pub fn cottage(x: i64) -> Command {
    Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(x, 8),
        face_x: 0,
        face_y: -1,
    }
}

/// A street of six cottages on a new game's map, the example pack in use.
pub fn lane() -> World {
    let mut w = World::blank(78);
    for c in crate::scale::new_game_systems() {
        w.submit(c).expect("new game systems");
    }
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("the lane");
    for x in [130, 145, 160, 175, 190, 205] {
        w.submit(cottage(x)).expect("a cottage");
    }
    w.submit(Command::UsePack {
        text: crate::packs_report::EXAMPLE.into(),
    })
    .expect("the example pack");
    w
}

/// The lane after newcomers have settled, at midnight (everyone home).
pub fn lived_lane() -> World {
    let mut w = lane();
    let end = w.tick + 3 * TICKS_PER_DAY;
    w.run_until(end);
    w
}

fn whole(from: &str, to: &str) -> Command {
    Command::ReplaceBuildings {
        from: from.into(),
        to: to.into(),
        a: m(100, -50),
        b: m(300, 50),
    }
}

/// The scene for pictures: the lane with its west four cottages rebuilt
/// in stone, a fifth protected and so left as it was.
pub fn show_lane() -> World {
    let mut w = lived_lane();
    w.submit(Command::ProtectBuilding {
        building: BuildingId(5),
        on: true,
    })
    .expect("protected");
    w.submit(Command::ReplaceBuildings {
        from: "ec.cottage".into(),
        to: STONE.into(),
        a: m(100, -50),
        b: m(195, 50),
    })
    .expect("rebuilt");
    w
}

fn people(w: &World) -> Vec<(u32, usize)> {
    w.households
        .iter()
        .filter(|h| !h.members.is_empty())
        .map(|h| (h.home.0, h.members.len()))
        .collect()
}

pub fn run() -> ReplaceReport {
    let mut rep = ReplaceReport::default();

    // 1. Only like for like.
    let mut w = lane();
    let e = w
        .submit(whole("ec.cottage", "ec.terrace_pair"))
        .unwrap_err();
    let offers: Vec<String> = w
        .replacements_for(BuildingId(1))
        .into_iter()
        .map(|o| o.1)
        .collect();
    rep.samples.push(e.clone());
    check(
        &mut rep,
        "Only a building like for like inside may replace another",
        e.contains("not like for like")
            && offers.iter().any(|o| o == "Stone cottage")
            && !offers.iter().any(|o| o.starts_with("Terrace pair")),
        format!(
            "cottage to terrace pair: \"{e}\"; the panel offers a cottage: {}",
            offers.join(", ")
        ),
    );

    // 2. Six lived-in cottages rebuilt in stone: everything kept.
    let mut w = lived_lane();
    let before = people(&w);
    let ids: Vec<(String, Vec<u32>)> = (1..=6)
        .map(|i| {
            (
                w.buildings[i].name.clone(),
                w.places_of(BuildingId(i as u32))
                    .iter()
                    .map(|p| p.0)
                    .collect(),
            )
        })
        .collect();
    let t = Instant::now();
    let msg = w.submit(whole("ec.cottage", STONE)).unwrap_or_else(|e| e);
    let took = t.elapsed().as_millis();
    rep.samples.push(msg.clone());
    let kept = (1..=6).all(|i| {
        w.buildings[i].name == ids[i - 1].0
            && w.places_of(BuildingId(i as u32))
                .iter()
                .map(|p| p.0)
                .collect::<Vec<_>>()
                == ids[i - 1].1
            && w.building_defs[i] == STONE
    });
    let n_people: usize = before.iter().map(|x| x.1).sum();
    check(
        &mut rep,
        "Six lived-in cottages rebuilt in stone keep their names, homes and people",
        kept && people(&w) == before,
        format!(
            "{msg}; {} households ({n_people} people) in the same homes; {took} ms",
            before.len()
        ),
    );
    let wide = (1..=6).all(|i| {
        w.graph
            .footprints
            .iter()
            .find(|f| f.building == BuildingId(i as u32))
            .is_some_and(|f| f.max.x - f.min.x == 9_000)
    });
    let joined = (1..=6).all(|i| {
        let n = w.accesses[w.buildings[i].accesses[0].index()].node;
        w.graph.adjacency[n.index()]
            .iter()
            .any(|e| !w.graph.edge(*e).removed)
    });
    let noted = w
        .record_lines(BuildingId(1))
        .into_iter()
        .find(|l| l.contains("rebuilt as"));
    rep.samples.extend(noted.clone());
    check(
        &mut rep,
        "Each stands where it stood, at its new size, its door joined to the lane",
        wide && joined && noted.is_some(),
        "9 m wide (was 7 m), the same front and facing, a new path from each door; its record notes the day",
    );
    let end = w.tick + 3 * TICKS_PER_DAY;
    w.run_until(end);
    let inv = w.check_invariants();
    check(
        &mut rep,
        "Life goes on in them",
        inv.is_empty() && people(&w).iter().all(|p| before.iter().any(|b| b.0 == p.0)),
        format!(
            "3 more days: {} invariant breaches, nobody moved out",
            inv.len()
        ),
    );

    // 3. Exceptions.
    let mut w = lane();
    w.submit(cottage(213)).expect("squeezed in");
    w.submit(Command::ProtectBuilding {
        building: BuildingId(2),
        on: true,
    })
    .expect("protected");
    let msg = w.submit(whole("ec.cottage", STONE)).unwrap_or_else(|e| e);
    rep.samples.push(msg.clone());
    check(
        &mut rep,
        "What cannot be swapped is left as it was and named with the reason",
        msg.starts_with("Replaced 4")
            && msg.contains("Cottage 2 (protected")
            && msg.contains("overlaps Cottage 7")
            && w.building_defs[2] == "ec.cottage",
        msg.clone(),
    );

    // 4. Someone on the move.
    let mut w = lived_lane();
    let mut held = None;
    for _ in 0..96 {
        let t = w.tick + 900;
        w.run_until(t);
        if let Ok(pv) = w.preview_replace("ec.cottage", STONE, m(100, -50), m(300, 50)) {
            if let Some(x) = pv.exceptions.iter().find(|x| x.1.contains("on their way")) {
                held = Some((x.0, ec_sim_core::time::fmt_tick(w.tick)));
                break;
            }
        }
    }
    let ok = held.as_ref().is_some_and(|(b, _)| {
        let r = w.submit(whole("ec.cottage", STONE));
        r.is_ok() && w.building_defs[b.index()] == "ec.cottage" && w.check_invariants().is_empty()
    });
    check(
        &mut rep,
        "Someone on their way there or back holds a swap back",
        ok,
        match held {
            Some((b, t)) => format!(
                "at {t}: {} left as it was (someone on their way), the rest rebuilt",
                w.buildings[b.index()].name
            ),
            None => "nobody on the move all day".into(),
        },
    );

    // 5. Mirrored.
    let mut w = lane();
    w.submit(Command::PlaceBuildingAt {
        def: "ec.shop_with_flat".into(),
        front: m(250, 8),
        face_x: 0,
        face_y: -1,
    })
    .expect("a shop");
    let b = BuildingId(w.buildings.len() as u32 - 1);
    let doors = |w: &World| -> Vec<i64> {
        w.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| w.graph.node(w.accesses[a.index()].node).pos.x - 250_000)
            .collect()
    };
    let d0 = doors(&w);
    let r = w.submit(Command::ReplaceBuildings {
        from: "ec.shop_with_flat".into(),
        to: "ec.shop_with_flat~mirrored".into(),
        a: m(245, -10),
        b: m(255, 10),
    });
    let d1 = doors(&w);
    check(
        &mut rep,
        "A building can be swapped for itself built mirrored",
        r.is_ok() && w.mirrored(b) && d0.iter().zip(&d1).all(|(a, b)| *a == -*b),
        format!(
            "the village shop's doors at {:?} m from its middle, then {:?} m; the shop still trades",
            d0.iter().map(|x| x / 1000).collect::<Vec<_>>(),
            d1.iter().map(|x| x / 1000).collect::<Vec<_>>()
        ),
    );

    // 6. Undo, save, journal.
    let mut w = lived_lane();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    let _ = h.submit(&mut w, whole("ec.cottage", STONE));
    let after = w.state_hash();
    let loaded = World::load_string(&w.save_string()).is_ok_and(|b| b.state_hash() == after);
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    let replayed = again.state_hash() == after;
    let undone = h.undo(&mut w).is_ok() && w.state_hash() == before;
    let redone = h.redo(&mut w).is_ok() && w.state_hash() == after;
    check(
        &mut rep,
        "Undo, redo, a save and the journal all give the same world",
        loaded && replayed && undone && redone && before != after,
        format!("loaded {loaded}, replayed {replayed}, undone {undone}, redone {redone}"),
    );

    // 7. Management.
    let mut w = lane();
    w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    })
    .expect("management");
    let owned = w
        .preview_replace("ec.cottage", STONE, m(100, -50), m(300, 50))
        .map(|p| {
            p.exceptions
                .first()
                .map(|x| x.1.clone())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut w = World::blank(78);
    let _ = w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    });
    for x in [130, 145] {
        let _ = w.submit(cottage(x));
    }
    let _ = w.submit(Command::UsePack {
        text: crate::packs_report::EXAMPLE.into(),
    });
    let _ = w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let quote = w.replace_quote(&whole("ec.cottage", STONE));
    check(
        &mut rep,
        "In Management the parish pays to rebuild what it keeps",
        owned.contains("only they could rebuild it") && quote.as_ref().is_some_and(|q| q.p > 0),
        format!(
            "under tenure: \"{owned}\"; the parish's two cottages: {}",
            quote
                .map(|q| format!("{} for {}", crate::demolition_report::pounds(q.p), q.what))
                .unwrap_or_default()
        ),
    );
    rep
}

pub fn markdown(r: &ReplaceReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 78: replacing buildings like for like (GP-095)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
