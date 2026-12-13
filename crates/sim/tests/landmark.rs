//! Section 59: a restored castle reopens and draws real visitors (T-10).

use ec_sim::castle_report::ruin_world;
use ec_sim::landmark::{Phase, Use, PARTY};
use ec_sim::landmark_report::{invite_staff, museum, restored_world, run};
use ec_sim::model::PlaceKind;
use ec_sim::playtest::Preset;
use ec_sim::works::WorksMode;
use ec_sim::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_economy::ledger::Ledger;

fn days(w: &mut World, n: u64) {
    let t = w.tick;
    w.run_until(t + n * TICKS_PER_DAY);
}

fn money(w: &World, reason: &str, since: usize) -> (usize, i64) {
    let e: Vec<_> = w.ledger[since..]
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason == reason)
        .collect();
    (e.len(), e.iter().map(|x| x.amount).sum())
}

fn open_museum() -> World {
    let mut w = restored_world();
    w.submit(museum()).expect("open");
    invite_staff(&mut w).expect("staff");
    w
}

#[test]
fn the_report_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(r.all_pass());
}

#[test]
fn reopening_as_the_same_use_changes_only_the_admission() {
    let mut w = open_museum();
    let before = w.opening_of(0).expect("open").clone();
    let ledger = w.ledger.len();
    let r = w.submit(Command::ReopenCastle {
        castle: 0,
        opening: Use::Museum,
        admission_p: 1_500,
    });
    assert_eq!(
        r,
        Ok("admission at Ashendell Castle is now £15".to_string())
    );
    let after = w.opening_of(0).expect("open");
    assert_eq!(after.admission_p, 1_500);
    assert_eq!(after.place, before.place);
    assert_eq!(after.jobs, before.jobs);
    assert_eq!(after.since, before.since);
    assert_eq!(w.ledger.len(), ledger, "no second fit-out");
    // The next visitors pay the new price.
    let start = w.ledger.len();
    days(&mut w, 2);
    let (n, total) = money(&w, "admission to Ashendell Castle", start);
    assert!(n > 0);
    let people: i64 = w.ledger[start..]
        .iter()
        .filter(|e| e.reason == "admission to Ashendell Castle")
        .map(|e| e.amount / 1_500)
        .sum();
    assert_eq!(total, 1_500 * people);
}

#[test]
fn every_party_is_two_people_who_come_and_go_by_the_county_road() {
    let mut w = open_museum();
    days(&mut w, 4);
    for v in &w.landmarks.visits {
        assert_eq!(v.people, PARTY);
        match v.phase {
            Phase::Due => assert!(v.crossed_in.is_none()),
            Phase::Gone => {
                let i = v.crossed_in.expect("came in");
                let o = v.crossed_out.expect("went out");
                assert!(i < o, "visit {} left before it came", v.id);
            }
            Phase::CalledOff => assert!(v.crossed_in.is_none()),
            _ => assert!(v.crossed_in.is_some() && v.crossed_out.is_none()),
        }
        if v.paid_p > 0 {
            assert!(v.arrived.is_some(), "visit {} paid without arriving", v.id);
        }
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn castle_staff_bring_no_education_grant() {
    // The same days with the castle open, with and without its staff: the
    // grant the council claims is the same.
    let mut a = restored_world();
    a.submit(museum()).expect("open");
    let mut b = open_museum();
    let (sa, sb) = (a.ledger.len(), b.ledger.len());
    days(&mut a, 8);
    days(&mut b, 8);
    let (n, _) = money(&b, "wages", sb);
    assert!(n > 0, "the staff were paid");
    assert!(b.opening_of(0).expect("open").book.wages_p > 0);
    let (_, ga) = money(&a, "county education grant", sa);
    let (_, gb) = money(&b, "county education grant", sb);
    assert_eq!(ga, gb, "castle staff added to the grant");
}

#[test]
fn upkeep_is_billed_only_where_the_council_pays_for_works() {
    let mut w = restored_world();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("Creative");
    w.submit(museum()).expect("open");
    invite_staff(&mut w).expect("staff");
    let start = w.ledger.len();
    days(&mut w, 8);
    let (n, _) = money(&w, "upkeep of Ashendell Castle", start);
    assert_eq!(n, 0);
    assert_eq!(w.opening_of(0).expect("open").book.upkeep_p, 0);
}

#[test]
fn visitors_who_cannot_get_in_pay_nothing_and_leave() {
    // Opened with nobody to staff it.
    let mut w = restored_world();
    w.submit(museum()).expect("open");
    let start = w.ledger.len();
    days(&mut w, 2);
    let b = &w.opening_of(0).expect("open").book;
    assert!(b.closed > 0);
    assert_eq!(b.admitted, 0);
    assert_eq!(b.admission_p, 0);
    assert_eq!(money(&w, "admission to Ashendell Castle", start).0, 0);
    // They still went home: nobody is left standing at the gate.
    let left = w
        .landmarks
        .visits
        .iter()
        .filter(|v| v.note.contains("found Ashendell Castle shut"))
        .count();
    assert!(left > 0);
}

#[test]
fn a_castle_open_twice_in_a_save_is_refused() {
    let w = open_museum();
    let mut bad = w.clone();
    let o = bad.landmarks.list[0].clone();
    bad.landmarks.list.push(o);
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("castle 0 is open twice"),
        "{err:?}"
    );
}

#[test]
fn a_visit_to_a_castle_not_open_is_refused_on_load() {
    let mut w = open_museum();
    days(&mut w, 1);
    let mut bad = w.clone();
    bad.landmarks.visits[0].castle = 7;
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("a visit is to a castle that is not open"),
        "{err:?}"
    );
}

#[test]
fn an_opening_that_names_no_castle_or_the_wrong_place_is_refused_on_load() {
    let w = open_museum();
    let mut bad = w.clone();
    bad.landmarks.list[0].castle = 5;
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("castle 5 is open but the save has no such castle"),
        "{err:?}"
    );
    let home = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home)
        .expect("a home")
        .id;
    let mut bad = w.clone();
    bad.landmarks.list[0].place = home;
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("castle 0's way in is not a landmark place"),
        "{err:?}"
    );
}

#[test]
fn a_ruin_is_not_a_landmark_until_it_is_reopened() {
    let mut w = ruin_world(Preset::Management);
    days(&mut w, 2);
    assert!(w.landmarks.list.is_empty());
    assert!(!w.places.iter().any(|p| p.kind == PlaceKind::Landmark));
    assert!(
        !w.save_string().contains("landmarks"),
        "no part until one opens"
    );
}

#[test]
fn the_reopening_preview_says_what_it_would_do_and_changes_nothing() {
    let w = restored_world();
    let saved = w.save_string();
    let lines = w
        .reopen_preview(0, Use::Museum, 1_200)
        .expect("a museum is possible");
    assert_eq!(
        lines,
        vec![
            "Reopen as a museum at £12: £43,200 to fit out from the parish; room for 72 at once"
                .to_string(),
            "Posts to fill: Museum manager, 2 Visitor assistants".to_string(),
            "Would draw about 32,120 people a year".to_string(),
        ]
    );
    assert_eq!(w.save_string(), saved);
    let ruin = ruin_world(Preset::Management);
    assert_eq!(
        ruin.reopen_preview(0, Use::Museum, 1_200),
        Err("its way in, the gatehouse, is unsafe: make it safe first".to_string())
    );
    let mut open = w.clone();
    open.submit(museum()).expect("open");
    assert_eq!(
        open.reopen_preview(0, Use::Venue, 0),
        Err("Ashendell Castle is open as a museum already".to_string())
    );
}

#[test]
fn numbers_are_grouped_by_thousands() {
    use ec_sim::landmark::grouped;
    assert_eq!(grouped(0), "0");
    assert_eq!(grouped(999), "999");
    assert_eq!(grouped(1_000), "1,000");
    assert_eq!(grouped(32_120), "32,120");
    assert_eq!(grouped(-1_234_567), "-1,234,567");
}

/// Review: works begun on an open castle left it admitting visitors to a
/// building site. While its works are under way it admits nobody.
#[test]
fn an_open_castle_under_works_admits_nobody() {
    use ec_sim::castle::{Job, Plan, Work};
    let mut w = open_museum();
    days(&mut w, 1);
    let before = w.opening_of(0).expect("open").book.clone();
    let r = w.submit(Command::RestoreCastle {
        plan: Plan {
            castle: 0,
            jobs: vec![Job {
                piece: 0,
                work: Work::Restore,
            }],
            instant: false,
        },
    });
    assert!(r.is_ok(), "{r:?}");
    days(&mut w, 2);
    assert!(w.castles.list[0].works.is_some(), "still under way");
    let b = &w.opening_of(0).expect("open").book;
    assert_eq!(b.admitted, before.admitted, "admitted during the works");
    assert!(b.closed > before.closed);
    assert!(
        w.landmarks
            .visits
            .iter()
            .any(|v| v.note.contains("found Ashendell Castle closed for works")),
        "no party was told why"
    );
    assert!(
        w.landmark_lines(0)[0].contains("closed for works"),
        "{:?}",
        w.landmark_lines(0)
    );
}

/// Review: a piece added to an open castle could move its way in away from
/// the door its visitors use. That is refused while it is open.
#[test]
fn a_piece_that_would_move_an_open_castles_way_in_is_refused() {
    use ec_sim::castle::{Design, Kind, Spec};
    use ec_sim::geo::EdgeKind;
    let m = |x: i64, y: i64| ec_sim_core::PosMm::new(x * 1000, y * 1000, 0);
    let mut w = restored_world();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("Creative");
    w.submit(Command::BuildRoad {
        a: m(120, 0),
        b: m(-150, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a street west");
    // A hall on its own: its door is the way in.
    w.submit(Command::BuildCastle {
        design: Design {
            name: "Ash Hall".into(),
            pieces: vec![Spec::new(Kind::Hall, m(20, -8), m(20, -22), 8_000, 10_000)],
        },
    })
    .expect("a hall");
    // A keep beside it would be the way in instead.
    let keep = Spec::new(Kind::Keep, m(34, -8), m(34, -22), 12_000, 18_000);
    let mut shut = w.clone();
    let r = shut.submit(Command::AddCastlePiece {
        castle: 1,
        piece: keep.clone(),
    });
    assert!(r.is_ok(), "before it opens a keep may be added: {r:?}");
    assert_eq!(shut.castles.list[1].entrance(), Some(1));
    w.submit(Command::ReopenCastle {
        castle: 1,
        opening: Use::Museum,
        admission_p: 1_200,
    })
    .expect("open");
    let r = w.submit(Command::AddCastlePiece {
        castle: 1,
        piece: keep,
    });
    assert_eq!(
        r,
        Err("it would move the way in of Ash Hall, which is open to visitors".to_string())
    );
}

/// Review: the staff were paid by the council of the castle's door while
/// what it cost went to the council of its middle. One council does both.
#[test]
fn the_castle_staff_are_paid_by_the_council_that_pays_for_it() {
    use ec_sim::castle::{Design, Kind, Spec};
    use ec_sim::geo::EdgeKind;
    use ec_sim_core::PosMm;
    let mut w = restored_world();
    let mut probe = w.clone();
    probe
        .submit(Command::FoundVillage {
            name: "Probe".into(),
            centre: PosMm::new(3_000_000, 3_000_000, 0),
            own_council: true,
        })
        .expect("a probe");
    let v1 = probe.region.villages[0].centre;
    // A keep 200 m west of the village's centre, beside a street west, its
    // door at its east end and its middle 7 m further west; a second
    // village due west, placed so the line halfway between the two
    // villages runs between the door and the middle.
    let (x, y) = (v1.x - 200_000, -15_000);
    let v2 = PosMm::new(v1.x - 2 * (200_000 + 3_500), v1.y, 0);
    w.submit(Command::FoundVillage {
        name: "Netherby".into(),
        centre: v2,
        own_council: true,
    })
    .expect("Netherby");
    w.submit(Command::BuildRoad {
        a: PosMm::new(120_000, 0, 0),
        b: PosMm::new(-150_000, 0, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a street west");
    w.submit(Command::BuildCastle {
        design: Design {
            name: "Ash Keep".into(),
            pieces: vec![Spec::new(
                Kind::Keep,
                PosMm::new(x, y, 0),
                PosMm::new(x - 14_000, y, 0),
                12_000,
                18_000,
            )],
        },
    })
    .expect("the keep");
    let start = w.ledger.len();
    w.submit(Command::ReopenCastle {
        castle: 1,
        opening: Use::Museum,
        admission_p: 1_200,
    })
    .expect("open");
    invite_staff(&mut w).expect("staff");
    let pays = w.ledger[start..]
        .iter()
        .find(|e| e.reason == "public works: Ash Keep: fitting out as a museum")
        .expect("the fit-out")
        .from;
    let place = w.opening_of(1).expect("open").place;
    assert_ne!(
        w.council_of_place(place),
        pays,
        "the door and the middle should be in different councils' areas"
    );
    let jobs = w.opening_of(1).expect("open").jobs.clone();
    for j in &jobs {
        assert_eq!(w.employer_account(*j), pays);
    }
    days(&mut w, 8);
    let marsh: Vec<_> = jobs
        .iter()
        .filter_map(|j| w.jobs[j.index()].holder)
        .map(|r| ec_sim_economy::ledger::Account::Household(w.resident(r).household))
        .collect();
    assert_eq!(marsh.len(), 3, "the staff took the posts");
    let wages: Vec<_> = w.ledger[start..]
        .iter()
        .filter(|e| e.reason == "wages" && marsh.contains(&e.to))
        .collect();
    assert!(!wages.is_empty());
    assert!(
        wages.iter().all(|e| e.from == pays),
        "paid by another council"
    );
}
