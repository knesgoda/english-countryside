//! Deterministic town layouts built only through ordinary player commands.
//! Used by the dense district fixture and the benchmark ladder, so the bench
//! measures the same code paths a player's village uses.
//!
//! Layout: a north-south spine street off the regional road, east-west streets
//! every 60 m, a service lane behind each row of plots, and plots on both sides
//! of each street.

use crate::content;
use crate::geo::EdgeKind;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

const SPINE_X: i64 = 280;
const STREET_GAP: i64 = 60;
const SECTION: i64 = 200;
const PLOT_GAP: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// Cottages and terraced pairs, a shop, a pub, a school and a carrier's
    /// yard.
    Village,
    /// Blocks of flats, corner shops with flats above, and carriers' yards.
    Dense,
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(out: &mut Vec<Command>, a: (i64, i64), b: (i64, i64), kind: EdgeKind) {
    out.push(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    });
}

/// Build a straight road in sections no longer than the per-command limit.
fn long_road(out: &mut Vec<Command>, a: (i64, i64), b: (i64, i64), kind: EdgeKind) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.abs().max(dy.abs());
    let n = (len + SECTION - 1) / SECTION;
    for i in 0..n {
        let p = (a.0 + dx * i / n, a.1 + dy * i / n);
        let q = (a.0 + dx * (i + 1) / n, a.1 + dy * (i + 1) / n);
        road(out, p, q, kind);
    }
}

fn pick(mix: Mix, plot: usize) -> &'static str {
    match mix {
        Mix::Village => match plot {
            p if p % 40 == 21 => "ec.yard",
            p if p % 60 == 7 => "ec.pub",
            p if p % 120 == 30 => "ec.school",
            p if p % 20 == 3 => "ec.shop_with_flat",
            p if p % 3 == 0 => "ec.cottage",
            _ => "ec.terrace_pair",
        },
        Mix::Dense => match plot {
            p if p % 24 == 21 => "ec.yard",
            p if p % 60 == 7 => "ec.pub",
            p if p % 120 == 30 => "ec.school",
            p if p % 8 == 3 => "ec.shop_with_flats",
            _ => "ec.flats_block",
        },
    }
}

fn homes_in(def: &content::BuildingDef) -> usize {
    def.units.iter().filter(|u| u.capacity > 0).count()
}

/// Commands that lay out a town with at least `target_homes` dwellings.
pub fn town_commands(target_homes: usize, mix: Mix, street_len: i64) -> Vec<Command> {
    let cat = content::catalogue();
    let def = |id: &str| cat.iter().find(|d| d.id == id).unwrap();
    // Plan plots street by street until there are enough homes.
    let mut plots: Vec<(i64, i64, u32, &'static str)> = Vec::new();
    let mut streets: Vec<i64> = Vec::new();
    let mut homes = 0;
    let mut k = 0i64;
    let mut plot = 0usize;
    'streets: loop {
        // Streets alternate north and south of the junction: 0, 60, -60, 120, ...
        let y = if k == 0 {
            0
        } else if k % 2 == 1 {
            (k + 1) / 2 * STREET_GAP
        } else {
            -(k / 2) * STREET_GAP
        };
        k += 1;
        streets.push(y);
        for (side_y, rot) in [(y + 6, 0u32), (y - 6, 2u32)] {
            let mut x = SPINE_X - 12;
            loop {
                let id = pick(mix, plot);
                let d = def(id);
                let w = d.width_mm / 1000;
                if x - w < SPINE_X - street_len + 5 {
                    break;
                }
                plots.push((x - w / 2, side_y, rot, id));
                plot += 1;
                homes += homes_in(d);
                x -= w + PLOT_GAP;
                if homes >= target_homes {
                    break 'streets;
                }
            }
        }
    }
    let (lo, hi) = (
        *streets.iter().min().unwrap(),
        *streets.iter().max().unwrap(),
    );
    let mut out = Vec::new();
    // Spine first, then the link from the regional road, then the streets.
    long_road(
        &mut out,
        (SPINE_X, lo - 40),
        (SPINE_X, hi + 40),
        EdgeKind::Street,
    );
    road(&mut out, (300, 0), (SPINE_X, 0), EdgeKind::Street);
    let mut lanes = std::collections::BTreeSet::new();
    for &y in &streets {
        long_road(
            &mut out,
            (SPINE_X, y),
            (SPINE_X - street_len, y),
            EdgeKind::Street,
        );
        lanes.insert(y + STREET_GAP / 2);
        lanes.insert(y - STREET_GAP / 2);
    }
    // Service lanes behind each row of plots, shared by back-to-back rows.
    for ly in lanes {
        long_road(
            &mut out,
            (SPINE_X, ly),
            (SPINE_X - street_len, ly),
            EdgeKind::ServiceLane,
        );
    }
    for (x, y, rot, id) in plots {
        out.push(Command::PlaceBuilding {
            def: id.into(),
            front: m(x, y),
            rot,
        });
    }
    out
}

#[derive(Clone, Debug)]
pub struct TownBuild {
    pub commands: usize,
    pub rejected: Vec<String>,
    pub days_to_fill: u64,
}

/// Lay out a town on a blank map, welcome newcomers, and run until every home
/// is taken (or `max_days` pass).
pub fn build_town(seed: u64, target_homes: usize, mix: Mix, max_days: u64) -> (World, TownBuild) {
    build_town_with(seed, target_homes, mix, max_days, |_| {})
}

/// As `build_town`, with `before_settlers` run once the town is laid out and
/// before newcomers start arriving (to invite chosen households first or add
/// buildings, through ordinary commands).
pub fn build_town_with(
    seed: u64,
    target_homes: usize,
    mix: Mix,
    max_days: u64,
    before_settlers: impl FnOnce(&mut World),
) -> (World, TownBuild) {
    let mut w = World::blank(seed);
    let cmds = town_commands(target_homes, mix, 600);
    let mut rejected = Vec::new();
    for c in &cmds {
        if let Err(e) = w.submit(c.clone()) {
            rejected.push(format!("{}: {e}", crate::world::command_label(c)));
        }
    }
    before_settlers(&mut w);
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: u32::MAX,
    })
    .expect("gateway exists");
    let mut days = 0;
    while !w.vacant_homes().is_empty() && days < max_days {
        days += 1;
        w.run_until(days * TICKS_PER_DAY);
    }
    let n = cmds.len();
    (
        w,
        TownBuild {
            commands: n,
            rejected,
            days_to_fill: days,
        },
    )
}
