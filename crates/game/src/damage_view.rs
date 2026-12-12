//! Flood harm to buildings on screen (SYS-13 part 3): a building with flood
//! water in it is drawn dark and muddy, one being dried out and repaired
//! pale (plaster stripped), and each household whose home is being repaired
//! has its caravan beside the house, on the drive. A home on fire glows
//! orange, and one being put right after a fire is drawn charred, its
//! family in a caravan too (Section 33).

use bevy::prelude::*;
use ec_sim::model::PlaceKind;
use ec_sim::World as SimWorld;
use ec_sim_core::ids::{BuildingId, PlaceId};
use ec_sim_core::PosMm;

/// How a building looks after a flood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Dry,
    WaterIn,
    Repairs,
    Burning,
    FireRepairs,
}

pub fn look(w: &SimWorld, b: BuildingId) -> Look {
    let places = || w.places.iter().filter(|p| p.building == b);
    if places().any(|p| w.on_fire(p.id)) {
        return Look::Burning;
    }
    let mut l = Look::Dry;
    for x in w.damage.wet.iter().filter(|x| x.building == b && x.open()) {
        if x.water_out.is_none() {
            return Look::WaterIn;
        }
        l = Look::Repairs;
    }
    if l == Look::Dry && places().any(|p| w.fire_repairs_at(p.id)) {
        return Look::FireRepairs;
    }
    l
}

pub fn colour(look: Look, base: Color) -> Color {
    match look {
        Look::Dry => base,
        Look::WaterIn => Color::srgb(0.40, 0.34, 0.26),
        Look::Repairs => Color::srgb(0.72, 0.70, 0.64),
        Look::Burning => Color::srgb(0.92, 0.38, 0.08),
        Look::FireRepairs => Color::srgb(0.22, 0.20, 0.19),
    }
}

/// A caravan on the drive: its home, centre and whether its length runs
/// along the world's x axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caravan {
    pub home: PlaceId,
    pub at: Vec3,
    pub along_x: bool,
}

/// Caravan length and width (m).
pub const CARAVAN_LEN: f32 = 6.0;
pub const CARAVAN_WIDE: f32 = 2.3;
pub const CARAVAN_HIGH: f32 = 2.6;

fn v(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// Every household living in a caravan while its home is repaired: beside
/// the house on the side nearer its front door, running back from the
/// front.
pub fn caravans(w: &SimWorld) -> Vec<Caravan> {
    let mut out = Vec::new();
    let lived = |place: PlaceId, h: Option<ec_sim_core::ids::HouseholdId>| {
        h.is_some_and(|h| {
            w.households
                .get(h.index())
                .is_some_and(|hh| hh.home == place && !hh.members.is_empty())
        })
    };
    // Homes being repaired after a flood, then after a fire.
    let mut homes: Vec<(PlaceId, BuildingId)> = Vec::new();
    for x in &w.damage.wet {
        if x.open() && x.until.is_some() && x.kind == PlaceKind::Home && lived(x.place, x.household)
        {
            homes.push((x.place, x.building));
        }
    }
    for f in &w.fires.fires {
        if w.fire_repairs_at(f.place)
            && lived(f.place, f.household)
            && !homes.iter().any(|h| h.0 == f.place)
        {
            homes.push((f.place, f.building));
        }
    }
    for (place_id, building) in homes {
        let Some(f) = w.graph.footprints.iter().find(|f| f.building == building) else {
            continue;
        };
        let place = w.place(place_id);
        let door = w.graph.node(w.access(place.access).node).pos;
        let (cx, cy) = ((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2);
        let (dx, dy) = (door.x - cx, door.y - cy);
        // The front faces along x (door left or right of centre) or y.
        let front_x = dx.abs() > dy.abs();
        let (half_along, door_along) = if front_x {
            ((f.max.y - f.min.y) / 2, dy)
        } else {
            ((f.max.x - f.min.x) / 2, dx)
        };
        let side = if door_along < 0 { -1 } else { 1 };
        let along = side * (half_along + 1_400);
        // Back from the front by half its length less a little.
        let out_sign = if front_x { dx.signum() } else { dy.signum() };
        let back = -out_sign * (CARAVAN_LEN * 500.0) as i64 + out_sign * 500;
        let (px, py) = if front_x {
            (door.x + back, cy + along)
        } else {
            (cx + along, door.y + back)
        };
        out.push(Caravan {
            home: place_id,
            at: v(PosMm::new(px, py, 0), CARAVAN_HIGH / 2.0),
            along_x: front_x,
        });
    }
    out
}

/// The building panel's lines for a flooded place.
pub fn place_lines(w: &SimWorld, place: PlaceId) -> Vec<String> {
    let Some(i) = w.damage.open_at(place) else {
        // Put right: say when.
        return w
            .damage
            .wet
            .iter()
            .rev()
            .find(|x| x.place == place)
            .map(|x| {
                vec![format!(
                    "  flooded {} ({} at its deepest), repaired {}",
                    w.when(x.water_in),
                    ec_sim::damage::fmt_cm(x.deepest_mm),
                    x.until.map(|u| w.when(u)).unwrap_or_default()
                )]
            })
            .unwrap_or_default();
    };
    let x = &w.damage.wet[i];
    let mut v = Vec::new();
    match x.until {
        None => v.push(format!(
            "  FLOOD WATER IN: {} over the floor now, {} at its deepest",
            ec_sim::damage::fmt_cm(w.water_over_floor(place).max(0)),
            ec_sim::damage::fmt_cm(x.deepest_mm)
        )),
        Some(u) => {
            v.push(format!(
                "  {} until {}",
                if x.kind == PlaceKind::Home {
                    "drying out and repairs, living in a caravan on the drive,"
                } else {
                    "SHUT for flood repairs"
                },
                w.when(u)
            ));
            v.push(format!(
                "  damage {} ({} m² at {}), owner paid {}",
                w.money_at(x.damage_p, x.water_in),
                x.area_m2,
                ec_sim::damage::fmt_cm(x.deepest_mm),
                w.money_at(x.excess_p, x.water_in)
            ));
        }
    }
    if x.stock_lost > 0 {
        v.push(format!("  {} units of stock spoiled", x.stock_lost));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lane_in_the_storm_and_after() {
        let lw = ec_sim::t09e::lane_world();
        let mut w = lw.w.clone();
        assert!(lw.buildings.iter().all(|b| look(&w, *b) == Look::Dry));
        ec_sim::t09e::storm(&mut w);
        w.run_until(ec_sim_core::time::at(ec_sim::t09e::STORM_DAY + 1, 12, 0));
        assert_eq!(look(&w, lw.buildings[0]), Look::WaterIn);
        assert_eq!(look(&w, lw.buildings[4]), Look::Dry, "up the valley side");
        assert!(caravans(&w).is_empty(), "upstairs while the water is in");
        w.run_until(ec_sim_core::time::at(ec_sim::t09e::STORM_DAY + 3, 0, 0));
        assert_eq!(look(&w, lw.buildings[0]), Look::Repairs);
        let c = caravans(&w);
        assert_eq!(c.len(), 3, "the cottage and the terrace pair");
        // Beside the houses, not on the lane or in each other.
        for a in &c {
            assert!(a.at.x < ec_sim::t09e::LANE_X as f32 - 3.0, "{a:?}");
            for b in &c {
                if a.home != b.home {
                    assert!(a.at.distance(b.at) > CARAVAN_LEN, "{a:?} {b:?}");
                }
            }
        }
        let shop = w.shop(lw.shop).place;
        let lines = place_lines(&w, shop).join("\n");
        assert!(lines.contains("SHUT for flood repairs"), "{lines}");
        assert!(lines.contains("units of stock spoiled"), "{lines}");
    }
}
