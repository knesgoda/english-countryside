//! T-34 G2: wild animals named and found again (Section 47; SYS-12, 17,
//! 18, 21, 22, 24; GP-096).
//!
//! The fixture is T-19's managed hamlet (Brookside, 50 homes, with its
//! farm's two fields) grown from its own seed, with wildlife turned on at
//! noon on its first day. Two worlds run side by side, second for second:
//! the **story**, where the player names, renames, follows, stops
//! following and forgets animals and asks for notes, and its **twin**,
//! given every other command (the same building put up over a hedgehog's
//! nest) but no journal command at all. The twin is the proof that the
//! journal changes nothing the animals do: the two must agree on every
//! chunk but the command journal and the wildlife journal.
//!
//! What it does, in the order T-34 asks:
//! - names two foxes, a hedgehog, a badger and (the extra kind) a roe deer
//!   as each is first seen out at night; gives a fox and the hedgehog the
//!   same name, then renames the fox, keeping its number;
//! - follows them through a whole night, every minute: where they go
//!   (gardens, fields, cover, open ground), across the 250 m districts
//!   that stand for the map's storage chunks, at the three levels of
//!   detail (the exact position, the status and record, the district
//!   counts), never through a building or faster than they can go;
//! - saves while followed animals are out of sight, loads, runs both on to
//!   the next night and finds the same animals in the same places;
//! - stops following and follows again, forgets one and names it again
//!   later, finds no name carried across;
//! - puts a cottage up over a hedgehog's nest while it is out;
//! - names a young animal once it is out (not before), follows young ones,
//!   runs into winter (hibernation) and on into the next year until a
//!   followed animal has died or left, and checks the young born after
//!   have new numbers;
//! - counts what the record costs.

use crate::acceptance::Check;
use crate::wildlife::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_hm, fmt_tick, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::collections::{BTreeMap, BTreeSet};

pub const WILD_NAME: &str = "t34-wildlife";
pub const WILD_VERSION: u32 = 1;
pub const WILD_SEED: u64 = 0xEC34_0001;
/// The districts standing for the map's storage chunks, metres.
pub const CHUNK_M: i64 = 250;
/// Days the story runs (a villager year and a half).
pub const STORY_DAYS: u64 = 44;

const MIN: Tick = TICKS_PER_MINUTE;
const DAY: Tick = TICKS_PER_DAY;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// The hamlet with wildlife on, at noon of its first day.
pub fn village(seed: u64) -> (World, String) {
    let h = crate::t19::hamlet(seed);
    let mut w = h.w;
    w.run_until(at(h.day, 12, 0).max(w.tick));
    let said = w
        .submit(Command::SetWildlife { on: true })
        .unwrap_or_else(|e| format!("REFUSED {e}"));
    (w, said)
}

fn both(a: &mut World, b: &mut World, t: Tick) {
    a.run_until(t);
    b.run_until(t);
}

fn is_journal(c: &Command) -> bool {
    matches!(
        c,
        Command::NameAnimal { .. }
            | Command::TrackAnimal { .. }
            | Command::ForgetAnimal { .. }
            | Command::SetWildNotes { .. }
    )
}

/// Gives a command to the story (and, if it is not a journal command, to
/// the twin too).
fn give(a: &mut World, b: &mut World, c: Command) -> Result<String, String> {
    if !is_journal(&c) {
        let rb = b.submit(c.clone());
        let ra = a.submit(c);
        assert_eq!(
            ra.is_ok(),
            rb.is_ok(),
            "story and twin disagree on a command"
        );
        ra
    } else {
        a.submit(c)
    }
}

fn twin_same(a: &World, b: &World) -> bool {
    a.hash_without(&["journal", "wildjournal"]) == b.hash_without(&["journal", "wildjournal"])
}

fn pos_label(p: PosMm) -> String {
    format!(
        "({:.0} m, {:.0} m)",
        p.x as f64 / 1000.0,
        p.y as f64 / 1000.0
    )
}

#[derive(Clone, Debug, Default)]
pub struct Night {
    pub samples: u32,
    pub followed: Vec<AnimalId>,
    /// Per animal: habitats it was seen in, districts, crossings, minutes
    /// out / beyond / at home, fastest move (mm/s) and its kind's pace.
    pub habitats: BTreeMap<AnimalId, BTreeSet<String>>,
    pub districts: BTreeMap<AnimalId, BTreeSet<u32>>,
    pub crossings: BTreeMap<AnimalId, u32>,
    pub minutes: BTreeMap<AnimalId, (u32, u32, u32)>,
    pub fastest: BTreeMap<AnimalId, (i64, i64)>,
    pub km: BTreeMap<AnimalId, f64>,
    pub in_buildings: Vec<String>,
    pub jumps: Vec<String>,
    /// Where the three levels of detail disagreed.
    pub tier_faults: Vec<String>,
    /// Statuses that gave a place for an animal that could not be seen.
    pub made_up: Vec<String>,
    /// Last seen per the journal vs the last minute it was seen out.
    pub last_seen: Vec<(AnimalId, Tick, Tick)>,
    pub violations: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct WildReport {
    pub settled: String,
    pub room: [i64; 4],
    pub counts0: [u32; 4],
    pub dens_ok: bool,
    /// (role, animal, name, time named, what was said).
    pub named: Vec<(String, AnimalId, String, Tick, String)>,
    pub rename: (String, Option<AnimalId>, Option<AnimalId>, String, String),
    pub refusals: Vec<(String, bool, String)>,
    pub night: Night,
    /// Save: when, who was out of sight, the hashes, and the next night.
    pub save_at: Tick,
    pub offscreen: Vec<(AnimalId, String)>,
    pub save_same: bool,
    pub next_night_same: bool,
    pub next_night: Vec<(AnimalId, String)>,
    pub untrack: Vec<String>,
    pub forget: Vec<String>,
    pub renamed_later: Option<(AnimalId, String, Tick)>,
    pub old_name_gone: bool,
    pub build: Vec<String>,
    pub build_ok: bool,
    pub young_refused: Option<(AnimalId, String)>,
    pub young_named: Option<(AnimalId, String, Tick, String)>,
    pub young_followed: Vec<AnimalId>,
    pub hibernating: Option<(AnimalId, String)>,
    pub gone: Vec<(AnimalId, String)>,
    pub archived_lines: Vec<String>,
    pub fresh_after: Option<(AnimalId, AnimalId, AnimalId)>,
    pub ids_dense: bool,
    pub reconciled: Vec<String>,
    pub notes: Vec<String>,
    pub notes_journal_only: bool,
    pub twin_checks: Vec<(String, bool)>,
    pub end_counts: [u32; 4],
    pub totals: (u32, u32, u32, u32, u32),
    pub log_tail: Vec<String>,
    pub violations: Vec<String>,
    pub bytes: (usize, usize, usize, usize),
    pub ms_per_day: (f64, f64),
    pub old_save_ok: bool,
    pub plain_no_chunk: bool,
    pub checks: Vec<Check>,
}

impl WildReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn visible_of(w: &World, s: Species, adult: bool, not: &[AnimalId]) -> Option<AnimalId> {
    let day = day_of(w.tick);
    w.wild_visible(w.tick)
        .into_iter()
        .filter(|(id, sp, _)| *sp == s && !not.contains(id))
        .filter(|(id, _, _)| !adult || w.animal(*id).is_some_and(|a| a.adult(day)))
        .map(|(id, _, _)| id)
        .next()
}

/// Watches the followed animals through one night, minute by minute.
fn follow_night(a: &mut World, b: &mut World, day: u64) -> Night {
    let mut n = Night::default();
    let followed: Vec<AnimalId> = a
        .wild_journal
        .entries
        .iter()
        .filter(|e| e.tracked)
        .map(|e| e.animal)
        .collect();
    n.followed = followed.clone();
    let cell = CHUNK_M * 1000;
    let mut prev: BTreeMap<AnimalId, (Tick, PosMm, u32)> = BTreeMap::new();
    let mut last_vis: BTreeMap<AnimalId, Tick> = BTreeMap::new();
    let (from, to) = (at(day, 18, 0), at(day + 1, 8, 0));
    let mut t = from;
    while t <= to {
        both(a, b, t);
        n.samples += 1;
        // Macro: every animal on the map counted in exactly one district.
        let by = a.wild_by_district(t, cell);
        let total: u32 = by.values().sum();
        let here: u32 = a.wild_counts(t).iter().sum();
        if total != here {
            n.tier_faults.push(format!(
                "{}: {total} in districts, {here} on the map",
                fmt_hm(t)
            ));
        }
        for id in &followed {
            let an = a.animal(*id).expect("animal").clone();
            let seen = a.animal_seen(*id, t);
            let status = a.animal_status(*id, t);
            let micro = a.animal_pos(*id, t);
            match (&seen, micro) {
                (Seen::Out { pos, hab }, Some(p)) => {
                    if *pos != p {
                        n.tier_faults
                            .push(format!("{id} at {}: status and position differ", fmt_hm(t)));
                    }
                    if !status.starts_with("out ") {
                        n.tier_faults
                            .push(format!("{id} out but its status says {status}"));
                    }
                    n.habitats
                        .entry(*id)
                        .or_default()
                        .insert(hab.label().to_string());
                    n.minutes.entry(*id).or_default().0 += 1;
                    last_vis.insert(*id, t);
                }
                (Seen::Beyond { .. }, Some(_)) => {
                    n.minutes.entry(*id).or_default().1 += 1;
                    if status.contains(" m, ") && !status.contains("last seen") {
                        n.made_up.push(format!("{id}: {status}"));
                    }
                }
                (Seen::Home { .. }, Some(_)) => {
                    n.minutes.entry(*id).or_default().2 += 1;
                    if status.starts_with("out") {
                        n.made_up.push(format!("{id}: {status}"));
                    }
                }
                (Seen::Died { .. } | Seen::Left { .. }, None) => {}
                (s, m) => n
                    .tier_faults
                    .push(format!("{id} at {}: {s:?} with position {m:?}", fmt_hm(t))),
            }
            if let Some(p) = micro {
                let d = crate::partition::district_at(p, cell);
                if by.get(&(d, an.species)).copied().unwrap_or(0) == 0 {
                    n.tier_faults
                        .push(format!("{id} not counted in its district at {}", fmt_hm(t)));
                }
                n.districts.entry(*id).or_default().insert(d);
                if crate::wildlife::in_building(&a.graph.footprints, p) {
                    n.in_buildings.push(format!("{id} at {}", fmt_hm(t)));
                }
                if let Some((t0, p0, d0)) = prev.get(id) {
                    let mm = p.dist_mm(*p0);
                    let v = mm / (t - t0) as i64;
                    let pace = an.species.ways().speed;
                    let e = n.fastest.entry(*id).or_insert((0, pace));
                    e.0 = e.0.max(v);
                    *n.km.entry(*id).or_default() += mm as f64 / 1e6;
                    if mm > pace * 11 / 10 * (t - t0) as i64 + 1_000 {
                        n.jumps.push(format!(
                            "{id} moved {} m in {} s at {}",
                            mm / 1000,
                            t - t0,
                            fmt_hm(t)
                        ));
                    }
                    if *d0 != d {
                        *n.crossings.entry(*id).or_default() += 1;
                    }
                }
                prev.insert(*id, (t, p, d));
            }
        }
        n.violations.extend(a.wild_violations());
        t += MIN;
    }
    // The journal's last sightings, after the noon catch-up.
    both(a, b, at(day + 1, 12, 0) + 1);
    for id in &followed {
        if let (Some(e), Some(v)) = (a.journal_entry(*id), last_vis.get(id)) {
            n.last_seen.push((*id, e.last_seen, *v));
        }
    }
    n
}

pub fn run() -> WildReport {
    let mut r = WildReport::default();
    let (mut a, said) = village(WILD_SEED);
    let mut b = a.clone();
    // The twin is the same world before any journal command.
    r.settled = said;
    let g = a.wild_ground();
    r.room = room(&g);
    r.counts0 = a.wild_counts(a.tick);
    r.dens_ok = a.wildlife.homes.iter().all(|d| {
        g.cell_at(d.pos).is_some_and(|c| home_ok(d.species, c))
            && !in_building(&a.graph.footprints, d.pos)
    });
    let day0 = day_of(a.tick);
    let mut journal_ever: BTreeSet<AnimalId> = BTreeSet::new();

    // -------------------------------------------------- naming, first nights
    let roles: [(&str, Species, &str); 5] = [
        ("first fox", Species::Fox, "Bramble"),
        ("hedgehog", Species::Hedgehog, "Bramble"),
        ("second fox", Species::Fox, "Rusty"),
        ("badger", Species::Badger, "Old Grey"),
        ("roe deer", Species::RoeDeer, "Willow"),
    ];
    let mut t = at(day0, 17, 0);
    let mut night_day = day0;
    while r.named.len() < roles.len() && night_day < day0 + 4 {
        both(&mut a, &mut b, t);
        for (role, s, name) in roles {
            if r.named.iter().any(|x| x.0 == role) {
                continue;
            }
            let taken: Vec<AnimalId> = r.named.iter().map(|x| x.1).collect();
            if let Some(id) = visible_of(&a, s, true, &taken) {
                let res = give(
                    &mut a,
                    &mut b,
                    Command::NameAnimal {
                        animal: id,
                        name: name.into(),
                    },
                );
                let msg = res.unwrap_or_else(|e| format!("REFUSED {e}"));
                journal_ever.insert(id);
                r.named.push((role.into(), id, name.into(), a.tick, msg));
            }
        }
        t += 5 * MIN;
        if t > at(night_day + 1, 7, 0) {
            night_day += 1;
            t = at(night_day, 17, 0);
        }
    }
    // Notes asked for.
    let _ = give(&mut a, &mut b, Command::SetWildNotes { on: true });
    // The fox renamed: the hedgehog keeps the name.
    let fox1 = r.named.iter().find(|x| x.0 == "first fox").map(|x| x.1);
    let hog = r.named.iter().find(|x| x.0 == "hedgehog").map(|x| x.1);
    if let (Some(f), Some(h)) = (fox1, hog) {
        let said = give(
            &mut a,
            &mut b,
            Command::NameAnimal {
                animal: f,
                name: "Ember".into(),
            },
        )
        .unwrap_or_else(|e| format!("REFUSED {e}"));
        let fid = a
            .wild_journal
            .entries
            .iter()
            .find(|e| e.name == "Ember")
            .map(|e| e.animal);
        let hname = a.journal_entry(h).map_or(String::new(), |e| e.name.clone());
        r.rename = (
            said,
            Some(f),
            fid,
            hname,
            a.journal_entry(f).map_or(String::new(), |e| {
                e.renames
                    .iter()
                    .map(|x| format!("{} -> {}", x.from, x.to))
                    .collect::<Vec<_>>()
                    .join(", ")
            }),
        );
    }

    // --------------------------------------------------------------- refusals
    {
        let day = day_of(a.tick);
        let noon = at(day, 13, 0).max(a.tick);
        both(&mut a, &mut b, noon);
        let mut try_ = |what: &str, c: Command, want: &str, a: &mut World, b: &mut World| {
            let res = give(a, b, c);
            let (ok, msg) = match res {
                Ok(m) => (false, format!("ACCEPTED {m}")),
                Err(e) => (e.contains(want), e),
            };
            r.refusals.push((what.into(), ok, msg));
        };
        try_(
            "an animal that never lived here",
            Command::NameAnimal {
                animal: AnimalId(99_999),
                name: "Ghost".into(),
            },
            "no animal numbered",
            &mut a,
            &mut b,
        );
        let any = a
            .wildlife
            .animals
            .iter()
            .find(|x| x.here_at(a.tick) && a.journal_entry(x.id).is_none())
            .map(|x| x.id)
            .unwrap_or(AnimalId(0));
        try_(
            "an empty name",
            Command::NameAnimal {
                animal: any,
                name: "   ".into(),
            },
            "cannot be empty",
            &mut a,
            &mut b,
        );
        try_(
            "a name of 41 letters",
            Command::NameAnimal {
                animal: any,
                name: "x".repeat(41),
            },
            "at most 40",
            &mut a,
            &mut b,
        );
        let indoors = a
            .wildlife
            .animals
            .iter()
            .find(|x| {
                x.here_at(a.tick)
                    && a.journal_entry(x.id).is_none()
                    && matches!(
                        a.animal_seen(x.id, a.tick),
                        Seen::Home {
                            hibernating: false,
                            unborn_out: false,
                            ..
                        }
                    )
            })
            .map(|x| x.id)
            .unwrap_or(AnimalId(0));
        try_(
            "an animal asleep in its home at 1 pm",
            Command::NameAnimal {
                animal: indoors,
                name: "Shy".into(),
            },
            "out of sight",
            &mut a,
            &mut b,
        );
        try_(
            "stop following one not in the journal",
            Command::TrackAnimal {
                animal: indoors,
                on: false,
            },
            "not in the journal",
            &mut a,
            &mut b,
        );
        try_(
            "forget one not in the journal",
            Command::ForgetAnimal { animal: indoors },
            "not in the journal",
            &mut a,
            &mut b,
        );
        try_(
            "take the animals off the map",
            Command::SetWildlife { on: false },
            "cannot be taken off the map",
            &mut a,
            &mut b,
        );
    }

    // ------------------------------------------------- a night followed
    let follow_day = day_of(a.tick);
    r.night = follow_night(&mut a, &mut b, follow_day);
    r.twin_checks.push((
        format!("after the followed night ({})", fmt_tick(a.tick)),
        twin_same(&a, &b),
    ));

    // ------------------------------------------- save with animals unseen
    let sday = day_of(a.tick);
    let mut st = at(sday, 21, 0);
    let followed: Vec<AnimalId> = r.named.iter().map(|x| x.1).collect();
    loop {
        both(&mut a, &mut b, st);
        let unseen: Vec<AnimalId> = followed
            .iter()
            .copied()
            .filter(|id| !a.animal_visible(*id, st))
            .collect();
        if (!unseen.is_empty() && unseen.len() < followed.len()) || st > at(sday + 1, 6, 0) {
            r.offscreen = unseen
                .iter()
                .map(|id| (*id, a.animal_status(*id, st)))
                .collect();
            break;
        }
        st += 7 * MIN;
    }
    r.save_at = a.tick;
    let text = a.save_string();
    let mut c = World::load_string(&text).expect("the save loads");
    r.save_same = c.state_hash() == a.state_hash() && c.save_string() == text;
    let next = at(sday + 1, 23, 0);
    both(&mut a, &mut b, next);
    c.run_until(next);
    r.next_night_same = c.state_hash() == a.state_hash();
    for id in &followed {
        let (sa, sc) = (a.animal_status(*id, next), c.animal_status(*id, next));
        r.next_night_same &= sa == sc && a.animal_pos(*id, next) == c.animal_pos(*id, next);
        r.next_night.push((*id, sa));
    }
    r.twin_checks.push((
        format!("after save and load ({})", fmt_tick(a.tick)),
        twin_same(&a, &b),
    ));

    // ---------------------------------- stop following, forget, name again
    let badger = r.named.iter().find(|x| x.0 == "badger").map(|x| x.1);
    if let Some(bd) = badger {
        let before = a.animal(bd).cloned();
        let off = give(
            &mut a,
            &mut b,
            Command::TrackAnimal {
                animal: bd,
                on: false,
            },
        )
        .unwrap_or_else(|e| format!("REFUSED {e}"));
        let kept = a.journal_entry(bd).map(|e| (e.tracked, e.name.clone()));
        let on = give(
            &mut a,
            &mut b,
            Command::TrackAnimal {
                animal: bd,
                on: true,
            },
        )
        .unwrap_or_else(|e| format!("REFUSED {e}"));
        let after = a.journal_entry(bd).map(|e| (e.tracked, e.name.clone()));
        r.untrack = vec![
            off,
            format!("in the journal while not followed: {kept:?}"),
            on,
            format!(
                "after: {after:?}; the badger itself unchanged: {}",
                before.as_ref() == a.animal(bd)
            ),
        ];
    }
    if let Some(h) = hog {
        let before = a.animal(h).cloned();
        let said = give(&mut a, &mut b, Command::ForgetAnimal { animal: h })
            .unwrap_or_else(|e| format!("REFUSED {e}"));
        r.forget = vec![
            said,
            format!("in the journal: {}", a.journal_entry(h).is_some()),
            format!(
                "the hedgehog itself unchanged and alive: {}",
                before.as_ref() == a.animal(h) && a.animal(h).is_some_and(|x| x.here_at(a.tick))
            ),
            format!(
                "journal search for Bramble: {:?}",
                a.journal_find("Bramble")
            ),
        ];
    }

    // -------------------------------- a cottage over a hedgehog's nest
    let bday = day_of(a.tick) + 1;
    both(&mut a, &mut b, at(bday, 1, 0));
    let mut placed = None;
    'find: for an in a.wildlife.animals.clone() {
        if an.species != Species::Hedgehog || !a.animal_visible(an.id, a.tick) {
            continue;
        }
        let nest = a.wildlife.homes[an.home as usize].pos;
        for rot in 0..4u32 {
            for dx in (-10..=10).step_by(2) {
                for dy in (-10..=10).step_by(2) {
                    let front = PosMm::new(nest.x + dx * 1000, nest.y + dy * 1000, 0);
                    let p = a.preview_building("ec.cottage", front, rot);
                    if p.ok
                        && p.min.x < nest.x
                        && nest.x < p.max.x
                        && p.min.y < nest.y
                        && nest.y < p.max.y
                    {
                        placed = Some((an.id, an.home, nest, front, rot));
                        break 'find;
                    }
                }
            }
        }
    }
    if let Some((id, den, nest, front, rot)) = placed {
        let before = a.animal_pos(id, a.tick);
        let said = give(
            &mut a,
            &mut b,
            Command::PlaceBuilding {
                def: "ec.cottage".into(),
                front,
                rot,
            },
        )
        .unwrap_or_else(|e| format!("REFUSED {e}"));
        let now = a.tick;
        let newpos = a.wildlife.homes[den as usize].pos;
        let after = a.animal_pos(id, now);
        let crossing: Vec<String> = a
            .wildlife
            .animals
            .iter()
            .filter(|x| x.here_at(now))
            .filter(|x| {
                x.round.windows(2).any(|s| {
                    s[1].arrive > now
                        && !clear_of(
                            &a.graph.footprints,
                            if s[0].leave >= now {
                                s[0].pos
                            } else {
                                pos_on(&x.round, now).map_or(s[0].pos, |q| q.0)
                            },
                            s[1].pos,
                        )
                })
            })
            .map(|x| x.id.to_string())
            .collect();
        let mut ends = String::new();
        both(&mut a, &mut b, at(bday, 11, 0));
        let home_at_end = a.animal_pos(id, a.tick);
        if let Some(p) = home_at_end {
            ends = pos_label(p);
        }
        r.build_ok = said.starts_with("REFUSED").not()
            && a.wildlife.homes[den as usize].moved >= 1
            && !in_building(&a.graph.footprints, newpos)
            && before == after
            && crossing.is_empty()
            && home_at_end == Some(newpos)
            && a.wild_violations().is_empty();
        r.build = vec![
            format!(
                "hedgehog {id} out at 01:00; its nest at {} built over by a cottage: {said}",
                pos_label(nest)
            ),
            format!(
                "its new nest {}; where it was at the moment of building {:?} = after {:?}",
                pos_label(newpos),
                before.map(pos_label),
                after.map(pos_label)
            ),
            format!(
                "rounds still crossing a building: {}",
                if crossing.is_empty() {
                    "none".into()
                } else {
                    crossing.join(", ")
                }
            ),
            format!("at 11:00 it is at {ends} (its new nest)"),
        ];
    } else {
        r.build = vec!["no hedgehog out with a nest a cottage could stand on".into()];
    }
    r.twin_checks.push((
        format!("after the cottage ({})", fmt_tick(a.tick)),
        twin_same(&a, &b),
    ));

    // ------------------------------------------- young, winter, next year
    let end = at(day0 + STORY_DAYS, 12, 0) + 2 * 3600;
    let mut tt = a.tick;
    let mut seen_ids = a.wildlife.animals.len();
    let mut rename_done = false;
    while tt < end {
        tt += 10 * MIN;
        both(&mut a, &mut b, tt);
        let now = tt;
        // Young just born: refused while still in the home.
        if r.young_refused.is_none() && a.wildlife.animals.len() > seen_ids {
            if let Some(y) = a.wildlife.animals[seen_ids..]
                .iter()
                .find(|x| x.came == Came::Born && x.here_at(now))
            {
                let id = y.id;
                let res = give(
                    &mut a,
                    &mut b,
                    Command::NameAnimal {
                        animal: id,
                        name: "Pip".into(),
                    },
                );
                if let Err(e) = res {
                    r.young_refused = Some((id, e));
                }
            }
        }
        seen_ids = a.wildlife.animals.len();
        // Young out: named and followed.
        let young_out: Vec<AnimalId> = a
            .wild_visible(now)
            .into_iter()
            .filter(|(id, _, _)| {
                a.animal(*id)
                    .is_some_and(|x| x.came == Came::Born && x.young(day_of(now)))
            })
            .map(|(id, _, _)| id)
            .collect();
        for id in young_out {
            if r.young_named.is_none() {
                if let Ok(m) = give(
                    &mut a,
                    &mut b,
                    Command::NameAnimal {
                        animal: id,
                        name: "Pip".into(),
                    },
                ) {
                    journal_ever.insert(id);
                    r.young_named = Some((
                        id,
                        a.animal(id).map_or("", |x| x.species.name()).to_string(),
                        now,
                        m,
                    ));
                }
            } else if r.young_followed.len() < 8
                && a.journal_entry(id).is_none()
                && give(
                    &mut a,
                    &mut b,
                    Command::TrackAnimal {
                        animal: id,
                        on: true,
                    },
                )
                .is_ok()
            {
                journal_ever.insert(id);
                r.young_followed.push(id);
            }
        }
        // The forgotten hedgehog named again when next seen.
        if !rename_done {
            if let Some(h) = hog {
                if a.animal_visible(h, now) {
                    if let Ok(m) = give(
                        &mut a,
                        &mut b,
                        Command::NameAnimal {
                            animal: h,
                            name: "Prickles".into(),
                        },
                    ) {
                        journal_ever.insert(h);
                        r.renamed_later = Some((h, m, now));
                        let e = a.journal_entry(h);
                        r.old_name_gone = e.is_some_and(|e| {
                            e.renames.is_empty() && e.name == "Prickles" && e.first_seen == now
                        }) && !a.journal_find("Bramble").contains(&h);
                    }
                    rename_done = true;
                } else if !a.animal(h).is_some_and(|x| x.here_at(now)) {
                    rename_done = true;
                }
            }
        }
        // A followed hedgehog hibernating.
        if r.hibernating.is_none() && ec_sim_core::time::time_of_day(now) == 13 * 3600 {
            for e in &a.wild_journal.entries {
                if matches!(
                    a.animal_seen(e.animal, now),
                    Seen::Home {
                        hibernating: true,
                        ..
                    }
                ) {
                    r.hibernating = Some((e.animal, a.animal_status(e.animal, now)));
                    break;
                }
            }
        }
    }
    // Who in the journal has died or left.
    let now = a.tick;
    for e in &a.wild_journal.entries {
        if matches!(
            a.animal_seen(e.animal, now),
            Seen::Died { .. } | Seen::Left { .. }
        ) {
            r.gone.push((e.animal, a.animal_status(e.animal, now)));
        }
    }
    r.archived_lines = a
        .journal_lines()
        .into_iter()
        .filter(|l| l.starts_with("[archived]"))
        .collect();
    if let Some((g0, _)) = r.gone.first() {
        let fate_at = a.animal(*g0).map_or(0, |x| x.fate_at);
        let max_then = a
            .wildlife
            .animals
            .iter()
            .filter(|x| x.since <= fate_at)
            .map(|x| x.id)
            .max();
        let born_after = a
            .wildlife
            .animals
            .iter()
            .find(|x| x.came == Came::Born && x.since > fate_at)
            .map(|x| x.id);
        if let (Some(m), Some(bn)) = (max_then, born_after) {
            r.fresh_after = Some((*g0, m, bn));
        }
    }
    r.ids_dense = a
        .wildlife
        .animals
        .iter()
        .enumerate()
        .all(|(i, x)| x.id.index() == i);
    for s in Species::ALL {
        let of = |f: &dyn Fn(&Animal) -> bool| {
            a.wildlife
                .animals
                .iter()
                .filter(|x| x.species == s && f(x))
                .count() as i64
        };
        let came = of(&|x: &Animal| x.since <= now);
        let died = of(&|x: &Animal| x.fate == Fate::Died && x.fate_at <= now);
        let left = of(&|x: &Animal| x.fate == Fate::Left && x.fate_at <= now);
        let here = a.wild_counts(now)[s.ix()] as i64;
        r.reconciled.push(format!(
            "{}: {came} came (settled, born or arrived) - {died} died - {left} left = {} = {here} on the map{}",
            s.plural(),
            came - died - left,
            if came - died - left == here { "" } else { " MISMATCH" }
        ));
    }
    r.notes = a
        .wild_journal
        .notes
        .iter()
        .map(|n| format!("{} {}", fmt_hm(n.at), n.text))
        .collect();
    r.notes_journal_only = a
        .wild_journal
        .notes
        .iter()
        .all(|n| journal_ever.contains(&n.animal))
        && b.wild_journal.notes.is_empty();
    r.twin_checks.push((
        format!("at the end ({})", fmt_tick(a.tick)),
        twin_same(&a, &b),
    ));
    r.twin_checks.push((
        "the wildlife chunk, byte for byte, at the end".into(),
        crate::wildlife::save_chunk(&a) == crate::wildlife::save_chunk(&b),
    ));
    r.end_counts = a.wild_counts(now);
    let wl = &a.wildlife;
    r.totals = (wl.settled, wl.born, wl.arrived, wl.died, wl.left);
    r.log_tail = wl
        .log
        .iter()
        .rev()
        .take(12)
        .map(|h| format!("{} {} {}", fmt_hm(h.at), h.animal, h.what))
        .collect();
    r.violations = a.wild_violations();
    let wj = crate::wildlife::save_journal(&a);
    let wc = crate::wildlife::save_chunk(&a);
    r.bytes = (
        wj.len(),
        a.wild_journal.entries.len(),
        wc.len(),
        a.wildlife.animals.len(),
    );
    // What a day of wildlife costs: the same week with and without.
    {
        let (mut on, _) = village(WILD_SEED);
        let h = crate::t19::hamlet(WILD_SEED);
        let mut off = h.w;
        off.run_until(on.tick);
        let start = on.tick;
        let t0 = std::time::Instant::now();
        on.run_until(start + 7 * DAY);
        let with = t0.elapsed().as_secs_f64() * 1000.0 / 7.0;
        let t1 = std::time::Instant::now();
        off.run_until(start + 7 * DAY);
        let without = t1.elapsed().as_secs_f64() * 1000.0 / 7.0;
        r.ms_per_day = (with, without);
    }
    // Old saves load with no animals; worlds without them save no chunk.
    let old = World::load_string(include_str!("../tests/fixtures/v9_s40_gateway.ecsave"));
    r.old_save_ok = old.as_ref().is_ok_and(|w| {
        !w.wildlife.on && w.wildlife.animals.is_empty() && w.wild_journal.entries.is_empty()
    });
    let plain = crate::t19::hamlet(WILD_SEED).w.save_string();
    r.plain_no_chunk = !plain.contains("\nwildlife ") && !plain.contains("\nwildjournal ");
    r.checks = checks(&r);
    r
}

trait Not {
    fn not(self) -> bool;
}
impl Not for bool {
    fn not(self) -> bool {
        !self
    }
}

fn checks(r: &WildReport) -> Vec<Check> {
    let mut v = Vec::new();
    let n = &r.night;
    v.push(check(
        "Animals live where the ground has room for them",
        r.counts0.iter().all(|c| *c > 0) && r.dens_ok,
        format!("{}; room for {} fox earths, {} badger setts, {} hedgehogs, {} roe deer; every home on ground its kind can use and clear of buildings: {}", r.settled, r.room[0], r.room[1], r.room[2], r.room[3], r.dens_ok),
    ));
    let roles_ok = ["first fox", "second fox", "hedgehog", "badger", "roe deer"]
        .iter()
        .all(|role| {
            r.named
                .iter()
                .any(|x| x.0 == *role && !x.4.starts_with("REFUSED"))
        });
    v.push(check(
        "Two foxes, a hedgehog, a badger and a roe deer are named as they are first seen out",
        roles_ok,
        r.named
            .iter()
            .map(|x| format!("{} {} \"{}\" at {}", x.0, x.1, x.2, fmt_hm(x.3)))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    v.push(check(
        "Two animals share a name; renaming one keeps its number and leaves the other's name alone",
        r.rename.1.is_some()
            && r.rename.1 == r.rename.2
            && r.rename.3 == "Bramble"
            && r.rename.4.contains("Bramble -> Ember"),
        format!(
            "{}; Ember is {:?} after the rename; the hedgehog is still called {}; renames: {}",
            r.rename.0, r.rename.2, r.rename.3, r.rename.4
        ),
    ));
    v.push(check(
        "Naming is refused with a reason where it cannot be done",
        r.refusals.len() == 7 && r.refusals.iter().all(|x| x.1),
        r.refusals
            .iter()
            .map(|x| format!("{}: {}", x.0, x.2))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let habs: BTreeSet<String> = n.habitats.values().flatten().cloned().collect();
    let crossings: u32 = n.crossings.values().sum();
    v.push(check(
        "Followed through a night across gardens, fields, cover and districts",
        n.samples > 800 && habs.contains("in a garden") && habs.len() >= 3 && crossings >= 3,
        format!("{} minutes of {} followed animals; seen in: {}; {} district crossings ({} m districts)", n.samples, n.followed.len(), habs.into_iter().collect::<Vec<_>>().join(", "), crossings, CHUNK_M),
    ));
    v.push(check(
        "Never through a building, never faster than its kind can go",
        n.in_buildings.is_empty() && n.jumps.is_empty(),
        format!(
            "inside a building: {}; jumps: {}; fastest each: {}",
            if n.in_buildings.is_empty() {
                "never".into()
            } else {
                n.in_buildings.join(", ")
            },
            if n.jumps.is_empty() {
                "none".into()
            } else {
                n.jumps.join(", ")
            },
            n.fastest
                .iter()
                .map(|(id, (v, p))| format!(
                    "{id} {:.1} m/s (pace {:.1})",
                    *v as f64 / 1000.0,
                    *p as f64 / 1000.0
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));
    v.push(check(
        "The three levels of detail agree every minute (position, status, district counts)",
        n.tier_faults.is_empty(),
        if n.tier_faults.is_empty() {
            format!("{} samples, no disagreement", n.samples)
        } else {
            n.tier_faults
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        },
    ));
    let unseen_mins: u32 = n.minutes.values().map(|m| m.1 + m.2).sum();
    v.push(check(
        "Out of sight, an animal says why and where it was last seen, never a made-up place",
        n.made_up.is_empty() && unseen_mins > 0,
        format!("{unseen_mins} followed-animal minutes out of sight (in a home or beyond the map edge); statuses giving a place: {}", if n.made_up.is_empty() { "none".into() } else { n.made_up.join("; ") }),
    ));
    v.push(check(
        "The journal's last sighting is the last minute the animal was out",
        !n.last_seen.is_empty() && n.last_seen.iter().all(|(_, j, s)| *j >= *s && *j <= *s + MIN),
        format!(
            "{} (the journal's moment is exact; the watch looked once a minute, so it falls within the minute after the last look that found the animal out)",
            n.last_seen.iter().map(|(id, j, s)| format!("{id}: journal {} / last look out {}", fmt_tick(*j), fmt_tick(*s))).collect::<Vec<_>>().join("; ")
        ),
    ));
    v.push(check(
        "Saved while followed animals were out of sight, loaded, and found again the next night",
        r.save_same && r.next_night_same && !r.offscreen.is_empty(),
        format!(
            "saved {}: out of sight then: {}; same save and hash after loading: {}; next night at 23:00 the loaded world agrees: {} ({})",
            fmt_tick(r.save_at),
            r.offscreen.iter().map(|(id, s)| format!("{id} {s}")).collect::<Vec<_>>().join("; "),
            r.save_same,
            r.next_night_same,
            r.next_night.iter().map(|(id, s)| format!("{id} {s}")).collect::<Vec<_>>().join("; ")
        ),
    ));
    v.push(check(
        "Stop following and follow again: the name and the animal stay as they were",
        r.untrack.len() == 4
            && r.untrack[1].contains("(false,")
            && r.untrack[3].contains("(true,")
            && r.untrack[3].ends_with("true"),
        r.untrack.join("; "),
    ));
    v.push(check(
        "Forgotten, the animal lives on; named again later, no old name comes back",
        r.forget.len() == 4
            && r.forget[1].ends_with("false")
            && r.forget[2].ends_with("true")
            && r.old_name_gone,
        format!(
            "{}; later: {:?}",
            r.forget.join("; "),
            r.renamed_later
                .as_ref()
                .map(|x| format!("{} {} at {}", x.0, x.1, fmt_hm(x.2)))
        ),
    ));
    v.push(check(
        "A cottage over a hedgehog's nest: it moves home and nobody walks through the building",
        r.build_ok,
        r.build.join("; "),
    ));
    v.push(check(
        "Young are born with new numbers, cannot be named before they come out, and can after",
        r.young_refused.is_some() && r.young_named.is_some(),
        format!(
            "refused: {:?}; named: {:?}; young followed: {}",
            r.young_refused.as_ref().map(|x| x.1.clone()),
            r.young_named.as_ref().map(|x| format!(
                "{} ({}) at {}: {}",
                x.0,
                x.1,
                fmt_tick(x.2),
                x.3
            )),
            r.young_followed
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));
    v.push(check(
        "A followed hedgehog hibernates and says so",
        r.hibernating
            .as_ref()
            .is_some_and(|x| x.1.starts_with("hibernating")),
        r.hibernating
            .as_ref()
            .map_or("none hibernating in the journal".into(), |x| {
                format!("{} {}", x.0, x.1)
            }),
    ));
    v.push(check(
        "A followed animal dies or leaves: archived with its true fate and last sighting",
        !r.gone.is_empty()
            && r.gone.iter().all(|x| {
                (x.1.contains("died") || x.1.starts_with("left the map"))
                    && x.1.contains("last seen")
            })
            && r.archived_lines.len() >= r.gone.len(),
        r.gone
            .iter()
            .map(|x| format!("{} {}", x.0, x.1))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    v.push(check(
        "Numbers are never used twice: those born later have new ones",
        r.ids_dense && r.fresh_after.is_some_and(|(g, m, b)| b > m && b > g),
        format!(
            "{:?} (the animal gone, the highest number then, one born after)",
            r.fresh_after
        ),
    ));
    v.push(check(
        "Every animal is accounted for",
        r.reconciled.iter().all(|x| !x.contains("MISMATCH")),
        r.reconciled.join("; "),
    ));
    v.push(check(
        "Notes, when asked for, are about journal animals only (none in the twin)",
        !r.notes.is_empty() && r.notes_journal_only,
        format!(
            "{} notes, e.g. {}",
            r.notes.len(),
            r.notes
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(" / ")
        ),
    ));
    v.push(check(
        "No behaviour change: the twin with no journal agrees on everything else",
        r.twin_checks.iter().all(|x| x.1),
        r.twin_checks
            .iter()
            .map(|x| format!("{}: {}", x.0, if x.1 { "same" } else { "DIFFERENT" }))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    v.push(check(
        "No broken rules at the end",
        r.violations.is_empty() && n.violations.is_empty(),
        if r.violations.is_empty() {
            "none".into()
        } else {
            r.violations
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        },
    ));
    let (jb, je, wb, wa) = r.bytes;
    v.push(check(
        "The journal and the animals cost little to keep",
        je > 0 && jb / je.max(1) < 400 && r.ms_per_day.0 - r.ms_per_day.1 < 50.0,
        format!("journal {jb} bytes for {je} animals ({} bytes each); animals {wb} bytes for {wa} on record; a day costs {:.1} ms with wildlife, {:.1} ms without (this machine, release build)", jb / je.max(1), r.ms_per_day.0, r.ms_per_day.1),
    ));
    v.push(check(
        "Older saves load with no animals; worlds without them save no wildlife chunks",
        r.old_save_ok && r.plain_no_chunk,
        format!(
            "v9 save: {}; plain hamlet save has no chunk: {}",
            r.old_save_ok, r.plain_no_chunk
        ),
    ));
    v
}

pub fn markdown(r: &WildReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str("# Wild animals named and found again (Section 47; T-34 G2, SYS-12/17/18/21/22/24, GP-096)\n\n");
    md.push_str(&format!("Fixture {WILD_NAME} v{WILD_VERSION} (T-19's hamlet, seed {WILD_SEED:#x}). Build: {build}. Wall time {wall}.\n\n"));
    let pass = r.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("{pass} of {} checks pass.\n\n", r.checks.len()));
    for c in &r.checks {
        md.push_str(&format!(
            "- {} {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str(&format!(
        "\n## On the map\n\nAt the start: {} foxes, {} badgers, {} hedgehogs, {} roe deer. At the end (day {}): {} foxes, {} badgers, {} hedgehogs, {} roe deer. Over the run: {} settled, {} born, {} came in, {} died, {} left.\n\n",
        r.counts0[0], r.counts0[1], r.counts0[2], r.counts0[3],
        STORY_DAYS,
        r.end_counts[0], r.end_counts[1], r.end_counts[2], r.end_counts[3],
        r.totals.0, r.totals.1, r.totals.2, r.totals.3, r.totals.4
    ));
    md.push_str("## The followed night\n\n| animal | out / beyond the edge / at home (minutes) | km | seen in | districts | crossings |\n|---|---|---|---|---|---|\n");
    for id in &r.night.followed {
        let m = r.night.minutes.get(id).copied().unwrap_or_default();
        md.push_str(&format!(
            "| {id} | {} / {} / {} | {:.1} | {} | {} | {} |\n",
            m.0,
            m.1,
            m.2,
            r.night.km.get(id).copied().unwrap_or(0.0),
            r.night.habitats.get(id).map_or(String::new(), |h| h
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")),
            r.night.districts.get(id).map_or(0, |d| d.len()),
            r.night.crossings.get(id).copied().unwrap_or(0)
        ));
    }
    md.push_str("\n## The journal's notes (latest)\n\n");
    for n in r.notes.iter().rev().take(12) {
        md.push_str(&format!("- {n}\n"));
    }
    md.push_str("\n## Archived\n\n");
    for l in &r.archived_lines {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## Lately on the map\n\n");
    for l in &r.log_tail {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\nRun it: `cargo run --release -p ec_headless -- wildlife`.\n");
    md
}
