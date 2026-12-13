//! Named wild animals and the journal (T-34 G2, Section 47): foxes,
//! badgers, hedgehogs and roe deer living where the ground has room for
//! them, going out on their own rounds, born, dying, moving on and coming
//! in from beyond the map, and a journal where the player names, follows
//! and forgets them. Nothing the journal does changes what the animals do,
//! and no animal is ever moved anywhere it did not walk.

use ec_sim::wildlife::*;
use ec_sim::wildlife_report::{self as wr, village, WILD_SEED};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const DAY: Tick = TICKS_PER_DAY;

/// Everything but the two journals.
fn journal_free(w: &World) -> u64 {
    w.hash_without(&["journal", "wildjournal"])
}

fn name(w: &mut World, id: AnimalId, n: &str) -> Result<String, String> {
    w.submit(Command::NameAnimal {
        animal: id,
        name: n.into(),
    })
}

/// Steps on five minutes at a time until a grown animal of this kind is
/// out in the open.
fn next_out(w: &mut World, s: Species, not: &[AnimalId]) -> AnimalId {
    let end = w.tick + 3 * DAY;
    loop {
        let day = day_of(w.tick);
        let found = w
            .wild_visible(w.tick)
            .into_iter()
            .filter(|(id, sp, _)| *sp == s && !not.contains(id))
            .find(|(id, _, _)| w.animal(*id).is_some_and(|a| a.adult(day)))
            .map(|(id, _, _)| id);
        if let Some(id) = found {
            return id;
        }
        assert!(w.tick < end, "no grown {} came out in three days", s.name());
        let t = w.tick + 5 * MIN;
        w.run_until(t);
    }
}

/// The first day on or after `from` with this day of the villager year.
fn next_doy(from: u64, doy: u64) -> u64 {
    (from..from + 28)
        .find(|d| (d - 1) % 28 == doy)
        .expect("within a year")
}

#[test]
fn the_report_passes() {
    let rep = wr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(rep.checks.len() >= 20);
}

#[test]
fn every_kind_settles_on_ground_it_can_use() {
    let (w, said) = village(WILD_SEED);
    assert!(said.starts_with("Wildlife on:"), "{said}");
    let counts = w.wild_counts(w.tick);
    assert!(counts.iter().all(|c| *c > 0), "{counts:?}");
    let g = w.wild_ground();
    let room = room(&g);
    for s in Species::ALL {
        let homes = w.wildlife.homes.iter().filter(|d| d.species == s).count() as i64;
        assert!(
            homes <= room[s.ix()].max(1),
            "{} homes {homes} > room {}",
            s.name(),
            room[s.ix()]
        );
    }
    // Earths and setts well away from houses and roads and not under the
    // plough; hedgehogs in gardens, cover or rough ground; deer lying up
    // far from people.
    for d in &w.wildlife.homes {
        let c = g.cell_at(d.pos).expect("a home on the map");
        let (building, road, ground_ok) = match d.species {
            Species::Fox => (40, 20, c.hab != Habitat::Field),
            Species::Badger => (100, 30, c.hab != Habitat::Field),
            Species::Hedgehog => (
                3,
                10,
                matches!(c.hab, Habitat::Garden | Habitat::Cover | Habitat::Open),
            ),
            Species::RoeDeer => (120, 40, true),
        };
        assert!(
            c.to_building_m >= building && c.to_road_m >= road && ground_ok,
            "{} home at {:?}: {} m from a building, {} m from a road, {:?}",
            d.species.name(),
            d.pos,
            c.to_building_m,
            c.to_road_m,
            c.hab
        );
        assert!(!in_building(&w.graph.footprints, d.pos));
    }
    for a in &w.wildlife.animals {
        assert_eq!(w.wildlife.homes[a.home as usize].species, a.species);
    }
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
}

#[test]
fn an_animal_is_named_only_once_it_has_been_seen() {
    let (mut w, _) = village(WILD_SEED);
    w.run_until(at(day_of(w.tick), 13, 0).max(w.tick));
    let day = day_of(w.tick);
    let dog = w
        .wildlife
        .animals
        .iter()
        .find(|a| {
            a.species == Species::Fox
                && !a.female
                && a.adult(day)
                && matches!(
                    w.animal_seen(a.id, w.tick),
                    Seen::Home {
                        hibernating: false,
                        unborn_out: false,
                        ..
                    }
                )
        })
        .map(|a| a.id)
        .expect("a dog fox asleep in its earth by day");
    let e = name(&mut w, dog, "Shy").unwrap_err();
    assert!(e.contains("out of sight"), "{e}");
    assert!(w.journal_entry(dog).is_none());
    let e = w
        .submit(Command::TrackAnimal {
            animal: dog,
            on: true,
        })
        .unwrap_err();
    assert!(e.contains("out of sight"), "{e}");
    let end = w.tick + 2 * DAY;
    while !w.animal_visible(dog, w.tick) {
        assert!(w.tick < end, "the fox never came out");
        let t = w.tick + MIN;
        w.run_until(t);
    }
    let pos = w.animal_pos(dog, w.tick).expect("out");
    let said = name(&mut w, dog, "  Shy  ").expect("named once seen");
    assert!(said.contains("Shy: a fox"), "{said}");
    let e = w.journal_entry(dog).expect("in the journal");
    assert_eq!(
        (e.name.as_str(), e.first_seen, e.first_pos, e.tracked),
        ("Shy", w.tick, pos, true)
    );
    for (bad, why) in [
        ("", "cannot be empty"),
        ("a\u{7}b", "control"),
        (&"x".repeat(41)[..], "at most 40"),
    ] {
        let e = name(&mut w, dog, bad).unwrap_err();
        assert!(e.contains(why), "{bad:?}: {e}");
    }
    let e = name(&mut w, AnimalId(9_999), "Ghost").unwrap_err();
    assert!(e.contains("no animal numbered"), "{e}");
}

#[test]
fn a_rename_keeps_the_number_and_leaves_the_other_bramble_alone() {
    let (mut w, _) = village(WILD_SEED);
    let fox = next_out(&mut w, Species::Fox, &[]);
    name(&mut w, fox, "Bramble").expect("the fox named");
    let hog = next_out(&mut w, Species::Hedgehog, &[]);
    let said = name(&mut w, hog, "Bramble").expect("the hedgehog named");
    assert!(
        said.contains("another animal is called Bramble too"),
        "{said}"
    );
    assert_eq!(w.journal_find("bramble"), vec![fox, hog]);
    // A journal animal can be renamed whether it can be seen or not.
    w.run_until(at(day_of(w.tick) + 1, 13, 0));
    let said = name(&mut w, fox, "Ember").expect("renamed");
    assert!(
        said.contains("Bramble") && said.contains("renamed Ember"),
        "{said}"
    );
    let e = w.journal_entry(fox).expect("still in the journal");
    assert_eq!(e.animal, fox);
    assert_eq!(e.name, "Ember");
    assert_eq!(e.renames.len(), 1);
    assert_eq!(
        (e.renames[0].from.as_str(), e.renames[0].to.as_str()),
        ("Bramble", "Ember")
    );
    assert_eq!(w.journal_entry(hog).expect("hedgehog").name, "Bramble");
    assert_eq!(w.journal_find("bramble"), vec![hog]);
    assert_eq!(w.journal_find("ember"), vec![fox]);
    assert!(w.animal_lines(fox)[0].starts_with(&format!("Ember ({fox})")));
    assert!(w
        .animal_lines(fox)
        .iter()
        .any(|l| l.contains("renamed 1 time")));
    let same = name(&mut w, fox, "Ember").expect("the same name again");
    assert!(same.contains("already called Ember"), "{same}");
    assert_eq!(w.journal_entry(fox).expect("fox").renames.len(), 1);
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
}

#[test]
fn forgetting_takes_it_out_of_the_journal_and_nothing_else() {
    let (mut w, _) = village(WILD_SEED);
    let mut twin = w.clone();
    let hog = next_out(&mut w, Species::Hedgehog, &[]);
    name(&mut w, hog, "Bramble").expect("named");
    let before = w.animal(hog).cloned();
    w.submit(Command::TrackAnimal {
        animal: hog,
        on: false,
    })
    .expect("not followed");
    assert!(w
        .journal_entry(hog)
        .is_some_and(|e| !e.tracked && e.name == "Bramble"));
    let said = w
        .submit(Command::ForgetAnimal { animal: hog })
        .expect("forgotten");
    assert!(said.contains("the animal itself is untouched"), "{said}");
    assert!(w.journal_entry(hog).is_none());
    assert!(w.journal_find("bramble").is_empty());
    assert_eq!(w.wild_journal.forgotten, 1);
    assert_eq!(w.animal(hog).cloned(), before);
    let e = w.submit(Command::ForgetAnimal { animal: hog }).unwrap_err();
    assert!(e.contains("not in the journal"), "{e}");
    // Found again (the next night) it starts afresh: no old name carried
    // over.
    w.run_until(at(day_of(w.tick) + 1, 13, 0));
    let end = w.tick + 3 * DAY;
    while !w.animal_visible(hog, w.tick) {
        assert!(w.tick < end, "the hedgehog was not seen again");
        let t = w.tick + 5 * MIN;
        w.run_until(t);
    }
    w.submit(Command::TrackAnimal {
        animal: hog,
        on: true,
    })
    .expect("followed again once seen");
    let e = w.journal_entry(hog).expect("back in the journal");
    assert!(e.name.is_empty() && e.renames.is_empty() && e.first_seen == w.tick);
    twin.run_until(w.tick);
    assert_eq!(journal_free(&w), journal_free(&twin));
}

#[test]
fn the_journal_changes_nothing_the_animals_do() {
    let (mut w, _) = village(WILD_SEED);
    let mut twin = w.clone();
    w.submit(Command::SetWildNotes { on: true }).expect("notes");
    let mut named = Vec::new();
    for (s, n) in [
        (Species::Fox, "Rusty"),
        (Species::Badger, "Old Grey"),
        (Species::RoeDeer, "Willow"),
        (Species::Hedgehog, "Spike"),
    ] {
        let id = next_out(&mut w, s, &named);
        name(&mut w, id, n).expect("named");
        named.push(id);
    }
    w.submit(Command::TrackAnimal {
        animal: named[1],
        on: false,
    })
    .expect("untracked");
    w.submit(Command::ForgetAnimal { animal: named[3] })
        .expect("forgotten");
    let start = w.tick;
    for d in 0..30 {
        let t = start + d * DAY + 11 * 3600;
        w.run_until(t);
        twin.run_until(t);
        assert_eq!(
            journal_free(&w),
            journal_free(&twin),
            "differ by {}",
            ec_sim_core::time::fmt_tick(t)
        );
    }
    assert_ne!(
        w.state_hash(),
        twin.state_hash(),
        "the journal itself is kept"
    );
    assert!(twin.wild_journal.notes.is_empty() && twin.wild_journal.entries.is_empty());
    // Notes only about animals in the journal, and only in the journal.
    assert!(w
        .wild_journal
        .notes
        .iter()
        .all(|n| named.contains(&n.animal)));
    assert_eq!(w.wildlife, twin.wildlife);
}

#[test]
fn notes_come_only_while_asked_for() {
    let (mut w, _) = village(WILD_SEED);
    assert!(!w.wild_journal.notify, "off unless asked for");
    let mut named = Vec::new();
    for s in [
        Species::Fox,
        Species::Hedgehog,
        Species::Badger,
        Species::RoeDeer,
        Species::Fox,
    ] {
        let id = next_out(&mut w, s, &named);
        name(&mut w, id, "Watched").expect("named");
        named.push(id);
    }
    let start = w.tick;
    // A villager year and more of births, deaths, hibernation and waking
    // among them: no notes.
    w.run_until(start + 40 * DAY);
    let happened = w
        .wildlife
        .log
        .iter()
        .filter(|h| h.at > start && named.contains(&h.animal))
        .count();
    assert!(happened > 0, "something happened to them");
    assert!(
        w.wild_journal.notes.is_empty(),
        "{:?}",
        w.wild_journal.notes.first().map(|n| &n.text)
    );
    // Asked for: they come.
    w.submit(Command::SetWildNotes { on: true }).expect("on");
    w.run_until(start + 50 * DAY);
    let n = w.wild_journal.notes.len();
    assert!(n > 0, "notes once asked for");
    // Off again: no more, and those written stay.
    w.submit(Command::SetWildNotes { on: false }).expect("off");
    w.run_until(start + 60 * DAY);
    assert_eq!(w.wild_journal.notes.len(), n);
}

#[test]
fn a_save_in_the_night_carries_on_exactly() {
    let (mut w, _) = village(WILD_SEED);
    let fox = next_out(&mut w, Species::Fox, &[]);
    name(&mut w, fox, "Rusty").expect("named");
    w.run_until(at(day_of(w.tick) + 1, 23, 30));
    assert!(!w.wild_visible(w.tick).is_empty(), "some out at 23:30");
    assert!(
        w.wildlife
            .animals
            .iter()
            .any(|a| a.here_at(w.tick) && !w.animal_visible(a.id, w.tick)),
        "some out of sight at 23:30"
    );
    let text = w.save_string();
    assert!(text.contains("\nwildlife ") && text.contains("\nwildjournal "));
    let mut c = World::load_string(&text).expect("loads");
    assert_eq!(c.state_hash(), w.state_hash());
    assert_eq!(c.save_string(), text);
    for later in [37 * MIN, 5 * 3600, 2 * DAY + 77] {
        let t = w.tick.max(c.tick) + later;
        w.run_until(t);
        c.run_until(t);
        assert_eq!(c.state_hash(), w.state_hash(), "apart {later} s on");
        for a in &w.wildlife.animals {
            assert_eq!(c.animal_pos(a.id, t), w.animal_pos(a.id, t));
            assert_eq!(c.animal_status(a.id, t), w.animal_status(a.id, t));
        }
    }
}

#[test]
fn a_cottage_on_a_nest_moves_the_nest_and_no_way_crosses_the_cottage() {
    let (mut w, _) = village(WILD_SEED);
    w.run_until(at(day_of(w.tick) + 1, 1, 0));
    let mut placed = None;
    'find: for an in w.wildlife.animals.clone() {
        if an.species != Species::Hedgehog || !w.animal_visible(an.id, w.tick) {
            continue;
        }
        let nest = w.wildlife.homes[an.home as usize].pos;
        for rot in 0..4u32 {
            for dx in (-10..=10).step_by(2) {
                for dy in (-10..=10).step_by(2) {
                    let front = PosMm::new(nest.x + dx * 1000, nest.y + dy * 1000, 0);
                    let p = w.preview_building("ec.cottage", front, rot);
                    if p.ok
                        && p.min.x < nest.x
                        && nest.x < p.max.x
                        && p.min.y < nest.y
                        && nest.y < p.max.y
                    {
                        placed = Some((an.id, an.home, front, rot));
                        break 'find;
                    }
                }
            }
        }
    }
    let (hog, den, front, rot) =
        placed.expect("a hedgehog out with a nest a cottage could stand on");
    let before = w.animal_pos(hog, w.tick);
    let moved0 = w.wildlife.homes[den as usize].moved;
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front,
        rot,
    })
    .expect("the cottage goes up");
    let now = w.tick;
    assert_eq!(w.animal_pos(hog, now), before, "not moved by the building");
    let nest = w.wildlife.homes[den as usize].pos;
    assert_eq!(w.wildlife.homes[den as usize].moved, moved0 + 1);
    assert!(!in_building(&w.graph.footprints, nest));
    for a in w.wildlife.animals.iter().filter(|a| a.here_at(now)) {
        let mut from = pos_on(&a.round, now).map(|q| q.0);
        for s in a.round.iter().filter(|s| s.arrive > now) {
            if let Some(p) = from {
                assert!(
                    clear_of(&w.graph.footprints, p, s.pos),
                    "{} would walk through a building",
                    a.id
                );
            }
            from = Some(s.pos);
        }
    }
    // Every minute to noon, nobody inside it; the hedgehog ends at its new nest.
    let fps = w.graph.footprints.clone();
    let mut t = now;
    while t < at(day_of(now), 11, 0) {
        t += MIN;
        w.run_until(t);
        for (id, _, p) in w.wild_visible(t) {
            assert!(!in_building(&fps, p), "{id} inside a building at {t}");
        }
    }
    assert_eq!(w.animal_pos(hog, w.tick), Some(nest));
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
}

#[test]
fn no_animal_walks_through_a_building_or_faster_than_its_kind() {
    let (mut w, _) = village(WILD_SEED);
    let fps = w.graph.footprints.clone();
    let day = day_of(w.tick) + 2;
    let mut prev: std::collections::BTreeMap<AnimalId, (Tick, PosMm)> = Default::default();
    let mut t = at(day, 16, 0);
    let mut moved = 0u64;
    while t <= at(day + 1, 9, 0) {
        w.run_until(t);
        for a in w.wildlife.animals.iter().filter(|a| a.here_at(t)) {
            let p = w.animal_pos(a.id, t).expect("on the map");
            assert!(!in_building(&fps, p), "{} inside a building at {t}", a.id);
            if let Some((t0, p0)) = prev.get(&a.id) {
                let d = p.dist_mm(*p0);
                moved += d as u64;
                let pace = a.species.ways().speed;
                assert!(
                    d <= pace * 11 / 10 * (t - t0) as i64 + 1_000,
                    "{} moved {} m in {} s",
                    a.id,
                    d / 1000,
                    t - t0
                );
            }
            prev.insert(a.id, (t, p));
        }
        t += 2 * MIN;
    }
    assert!(
        moved > 20_000_000,
        "they went somewhere ({} m)",
        moved / 1000
    );
}

#[test]
fn those_that_leave_walk_off_an_edge_and_newcomers_walk_on() {
    let (mut w, _) = village(WILD_SEED);
    let start = w.tick;
    // Through the next litter's first autumn (fox cubs go on days 17 to 24
    // of the year).
    let litter = next_doy(day_of(start) + 1, 1);
    let autumn_done = next_doy(litter + 1, 25);
    // Each noon, anyone due to come in tonight starts on an edge.
    let g = w.wild_ground();
    let on_edge = |p: PosMm| p.x == g.min.x || p.x == g.max.x || p.y == g.min.y || p.y == g.max.y;
    let mut came_in = 0;
    for d in day_of(start) + 1..=autumn_done {
        w.run_until(at(d, 12, 0) + 1);
        for a in w
            .wildlife
            .animals
            .iter()
            .filter(|a| a.came == Came::Arrived && a.since > w.tick)
        {
            let first = a.round.first().expect("its way in");
            assert_eq!(
                (first.kind, first.arrive),
                (StopKind::Edge, a.since),
                "{}",
                a.id
            );
            assert!(on_edge(first.pos), "{} comes in at {:?}", a.id, first.pos);
            assert_eq!(w.animal_pos(a.id, w.tick), None, "not here before it comes");
            came_in += 1;
        }
    }
    assert!(came_in >= 1, "somebody came in");
    let mut left = [0u32; 4];
    for a in &w.wildlife.animals {
        if a.fate == Fate::Left {
            left[a.species.ix()] += 1;
            assert!(
                on_edge(a.fate_pos),
                "{} left from {:?}, not an edge",
                a.id,
                a.fate_pos
            );
            // Its round is kept until the noon after it went: it ends on
            // that edge.
            if let Some(last) = a.round.last() {
                assert_eq!(last.kind, StopKind::Edge, "{}", a.id);
                assert_eq!((last.arrive, last.pos), (a.fate_at, a.fate_pos));
            }
            if a.fate_at <= w.tick {
                assert!(matches!(w.animal_seen(a.id, w.tick), Seen::Left { .. }));
                assert_eq!(w.animal_pos(a.id, w.tick), None);
                assert!(a.fate_at > a.since);
            }
        }
    }
    assert!(left[Species::Fox.ix()] >= 1, "foxes disperse: {left:?}");
    // No dog fox born here stays past its first autumn.
    for a in w
        .wildlife
        .animals
        .iter()
        .filter(|a| a.species == Species::Fox && a.came == Came::Born)
    {
        if !a.female && a.born_day as u64 == litter {
            assert_ne!(
                a.fate,
                Fate::Alive,
                "{} still here after its first autumn",
                a.id
            );
        }
        if a.fate == Fate::Left {
            let doy = (day_of(a.fate_at) - 1) % 28;
            assert!(
                (17..=25).contains(&doy),
                "{} left on day {doy} of the year",
                a.id
            );
        }
    }
    assert!(
        left[Species::RoeDeer.ix()] >= 1,
        "yearling deer move on: {left:?}"
    );
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
}

#[test]
fn every_animal_is_accounted_for_and_no_number_is_used_twice() {
    let (mut w, _) = village(WILD_SEED);
    let start = w.tick;
    let mut last_len = w.wildlife.animals.len();
    for d in 0..44 {
        for h in [1, 6, 13, 20] {
            let t = at(day_of(start) + d, h, 0).max(start);
            w.run_until(t);
            let v = w.wild_violations();
            assert!(v.is_empty(), "day {d} {h}:00: {v:?}");
            for s in Species::ALL {
                let of = |f: &dyn Fn(&Animal) -> bool| {
                    w.wildlife
                        .animals
                        .iter()
                        .filter(|x| x.species == s && f(x))
                        .count() as i64
                };
                let came = of(&|x| x.since <= t);
                let gone = of(&|x| x.fate != Fate::Alive && x.fate_at <= t);
                assert_eq!(
                    came - gone,
                    w.wild_counts(t)[s.ix()] as i64,
                    "{} on day {d}",
                    s.plural()
                );
            }
            // The record only grows: nobody is taken off it.
            assert!(w.wildlife.animals.len() >= last_len);
            last_len = w.wildlife.animals.len();
        }
    }
    let wl = &w.wildlife;
    assert!(
        wl.born > 0 && wl.died > 0 && wl.left > 0,
        "a year and a half of lives"
    );
    for (i, a) in wl.animals.iter().enumerate() {
        assert_eq!(a.id.index(), i);
        if let Some(m) = a.mother {
            assert!(m < a.id, "{} younger than its mother {m}", a.id);
        }
    }
    // A death never frees a number: anything born after it is numbered past
    // everything that had lived before.
    let first_death = wl
        .animals
        .iter()
        .filter(|a| a.fate == Fate::Died)
        .min_by_key(|a| a.fate_at)
        .expect("a death");
    let before = wl
        .animals
        .iter()
        .filter(|a| a.since <= first_death.fate_at)
        .map(|a| a.id)
        .max()
        .expect("some");
    assert!(wl
        .animals
        .iter()
        .filter(|a| a.came == Came::Born && a.since > first_death.fate_at)
        .all(|a| a.id > before));
}

#[test]
fn hedgehogs_hibernate_out_of_sight_and_wake_in_spring() {
    let (mut w, _) = village(WILD_SEED);
    let winter = next_doy(day_of(w.tick) + 1, 23);
    w.run_until(at(winter, 23, 0));
    let t = w.tick;
    let hogs: Vec<AnimalId> = w
        .wildlife
        .animals
        .iter()
        .filter(|a| a.species == Species::Hedgehog && a.here_at(t))
        .map(|a| a.id)
        .collect();
    assert!(!hogs.is_empty(), "hedgehogs through the year");
    for h in &hogs {
        assert!(!w.animal_visible(*h, t), "{h} out in winter");
        assert!(
            matches!(
                w.animal_seen(*h, t),
                Seen::Home {
                    hibernating: true,
                    ..
                }
            ),
            "{h}"
        );
        assert!(
            w.animal_status(*h, t).contains("hibernat"),
            "{}",
            w.animal_status(*h, t)
        );
    }
    // Foxes are about all winter.
    let mut foxes_out = false;
    let mut x = t;
    while x < at(winter + 1, 6, 0) && !foxes_out {
        x += 10 * MIN;
        w.run_until(x);
        foxes_out = w.wild_visible(x).iter().any(|v| v.1 == Species::Fox);
    }
    assert!(foxes_out, "a fox out on a winter night");
    let spring = next_doy(winter, 5);
    let mut seen = false;
    let mut x = at(spring, 18, 0);
    while x < at(spring + 1, 6, 0) && !seen {
        w.run_until(x);
        seen = w.wild_visible(x).iter().any(|v| v.1 == Species::Hedgehog);
        x += 10 * MIN;
    }
    assert!(seen, "hedgehogs about again in spring");
}

#[test]
fn young_stay_in_until_old_enough_and_cannot_be_named_before() {
    let (mut w, _) = village(WILD_SEED);
    let born_day = next_doy(day_of(w.tick) + 1, 1);
    w.run_until(at(born_day, 12, 0) + 1);
    let t = w.tick;
    let cubs: Vec<Animal> = w
        .wildlife
        .animals
        .iter()
        .filter(|a| a.species == Species::Fox && a.came == Came::Born && a.here_at(t))
        .cloned()
        .collect();
    assert!(!cubs.is_empty(), "fox cubs born on day 1 of the year");
    for c in &cubs {
        let m = w.animal(c.mother.expect("a mother")).expect("she lived");
        assert!(m.female && m.home == c.home && m.species == Species::Fox);
        let e = name(&mut w, c.id, "Pip").unwrap_err();
        assert!(e.contains("nobody has seen it yet"), "{e}");
        assert!(w.animal_status(c.id, t).contains("too young to come out"));
    }
    // Every minute of the next two nights the cubs stay in.
    let mut x = t;
    while x < at(born_day + 2, 9, 0) {
        x += 5 * MIN;
        w.run_until(x);
        for c in &cubs {
            assert!(
                !w.animal_visible(c.id, x),
                "{} out at {} days old",
                c.id,
                day_of(x) - born_day
            );
        }
    }
    // From the third evening they come out to play by the earth (late
    // April), never far from it until they range with the family.
    let mut out = None;
    while x < at(born_day + 6, 9, 0) {
        x += 5 * MIN;
        w.run_until(x);
        for c in &cubs {
            if let Some(p) = w.animal_pos(c.id, x).filter(|_| w.animal_visible(c.id, x)) {
                let earth = w.wildlife.homes[c.home as usize].pos;
                let d = p.dist_mm(earth);
                assert!(
                    d <= 41_000,
                    "{} {} m from its earth at {} days old",
                    c.id,
                    d / 1000,
                    day_of(x) - born_day
                );
                if out.is_none() {
                    out = Some(x);
                    // Seen at last, it can be named.
                    let said = name(&mut w, c.id, "Pip").expect("named once out");
                    assert!(said.starts_with("Pip: a fox"), "{said}");
                }
            }
        }
    }
    let when = out.expect("cubs out by the earth");
    assert!(
        when < at(born_day + 4, 9, 0),
        "first out on day {}",
        day_of(when) - born_day
    );
}

#[test]
fn the_checker_catches_a_jump_a_lost_count_and_a_den_indoors() {
    let (mut w, _) = village(WILD_SEED);
    w.run_until(at(day_of(w.tick) + 1, 23, 0));
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
    let now = w.tick;
    let i = w
        .wildlife
        .animals
        .iter()
        .position(|a| a.here_at(now) && a.round.len() >= 3)
        .expect("an animal with a round");
    let mut bad = w.clone();
    let last = bad.wildlife.animals[i].round.len() - 1;
    bad.wildlife.animals[i].round[last].pos.x += 50_000_000;
    assert!(
        bad.wild_violations().iter().any(|v| v.contains("jumps")),
        "{:?}",
        bad.wild_violations()
    );
    let mut bad = w.clone();
    bad.wildlife.died += 1;
    assert!(bad
        .wild_violations()
        .iter()
        .any(|v| v.contains("dead on record")));
    let mut bad = w.clone();
    bad.wildlife.animals.pop();
    assert!(bad
        .wild_violations()
        .iter()
        .any(|v| v.contains("on record")));
    let mut bad = w.clone();
    let other = Species::ALL
        .into_iter()
        .find(|s| *s != bad.wildlife.animals[i].species)
        .unwrap();
    let home = bad.wildlife.animals[i].home as usize;
    bad.wildlife.homes[home].species = other;
    assert!(bad.wild_violations().iter().any(|v| v.contains("home")));
    let mut bad = w.clone();
    let fp = bad.graph.footprints[0].clone();
    let inside = PosMm::new((fp.min.x + fp.max.x) / 2, (fp.min.y + fp.max.y) / 2, 0);
    let r = &mut bad.wildlife.animals[i].round;
    for s in r.iter_mut() {
        s.pos = inside;
    }
    assert!(
        bad.wild_violations()
            .iter()
            .any(|v| v.contains("inside a building")),
        "{:?}",
        bad.wild_violations()
    );
}

#[test]
fn old_saves_load_with_no_animals_and_can_turn_them_on() {
    let old = World::load_string(include_str!("fixtures/v9_s40_gateway.ecsave"))
        .expect("the old save loads");
    assert!(
        !old.wildlife.on && old.wildlife.animals.is_empty() && old.wild_journal.entries.is_empty()
    );
    assert!(!old.save_string().contains("\nwildlife "));
    let mut w = old.clone();
    assert_eq!(
        w.submit(Command::SetWildlife { on: false }).expect("off"),
        "Wildlife is already off"
    );
    let said = w.submit(Command::SetWildlife { on: true }).expect("on");
    assert!(said.starts_with("Wildlife on:"), "{said}");
    assert!(!w.wildlife.animals.is_empty());
    let e = w.submit(Command::SetWildlife { on: false }).unwrap_err();
    assert!(e.contains("cannot be taken off the map"), "{e}");
    let t = w.tick + 3 * DAY;
    w.run_until(t);
    assert!(w.wild_violations().is_empty(), "{:?}", w.wild_violations());
    let text = w.save_string();
    let c = World::load_string(&text).expect("loads again");
    assert_eq!(c.state_hash(), w.state_hash());
    // A world never given animals saves no wildlife at all.
    let plain = ec_sim::t19::hamlet(WILD_SEED).w.save_string();
    assert!(!plain.contains("\nwildlife ") && !plain.contains("\nwildjournal "));
}
