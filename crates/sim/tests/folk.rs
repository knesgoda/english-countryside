//! SYS-08 folk: daily routines, care for children, family help, replans,
//! invited households, meals and wellbeing, weekdays and weekends, saves.

use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::settlement::{KinSpec, MemberSpec};
use ec_sim::t05;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const MIN: u64 = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
}

fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

fn member(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(2),
    }
}

fn invite(
    w: &mut World,
    home: PlaceId,
    surname: &str,
    members: Vec<MemberSpec>,
) -> Result<String, String> {
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin: None,
    })
}

/// Step a minute at a time, checking the care rule every five minutes.
fn run_checked(w: &mut World, to: u64) {
    while w.tick < to {
        let next = (w.tick + MIN).min(to);
        w.run_until(next);
        if w.tick.is_multiple_of(5 * MIN) {
            let v = w.care_violations();
            assert!(
                v.is_empty(),
                "{}: {v:?}",
                ec_sim_core::time::fmt_tick(w.tick)
            );
        }
    }
}

fn where_is(w: &World, r: ResidentId) -> Option<PlaceId> {
    match w.resident(r).state {
        ResState::At(p) => Some(p),
        _ => None,
    }
}

#[test]
fn t05_daily_routine_passes_and_is_deterministic() {
    let a = t05::run();
    for c in &a.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(a.checks.len() >= 15);
    let b = t05::run();
    assert_eq!(a.final_hash, b.final_hash, "same seed, same day");
}

#[test]
fn care_rule_holds_in_the_frozen_village_every_five_minutes() {
    let (mut w, _) = build_fixture(ACCEPTANCE_SEED);
    run_checked(&mut w, at(3, 0, 0));
    // Young children really were walked about, not left in place.
    let escorted = w
        .residents
        .iter()
        .filter(|r| needs_escort(r.age) && r.school.is_some())
        .count();
    assert!(escorted > 0);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// A single parent on the evening shift with nobody to mind a five-year-old:
/// she does the school run, then will not leave him alone to go to work.
#[test]
fn nobody_leaves_a_young_child_alone() {
    let mut w = World::blank(21);
    road(&mut w, (300, 0), (50, 0));
    let home = place(&mut w, "ec.cottage", 80, 6, 0);
    let school = place(&mut w, "ec.school", 150, -6, 2);
    let pub_ = place(&mut w, "ec.pub", 230, -6, 2);
    invite(
        &mut w,
        home,
        "Marsh",
        vec![
            member("Ellie", 29, Some("Bar staff")),
            member("Sam", 5, None),
        ],
    )
    .unwrap();
    let (ellie, sam) = (ResidentId(0), ResidentId(1));
    run_checked(&mut w, at(1, 12, 0));
    assert_eq!(where_is(&w, sam), Some(school), "Sam at school");
    assert_eq!(
        where_is(&w, ellie),
        Some(home),
        "Ellie went home after the drop-off"
    );
    run_checked(&mut w, at(1, 16, 0));
    assert_eq!(where_is(&w, sam), Some(home), "collected before her shift");
    // At the door for her 17:00 shift: she waits with him.
    run_checked(&mut w, at(1, 17, 15));
    assert_eq!(where_is(&w, ellie), Some(home));
    assert!(
        w.resident(ellie).last_note.contains("waiting with Sam"),
        "{}",
        w.resident(ellie).last_note
    );
    run_checked(&mut w, at(1, 23, 59));
    assert_ne!(where_is(&w, ellie), Some(pub_));
    let ex = &w.resident(ellie).exceptions;
    assert!(
        ex.iter()
            .any(|e| e.1.contains("did not go to Pub 1: stayed with Sam")),
        "{ex:?}"
    );
    // It counts against her day.
    assert!(w.resident(ellie).today.care_trouble > 0);
}

#[test]
fn invited_households_are_validated() {
    let mut w = World::blank(4);
    road(&mut w, (300, 0), (50, 0));
    let home = place(&mut w, "ec.cottage", 80, 6, 0);
    let pub_ = place(&mut w, "ec.pub", 230, -6, 2);
    let before = w.state_hash();
    let cases: Vec<(PlaceId, &str, Vec<MemberSpec>, &str)> = vec![
        (home, "Ash", vec![], "at least one person"),
        (home, " ", vec![member("A", 30, None)], "needs a surname"),
        (
            pub_,
            "Ash",
            vec![member("A", 30, None)],
            "not an empty home",
        ),
        (
            home,
            "Ash",
            (0..9).map(|i| member(&format!("P{i}"), 30, None)).collect(),
            "has room for",
        ),
        (
            home,
            "Ash",
            vec![member("Kit", 8, None)],
            "children need an adult",
        ),
        (
            home,
            "Ash",
            vec![member("A", 30, Some("Astronaut"))],
            "no vacant job",
        ),
        (
            home,
            "Ash",
            vec![
                member("A", 30, Some("Landlord")),
                member("B", 30, Some("Landlord")),
            ],
            "only 1 vacant Landlord",
        ),
        (home, "Ash", vec![member("A", 111, None)], "110 or under"),
    ];
    for (h, s, ms, want) in cases {
        let e = invite(&mut w, h, s, ms).unwrap_err();
        assert!(e.contains(want), "{e} (wanted {want})");
    }
    let e = w
        .submit(Command::InviteHousehold {
            home,
            surname: "Ash".into(),
            members: vec![member("A", 30, None)],
            kin: Some(KinSpec {
                member: 3,
                of: ResidentId(0),
                rel: Rel::Parent,
            }),
        })
        .unwrap_err();
    assert!(e.contains("not there"), "{e}");
    // Rejections are journaled and change nothing else.
    let mut w2 = w.clone();
    w2.journal.clear();
    let mut w3 = World::blank(4);
    road(&mut w3, (300, 0), (50, 0));
    place(&mut w3, "ec.cottage", 80, 6, 0);
    place(&mut w3, "ec.pub", 230, -6, 2);
    w3.journal.clear();
    assert_eq!(w2.save_string(), w3.save_string());
    assert_ne!(before, 0);
    // A good invitation: walks in from the region with a named job.
    let msg = invite(
        &mut w,
        home,
        "Ash",
        vec![member("Ann", 40, Some("Landlord"))],
    )
    .unwrap();
    assert!(msg.contains("on its way"), "{msg}");
    let ann = w.residents.last().unwrap();
    assert!(
        matches!(ann.state, ResState::Walking(_)),
        "arrives on foot, never inside"
    );
    assert!(ann.job.is_some());
}

#[test]
fn no_shop_means_hunger_and_wellbeing_says_why() {
    let mut w = World::blank(8);
    road(&mut w, (300, 0), (50, 0));
    let home = place(&mut w, "ec.cottage", 80, 6, 0);
    invite(
        &mut w,
        home,
        "Lowe",
        vec![member("Rob", 40, None), member("Kay", 38, None)],
    )
    .unwrap();
    let rob = ResidentId(0);
    w.run_until(at(4, 12, 0));
    let r = w.resident(rob);
    let food = r
        .factors
        .iter()
        .find(|f| f.kind == FactorKind::Food)
        .unwrap();
    assert!(food.score < 0, "{:?}", r.factors);
    let services = r
        .factors
        .iter()
        .find(|f| f.kind == FactorKind::Services)
        .unwrap();
    assert!(services.score < 0, "{:?}", r.factors);
    let work = r
        .factors
        .iter()
        .find(|f| f.kind == FactorKind::Work)
        .unwrap();
    assert!(work.score < 0, "looking for work: {:?}", r.factors);
    assert!(r.wellbeing < 600, "wellbeing {}", r.wellbeing);
    // Food really was eaten through the ledger, never conjured.
    assert!(w
        .ledger
        .iter()
        .any(|e| e.reason == "eaten" && e.to == Account::External));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Build a shop and a pub: they shop, eat, and things improve.
    place(&mut w, "ec.shop_with_flat", 150, 6, 0);
    place(&mut w, "ec.pub", 230, -6, 2);
    let low = w.resident(rob).wellbeing;
    w.run_until(at(9, 12, 0));
    let r = w.resident(rob);
    assert!(r.wellbeing > low, "{} -> {}", low, r.wellbeing);
    assert!(r.job.is_some(), "took the pub job once it was in reach");
    assert!(w.shops[0].sales_units > 0);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn work_follows_the_week() {
    let (mut w, r) = t05::build(t05::T05_SEED);
    let priya = ResidentId(4);
    let dev = ResidentId(5);
    assert!(w.resident(priya).name.starts_with("Priya"));
    w.run_until(at(5, 12, 0));
    assert_eq!(where_is(&w, dev), Some(r.school), "Friday: Dev teaching");
    w.run_until(at(6, 12, 0));
    assert_eq!(where_is(&w, priya), Some(r.shop), "Saturday: shop open");
    assert_ne!(where_is(&w, dev), Some(r.school), "Saturday: no school");
    w.run_until(at(7, 12, 0));
    assert_ne!(where_is(&w, priya), Some(r.shop), "Sunday: shop shut");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// T-04 style: save while a child is mid-walk with her grandmother, reload,
/// and carry on: identical to never stopping, and identical to a replay of
/// the journal from a blank map.
#[test]
fn saves_mid_school_run_continue_identically() {
    let (mut a, r) = t05::build(t05::T05_SEED);
    a.run_until(at(1, 15, 22));
    assert!(
        matches!(a.resident(r.child).state, ResState::Walking(_)),
        "Lily is walking: {:?}",
        a.resident(r.child).state
    );
    let saved = a.save_string();
    let mut b = World::load_string(&saved).unwrap();
    assert_eq!(b.save_string(), saved);
    a.run_until(at(2, 20, 0));
    b.run_until(at(2, 20, 0));
    assert_eq!(a.save_string(), b.save_string());
    let mut c = World::blank(t05::T05_SEED);
    for j in a.journal.clone() {
        c.run_until(j.tick);
        let _ = c.submit(j.command);
    }
    c.run_until(a.tick);
    assert_eq!(c.save_string(), a.save_string());
}

/// The planner's cached walking reach matches a fresh search from every
/// node, before and after a road is removed.
#[test]
fn cached_reach_matches_a_fresh_search() {
    let (mut w, r) = t05::build(t05::T05_SEED);
    w.run_until(at(1, 9, 0));
    let check = |w: &World| {
        for n in 0..w.graph.nodes.len() {
            let fresh = w
                .graph
                .reachable_from(NodeId(n as u32), ec_sim::geo::Mode::Walk);
            let cached = w.walk_reach(NodeId(n as u32));
            for (i, f) in fresh.iter().enumerate() {
                assert_eq!(cached[i], *f, "from node {n} to node {i}");
            }
        }
    };
    check(&w);
    let lane = t05::mill_lane(&w).unwrap();
    w.submit(Command::RemoveRoad { road: lane }).unwrap();
    check(&w);
    let gran_home = w.place(r.gran_home).node;
    let school = w.place(r.school).node;
    assert!(!w.walk_reach(gran_home)[school.index()]);
}

/// Review finding: a grandparent already walking to fetch a child is turned
/// back by a road removal. The family must replan; the child must not be
/// left at school.
#[test]
fn turned_back_school_run_replans() {
    let (mut w, r) = t05::build(t05::T05_SEED);
    // Run until Joan has set off to collect Lily.
    while w.tick < at(1, 16, 0) {
        let next = w.tick + 10;
        w.run_until(next);
        if matches!(&w.resident(r.gran).state, ResState::Walking(t) if t.purpose == Purpose::Collect)
        {
            break;
        }
    }
    assert!(
        matches!(&w.resident(r.gran).state, ResState::Walking(t) if t.purpose == Purpose::Collect),
        "Joan should be on her way to school"
    );
    let lane = t05::mill_lane(&w).unwrap();
    let msg = w.submit(Command::RemoveRoad { road: lane }).unwrap();
    assert!(msg.contains("turned back"), "{msg}");
    run_checked(&mut w, at(1, 15, 20));
    // The lane comes back; it must not matter.
    w.submit(Command::BuildRoad {
        a: m(-150, 0),
        b: m(-150, 180),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    run_checked(&mut w, at(1, 20, 0));
    assert_eq!(where_is(&w, r.child), Some(r.home), "Lily is home");
    assert!(w
        .resident(r.gran)
        .exceptions
        .iter()
        .any(|e| e.1.contains("turned back")));
    assert!(w
        .resident(r.parent)
        .exceptions
        .iter()
        .any(|e| e.1.starts_with("plans changed")));
    run_checked(&mut w, at(2, 6, 0));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

/// Review finding: retired newcomers can move near a young family and become
/// the children's grandparents (kin across households).
#[test]
fn grandparents_move_near_young_families() {
    let (w, _) = ec_sim::town::build_town(5, 120, ec_sim::town::Mix::Village, 10);
    let cross = w.residents.iter().any(|r| {
        r.kin
            .iter()
            .any(|k| k.rel == Rel::Grandparent && w.resident(k.who).household != r.household)
    });
    assert!(
        cross,
        "no grandparent linked to a family in another household"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
