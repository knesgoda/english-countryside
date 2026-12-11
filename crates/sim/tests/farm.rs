//! Farms and fields: winter wheat (SYS-12 part 1, T-09 part 3).

use ec_sim::farm::*;
use ec_sim::model::PlaceKind;
use ec_sim::t09c::{farm_world, BROOK_PIECE, SOW_DAY, TOP_FIELD};
use ec_sim::weather::Sky;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::PlaceId;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn corners(c: &[(i64, i64)]) -> Vec<PosMm> {
    c.iter().map(|p| m(p.0, p.1)).collect()
}

#[test]
fn t09c_every_check_passes() {
    let rep = ec_sim::t09c::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 12);
}

/// Areas, insides and 10 m squares of a field's shape.
#[test]
fn a_fields_shape() {
    let r = corners(&[(0, 0), (100, 0), (100, 50), (0, 50)]);
    assert_eq!(area_m2(&r), 5_000);
    // The same corners the other way round are the same field.
    let mut back = r.clone();
    back.reverse();
    assert_eq!(area_m2(&back), 5_000);
    assert!(inside(&r, m(50, 25)));
    assert!(!inside(&r, m(150, 25)));
    assert!(!inside(&r, m(50, -1)));
    assert_eq!(cells_of(&r).len(), 50);
    // An L: the notch is not in it.
    let l = corners(&[(0, 0), (100, 0), (100, 40), (40, 40), (40, 100), (0, 100)]);
    assert_eq!(area_m2(&l), 100 * 40 + 40 * 60);
    assert!(!inside(&l, m(70, 70)));
    assert!(inside(&l, m(20, 70)));
    assert_eq!(cells_of(&l).len(), 64);
}

/// Sowing opens on autumn day 2 (mid September) and runs to the end of
/// winter; after early November each village day late costs 3%.
#[test]
fn the_sowing_window() {
    assert!(!sowing_open(SOW_FROM - 1));
    assert!(sowing_open(SOW_FROM));
    assert!(sowing_open(SOW_UNTIL));
    assert!(!sowing_open(0), "not in spring");
    assert!(!sowing_open(10), "not in summer");
    for doy in SOW_FROM..=SOW_LATE {
        assert_eq!(late_loss(doy), 0, "day {doy}");
    }
    assert_eq!(late_loss(SOW_LATE + 1), LATE_PML);
    assert_eq!(
        late_loss(SOW_UNTIL),
        (SOW_UNTIL - SOW_LATE) as i64 * LATE_PML
    );
}

/// A crop counts warmth, not time: it comes up after 150 °C days, nothing
/// grows below freezing, and rain on the ripe crop costs grain.
#[test]
fn the_crop_grows_by_warmth() {
    let mut f = Field::new(
        "Test".into(),
        corners(&[(0, 0), (100, 0), (100, 100), (0, 100)]),
        PlaceId(0),
        PlaceId(1),
    );
    assert_eq!(f.task(SOW_FROM), Some(Task::Sow));
    assert_eq!(f.task(5), None, "nothing to do on bare ground in spring");
    f.stage = Stage::Sown;
    // Frost: nothing.
    for _ in 0..200 {
        assert_eq!(f.grow(-30, SOW_FROM, 20_000, Sky::Clear), None);
    }
    assert_eq!(f.tt, 0);
    // 10 °C: each half hour is 13 crop half hours, 150 °C days takes
    // 150 * 48 / (10 * 13) = 55.4 of them.
    for i in 0..55 {
        assert_eq!(f.grow(100, SOW_FROM, 20_000, Sky::Clear), None, "step {i}");
    }
    assert_eq!(
        f.grow(100, SOW_FROM, 20_000, Sky::Clear),
        Some(Stage::Growing)
    );
    // Waterlogged ground while it grows costs yield, capped.
    for _ in 0..1_000 {
        f.grow(100, SOW_FROM, ec_sim::weather::WATERLOGGED_UM, Sky::Clear);
    }
    assert_eq!(f.wet_pml, LOSS_CAP_PML);
    // Ripe: rain on it before the cut costs grain, a dry day nothing.
    f.stage = Stage::Ripe;
    let before = f.rain_pml;
    f.grow(150, 11, 20_000, Sky::Clear);
    assert_eq!(f.rain_pml, before);
    f.grow(150, 11, 20_000, Sky::Rain);
    assert_eq!(f.rain_pml, before + RAIN_PML);
    assert_eq!(f.task(11), Some(Task::Harvest));
    assert!(f.expected_kg() < 10_000 * POTENTIAL_G_M2 / 1000);
}

/// A field is a place of its own with a gate and a track to the road,
/// and the farmyard that works it is where its hands clock on.
#[test]
fn a_field_has_a_gate_and_a_track() {
    let fw = farm_world();
    let w = &fw.w;
    assert_eq!(w.farm.fields.len(), 2);
    for (f, c) in w.farm.fields.iter().zip([&TOP_FIELD[..], &BROOK_PIECE[..]]) {
        assert_eq!(f.farm, fw.farm);
        assert_eq!(f.area_m2, area_m2(&corners(c)));
        let p = w.place(f.place);
        assert_eq!(p.kind, PlaceKind::Field);
        assert_eq!(w.work_site(f.place), fw.farm);
        // The gate's track joins a way within reach.
        let gate = p.node;
        let adj = &w.graph.adjacency[gate.index()];
        assert_eq!(adj.len(), 1, "{}: one track from the gate", f.name);
        let e = w.graph.edge(adj[0]);
        assert!(e.label.ends_with("track"), "{}", e.label);
        assert!(e.length_mm <= GATE_REACH_MM, "{}: {}", f.name, e.length_mm);
        assert_eq!(f.stage, Stage::Stubble);
    }
    assert_eq!(w.work_site(fw.farm), fw.farm);
    assert_eq!(w.farm.store_of(fw.farm), 0);
    assert!(w.check_invariants().is_empty());
}

/// Fields that cannot be are refused with a reason, and nothing changes.
#[test]
fn fields_refused_with_reasons() {
    let fw = farm_world();
    let farm = fw.farm;
    let try_add = |name: &str, c: &[(i64, i64)]| -> String {
        let mut w = fw.w.clone();
        let e = w
            .submit(Command::AddField {
                name: name.into(),
                corners: corners(c),
                farm,
            })
            .expect_err(name);
        // Refused, nothing changed (the journal notes the refusal).
        assert_eq!(w.farm, fw.w.farm, "{name}");
        assert_eq!(w.places.len(), fw.w.places.len(), "{name}");
        assert_eq!(w.graph.edges.len(), fw.w.graph.edges.len(), "{name}");
        assert_eq!(w.events.len(), fw.w.events.len(), "{name}");
        e
    };
    let far = [(-300, -320), (-100, -320), (-100, -420), (-300, -420)];
    assert!(try_add("", &far).contains("name"));
    assert!(try_add("Top Field", &far).contains("already"));
    assert!(try_add("Line", &[(-300, -320), (-100, -320)]).contains("corners"));
    assert!(try_add(
        "Tiny",
        &[(-300, -320), (-280, -320), (-280, -340), (-300, -340)]
    )
    .contains("(this is 400 m²)"));
    assert!(try_add("Far Ground", &far).contains("gate"));
    // Not a farmyard.
    let house =
        fw.w.places
            .iter()
            .find(|p| p.kind == PlaceKind::Home)
            .expect("a house")
            .id;
    let mut w = fw.w.clone();
    let e = w
        .submit(Command::AddField {
            name: "Garden".into(),
            corners: corners(&[(-300, -270), (-100, -270), (-100, -300), (-300, -300)]),
            farm: house,
        })
        .expect_err("a house is no farm");
    assert!(e.contains("farm"), "{e}");
}

/// A save mid-crop loads to the same world, and a run split by a save
/// ends where an unbroken one does.
#[test]
fn saves_keep_the_crop() {
    let fw = farm_world();
    // Into the winter: sown and up.
    let end = at(SOW_DAY + 6, 12, 0);
    let mut a = fw.w.clone();
    a.run_until(end);
    assert!(a.farm.fields.iter().all(|f| f.stage == Stage::Growing));
    let s = a.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.save_string(), s);
    assert_eq!(back.farm, a.farm);

    let mut b = fw.w.clone();
    b.run_until(at(SOW_DAY, 7, 15));
    assert!(!b.farm.crew.is_empty(), "the hands are out sowing");
    let mut b = World::load_string(&b.save_string()).unwrap();
    b.run_until(end);
    assert_eq!(b.save_string(), s);
}

/// Grain and money: what the store holds is what was cut less what was
/// sold, and the sowing bill is the area's.
#[test]
fn the_sowing_bill() {
    let fw = farm_world();
    let w = &fw.w;
    let area: i64 = w.farm.fields.iter().map(|f| f.area_m2).sum();
    assert_eq!(w.sowing_bill_p(fw.farm), area * INPUTS_P_PER_HA / 10_000);
    assert_eq!(w.credit_p(w.business_at(fw.farm).unwrap()), OVERDRAFT_P);
}

/// A field keeps its land: roads (not footpaths), buildings and brooks
/// built after it are refused where it lies, as it is refused where they
/// are.
#[test]
fn fields_keep_their_land() {
    let fw = farm_world();
    let road = |w: &mut World, a: (i64, i64), b: (i64, i64), kind| {
        w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind,
            bend: None,
            raised: false,
        })
    };
    use ec_sim::geo::EdgeKind;
    let mut w = fw.w.clone();
    let e = road(&mut w, (-290, -150), (-110, -150), EdgeKind::Street).expect_err("street");
    assert!(e.contains("Top Field"), "{e}");
    let e = road(&mut w, (-320, -150), (-301, -150), EdgeKind::ServiceLane).expect_err("lane");
    assert!(e.contains("too close to Top Field"), "{e}");
    assert_eq!(w.farm.fields[0].area_m2, 200 * 168);
    // A footpath may cross it.
    road(&mut w, (-320, -150), (-80, -150), EdgeKind::Footpath).expect("footpath");
    let e = w
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(-200, -150),
            rot: 0,
        })
        .expect_err("cottage");
    assert!(e.contains("would stand in Top Field"), "{e}");
    let e = w
        .submit(Command::AddBrook {
            name: "Ditch".into(),
            points: vec![m(-200, 0), m(-200, -400)],
            width_mm: 1_000,
            bank_mm: 500,
            meadow_mm: 5_000,
            catchment_ha: 10,
            fall_mm_per_km: 2_000,
        })
        .expect_err("brook");
    assert!(
        e.contains("Top Field lies where the brook would run"),
        "{e}"
    );
    assert!(w.check_invariants().is_empty());
}
