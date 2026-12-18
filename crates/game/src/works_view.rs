//! Building works on lived-in houses, and dividing and joining plots, in
//! the building and plot panels (Section 54, T-23).
//!
//! On a house: 6 drafts a rear extension (again: 50 cm deeper, back to 2 m
//! after 6 m), 7 a shop below with the household's own door first (again:
//! moving the household out instead); the panel shows the preview. 8
//! begins the draft (Ctrl+8: the council's delegate decides), 9 pauses or
//! resumes the house's works, Shift+9 cancels them (with Ctrl: as the
//! delegate). 0 divides a free plot off the side of the house's plot;
//! Shift+0 joins the house's plot with a free one beside it. On a free
//! plot: 0 divides it in half, Shift+0 joins it with one beside it.

use ec_sim::redevelop::{Ask, WorkKind, EXTEND_MAX_MM, EXTEND_MIN_MM, EXTEND_STEP_MM};
use ec_sim::world::{Command, World as SimWorld};
use ec_sim_core::ids::*;

/// 6 on a house: a rear extension, 50 cm deeper each press.
pub fn draft_extension(b: BuildingId, now: Option<&Ask>) -> Ask {
    let size_mm = match now {
        Some(a) if a.building == b && a.work == WorkKind::Extend => {
            if a.size_mm + EXTEND_STEP_MM > EXTEND_MAX_MM {
                EXTEND_MIN_MM
            } else {
                a.size_mm + EXTEND_STEP_MM
            }
        }
        _ => 3_000,
    };
    Ask {
        building: b,
        work: WorkKind::Extend,
        size_mm,
        door_first: false,
        rehouse: false,
        delegate: false,
    }
}

/// 7 on a house: a shop below with their own door first; again, moving
/// the household out instead.
pub fn draft_shop(b: BuildingId, now: Option<&Ask>) -> Ask {
    let door_first = !matches!(now, Some(a) if a.building == b
        && a.work == WorkKind::ShopBelow
        && a.door_first);
    Ask {
        building: b,
        work: WorkKind::ShopBelow,
        size_mm: 0,
        door_first,
        rehouse: !door_first,
        delegate: false,
    }
}

/// The building panel's works lines: its projects, the draft's preview,
/// and the keys.
pub fn works_text(w: &SimWorld, b: BuildingId, draft: Option<&Ask>) -> String {
    let mut s = String::new();
    for l in w.project_lines(b) {
        s.push_str(&l);
        s.push('\n');
    }
    if let Some(a) = draft.filter(|a| a.building == b) {
        let pv = w.project_preview(a);
        s.push_str("WORKS DRAFT (8 begins, Ctrl+8 the delegate decides):\n");
        for l in pv.lines {
            s.push_str(&format!(" {l}\n"));
        }
        if let Some(r) = pv.refusal {
            s.push_str(&format!(" Cannot go ahead: {r}\n"));
        }
    }
    let house = w.buildings.get(b.index()).is_some_and(|x| {
        x.units.len() == 1
            && x.accesses.len() == 1
            && w.units[x.units[0].index()].usage == ec_sim::model::UnitUse::Dwelling
    });
    if let Some(site) = w.works_site(b) {
        s.push_str(&site_line(&site));
        s.push('\n');
    }
    if w.project_on(b).is_some() {
        s.push_str("9 pause or resume the works, Shift+9 cancel them (Ctrl: as the delegate)\n");
        s.push_str("Shift+8 finish the works at once (Creative)\n");
    } else if house {
        s.push_str(
            "6 draft a rear extension (again: deeper), 7 a shop below (again: moving them out)\n",
        );
    }
    if let Some((zi, pi)) = w.plot_of_building(b) {
        let hist = w.parcel_history(zi, pi);
        for h in hist.iter().rev().take(3) {
            s.push_str(&format!("Plot: {h}\n"));
        }
        s.push_str(
            "0 divide a plot off this one's free side, Shift+0 join a free plot beside it\n",
        );
    }
    s
}

/// The site in one line: the stage, how far on, and who and what is there.
pub fn site_line(site: &ec_sim::site::Site) -> String {
    let mut s = format!("On site: {} ({}% done)", site.stage, site.progress_pm / 10);
    if site.paused {
        s.push_str(", paused");
    } else if site.workers.is_empty() {
        s.push_str(", no builders here now");
    } else {
        s.push_str(&format!(", {} builders at work", site.workers.len()));
    }
    if !site.kit.is_empty() {
        let kit: Vec<&str> = site.kit.iter().map(|(k, _)| k.label()).collect();
        s.push_str(&format!("; {}", kit.join(", ")));
    }
    s
}

/// Where to divide a house's plot: as far from the house's side as leaves
/// the wider free part, if either side has room.
pub fn split_beside_house(w: &SimWorld, zone: u32, plot: u32) -> Option<i64> {
    let p = w
        .zoning
        .zones
        .get(zone as usize)?
        .plots
        .get(plot as usize)?;
    let front = p.corners[0].dist_mm(p.corners[1]);
    let step = 500;
    let mut best: Option<(i64, i64)> = None;
    let mut at = ec_sim::redevelop::PART_MIN_MM;
    while at <= front - ec_sim::redevelop::PART_MIN_MM {
        if let Ok((parts, _, _)) = w.split_layout(zone, plot, at) {
            let free = parts[1][0].dist_mm(parts[1][1]);
            if best.is_none_or(|(f, _)| free > f) {
                best = Some((free, at));
            }
        }
        at += step;
    }
    best.map(|(_, at)| at)
}

/// A plot beside `plot` in its zone that it could join (sharing a side,
/// not both built).
pub fn join_partner(w: &SimWorld, zone: u32, plot: u32) -> Option<u32> {
    let z = w.zoning.zones.get(zone as usize)?;
    let me = z.plots.get(plot as usize)?;
    let a = me.quad();
    (0..z.plots.len() as u32).filter(|o| *o != plot).find(|o| {
        let q = &z.plots[*o as usize];
        let b = q.quad();
        !q.removed
            && !(q.building.is_some() && me.building.is_some())
            && ((a[1] == b[0] && a[2] == b[3]) || (b[1] == a[0] && b[2] == a[3]))
    })
}

/// The commands the plot keys make: divide (or, with Shift, join).
pub fn plot_command(w: &SimWorld, zone: u32, plot: u32, join: bool) -> Result<Command, String> {
    if join {
        let other =
            join_partner(w, zone, plot).ok_or("no plot beside it that could be joined to it")?;
        return Ok(Command::JoinPlots { zone, plot, other });
    }
    let p = &w.zoning.zones[zone as usize].plots[plot as usize];
    let at_mm = if p.building.is_some() {
        split_beside_house(w, zone, plot).ok_or("no room beside the house for another plot")?
    } else {
        p.corners[0].dist_mm(p.corners[1]) / 2
    };
    Ok(Command::SplitPlot { zone, plot, at_mm })
}

/// Alt+8: gives the delegate of the council `b` is in the building works
/// power, or takes it away. A council not handed over yet is told how.
pub fn toggle_works_power(w: &mut SimWorld, b: BuildingId) -> String {
    let village = w.village_of_building(b);
    let Some(a) = w.delegate_of(w.council_of(village)) else {
        return "Hand its council to a delegate first (F3), then Alt+8 gives it building works"
            .into();
    };
    let a = ec_sim::delegation::Assignment {
        powers: a.powers ^ ec_sim::delegation::REDEVELOP,
        ..a
    };
    w.submit(Command::SetDelegate {
        village,
        on: true,
        assignment: Some(a),
    })
    .unwrap_or_else(|e| format!("No change: {e}"))
}
