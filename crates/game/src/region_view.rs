//! Villages on the map (SYS-01 two settlements): a ring at each village's
//! centre and the names offered when the player founds a new one.

use bevy::prelude::*;
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

/// Names offered, in order, for new villages. The player can rename one
/// later; these only save typing a name in the placeholder view.
pub const NAMES: [&str; 12] = [
    "Netherby",
    "Upcote",
    "Ashwell",
    "Thornleigh",
    "Kingsmead",
    "Hollowfield",
    "Oakham End",
    "Fenwick",
    "Larkhill",
    "Mossbridge",
    "Coldharbour",
    "Stonecross",
];

/// The first name on the list that no village has yet.
pub fn next_name(w: &SimWorld) -> String {
    let taken = |n: &str| {
        w.region
            .villages
            .iter()
            .any(|v| v.name.eq_ignore_ascii_case(n))
    };
    NAMES
        .iter()
        .find(|n| !taken(n))
        .map(|n| n.to_string())
        .unwrap_or_else(|| {
            (w.region.villages.len() + 1..)
                .map(|i| format!("Village {i}"))
                .find(|n| !taken(n))
                .unwrap_or_default()
        })
}

fn mmz(p: PosMm, lift: f32) -> Vec3 {
    Vec3::new(
        p.x as f32 / 1000.0,
        p.z as f32 / 1000.0 + lift,
        -(p.y as f32) / 1000.0,
    )
}

/// A ring 40 m across at each village's centre: gold for a village with
/// its own council, pale for one the first council looks after.
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
    for v in &w.region.villages {
        let c = mmz(v.centre, 0.4);
        let colour = if v.council.is_some() || v.id.index() == 0 {
            Color::srgb(0.95, 0.78, 0.25)
        } else {
            Color::srgb(0.85, 0.85, 0.75)
        };
        const N: usize = 32;
        for i in 0..N {
            let a0 = i as f32 / N as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / N as f32 * std::f32::consts::TAU;
            gizmos.line(
                c + Vec3::new(a0.cos() * 20.0, 0.0, a0.sin() * 20.0),
                c + Vec3::new(a1.cos() * 20.0, 0.0, a1.sin() * 20.0),
                colour,
            );
        }
        gizmos.line(
            c + Vec3::new(-4.0, 0.0, 0.0),
            c + Vec3::new(4.0, 0.0, 0.0),
            colour,
        );
        gizmos.line(
            c + Vec3::new(0.0, 0.0, -4.0),
            c + Vec3::new(0.0, 0.0, 4.0),
            colour,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_offered_in_order_and_never_twice() {
        let p = ec_sim::brookside::village_with(false);
        let mut w = p.w;
        assert_eq!(next_name(&w), "Netherby");
        w.submit(ec_sim::Command::FoundVillage {
            name: next_name(&w),
            centre: PosMm::new(180_000, 400_000, 0),
            own_council: true,
        })
        .unwrap();
        assert_eq!(next_name(&w), "Upcote");
        let mut seen: Vec<&str> = NAMES.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), NAMES.len());
    }
}
