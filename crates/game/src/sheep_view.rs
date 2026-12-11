//! Pastures and sheep in the game view (SYS-12 part 2). A pasture is
//! coloured by its grass: lush green when the cover is long, paler as it
//! is grazed down, and the brown of bare turf at the floor. Every sheep
//! the sim holds is drawn, one body each: on its pasture it stands at a
//! spot of its own (lambs at their mother's side), drifting a little as
//! the day goes on; on the road it follows whoever is moving it, in a
//! bunch along the way they have just walked. Where a sheep stands inside the pasture is the view's
//! choice (the sim has the flock on the field, not where in it).
//! Placeholder look: a pale box with a dark head.

use bevy::prelude::*;
use ec_sim::farm::{cells_of, CELL_MM};
use ec_sim::sheep::{Kind, Leg, Sheep, FLOOR_KG_HA, MAX_EWES_PER_HA};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::{PlaceId, ResidentId};
use ec_sim_core::PosMm;
use std::collections::BTreeMap;

fn flat(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// A pasture's colour from its grass, and a step that changes only when
/// the colour does visibly. None if the field is not pasture.
pub fn pasture_colour(w: &SimWorld, field: usize) -> Option<(Color, u32)> {
    let kg = w.field_cover(field)?;
    let bare = Vec3::new(0.52, 0.47, 0.30);
    let short = Vec3::new(0.55, 0.66, 0.38);
    let lush = Vec3::new(0.27, 0.55, 0.22);
    // Below the floor the turf shows through; 1,200 to 3,000 kg DM/ha is
    // the run from just grazed to long grass.
    let c = if kg < FLOOR_KG_HA {
        mix(bare, short, kg as f32 / FLOOR_KG_HA as f32)
    } else {
        mix(short, lush, (kg - FLOOR_KG_HA) as f32 / 1_800.0)
    };
    Some((
        Color::srgb(c.x, c.y, c.z),
        1_000 + (kg / 100).clamp(0, 60) as u32,
    ))
}

/// A sheep's own fixed numbers for the view (where it stands, which way
/// it faces), from its number.
fn hash(id: u32, k: u32) -> u64 {
    let mut z = (id as u64) << 8 | k as u64;
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// -1 to 1 from a sheep's hash.
fn unit(id: u32, k: u32) -> f32 {
    (hash(id, k) % 2001) as f32 / 1000.0 - 1.0
}

/// How big a sheep is drawn (length of its body, m) and its fleece.
pub fn look(s: &Sheep) -> (f32, Color) {
    match s.kind {
        Kind::Ewe => (1.6, Color::srgb(0.90, 0.88, 0.80)),
        Kind::Ram => (1.9, Color::srgb(0.84, 0.81, 0.72)),
        Kind::Lamb => (0.9, Color::srgb(0.97, 0.96, 0.92)),
    }
}

/// A sheep in the view: where it stands and which way it faces (radians).
pub struct Spot {
    pub id: u32,
    pub at: Vec3,
    pub yaw: f32,
}

/// Where every live sheep stands now.
pub fn spots(w: &SimWorld) -> Vec<Spot> {
    let t = w.tick as f32;
    let mut out = Vec::new();
    let mut by_id: BTreeMap<u32, Vec3> = BTreeMap::new();
    for fl in &w.sheep.flocks {
        let farm = fl.farm;
        let flock: Vec<&Sheep> = w.sheep.alive_at(farm).collect();
        match fl.on {
            Some(field) => {
                let Some(f) = w.farm.fields.get(field as usize) else {
                    continue;
                };
                let cells = cells_of(&f.corners);
                let centre = w.flock_pos(farm).unwrap_or_default();
                let half = CELL_MM as f32 / 1000.0 * 0.3;
                // Grown sheep first, so each lamb can stand by its mother.
                for s in flock.iter().filter(|s| s.kind != Kind::Lamb) {
                    let base = if cells.is_empty() {
                        flat(centre, 0.0)
                    } else {
                        flat(cells[(hash(s.id, 1) % cells.len() as u64) as usize], 0.0)
                    };
                    // A slow wander about its spot through the day.
                    let phase = unit(s.id, 2) * std::f32::consts::PI;
                    let drift = Vec3::new(
                        (t / 2_400.0 + phase).sin(),
                        0.0,
                        (t / 3_100.0 + phase).cos(),
                    );
                    let at = base + Vec3::new(unit(s.id, 3), 0.0, unit(s.id, 4)) * half + drift;
                    by_id.insert(s.id, at);
                    out.push(Spot {
                        id: s.id,
                        at,
                        yaw: phase + t / 5_000.0,
                    });
                }
                for s in flock.iter().filter(|s| s.kind == Kind::Lamb) {
                    let mum = s.dam.and_then(|d| by_id.get(&d).copied());
                    let at = match mum {
                        Some(m) => m + Vec3::new(1.2 * unit(s.id, 5).signum(), 0.0, 1.0),
                        None if !cells.is_empty() => {
                            flat(cells[(hash(s.id, 1) % cells.len() as u64) as usize], 0.0)
                        }
                        None => flat(centre, 0.0),
                    };
                    out.push(Spot {
                        id: s.id,
                        at,
                        yaw: unit(s.id, 2) * std::f32::consts::PI,
                    });
                }
            }
            None => {
                let Some(rid) = w.sheep.driver_of(farm) else {
                    continue;
                };
                // Following the drover along the way they have just come,
                // in a bunch a lane wide: each sheep is where the drover
                // was a few seconds ago (at the gate, before they set off).
                let tick = w.tick;
                let at = |lag: u64| flat(w.resident_pos_at(rid, tick.saturating_sub(lag)), 0.0);
                let n = flock.len().max(1) as f32;
                let long = 3.0 + n / 3.0;
                for s in &flock {
                    let lag = 2 + ((unit(s.id, 3) + 1.0) / 2.0 * long) as u64;
                    let (here, ahead) = (at(lag), at(lag.saturating_sub(2)));
                    let dir = if (ahead - here).length() > 0.1 {
                        (ahead - here).normalize()
                    } else {
                        Vec3::Z
                    };
                    let side = Vec3::new(-dir.z, 0.0, dir.x);
                    out.push(Spot {
                        id: s.id,
                        at: here + side * unit(s.id, 4) * 2.0,
                        yaw: dir.x.atan2(dir.z) + unit(s.id, 2) * 0.4,
                    });
                }
            }
        }
    }
    out
}

/// Where someone seeing to a flock stands while they are with it (view
/// only: the sim has them at the pasture's gate): among the sheep.
pub fn shepherd_pos(w: &SimWorld, rid: ResidentId) -> Option<PosMm> {
    let e = w
        .sheep
        .errands
        .iter()
        .find(|e| e.shepherd == rid && e.leg == Leg::There)?;
    let fl = &w.sheep.flocks[w.sheep.flock_of(e.farm)?];
    fl.on?;
    w.flock_pos(e.farm)
}

/// The most ewes the farm's pastures carry, and how many it keeps.
pub fn room(w: &SimWorld, farm: PlaceId) -> (u32, u32) {
    let cap = (w.pasture_m2(farm) * MAX_EWES_PER_HA / 10_000) as u32;
    let have = w
        .sheep
        .flock_of(farm)
        .map(|i| w.sheep.flocks[i].ewes_wanted)
        .unwrap_or(0);
    (cap, have)
}

/// The flock's part of the field panel: the flock that grazes this
/// pasture (or could), and what the keys do here.
pub fn flock_text(w: &SimWorld, field: usize) -> String {
    let Some(f) = w.farm.fields.get(field) else {
        return String::new();
    };
    let farm = f.farm;
    let mut s = String::new();
    let pasture = w.sheep.is_pasture(field);
    if let Some(fl) = w.sheep.flock_of(farm) {
        if let Some(line) = w.flock_lines().get(fl) {
            s.push_str(line);
            s.push('\n');
        }
        let notes: Vec<_> = w
            .sheep
            .notes
            .iter()
            .filter(|n| n.farm == farm)
            .rev()
            .take(5)
            .collect();
        if !notes.is_empty() {
            s.push_str("The flock's news:\n");
            for n in notes.iter().rev() {
                s.push_str(&format!(" {}  {}\n", ec_sim::farm::when(n.t), n.text));
            }
        }
        if let Some(e) = w.sheep.errand_of(farm).map(|i| &w.sheep.errands[i]) {
            let who = &w.resident(e.shepherd).name;
            let to = &w.farm.fields[e.to as usize].name;
            let what = match (e.moving, e.leg) {
                (true, Leg::Out) => format!("walking out to move the flock to {to}"),
                (true, Leg::There) => "gathering the flock".to_string(),
                (true, Leg::Driving) => format!("moving the flock to {to}"),
                (true, _) => format!("walking back, the flock in on {to}"),
                (false, Leg::Out) => "walking out to look the flock over".to_string(),
                (false, Leg::There) => "looking the flock over".to_string(),
                (false, _) => "walking back from the flock".to_string(),
            };
            s.push_str(&format!("{who} is {what}\n"));
        }
    }
    let (cap, have) = room(w, farm);
    if pasture {
        s.push_str(&format!(
            "G: plough it up for arable.  K: buy {} ewes ({have} kept, the pastures carry {cap}).  M: move the flock here.\n",
            cap.saturating_sub(have).clamp(1, 10)
        ));
    } else if !f.has_crop() {
        s.push_str("G: put it down to grass (April to September), for sheep.\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_spread_and_stay_put() {
        let a: Vec<f32> = (0..200).map(|i| unit(i, 3)).collect();
        assert!(a.iter().all(|x| (-1.0..=1.0).contains(x)));
        assert!(a.iter().any(|x| *x < -0.5) && a.iter().any(|x| *x > 0.5));
        assert_eq!(unit(7, 3), unit(7, 3));
        assert_ne!(unit(7, 3), unit(7, 4));
    }
}
