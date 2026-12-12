//! T-15 scaling curves (Section 44): the region each rung measures, the
//! checks and budgets drawn from the rungs, and the rung record the
//! report is built from. The big rungs run from `ec_headless scale`;
//! these use the two small ones, which take a second or two.

use ec_sim::region::FIRST;
use ec_sim::scale::{self, Rung};
use ec_sim_core::ids::VillageId;
use ec_sim_geography::built::PlaceKind;

fn people_in(w: &ec_sim::world::World, v: VillageId) -> usize {
    w.households
        .iter()
        .filter(|h| w.village_of_household(h.id) == v)
        .map(|h| h.members.len())
        .sum()
}

#[test]
fn a_rung_region_is_a_town_and_a_village_with_their_own_councils_bus_and_railway() {
    let r = scale::region(300, scale::SEED);
    let w = &r.w;
    assert!(r.refused.is_empty(), "refused: {:?}", r.refused);
    assert_eq!(r.stations.len(), 2, "a station at each place");
    assert!(
        r.stations
            .iter()
            .all(|&p| w.places[p.0 as usize].kind == PlaceKind::Station),
        "stations are stations"
    );
    assert!(!w.rail.sections.is_empty(), "the branch railway is laid");
    let stops = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::BusStop)
        .count();
    assert_eq!(stops, 2, "a bus stop at each place");
    assert_ne!(
        w.council_of(FIRST),
        w.council_of(scale::VILLAGE_V),
        "the village runs its own council"
    );
    let (town, village) = (people_in(w, FIRST), people_in(w, scale::VILLAGE_V));
    assert!(town > 0 && village > 0, "people in both: {town}, {village}");
    // About a quarter of the people live in the village.
    let share = village * 100 / (town + village);
    assert!((15..=35).contains(&share), "village share {share}%");
    // Lived in: all but one home in a hundred taken.
    let homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    assert!(w.vacant_homes().len() * 100 <= homes);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn the_same_seed_lays_out_and_fills_the_same_region() {
    let a = scale::region(100, scale::SEED);
    let b = scale::region(100, scale::SEED);
    assert_eq!(a.w.state_hash(), b.w.state_hash());
    assert_eq!(a.w.population(), b.w.population());
}

#[test]
fn small_rungs_pass_every_check_but_the_core_sizes_they_leave_out() {
    let rungs: Vec<Rung> = [100, 300].iter().map(|&n| scale::rung(n).0).collect();
    let checks = scale::checks(&rungs);
    assert_eq!(checks.len(), 8);
    assert!(!checks[0].pass, "10,000 and 1,000 are missing");
    for c in &checks[1..] {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    for r in &rungs {
        assert_eq!(r.watched, scale::WATCHED);
        assert_eq!(r.edits.len(), scale::EDITS);
        assert_eq!(r.speeds.len(), scale::SPEEDS.len());
        assert!(r.save_kb > 0 && r.residents > 0);
    }
    // Budgets are judged on the Core reference sizes only.
    for b in scale::budgets(&rungs) {
        let sizes: Vec<usize> = b.at.iter().map(|a| a.0).collect();
        assert_eq!(sizes, vec![100], "{}", b.name);
    }
}

#[test]
fn a_rung_reads_back_as_it_was_written() {
    let (r, _) = scale::rung(100);
    let text = r.to_text();
    let back = Rung::from_text(&text).expect("reads back");
    assert_eq!(back.to_text(), text);
    assert_eq!(back.target, 100);
    assert_eq!(back.hash, r.hash);
    assert_eq!(back.edits.len(), r.edits.len());
    assert!(Rung::from_text("target\tnot a number\n").is_err());
}
