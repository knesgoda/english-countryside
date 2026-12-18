//! Section 85: hedgehog highways (GP-010A).

use super::*;
use crate::placement::EditHistory;
use crate::redevelop_report::{street_world, DETACHED, TERRACE};
use crate::wildlife::Species;
use crate::world::Command;
use ec_sim_core::time::at;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1_000, y * 1_000, 0)
}

/// Market Street with wild animals, its terrace's gardens fenced.
pub(crate) fn fenced(gaps: bool) -> World {
    let mut w = street_world();
    w.submit(Command::SetWildlife { on: true }).unwrap();
    w.submit(Command::FenceGardens {
        zone: TERRACE,
        gaps,
    })
    .unwrap();
    w
}

#[test]
fn a_crossing_is_seen_and_a_gap_lets_it_through_nearby_only() {
    let (a, b) = (m(0, 0), m(10, 0));
    assert!(meets(m(5, -1), m(5, 1), a, b));
    assert!(!meets(m(11, -1), m(11, 1), a, b));
    assert!(!meets(m(0, 1), m(10, 1), a, b));
    let shut = Barriers {
        panels: vec![Panel { prop: 0, a, b }],
        gaps: vec![],
    };
    assert!(!shut.clear(m(5, -1), m(5, 1)));
    assert!(shut.via(m(5, -1), m(5, 1)).is_empty());
    let open = Barriers {
        gaps: vec![Gap {
            prop: 0,
            at: m(2, 0),
            across: (0, 1_500),
        }],
        ..shut
    };
    // Far from the gap: still shut.
    assert!(!open.clear(m(5, -1), m(5, 1)));
    // By it: through, and by way of it.
    assert!(open.clear(m(2, -3), m(3, 3)));
    assert_eq!(open.via(m(2, -3), m(3, 3)), vec![m(2, 0)]);
    assert_eq!(
        open.gap_sides(m(0, -5), 20_000),
        vec![PosMm::new(2_000, 1_500, 0), PosMm::new(2_000, -1_500, 0)]
    );
}

#[test]
fn fence_gardens_fences_each_back_garden_once_with_a_gap_in_each() {
    let w = fenced(true);
    let (all, open) = w.hog_links();
    assert!(all >= 10 && open >= 5, "{all} {open}");
    // Shared sides are fenced once: no panel stands on another.
    let fence = kind_named("fence").unwrap();
    let ps: Vec<PosMm> = w
        .props
        .list
        .iter()
        .filter(|p| p.kind == fence && !p.removed)
        .map(|p| p.at)
        .collect();
    for (i, p) in ps.iter().enumerate() {
        assert!(ps[i + 1..].iter().all(|q| q.dist_mm(*p) > 500));
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Again: fenced already.
    let mut w = w;
    let e = w
        .submit(Command::FenceGardens {
            zone: TERRACE,
            gaps: true,
        })
        .unwrap_err();
    assert!(e.contains("fenced already"), "{e}");
    // The detached houses opposite are fenced on their own.
    w.submit(Command::FenceGardens {
        zone: DETACHED,
        gaps: false,
    })
    .unwrap();
    let (all2, open2) = w.hog_links();
    assert!(all2 > all && open2 == open, "{all2} {open2}");
}

#[test]
fn a_gap_is_cut_filled_saved_and_undone() {
    let mut w = fenced(false);
    let fence = kind_named("fence").unwrap();
    let p = w.props.list.iter().position(|x| x.kind == fence).unwrap() as u32;
    assert!(
        w.hog_lines(p)[1].contains("No hedgehog gap"),
        "{:?}",
        w.hog_lines(p)
    );
    let before = w.state_hash();
    let mut h = EditHistory::new();
    h.submit(&mut w, Command::HedgehogGap { prop: p, on: true })
        .unwrap();
    assert!(w.hog_gap(p));
    assert!(w.hog_lines(p)[0].contains("Hedgehog highway"));
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    w.submit(Command::HedgehogGap { prop: p, on: true })
        .unwrap();
    let e = w
        .submit(Command::HedgehogGap { prop: p, on: true })
        .unwrap_err();
    assert!(e.contains("already"), "{e}");
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.hog_gaps, w.hog_gaps);
    assert_eq!(back.state_hash(), w.state_hash());
    // Only a fence panel.
    let bench = kind_named("bench").unwrap();
    w.submit(Command::PlaceProp {
        kind: bench,
        at: m(150, -10),
        face_x: 0,
        face_y: 1,
    })
    .unwrap();
    let b = w.props.list.len() as u32 - 1;
    assert!(w
        .submit(Command::HedgehogGap { prop: b, on: true })
        .is_err());
}

#[test]
fn a_removed_panel_takes_its_gap_with_it() {
    let mut w = fenced(true);
    let g = w.hog_gaps.panels[0];
    w.submit(Command::RemoveProp { prop: g }).unwrap();
    assert!(!w.hog_gap(g));
    assert!(w.hog_barriers().panels.iter().all(|f| f.prop != g));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// Every hedgehog leg over the nights to `day`: (from, to).
fn hog_legs(w: &mut World, day: u64) -> Vec<(PosMm, PosMm)> {
    let mut legs = vec![];
    for d in 1..=day {
        w.run_until(at(d, 23, 0));
        for a in &w.wildlife.animals {
            if a.species != Species::Hedgehog {
                continue;
            }
            for s in a.round.windows(2) {
                legs.push((s[0].pos, s[1].pos));
            }
        }
    }
    legs.sort_by_key(|l| (l.0.x, l.0.y, l.1.x, l.1.y));
    legs.dedup();
    legs
}

#[test]
fn hedgehogs_keep_to_shut_fences_and_go_through_the_gaps() {
    let mut shut = fenced(false);
    let bar = shut.hog_barriers();
    let legs = hog_legs(&mut shut, 6);
    assert!(!legs.is_empty(), "hedgehogs about");
    assert!(
        legs.iter().all(|(p, q)| bar.clear(*p, *q)),
        "a hedgehog went through a shut fence"
    );
    let mut open = fenced(true);
    let bar = open.hog_barriers();
    let gaps: Vec<PosMm> = bar.gaps.iter().map(|g| g.at).collect();
    let legs = hog_legs(&mut open, 6);
    let through = legs
        .iter()
        .filter(|(p, q)| gaps.contains(p) || gaps.contains(q))
        .count();
    assert!(through > 0, "no hedgehog used a gap");
    // Each crossing of a fence is at a gap.
    for (p, q) in &legs {
        if !bar.via(*p, *q).is_empty() {
            assert!(gaps.contains(p) || gaps.contains(q), "{p:?} {q:?}");
        }
    }
}

#[test]
fn fenced_gardens_have_no_opening_at_their_corners() {
    // Review: the corner panel of the second line clashed with the first
    // and was left out, leaving a way round every fence.
    for zone in [TERRACE, DETACHED] {
        let mut w = street_world();
        w.submit(Command::FenceGardens { zone, gaps: false })
            .unwrap();
        let bar = w.hog_barriers();
        let z = &w.zoning.zones[zone as usize];
        for (pi, plot) in z.plots.iter().enumerate() {
            if w.garden_lines(zone as usize, pi).is_empty() {
                continue;
            }
            let q = plot.quad();
            let toward = |p: PosMm, to: PosMm, k: i64| {
                let d = p.dist_mm(to).max(1);
                PosMm::new(p.x + (to.x - p.x) * k / d, p.y + (to.y - p.y) * k / d, 0)
            };
            // Each back corner (with its front corner and the other back
            // corner): 50 cm along each line from it, straight across.
            for (c, front, other) in [(q[2], q[1], q[3]), (q[3], q[0], q[2])] {
                let on_back = toward(c, other, 500);
                let on_side = toward(c, front, 500);
                assert!(
                    !bar.clear(
                        toward(on_back, front, 1_000),
                        toward(on_back, front, -1_000)
                    ),
                    "zone {zone} plot {pi}: a way through the back by {c:?}"
                );
                assert!(
                    !bar.clear(
                        toward(on_side, other, 1_000),
                        toward(on_side, other, -1_000)
                    ),
                    "zone {zone} plot {pi}: a way through the side by {c:?}"
                );
            }
        }
    }
}

#[test]
fn a_hedgehog_built_over_does_not_leave_through_a_fence() {
    // Review: the way out of a building put up round a hedgehog only
    // looked at buildings, so it could step straight over a fence.
    let mut w = street_world();
    w.submit(Command::SetWildlife { on: true }).unwrap();
    w.run_until(at(1, 12, 0));
    let fence = kind_named("fence").unwrap();
    let mut done = false;
    let dens: Vec<PosMm> = w
        .wildlife
        .animals
        .iter()
        .filter(|a| a.species == Species::Hedgehog)
        .filter_map(|a| a.round.first().map(|s| s.pos))
        .collect();
    'dens: for den in dens {
        for dy in [-3_000, 3_000, 0] {
            let mut t = w.clone();
            let ok = t
                .submit(Command::PlaceBuilding {
                    def: "ec.terrace_house".into(),
                    front: PosMm::new(den.x, den.y + dy, 0),
                    rot: 0,
                })
                .is_ok();
            let Some(f) = t.graph.footprints.last().cloned() else {
                continue;
            };
            if !ok || !(f.min.x < den.x && den.x < f.max.x && f.min.y < den.y && den.y < f.max.y) {
                continue;
            }
            // A fence ring half a metre out all round.
            let (a, b) = (
                PosMm::new(f.min.x - 500, f.min.y - 500, 0),
                PosMm::new(f.max.x + 500, f.max.y + 500, 0),
            );
            let c = [a, PosMm::new(b.x, a.y, 0), b, PosMm::new(a.x, b.y, 0)];
            for i in 0..4 {
                let _ = t.submit(Command::PropLine {
                    kind: fence,
                    a: c[i],
                    b: c[(i + 1) % 4],
                    bend: None,
                    spacing_mm: crate::prop_lines::default_spacing(fence),
                });
            }
            let bar = t.hog_barriers();
            if bar.panels.len() < 8 {
                continue;
            }
            for d in 1..=3 {
                t.run_until(at(d + 1, 23, 0));
                for an in t
                    .wildlife
                    .animals
                    .iter()
                    .filter(|x| x.species == Species::Hedgehog)
                {
                    for s in an.round.windows(2) {
                        assert!(
                            bar.clear(s[0].pos, s[1].pos),
                            "{:?} -> {:?} over a fence",
                            s[0].pos,
                            s[1].pos
                        );
                    }
                }
            }
            done = true;
            break 'dens;
        }
    }
    assert!(done, "no hedgehog den could be built over");
}
