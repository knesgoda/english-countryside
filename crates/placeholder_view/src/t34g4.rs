//! Section 64: T-34 at G4, the wildlife journal in the region view.
//!
//! The fixture is Section 47's: T-19's managed hamlet with wildlife on at
//! noon of its first day. On the first evening the player names six
//! animals as each is first seen out (two foxes, two hedgehogs both called
//! Bramble, a badger, a roe deer), keeps following three of them (naming
//! follows) and asks for notes. The next night is then watched every minute from 17:00 to 07:00
//! through four eyes (standing in the street, and the aerial camera at
//! 100 m, 400 m and 1.5 km), and at every minute what each eye draws of the
//! animals ([`crate::wildview`]) is checked against the world. Partway
//! through, a fox is renamed. Then the hamlet runs on for ten days with
//! notes asked for, three days without, and three with again, and the
//! notices shown on the screen are checked against the journal's notes.

use crate::wildview::{
    self, compass, new_notes, tags, tier, wild_view, Eye, Tier, WildView, BODY_M, DISTRICT_M,
    MARK_M,
};
use crate::{p3, P3};
use ec_sim::acceptance::Check;
use ec_sim::wildlife::{Note, Species};
use ec_sim::wildlife_report::{self, WILD_SEED};
use ec_sim::{Command, World};
use ec_sim_core::ids::AnimalId;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub const SEED: u64 = WILD_SEED;
const MIN: Tick = TICKS_PER_MINUTE;

/// The four eyes, by name.
pub const EYES: [&str; 4] = [
    "in the street",
    "aerial at 100 m",
    "aerial at 400 m",
    "aerial at 1.5 km",
];

/// The kinds of problem looked for at every minute.
pub const KINDS: [&str; 7] = [
    "every animal out drawn once (itself, a marker or in its district's count), where it is, and nothing drawn where no animal is",
    "drawn as the eye's distance says, journal animals never only counted",
    "journal animals tagged with name and kind, the same tag from every eye, no two alike",
    "a followed animal out of sight pinned where it was last seen, saying why",
    "where each followed animal is, in words, from the street",
    "drawing changes nothing",
    "a reopened save drawn the same",
];

#[derive(Clone, Debug, Default)]
pub struct G4Report {
    pub seed: u64,
    pub checks: Vec<Check>,
    /// (role, animal, name, when, reply).
    pub named: Vec<(String, AnimalId, String, Tick, String)>,
    pub followed: Vec<AnimalId>,
    pub problems: BTreeMap<&'static str, (u64, Vec<String>)>,
    pub minutes: u64,
    /// Per eye: minutes with bodies, markers, counts; most drawn at once.
    pub seen: Vec<(&'static str, u64, u64, u64, usize)>,
    pub pins: u64,
    pub tag_samples: Vec<String>,
    pub words: Vec<String>,
    pub rename: (String, String, bool),
    /// Notices: told while asked for, told while not, notes found, repeats
    /// (or older than the hour they were found in).
    pub notices: Vec<(Tick, String)>,
    pub told_off: usize,
    pub notes_made: usize,
    pub repeats: usize,
    pub micros_per_view: f64,
    pub hashes: u64,
    pub reopened: u64,
    /// Saves for pictures: (name, tick, save, where to look).
    pub snaps: Vec<(String, Tick, String, P3)>,
}

impl G4Report {
    fn problem(&mut self, kind: &'static str, t: Tick, what: String) {
        let e = self.problems.entry(kind).or_default();
        e.0 += 1;
        if e.1.len() < 4 {
            e.1.push(format!("{}: {what}", fmt_tick(t)));
        }
    }
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

/// An adult of kind `s` out now, not one of `not`.
fn out_now(w: &World, s: Species, not: &[AnimalId]) -> Option<AnimalId> {
    let day = day_of(w.tick);
    w.wild_visible(w.tick)
        .into_iter()
        .filter(|(id, sp, _)| *sp == s && !not.contains(id))
        .filter(|(id, _, _)| w.animal(*id).is_some_and(|a| a.adult(day)))
        .map(|(id, _, _)| id)
        .next()
}

/// The middle of the animals' ground.
fn middle(w: &World) -> P3 {
    let (a, b) = w.wild_bounds();
    p3(ec_sim_core::PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0))
}

fn eyes(mid: P3) -> [Eye; 4] {
    [
        Eye {
            at: mid,
            dist_m: 0.0,
            street: true,
        },
        Eye {
            at: mid,
            dist_m: 100.0,
            street: false,
        },
        Eye {
            at: mid,
            dist_m: 400.0,
            street: false,
        },
        Eye {
            at: mid,
            dist_m: 1500.0,
            street: false,
        },
    ]
}

/// Checks one eye's view against the world now.
fn check_view(w: &World, eye: Eye, v: &WildView, rep: &mut G4Report) {
    let t = w.tick;
    let out: BTreeMap<AnimalId, (Species, P3)> = w
        .wild_visible(t)
        .into_iter()
        .map(|(id, s, p)| (id, (s, p3(p))))
        .collect();
    let tags = tags(w);
    // 1: each out drawn once, where it is; counts add up by district.
    let mut drawn: BTreeSet<AnimalId> = BTreeSet::new();
    for m in &v.marks {
        if !drawn.insert(m.id) {
            rep.problem(KINDS[0], t, format!("{} drawn twice", m.id));
        }
        match out.get(&m.id) {
            Some((s, p)) if *s == m.species && *p == m.pos => {}
            Some(_) => rep.problem(KINDS[0], t, format!("{} drawn away from where it is", m.id)),
            None => rep.problem(KINDS[0], t, format!("{} drawn but not out", m.id)),
        }
    }
    let mut want: BTreeMap<(i64, i64), BTreeMap<Species, u32>> = BTreeMap::new();
    for (id, (s, p)) in &out {
        if drawn.contains(id) {
            continue;
        }
        let cell = (
            (p.x / DISTRICT_M).floor() as i64,
            (p.y / DISTRICT_M).floor() as i64,
        );
        *want.entry(cell).or_default().entry(*s).or_default() += 1;
    }
    let got: BTreeMap<(i64, i64), BTreeMap<Species, u32>> = v
        .counts
        .iter()
        .map(|c| (c.cell, c.counts.iter().copied().collect()))
        .collect();
    if want != got {
        rep.problem(
            KINDS[0],
            t,
            format!("counts {got:?}, animals out and not drawn {want:?}"),
        );
    }
    // 2: tiers.
    let all = tier(eye);
    for m in &v.marks {
        let ok = if m.journal && all == Tier::Count {
            m.tier == Tier::Marker
        } else {
            m.tier == all
        };
        if !ok {
            rep.problem(
                KINDS[1],
                t,
                format!("{} drawn {:?} at {:?}", m.id, m.tier, eye),
            );
        }
    }
    if v.counts.iter().any(|c| {
        c.counts.iter().any(|(s, _)| {
            out.iter().any(|(id, (sp, _))| {
                sp == s && w.journal_entry(*id).is_some() && !drawn.contains(id)
            })
        })
    }) {
        rep.problem(KINDS[1], t, "a journal animal only counted".into());
    }
    // 3: tags.
    for m in &v.marks {
        let want = tags.get(&m.id);
        if m.tag.as_ref() != want || m.journal != want.is_some() {
            rep.problem(KINDS[2], t, format!("{} tagged {:?}", m.id, m.tag));
        }
    }
    let mut uniq = BTreeSet::new();
    for (id, tg) in &tags {
        let kind = w.animal(*id).map(|a| a.species.name()).unwrap_or("?");
        if !uniq.insert(tg.clone()) || !tg.contains(kind) {
            rep.problem(
                KINDS[2],
                t,
                format!("tag {tg:?} not unique or without its kind"),
            );
        }
    }
    // 4: pins for followed animals out of sight.
    let followed: Vec<AnimalId> = w
        .wild_journal
        .entries
        .iter()
        .filter(|e| e.tracked)
        .map(|e| e.animal)
        .collect();
    for id in &followed {
        let pin = v.last_seen.iter().find(|p| p.id == *id);
        let visible = out.contains_key(id);
        match (visible, pin, w.animal_last_seen(*id, t)) {
            (true, None, _) | (false, None, None) => {}
            (false, Some(p), Some((lt, lp))) => {
                if p.pos != p3(lp) || p.at != lt || p.status != w.animal_status(*id, t) {
                    rep.problem(KINDS[3], t, format!("{id} pinned wrongly"));
                }
                if !p.status.contains("cannot be seen")
                    && !p.status.contains("died")
                    && !p.status.contains("left")
                {
                    rep.problem(
                        KINDS[3],
                        t,
                        format!("{id}'s pin does not say why: {}", p.status),
                    );
                }
            }
            (v, p, l) => rep.problem(
                KINDS[3],
                t,
                format!("{id}: out {v}, pin {}, last seen {l:?}", p.is_some()),
            ),
        }
    }
    if v.last_seen.iter().any(|p| !followed.contains(&p.id)) {
        rep.problem(KINDS[3], t, "a pin for an animal not followed".into());
    }
}

/// Watches every minute from `from` to `to` through the four eyes.
fn watch_night(
    w: &mut World,
    from: Tick,
    to: Tick,
    rep: &mut G4Report,
    rename: Option<(Tick, AnimalId)>,
) {
    let mid = middle(w);
    let es = eyes(mid);
    rep.seen = EYES.iter().map(|n| (*n, 0, 0, 0, 0)).collect();
    let mut views = 0u64;
    let mut spent = 0f64;
    let mut renamed = false;
    let mut t = from;
    while t <= to {
        w.run_until(t);
        if let Some((rt, id)) = rename {
            if !renamed && t >= rt {
                let before = tags(w).get(&id).cloned().unwrap_or_default();
                let said = w
                    .submit(Command::NameAnimal {
                        animal: id,
                        name: "Cinders".into(),
                    })
                    .unwrap_or_else(|e| format!("REFUSED {e}"));
                let after = tags(w).get(&id).cloned().unwrap_or_default();
                let same_id = w.journal_entry(id).is_some_and(|e| e.name == "Cinders");
                rep.rename = (format!("{before} -> {after}"), said, same_id);
                renamed = true;
            }
        }
        rep.minutes += 1;
        let hashed = rep.minutes.is_multiple_of(10);
        let before = hashed.then(|| w.state_hash());
        let mut per_eye: Vec<WildView> = Vec::new();
        for (k, e) in es.iter().enumerate() {
            let c0 = Instant::now();
            let v = wild_view(w, *e);
            spent += c0.elapsed().as_secs_f64();
            views += 1;
            check_view(w, *e, &v, rep);
            let s = &mut rep.seen[k];
            if v.marks.iter().any(|m| m.tier == Tier::Body) {
                s.1 += 1;
            }
            if v.marks.iter().any(|m| m.tier == Tier::Marker) {
                s.2 += 1;
            }
            if !v.counts.is_empty() {
                s.3 += 1;
            }
            s.4 = s.4.max(v.marks.len() + v.counts.len());
            rep.pins += v.last_seen.len() as u64;
            per_eye.push(v);
        }
        // 3: the same tag for the same animal from every eye.
        let mut tag_of: BTreeMap<AnimalId, Option<String>> = BTreeMap::new();
        for v in &per_eye {
            for m in &v.marks {
                if let Some(old) = tag_of.insert(m.id, m.tag.clone()) {
                    if old != m.tag {
                        rep.problem(KINDS[2], t, format!("{} tagged differently by eye", m.id));
                    }
                }
            }
        }
        // 5: whereabouts from the street.
        for e in w.wild_journal.entries.iter().filter(|e| e.tracked) {
            let s = wildview::whereabouts(w, e.animal, mid);
            let ok = match w
                .animal_pos(e.animal, t)
                .filter(|_| w.animal_visible(e.animal, t))
            {
                Some(p) => {
                    let q = p3(p);
                    let (dx, dy) = (q.x - mid.x, q.y - mid.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    d < 5.0
                        || (s.contains(&format!("{:.0} m {}", d, compass(dx, dy)))
                            && !s.contains("from here"))
                }
                None => s.contains(&w.animal_status(e.animal, t)),
            };
            if !ok {
                rep.problem(KINDS[4], t, s.clone());
            }
            if rep.words.len() < 8 && rep.minutes.is_multiple_of(120) {
                rep.words.push(format!("{} {s}", fmt_tick(t)));
            }
        }
        if let Some(h) = before {
            rep.hashes += 1;
            if w.state_hash() != h {
                rep.problem(KINDS[5], t, "the world changed while drawn".into());
            }
        }
        // 7: saved and reopened, drawn the same (every hour).
        if rep.minutes.is_multiple_of(60) {
            let again = World::load_string(&w.save_string()).expect("reopen");
            rep.reopened += 1;
            if es.iter().map(|e| wild_view(&again, *e)).collect::<Vec<_>>() != per_eye {
                rep.problem(KINDS[6], t, "drawn differently after reopening".into());
            }
        }
        // Moments for pictures.
        snap_moments(w, &per_eye, mid, rep);
        t += MIN;
    }
    rep.micros_per_view = spent * 1e6 / views.max(1) as f64;
}

fn snap_moments(w: &World, per_eye: &[WildView], mid: P3, rep: &mut G4Report) {
    let have = |rep: &G4Report, n: &str| rep.snaps.iter().any(|s| s.0 == n);
    // A named animal out near the middle: seen at street level.
    if !have(rep, "street_named") {
        if let Some(m) = per_eye[0].marks.iter().find(|m| {
            m.tag.is_some()
                && ((m.pos.x - mid.x).powi(2) + (m.pos.y - mid.y).powi(2)).sqrt() < 120.0
        }) {
            rep.snaps
                .push(("street_named".into(), w.tick, w.save_string(), m.pos));
        }
    }
    // Markers with tags and a pin together.
    if !have(rep, "markers")
        && per_eye[2].marks.iter().filter(|m| m.tag.is_some()).count() >= 2
        && !per_eye[2].last_seen.is_empty()
    {
        rep.snaps
            .push(("markers".into(), w.tick, w.save_string(), mid));
    }
    if !have(rep, "counts") && per_eye[3].counts.len() >= 3 {
        rep.snaps
            .push(("counts".into(), w.tick, w.save_string(), mid));
    }
}

/// Names the six as each is first seen out on the first evening; follows
/// three; asks for notes.
fn name_them(w: &mut World, rep: &mut G4Report) {
    let day0 = day_of(w.tick);
    let roles: [(&str, Species, &str, bool); 6] = [
        ("fox", Species::Fox, "Ember", true),
        ("second fox", Species::Fox, "Rusty", false),
        ("hedgehog", Species::Hedgehog, "Bramble", true),
        ("second hedgehog", Species::Hedgehog, "Bramble", false),
        ("badger", Species::Badger, "Old Grey", false),
        ("roe deer", Species::RoeDeer, "Willow", true),
    ];
    let mut t = at(day0, 17, 0);
    let end = at(day0 + 3, 7, 0);
    while rep.named.len() < roles.len() && t < end {
        w.run_until(t);
        for (role, s, name, follow) in roles {
            if rep.named.iter().any(|x| x.0 == role) {
                continue;
            }
            let taken: Vec<AnimalId> = rep.named.iter().map(|x| x.1).collect();
            if let Some(id) = out_now(w, s, &taken) {
                let said = w
                    .submit(Command::NameAnimal {
                        animal: id,
                        name: name.into(),
                    })
                    .unwrap_or_else(|e| format!("REFUSED {e}"));
                // Naming follows it; three are then let go (they stay in
                // the journal, unfollowed).
                if follow {
                    rep.followed.push(id);
                } else {
                    let _ = w.submit(Command::TrackAnimal {
                        animal: id,
                        on: false,
                    });
                }
                rep.named.push((role.into(), id, name.into(), w.tick, said));
            }
        }
        t += 5 * MIN;
    }
    let _ = w.submit(Command::SetWildNotes { on: true });
}

/// Runs on `days`, an hour at a time, telling new notes as notices.
fn tell_notes(w: &mut World, days: u64, asked: bool, last: &mut Option<Note>, rep: &mut G4Report) {
    let _ = w.submit(Command::SetWildNotes { on: asked });
    let end = w.tick + days * TICKS_PER_DAY;
    while w.tick < end {
        let t0 = w.tick;
        w.run_until(w.tick + TICKS_PER_HOUR);
        let new: Vec<Note> = new_notes(w, last.as_ref()).into_iter().cloned().collect();
        rep.notes_made += new.len();
        for n in &new {
            // Told once: never one told before, and only ones made since.
            if rep
                .notices
                .iter()
                .any(|(t, s)| *t == n.at && *s == wildview::notice(n))
                || n.at < t0
            {
                rep.repeats += 1;
            }
            if asked {
                rep.notices.push((n.at, wildview::notice(n)));
            } else {
                rep.told_off += 1;
            }
        }
        if let Some(n) = new.last() {
            *last = Some(n.clone());
        }
    }
}

pub fn report(seed: u64) -> G4Report {
    let (mut w, _) = wildlife_report::village(seed);
    let mut rep = G4Report {
        seed,
        ..Default::default()
    };
    name_them(&mut w, &mut rep);
    // The next night, minute by minute; the fox renamed at 23:00.
    let day = day_of(w.tick) + 1;
    let fox = rep.named.iter().find(|x| x.0 == "fox").map(|x| x.1);
    let from = at(day, 17, 0);
    let to = at(day + 1, 7, 0);
    let mut last: Option<Note> = w.wild_journal.notes.last().cloned();
    rep.tag_samples = tags(&w).values().cloned().collect();
    watch_night(&mut w, from, to, &mut rep, fox.map(|f| (at(day, 23, 0), f)));
    // Notices: ten days asked for, three not, three again.
    last = new_notes(&w, last.as_ref())
        .last()
        .map(|n| (*n).clone())
        .or(last);
    tell_notes(&mut w, 10, true, &mut last, &mut rep);
    tell_notes(&mut w, 3, false, &mut last, &mut rep);
    tell_notes(&mut w, 3, true, &mut last, &mut rep);
    rep.checks = checks(&rep);
    rep
}

fn checks(rep: &G4Report) -> Vec<Check> {
    let mut v = Vec::new();
    let named_ok = rep.named.len() == 6 && rep.named.iter().all(|x| !x.4.starts_with("REFUSED"));
    v.push(check(
        "Six animals named as each is first seen out, three kept followed, two hedgehogs both Bramble",
        named_ok && rep.followed.len() == 3,
        rep.named
            .iter()
            .map(|x| format!("{} {} as {} at {}", x.0, x.1, x.2, fmt_tick(x.3)))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    for k in KINDS {
        let (n, eg) = rep.problems.get(k).cloned().unwrap_or_default();
        v.push(check(
            &format!("Every minute, from every eye: {k}"),
            n == 0,
            if n == 0 {
                format!("{} minutes, {} views", rep.minutes, rep.minutes * 4)
            } else {
                format!("{n} problem(s): {}", eg.join("; "))
            },
        ));
    }
    // Each eye drew what its distance says.
    let s = &rep.seen;
    let tiers_ok = s.len() == 4
        && s[0].1 > 0
        && s[0].2 == 0
        && s[0].3 == 0
        && s[1].1 > 0
        && s[1].2 == 0
        && s[2].2 > 0
        && s[2].1 == 0
        && s[2].3 == 0
        && s[3].3 > 0
        && s[3].2 > 0
        && s[3].1 == 0;
    v.push(check(
        &format!("Up close (street, under {BODY_M:.0} m) each animal is itself; to {MARK_M:.0} m a marker; beyond, counted by district with journal animals still marked"),
        tiers_ok,
        s.iter()
            .map(|(n, b, m, c, most)| format!("{n}: bodies {b} min, markers {m} min, counts {c} min, most drawn at once {most}"))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let dup = rep
        .tag_samples
        .iter()
        .filter(|t| t.starts_with("Bramble (hedgehog ANI"))
        .count()
        == 2;
    v.push(check(
        "Tags say name and kind; the two hedgehogs called Bramble are told apart by their numbers",
        dup,
        rep.tag_samples.join("; "),
    ));
    v.push(check(
        "Renamed mid-night: the tag changes from the next minute, the animal is the same",
        rep.rename.2 && rep.rename.0.contains("-> Cinders (fox)"),
        format!("{} ({})", rep.rename.0, rep.rename.1),
    ));
    v.push(check(
        "Followed animals out of sight are pinned where last seen, with why",
        rep.pins > 0,
        format!(
            "{} pin-minutes over the night; e.g. {}",
            rep.pins,
            rep.words
                .iter()
                .find(|w| w.contains("from here"))
                .cloned()
                .unwrap_or_default()
        ),
    ));
    v.push(check(
        "Notices: each journal note told once while notes are asked for, none while not",
        !rep.notices.is_empty() && rep.told_off == 0 && rep.repeats == 0,
        format!(
            "{} told; {} while not asked for; {} repeated; e.g. {}",
            rep.notices.len(),
            rep.told_off,
            rep.repeats,
            rep.notices
                .first()
                .map(|x| format!("{} {}", fmt_tick(x.0), x.1))
                .unwrap_or_default()
        ),
    ));
    v.push(check(
        "What the view costs: under 2 ms for each eye's animals",
        rep.micros_per_view < 2000.0,
        format!(
            "{:.0} µs a view, {} views",
            rep.micros_per_view,
            rep.minutes * 4
        ),
    ));
    v
}

pub fn markdown(rep: &G4Report, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str("# T-34 at G4: wild animals at every distance, with their names\n\n");
    s.push_str(&format!(
        "Build {build}; seed {:#x}; {wall}. `cargo run --release -p ec_headless -- t34g4`. Section 47's hamlet with wildlife on; six animals named on the first evening, three followed; the next night watched every minute from four eyes, and what each draws of the animals (`ec_placeholder_view::wildview`) checked against the world.\n\n",
        rep.seed
    ));
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "**{pass} of {} checks pass.**\n\n",
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## In words, from the street\n\n");
    for w in &rep.words {
        s.push_str(&format!("- {w}\n"));
    }
    s.push_str("\n## Notices shown (first ten)\n\n");
    for (t, n) in rep.notices.iter().take(10) {
        s.push_str(&format!("- {} {n}\n", fmt_tick(*t)));
    }
    s.push_str("\n## Saves for pictures\n\n");
    for (name, t, _, p) in &rep.snaps {
        s.push_str(&format!(
            "- `t34g4_{name}.ecsave` at {}, look at ({:.1}, {:.1}) m\n",
            fmt_tick(*t),
            p.x,
            p.y
        ));
    }
    s
}
