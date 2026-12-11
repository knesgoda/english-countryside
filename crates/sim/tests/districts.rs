//! T-28: districts. People are handed from district to district on the
//! second they cross, the simulation never reads the districts, and saves
//! carry each district's checkpoint.

use ec_sim::paired;
use ec_sim::partition::{self, How};
use ec_sim::world::Command;
use ec_sim::*;
use ec_sim_core::ids::ResidentId;
use ec_sim_core::time::at;
use ec_sim_core::{Enc, StateHasher, Tick};

const BOOKKEEPING: [&str; 2] = ["districts", "journal"];

/// The village from the paired worlds, at midnight before its ordinary day.
fn village() -> (World, u64) {
    let p = paired::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    (w, p.day)
}

/// A save's chunks, in order.
fn chunks(s: &str) -> Vec<(String, String)> {
    let mut lines = s.split_inclusive('\n');
    let head = lines.next().unwrap();
    let n: usize = head
        .split_ascii_whitespace()
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    let mut offset = head.len();
    let mut manifest = vec![];
    for _ in 0..n {
        let line = lines.next().unwrap();
        offset += line.len();
        let parts: Vec<&str> = line.split_ascii_whitespace().collect();
        manifest.push((parts[0].to_string(), parts[1].parse::<usize>().unwrap()));
    }
    manifest
        .into_iter()
        .map(|(name, len)| {
            let body = s[offset..offset + len].to_string();
            offset += len;
            (name, body)
        })
        .collect()
}

/// A save from chunks, with a manifest that matches them.
fn join(cs: &[(String, String)]) -> String {
    let mut out = format!("ECSAVE 2 {}\n", cs.len());
    for (name, body) in cs {
        out.push_str(&format!(
            "{name} {} {:016x}\n",
            body.len(),
            StateHasher::of(body.as_bytes())
        ));
    }
    for (_, body) in cs {
        out.push_str(body);
    }
    out
}

#[test]
fn districts_are_50_m_to_5_km_across_or_none() {
    let (mut w, _) = village();
    for bad in [1, 49, 5001, 100_000] {
        let err = w.submit(Command::SetDistricts { metres: bad }).unwrap_err();
        assert!(err.contains("50 to 5000"), "{err}");
    }
    assert_eq!(w.partitions.cell_mm, 0);
    let msg = w.submit(Command::SetDistricts { metres: 250 }).unwrap();
    assert!(msg.contains("250 m across"), "{msg}");
    assert_eq!(w.partitions.cell_mm, 250_000);
    // Everyone has a district (or the region), nobody is left unplaced.
    assert!(w.partitions.owner.iter().all(|&o| o != partition::UNSET));
    w.submit(Command::SetDistricts { metres: 0 }).unwrap();
    assert_eq!(w.partitions.cell_mm, 0);
    assert!(!w.save_string().contains("\ndistricts "));
}

#[test]
fn the_simulation_never_reads_the_districts() {
    let (w, day) = village();
    let end = at(day + 1, 0, 0);
    let mut plain = w.clone();
    plain.run_until(end);
    let mut split = w;
    split.submit(Command::SetDistricts { metres: 100 }).unwrap();
    split.run_until(end);
    assert!(
        split.partitions.handoffs > 0,
        "nobody crossed a 100 m district"
    );
    assert_eq!(
        plain.hash_without(&BOOKKEEPING),
        split.hash_without(&BOOKKEEPING)
    );
}

#[test]
fn everyone_belongs_to_the_district_they_are_in_every_second() {
    let (mut w, day) = village();
    w.submit(Command::SetDistricts { metres: 250 }).unwrap();
    w.run_until(at(day, 7, 30));
    let before = w.partitions.handoffs;
    for t in at(day, 7, 30) + 1..=at(day, 9, 0) {
        w.run_until(t);
        for i in 0..w.residents.len() {
            let r = ResidentId(i as u32);
            assert_eq!(
                w.partitions.owner[i],
                w.district_of(r, t),
                "{} at tick {t}",
                w.resident(r).name
            );
        }
    }
    assert!(
        w.partitions.handoffs > before,
        "nobody crossed in the morning"
    );
}

/// The tick of the first walker to cross after 08:00, watched second by
/// second, and the save made on it.
fn save_on_a_crossing(w: &mut World, day: u64) -> (Tick, String) {
    let mut seen = w.partitions.handoffs;
    let mut t = w.tick;
    loop {
        t += 1;
        w.run_until(t);
        if w.partitions.handoffs > seen {
            seen = w.partitions.handoffs;
            let h = w.partitions.log.last().unwrap();
            if h.how == How::Walk && h.tick >= at(day, 8, 0) {
                return (t, w.save_string());
            }
        }
        assert!(
            t < at(day + 1, 0, 0),
            "nobody walked across a district edge"
        );
    }
}

#[test]
fn a_save_made_on_a_crossing_runs_on_the_same_however_the_run_is_split() {
    let (mut w, day) = village();
    let end = at(day + 1, 0, 0);
    w.submit(Command::SetDistricts { metres: 250 }).unwrap();
    let (_, s) = save_on_a_crossing(&mut w, day);
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.save_string(), s);
    w.run_until(end);
    // In one go: the next event may be minutes away, and people who are
    // walking still cross on their second.
    let mut one = back.clone();
    one.run_until(end);
    assert_eq!(one.partitions.log, w.partitions.log);
    assert_eq!(one.state_hash(), w.state_hash());
    // A second at a time.
    let mut each = back;
    for t in each.tick + 1..=end {
        each.run_until(t);
    }
    assert_eq!(each.state_hash(), w.state_hash());
}

#[test]
fn a_district_whose_people_differ_from_its_checkpoint_is_named_on_load() {
    let (mut w, day) = village();
    w.submit(Command::SetDistricts { metres: 250 }).unwrap();
    w.run_until(at(day, 12, 0));
    let s = w.save_string();
    // Change one person's name in the folk chunk and fix up the manifest,
    // so only the districts' own checkpoints can catch it.
    let r = w
        .residents
        .iter()
        .find(|r| {
            let o = w.partitions.owner[r.id.index()];
            o != partition::REGION && o != partition::GONE
        })
        .map(|r| r.id)
        .unwrap();
    let mut e = Enc::new();
    e.put(w.resident(r));
    let rec = e.finish();
    let first = w.resident(r).name.split(' ').next().unwrap().to_string();
    let at_name = rec.find(&first).unwrap();
    let mut bad_rec = rec.clone();
    let swap = if first.starts_with('Q') { "Z" } else { "Q" };
    bad_rec.replace_range(at_name..at_name + 1, swap);
    let mut cs = chunks(&s);
    let folk = cs.iter_mut().find(|(n, _)| n == "folk").unwrap();
    assert_eq!(
        folk.1.matches(&rec).count(),
        1,
        "the record is in the folk chunk once"
    );
    folk.1 = folk.1.replacen(&rec, &bad_rec, 1);
    let err = World::load_string(&join(&cs)).unwrap_err().to_string();
    let named = partition::district_name(w.partitions.owner[r.index()]);
    assert!(err.contains(&named) && err.contains("checkpoint"), "{err}");
    // The untouched save still loads.
    assert_eq!(
        World::load_string(&join(&chunks(&s)))
            .unwrap()
            .save_string(),
        s
    );
}

#[test]
fn a_handoff_delivered_twice_is_applied_once() {
    let (mut w, day) = village();
    w.submit(Command::SetDistricts { metres: 250 }).unwrap();
    w.run_until(at(day, 12, 0));
    let h = w.partitions.log.last().unwrap().clone();
    let before = w.save_string();
    assert!(!w.redeliver(&h));
    assert_eq!(w.save_string(), before);
    // A handoff the person has not had yet is applied.
    let mut next = h.clone();
    next.seq += 1;
    next.to = next.from;
    assert!(w.redeliver(&next));
    assert_eq!(w.partitions.owner[h.who.index()], h.from);
    assert!(!w.redeliver(&next));
}
