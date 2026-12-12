//! Heritage part 1: funerals and the churchyard (G1 decision 6).

use ec_sim::funerals::*;
use ec_sim::model::*;
use ec_sim::regional_report::{village, REGIONAL_SEED};
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, TICKS_PER_DAY};
use ec_sim_core::PosMm;

fn church() -> Command {
    Command::PlaceBuilding {
        def: "ec.church".into(),
        front: PosMm::new(194_000, 30_000, 0),
        rot: 1,
    }
}

/// The Section 25 village, with or without a church, filled by the
/// regional economy, funerals on.
fn world(with_church: bool) -> World {
    let mut w = World::blank(REGIONAL_SEED);
    w.run_until(at(1, 8, 0));
    for c in village() {
        w.submit(c).unwrap();
    }
    if with_church {
        w.submit(church()).unwrap();
    }
    w.submit(Command::SetRegionalEconomy { on: true }).unwrap();
    w.submit(Command::SetFunerals { on: true }).unwrap();
    w.run_until(at(2, 22, 0));
    w
}

#[test]
fn a_death_brings_the_family_to_the_funeral_at_the_parish_church() {
    let mut w = world(true);
    let church = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Church)
        .map(|p| p.id)
        .unwrap();
    // Someone at home with family in the household.
    let who = w
        .residents
        .iter()
        .filter(|r| is_adult(r.age) && matches!(r.state, ResState::At(p) if p == r.home))
        .filter(|r| w.households[r.household.index()].members.len() >= 2)
        .map(|r| r.id)
        .next()
        .unwrap();
    assert!(w.pass_away(who, "test"));
    let f = w.funerals.open[0].clone();
    assert_eq!(f.place, church);
    assert!(f.slot >= w.tick + FUNERAL_GAP);
    assert!(!f.mourners.is_empty());
    eprintln!("{f:?}");
    w.run_until(f.slot + 2 * 3600);
    let done = &w.funerals.done[0];
    eprintln!("{done:?}");
    for l in w.funeral_lines() {
        eprintln!("{l}");
    }
    for l in w.church_lines(church) {
        eprintln!("{l}");
    }
    match &done.state {
        FuneralState::Held { came, missed, .. } => {
            assert!(!came.is_empty(), "{missed:?}");
        }
        s => panic!("{s:?}"),
    }
    assert_eq!(w.funerals.stats.came as usize, 2);
    assert!(w.check_invariants().is_empty());
}

fn church_of(w: &World) -> ec_sim_core::ids::PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == PlaceKind::Church)
        .map(|p| p.id)
        .unwrap()
}

/// A couple: the one who dies second is buried with the first.
#[test]
fn a_partner_is_laid_in_the_same_grave() {
    let mut w = world(true);
    let church = church_of(&w);
    let (a, b) = w
        .residents
        .iter()
        .filter(|r| matches!(r.state, ResState::At(p) if p == r.home))
        .find_map(|r| {
            let k = r.kin.iter().find(|k| k.rel == Rel::Partner)?;
            let o = w.resident(k.who);
            matches!(o.state, ResState::At(p) if p == o.home).then_some((r.id, o.id))
        })
        .expect("a couple at home");
    assert!(w.pass_away(a, "test"));
    // Whatever the draw, both are to be buried here.
    w.funerals.open[0].burial = true;
    let slot = w.funerals.open[0].slot;
    w.run_until(slot + 2 * 3600);
    assert_eq!(w.funerals.graves.len(), 1);
    // The partner was at the funeral.
    match &w.funerals.done[0].state {
        FuneralState::Held { came, .. } => assert!(came.contains(&b)),
        s => panic!("{s:?}"),
    }
    // Wait until they are home again.
    while !matches!(w.resident(b).state, ResState::At(p) if p == w.resident(b).home) {
        w.run_until(w.tick + 600);
    }
    assert!(w.pass_away(b, "test"));
    let f = w.funerals.open.last().unwrap().clone();
    w.funerals.open.last_mut().unwrap().burial = true;
    w.run_until(f.slot + 2 * 3600);
    assert_eq!(w.funerals.graves.len(), 1, "no second grave");
    let g = &w.funerals.graves[0];
    assert_eq!(g.church, church);
    let who: Vec<_> = g.buried.iter().map(|x| x.who).collect();
    assert_eq!(who, vec![a, b]);
    assert!(w
        .church_lines(church)
        .iter()
        .any(|l| l.starts_with("Grave 1:") && l.contains(&g.buried[1].name)));
    assert!(w.check_invariants().is_empty());
}

/// With no church the funeral is in the towns: those with a car go, those
/// with no car and no bus cannot, and say why.
#[test]
fn with_no_church_the_family_drive_to_the_towns_or_cannot_go() {
    let mut w = world(false);
    // Someone with family in the household who has no car to hand: every
    // car the household has is another member's car for work in the towns.
    let no_way = |w: &World, m: &Resident| {
        is_adult(m.age)
            && m.job.is_none_or(|j| !w.is_regional_job(j))
            && w.transport.cars_of(m.household).all(|v| {
                v.commuter.is_some_and(|c| {
                    c != m.id && w.resident(c).job.is_some_and(|j| w.is_regional_job(j))
                })
            })
    };
    let who = w
        .residents
        .iter()
        .filter(|r| matches!(r.state, ResState::At(p) if p == r.home))
        // Not the driver of the household's car, which would then be free.
        .filter(|r| {
            w.transport
                .cars_of(r.household)
                .all(|v| v.commuter != Some(r.id))
        })
        .find(|r| {
            w.households[r.household.index()]
                .members
                .iter()
                .any(|m| *m != r.id && no_way(&w, w.resident(*m)))
        })
        .map(|r| r.id);
    let Some(who) = who else {
        panic!("no household with an adult who has no way to the towns");
    };
    assert!(w.pass_away(who, "test"));
    let f = w.funerals.open[0].clone();
    assert!(w.is_region(f.place), "held in the towns");
    w.run_until(f.slot + 2 * 3600);
    match &w.funerals.done[0].state {
        FuneralState::Held { missed, came, .. } => {
            assert!(
                missed
                    .iter()
                    .any(|(_, why)| why == "no way to the towns (no car, no bus)"),
                "{missed:?}"
            );
            // The driver took the day off and drove there.
            assert!(!came.is_empty(), "{missed:?}");
        }
        s => panic!("{s:?}"),
    }
    assert!(w.check_invariants().is_empty());
}

/// A funeral still to come survives a save, and the replay matches.
#[test]
fn a_funeral_to_come_survives_a_save() {
    let mut w = world(true);
    let who = w
        .residents
        .iter()
        .find(|r| matches!(r.state, ResState::At(p) if p == r.home))
        .map(|r| r.id)
        .unwrap();
    assert!(w.pass_away(who, "test"));
    let slot = w.funerals.open[0].slot;
    w.run_until(w.tick + 3600);
    let save = w.save_string();
    assert!(save.contains("\nfunerals "), "a funerals chunk");
    let mut b = World::load_string(&save).unwrap();
    assert_eq!(b.funerals, w.funerals);
    w.run_until(slot + 3 * 3600);
    b.run_until(slot + 3 * 3600);
    assert_eq!(w.state_hash(), b.state_hash());
    assert_eq!(w.funerals.stats.held, 1);
}

/// Off by default; a church is built and paid for by the diocese, not the
/// parish.
#[test]
fn off_by_default_and_the_diocese_builds_the_church() {
    let mut w = World::blank(REGIONAL_SEED);
    w.run_until(at(1, 8, 0));
    for c in village() {
        w.submit(c).unwrap();
    }
    w.submit(church()).unwrap();
    w.submit(Command::SetRegionalEconomy { on: true }).unwrap();
    w.run_until(at(1, 20, 0));
    let who = w
        .residents
        .iter()
        .find(|r| matches!(r.state, ResState::At(p) if p == r.home))
        .map(|r| r.id)
        .unwrap();
    assert!(w.pass_away(who, "test"));
    w.run_until(at(5, 0, 0));
    assert_eq!(w.funerals, Funerals::default());
    assert!(w.funeral_lines().is_empty());
    let def = ec_sim::content::find("ec.church").unwrap();
    assert_eq!(ec_sim::works::building_price(&def), None);
    assert_eq!(ec_sim::works::building_levy(&def), 0);
    let _ = TICKS_PER_DAY;
}

/// A household re-planned during the service (a missed bus, a flood) keeps
/// the funeral: the family stay to the end and keep the day off.
#[test]
fn a_replan_during_the_service_keeps_the_family_there() {
    let mut w = world(true);
    let church = church_of(&w);
    // Someone at home in a household of grown-ups with a worker besides
    // them (a parent left alone with small children gives up work).
    let who = w
        .residents
        .iter()
        .filter(|r| is_adult(r.age) && matches!(r.state, ResState::At(p) if p == r.home))
        .find(|r| {
            let mem = &w.households[r.household.index()].members;
            mem.iter().all(|m| is_adult(w.resident(*m).age))
                && mem
                    .iter()
                    .any(|m| *m != r.id && w.resident(*m).job.is_some())
        })
        .map(|r| r.id)
        .unwrap();
    assert!(w.pass_away(who, "test"));
    let f = w.funerals.open[0].clone();
    w.run_until(f.slot + 10 * 60);
    let here: Vec<_> = f
        .mourners
        .iter()
        .copied()
        .filter(|m| matches!(w.resident(*m).state, ResState::At(p) if p == church))
        .collect();
    assert!(!here.is_empty());
    let h = w.resident(here[0]).household;
    w.schedule(w.tick, ec_sim::world::Event::Replan { household: h });
    let end = match &w.funerals.done[0].state {
        FuneralState::Held { .. } => f.slot + 40 * 60,
        s => panic!("{s:?}"),
    };
    while w.tick < end - 60 {
        w.run_until(w.tick + 60);
        for m in &here {
            assert!(
                matches!(w.resident(*m).state, ResState::At(p) if p == church),
                "{} left the church at {} ({})",
                w.resident(*m).name,
                w.tick,
                w.resident(*m).last_note
            );
        }
    }
    // Re-planned again once home, they still keep the day off: nobody
    // goes on to work that day (someone there has a job today).
    assert!(here.iter().any(|m| w.resident(*m).job.is_some()));
    while !matches!(w.resident(here[0]).state, ResState::At(p) if p == w.resident(here[0]).home) {
        w.run_until(w.tick + 60);
    }
    w.schedule(w.tick, ec_sim::world::Event::Replan { household: h });
    let day = f.slot / TICKS_PER_DAY;
    while w.tick < (day + 1) * TICKS_PER_DAY {
        w.run_until(w.tick + 600);
        for m in &here {
            let r = w.resident(*m);
            if let (ResState::At(p), Some(j)) = (&r.state, r.job) {
                assert_ne!(*p, w.jobs[j.index()].place, "{} went to work", r.name);
            }
        }
    }
}
