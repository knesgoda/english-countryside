//! Traffic controls as evidence: drivers who go through red lights, zebras
//! or people crossing (SYS-27 COL-04, T-31 G2 part 4).

use ec_sim::controls::Broke;
use ec_sim::emergency::Hurt;
use ec_sim::model::*;
use ec_sim::police::{decide_with, Evidence, Finding, Outcome, Rules, LIMIT_MM_S};
use ec_sim::t30::Control;
use ec_sim::t31g2d::{self, Scn, Split};
use ec_sim::world::Command;
use ec_sim::*;
use ec_sim_core::ids::{DogId, IncidentId, ResidentId};
use ec_sim_core::time::{at, TICKS_PER_HOUR};

#[test]
fn t31_g2d_every_check_passes() {
    let rep = t31g2d::report(t31g2d::SEED);
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 8);
}

fn evidence(actor: Actor, hurt: Hurt, gap_m: Option<i64>) -> Evidence {
    Evidence {
        incident: IncidentId(0),
        actor,
        hurt,
        speed_mm_s: LIMIT_MM_S,
        impact_mm_s: LIMIT_MM_S,
        braked: false,
        looking: true,
        gap_mm: gap_m.map(|g| g * 1000),
        doing: "crossing (signal)".into(),
        place: "Road 1, at JCT-0000".into(),
    }
}

/// Within the limit, with no gap known (someone on a crossing, not
/// stepping out): on its own, unavoidable. After going through a control,
/// the driver's fault on that alone: a red light is dangerous driving, a
/// zebra or someone crossing careless; a death is an arrest.
#[test]
fn going_through_a_control_makes_it_the_drivers_fault_whatever_the_speed() {
    let r = Rules::default();
    let person = Actor::Resident(ResidentId(0));
    let killed = evidence(person, Hurt::Fatal, None);
    let d = decide_with(&r, LIMIT_MM_S, std::slice::from_ref(&killed), &[None], true);
    assert_eq!(d.finding, Finding::Unavoidable);
    assert_eq!(d.outcome, Outcome::NoFurtherAction);

    let d = decide_with(
        &r,
        LIMIT_MM_S,
        std::slice::from_ref(&killed),
        &[Some(Broke::RedLight)],
        true,
    );
    assert_eq!(d.finding, Finding::RedLight);
    assert_eq!(d.outcome, Outcome::Arrested);
    assert_eq!(d.offence, "causing death by dangerous driving");

    let hurt = evidence(person, Hurt::Serious, None);
    for (b, f, offence) in [
        (
            Broke::PedLights,
            Finding::RedLight,
            "causing serious injury by dangerous driving",
        ),
        (
            Broke::Zebra,
            Finding::Zebra,
            "causing serious injury by careless driving",
        ),
        (
            Broke::Crossing,
            Finding::Crossing,
            "causing serious injury by careless driving",
        ),
    ] {
        let d = decide_with(
            &r,
            LIMIT_MM_S,
            std::slice::from_ref(&hurt),
            &[Some(b)],
            true,
        );
        assert_eq!((d.finding, d.outcome), (f, Outcome::Reported), "{b:?}");
        assert_eq!(d.offence, offence, "{b:?}");
    }

    // Minor injuries: the offence itself.
    let minor = evidence(person, Hurt::Minor, None);
    for (b, offence) in [
        (Broke::RedLight, "failing to stop at a red light"),
        (Broke::Zebra, "failing to give way at a zebra crossing"),
        (Broke::Crossing, "careless driving"),
    ] {
        let d = decide_with(
            &r,
            LIMIT_MM_S,
            std::slice::from_ref(&minor),
            &[Some(b)],
            true,
        );
        assert_eq!(d.offence, offence, "{b:?}");
    }

    // A dog killed after a red light, and a person killed in the same
    // collision who was not on that crossing (no breach for them, and it
    // could not be avoided): the death does not count against the driver.
    let dog = evidence(Actor::Dog(DogId(0)), Hurt::Fatal, None);
    let d = decide_with(
        &r,
        LIMIT_MM_S,
        &[dog, killed],
        &[Some(Broke::RedLight), None],
        true,
    );
    assert_eq!(d.lead, 0);
    assert_eq!(d.outcome, Outcome::Reported);
    assert_eq!(d.offence, "failing to stop at a red light");
}

/// The crossing checks allow a vehicle over people on a crossing only on
/// a recorded breach: take the record away and they report it.
#[test]
fn a_vehicle_over_people_on_a_crossing_without_a_breach_record_breaks_the_checks() {
    let f = ec_sim::t30::crossroads_on_foot(t31g2d::SEED);
    let mut base = t31g2d::prepared(&f, Control::OnFootLights);
    base.submit(Command::SetHarm { on: false }).unwrap();
    let driver = f
        .timetable
        .iter()
        .find(|t| base.resident(t.rid).name == "Alex Dunmore 76")
        .unwrap()
        .rid;
    let mut s = Scn {
        control: Control::OnFootLights,
        driver,
        delay: 0,
        ignore: true,
        scripted: vec![],
        end: at(1, 4, 6),
    };
    let run = t31g2d::play(&f, &base, &s, &Split::Jump);
    let b = run.w.controls.breaches[0].clone();
    assert_eq!(b.broke, Broke::RedLight);
    assert!(!b.people.is_empty());
    s.end = b.at + 1;
    let mut w = t31g2d::play(&f, &base, &s, &Split::Jump).w;
    assert!(w.check_invariants().is_empty());
    w.controls.breaches.clear();
    w.controls.linked.clear();
    let v = w.walker_violations();
    assert!(
        v.iter().any(|x| x.contains("with a vehicle over it")),
        "{v:?}"
    );
}

/// A save from Section 16 (a driver going round a scene) loads with no
/// controls record and runs on.
#[test]
fn a_save_from_section_16_runs_on() {
    let s = include_str!("fixtures/v5_s16_going_round.ecsave");
    let mut w = World::load_string(s).unwrap();
    assert_eq!(w.controls, Default::default());
    assert!(!w.save_string().lines().any(|l| l.starts_with("controls ")));
    let t = w.tick + 3 * TICKS_PER_HOUR;
    w.run_until(t);
    assert!(w.emergency.cases[0].scene.cleared.is_some());
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// A driver breaks a zebra or a crossing only because someone was there:
/// every such breach names them, including people waiting at the kerb of
/// a zebra (or of a road a turning driver goes into), whom the driver
/// should have stopped for.
#[test]
fn every_zebra_or_crossing_breach_names_who_was_there() {
    let f = ec_sim::t30::crossroads_on_foot(t31g2d::SEED);
    let mut named = 0;
    for control in [Control::OnFootZebras, Control::OnFootUnmarked] {
        let mut base = t31g2d::prepared(&f, control);
        base.submit(Command::SetHarm { on: false }).unwrap();
        for t in f.timetable.iter() {
            let s = Scn {
                control,
                driver: t.rid,
                delay: 0,
                ignore: true,
                scripted: vec![],
                end: t.depart + 6 * 60,
            };
            let w = t31g2d::play(&f, &base, &s, &Split::Jump).w;
            for b in &w.controls.breaches {
                assert!(
                    matches!(b.broke, Broke::Zebra | Broke::Crossing),
                    "{control:?}: {b:?}"
                );
                assert!(!b.people.is_empty(), "{control:?}: nobody named in {b:?}");
                named += 1;
            }
        }
    }
    assert!(named > 10, "only {named} breaches");
}
