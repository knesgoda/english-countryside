//! SYS-11 part 1: a village GP surgery on the common service model.
//! Requests are seen, missed or given up, always with a reason; the
//! appointment is a real trip in the patient's day; staff are villagers.

use ec_sim::health::{Practice, ReqState};
use ec_sim::paired;
use ec_sim::world::{Command, World};
use ec_sim::*;
use ec_sim_core::ids::{PlaceId, ResidentId};
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const MIN: u64 = TICKS_PER_MINUTE;

/// The paired village at midnight before its ordinary day, GP visits on.
fn village() -> (World, u64) {
    let p = paired::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    (w, p.day)
}

fn place_surgery(w: &mut World) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(284_000, -30_000, 0),
        rot: 3,
    })
    .expect("the surgery fits beside the street");
    w.places
        .iter()
        .rev()
        .find(|p| p.kind == model::PlaceKind::Surgery)
        .unwrap()
        .id
}

fn chunk_names(s: &str) -> Vec<String> {
    let mut lines = s.lines();
    let head = lines.next().unwrap();
    let n: usize = head
        .split_ascii_whitespace()
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    lines
        .take(n)
        .map(|l| l.split_ascii_whitespace().next().unwrap().to_string())
        .collect()
}

#[test]
fn off_by_default_and_no_chunk() {
    let p = paired::village();
    let mut w = p.w;
    assert!(!w.health.enabled);
    w.run_until(at(p.day + 2, 0, 0));
    assert_eq!(
        w.health.stats.raised, 0,
        "nobody asks for a GP with visits off"
    );
    let s = w.save_string();
    assert!(
        !chunk_names(&s).iter().any(|c| c == "health"),
        "old saves keep their hash"
    );
}

#[test]
fn a_month_with_a_surgery_everyone_seen_was_there() {
    let (mut w, d0) = village();
    let s = place_surgery(&mut w);
    let end = at(d0 + 28, 0, 0);
    let mut starts: Vec<(u32, ResidentId, u64)> = vec![];
    let mut t = w.tick;
    while t < end {
        // Step to just before each appointment and look.
        let next = w
            .health
            .open
            .iter()
            .filter_map(|q| match q.state {
                ReqState::Booked { at, slot, .. } if at == s && slot > t => Some(slot),
                _ => None,
            })
            .min()
            .unwrap_or(end)
            .min(t + 3600)
            .min(end);
        w.run_until(next);
        t = next;
        for q in &w.health.open {
            if let ReqState::Booked { at, slot, .. } = q.state {
                if at == s && slot == t {
                    let patient_in = w.resident(q.who).state == model::ResState::At(s);
                    let gp_in = w
                        .gp_at(s)
                        .is_some_and(|g| w.resident(g).state == model::ResState::At(s));
                    assert!(
                        patient_in && gp_in,
                        "{} not in with the GP at {t}",
                        w.resident(q.who).name
                    );
                    starts.push((q.id, q.who, slot));
                }
            }
        }
        if t < end {
            w.run_until(t + 1);
            t += 1;
        }
    }
    let st = &w.health.stats;
    assert!(st.seen_village >= 15, "seen {}", st.seen_village);
    assert_eq!(st.missed, 0);
    assert_eq!(st.seen_village as usize, starts.len());
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_surgery_without_a_gp_says_so() {
    let (mut w, d0) = village();
    // Nobody looks for work, so the posts stay empty.
    for r in w.residents.iter_mut() {
        r.seeking_work = false;
    }
    let s = place_surgery(&mut w);
    let mut t = w.tick;
    while t < at(d0 + 4, 12, 0) {
        for r in w.residents.iter_mut() {
            r.seeking_work = false;
        }
        t += MIN;
        w.run_until(t);
    }
    assert!(w.gp_at(s).is_none());
    assert_eq!(w.health.stats.seen_village, 0);
    let waiting: Vec<&str> = w.health.open.iter().map(|q| q.why.as_str()).collect();
    assert!(!waiting.is_empty());
    assert!(
        waiting
            .iter()
            .any(|y| y.contains("no GP") && y.contains("vacant")),
        "{waiting:?}"
    );
    let panel = w.surgery_lines(s).join("\n");
    assert!(panel.contains("GP: vacant"), "{panel}");
}

#[test]
fn the_gp_registers_elsewhere() {
    let (mut w, d0) = village();
    let s = place_surgery(&mut w);
    w.run_until(at(d0, 9, 0));
    let gp = w.gp_at(s).expect("a villager takes the GP post");
    assert_ne!(w.practice_of(gp), Ok(Practice::Surgery(s)));
    let rc = w.receptionist_at(s).expect("and the receptionist's");
    assert_eq!(w.practice_of(rc), Ok(Practice::Surgery(s)));
}

#[test]
fn save_while_waiting_loads_and_runs_on_the_same() {
    let (mut w, d0) = village();
    let s = place_surgery(&mut w);
    let end = at(d0 + 6, 0, 0);
    // Run to a minute when someone waits in the surgery for their slot.
    let mut t = w.tick;
    let mut saved = None;
    while t < end && saved.is_none() {
        t += MIN;
        w.run_until(t);
        let waiting = w.health.open.iter().any(|q| {
            matches!(q.state, ReqState::Booked { at, slot, .. }
                if at == s && slot > t && w.resident(q.who).state == model::ResState::At(s))
        });
        if waiting {
            saved = Some(w.save_string());
        }
    }
    let saved = saved.expect("someone waits for an appointment within six days");
    assert!(chunk_names(&saved).iter().any(|c| c == "health"));
    let mut back = World::load_string(&saved).unwrap();
    assert_eq!(back.health, w.health);
    w.run_until(end);
    back.run_until(end);
    assert_eq!(back.state_hash(), w.state_hash());
}

#[test]
fn without_a_surgery_adults_travel_to_the_towns_and_children_wait() {
    let (mut w, d0) = village();
    w.run_until(at(d0 + 21, 0, 0));
    let h = &w.health;
    assert!(h.stats.seen_towns > 0);
    assert_eq!(h.stats.seen_village, 0);
    for q in h.open.iter().chain(&h.done) {
        let r = w.resident(q.who);
        if !model::is_adult(r.age) {
            assert!(
                q.why.contains("children are not taken to the towns"),
                "{}: {}",
                r.name,
                q.why
            );
        }
    }
}

#[test]
fn nobody_takes_work_that_leaves_a_young_child_alone() {
    let p = paired::dense();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(300_000, -10_000, 0),
        rot: 1,
    })
    .unwrap();
    let s = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == model::PlaceKind::Surgery)
        .unwrap()
        .id;
    w.run_until(at(p.day, 5, 0));
    for who in [w.gp_at(s), w.receptionist_at(s)].into_iter().flatten() {
        assert_eq!(
            w.cannot_leave_children(who),
            None,
            "{}",
            w.resident(who).name
        );
    }
    // And someone who was turned away says why.
    let told = w.residents.iter().any(|r| {
        r.last_note
            .starts_with("looking for work, but nobody else could look after")
    });
    assert!(told);
    // The GP is in during the morning session.
    let gp = w.gp_at(s).unwrap();
    w.run_until(at(p.day + 1, 10, 0));
    assert_eq!(w.resident(gp).state, model::ResState::At(s));
    let _ = TICKS_PER_DAY;
}
