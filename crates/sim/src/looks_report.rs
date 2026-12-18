//! Section 74 report: each building its own (register L1: GP-005 custom
//! colours, GP-006 mirroring, GP-007 protection): `ec_headless looks`.
//! Seed 52's region and the Section 54 street (Management) painted,
//! protected and built mirrored, with prices, refusals, upkeep, delegates,
//! saves, the journal and a twin that shows protection changes nothing
//! else.

use crate::acceptance::Check;
use crate::condition::Part as Fabric;
use crate::looks::{
    colour_named, Part, BRICK_TINT_P_PER_M2, COLOURS, DOOR_P, MIRRORED, PARTS, RENDER_P_PER_M2,
    WINDOW_P,
};
use crate::redevelop::WorkKind;
use crate::redevelop_report::{
    ask, delegate, house, street_world, to_day, DETACHED, MARKET, TERRACE,
};
use crate::regiongen;
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::{day_of, TICKS_PER_DAY};
use ec_sim_core::PosMm;
use std::collections::BTreeMap;
use std::time::Instant;

/// The region painted and protected.
pub const SEED: u64 = 52;
/// No one door colour on more than this share of a region's homes as
/// built (per mille): a street is not all one colour.
pub const DOOR_SHARE_MAX_PM: i64 = 300;
/// Budgets (this container): one building's look, and a save's looks part
/// with this many buildings painted.
pub const LOOK_NS: u128 = 20_000;
pub const PAINTED: usize = 100;
pub const CHUNK_BYTES: usize = 40_000;

#[derive(Clone, Debug, Default)]
pub struct LooksReport {
    pub checks: Vec<Check>,
    /// What the panels say, for the record.
    pub samples: Vec<String>,
    /// As built across the region: (walls, roof) -> buildings.
    pub made: Vec<(String, usize)>,
    pub doors: Vec<(String, usize)>,
}

impl LooksReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut LooksReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

fn paint(b: BuildingId, part: Part, colour: &str, force: bool) -> Command {
    Command::PaintBuilding {
        building: b,
        part,
        colour: colour_named(colour).expect("a palette colour"),
        force,
    }
}

fn pounds(p: i64) -> String {
    let whole = (p / 100).to_string();
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    match p % 100 {
        0 => format!("£{out}"),
        pence => format!("£{out}.{pence:02}"),
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// Makes `b`'s part due for renewal at the next night survey.
fn wear_out(w: &mut World, b: BuildingId, part: Fabric) -> bool {
    let Some(i) = w.record_index(b) else {
        return false;
    };
    let now = w.tick as i64;
    match w.condition.records[i]
        .parts
        .iter_mut()
        .find(|f| f.part == part)
    {
        Some(f) => {
            f.installed = now - f.life - 1;
            true
        }
        None => false,
    }
}

fn refused(w: &mut World, c: Command, has: &str) -> (bool, String) {
    match w.submit(c) {
        Ok(m) => (false, format!("ACCEPTED: {m}")),
        Err(e) => (e.contains(has), format!("refused, \"{e}\"")),
    }
}

pub fn run() -> LooksReport {
    let mut rep = LooksReport::default();
    // 1. As built, across a region.
    let base = regiongen::generate(SEED).expect("seed 52");
    let w = &base.w;
    let mut suits = true;
    let mut made: BTreeMap<String, usize> = BTreeMap::new();
    let mut doors: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut homes = 0usize;
    for b in &w.buildings {
        let s = w.look_of(b.id);
        for p in PARTS {
            if let Some(i) = s.part(p).and_then(|x| x.paint) {
                suits &= w.paint_choices(b.id, p).is_ok_and(|ok| ok.contains(&i));
            }
        }
        *made
            .entry(format!(
                "walls {}; roof {}",
                s.made.0.label(),
                s.made.1.label()
            ))
            .or_insert(0) += 1;
        let home = w
            .places
            .iter()
            .any(|p| p.building == b.id && p.kind == crate::model::PlaceKind::Home);
        if home {
            homes += 1;
            if let Some(d) = &s.door {
                *doors.entry(d.name).or_insert(0) += 1;
            }
        }
    }
    let top = doors.values().copied().max().unwrap_or(0) as i64;
    let share = top * 1000 / homes.max(1) as i64;
    let again = regiongen::generate(SEED).expect("seed 52 again");
    let same = w
        .buildings
        .iter()
        .all(|b| w.look_of(b.id) == again.w.look_of(b.id));
    let ok = suits && share <= DOOR_SHARE_MAX_PM && same && w.looks.list.is_empty();
    check(
        &mut rep,
        "Every building shows colours that suit what it is made of",
        ok,
        format!(
            "seed {SEED}: {} buildings, every colour as built from its own part's palette: {}; {} kinds of walls and roof; {homes} homes' doors in {} colours, the most common on {}% (allowed {}%); made again from the seed, the same looks: {}; nothing chosen yet, nothing kept: {}",
            w.buildings.len(),
            if suits { "yes" } else { "NO" },
            made.len(),
            doors.len(),
            share / 10,
            DOOR_SHARE_MAX_PM / 10,
            if same { "yes" } else { "NO" },
            if w.looks.list.is_empty() { "yes" } else { "NO" }
        ),
    );
    rep.made = made.into_iter().collect();
    rep.doors = doors.into_iter().map(|(k, v)| (k.to_string(), v)).collect();

    // 2. Painting a council home in Management: priced, paid, recorded.
    let mut s = street_world();
    let b = house(&s, TERRACE, 0);
    let council = s.council_of_building(b);
    let mut notes = Vec::new();
    let mut ok = true;
    let wanted = [
        (Part::Door, "Oxford blue"),
        (Part::Windows, "black"),
        (Part::Walls, "buff brick"),
        (Part::Roof, "green slate"),
    ];
    let roof_before = s
        .condition_record(b)
        .and_then(|r| r.part(Fabric::Roof))
        .map_or(0, |f| f.replaced);
    for (part, colour) in wanted {
        let job = s
            .paint_job(b, part, colour_named(colour).unwrap(), false)
            .expect("a council home in Management");
        let expect = match part {
            Part::Door => DOOR_P * s.front_doors(b),
            Part::Windows => WINDOW_P * s.windows_on(b),
            Part::Walls => BRICK_TINT_P_PER_M2 * s.wall_m2(b),
            Part::Roof => job.p,
        };
        let before = s.balance(council);
        let r = s.submit(paint(b, part, colour, false));
        let paid = before - s.balance(council);
        let shown = s.look_of(b).part(part).map(|x| x.name) == Some(colour);
        ok &= r.is_ok() && paid == job.p && job.p == expect && shown;
        notes.push(format!(
            "{}: {} ({})",
            part.label(),
            colour,
            if paid == job.p {
                format!("{} paid by the council", pounds(paid))
            } else {
                format!("PAID {} FOR {}", pounds(paid), pounds(job.p))
            }
        ));
    }
    let roof_after = s
        .condition_record(b)
        .and_then(|r| r.part(Fabric::Roof))
        .map_or(0, |f| f.replaced);
    let hist = s.condition_record(b).map_or(0, |r| {
        r.history
            .iter()
            .filter(|e| {
                e.text.contains("painted")
                    || e.text.contains("tinted")
                    || e.text.contains("roof in")
            })
            .count()
    });
    ok &= roof_after == roof_before + 1 && hist >= 4;
    check(
        &mut rep,
        "Painting a council home is priced, paid and written into its record",
        ok,
        format!(
            "{} in Management: {}; door {} a door, windows {} each ({} windows), brick tint {} a m² ({} m²); the roof part renewed ({} to {} times); {hist} lines in its record",
            s.buildings[b.index()].name,
            notes.join("; "),
            pounds(DOOR_P),
            pounds(WINDOW_P),
            s.windows_on(b),
            pounds(BRICK_TINT_P_PER_M2),
            s.wall_m2(b),
            roof_before,
            roof_after
        ),
    );
    rep.samples.extend(s.look_lines(b));

    // 3. Refusals.
    let mut notes = Vec::new();
    let mut ok = true;
    let (r, n) = refused(
        &mut s,
        paint(b, Part::Walls, "cream", false),
        "not a colour for",
    );
    ok &= r;
    notes.push(format!("cream on brick: {n}"));
    let (r, n) = refused(
        &mut s,
        paint(b, Part::Roof, "red clay tile", false),
        "not a colour for",
    );
    ok &= r;
    notes.push(format!("clay tile on a slate roof: {n}"));
    let owned = house(&s, MARKET, 0);
    let (r, n) = refused(
        &mut s,
        paint(owned, Part::Door, "sage", false),
        "in Management only they could repaint it",
    );
    ok &= r;
    notes.push(format!("a home its household owns: {n}"));
    let mut small = small_world(SEED);
    let cottage = by_def(&small, "ec.cottage");
    let (r, n) = refused(
        &mut small,
        paint(cottage, Part::Walls, "cream", false),
        "stone keeps its own colour",
    );
    ok &= r;
    notes.push(format!("a stone cottage's walls: {n}"));
    let semi = by_def(&small, "ec.semi_house");
    let jr = small
        .paint_job(
            semi,
            Part::Walls,
            colour_named("Suffolk pink").unwrap(),
            false,
        )
        .map(|j| j.p);
    let rendered = jr == Ok(RENDER_P_PER_M2 * small.wall_m2(semi))
        && small
            .submit(paint(semi, Part::Walls, "Suffolk pink", false))
            .is_ok();
    ok &= rendered;
    notes.push(format!(
        "a rendered semi in Creative: painted Suffolk pink, {} at {} a m² ({})",
        jr.map_or("?".into(), pounds),
        pounds(RENDER_P_PER_M2),
        if rendered { "yes" } else { "NO" }
    ));
    check(
        &mut rep,
        "Colours that do not suit, and buildings the council does not keep, are refused",
        ok,
        notes.join("; "),
    );

    // 4. Protection: upkeep, delegates, works and the override.
    let mut s = street_world();
    let plain = house(&s, TERRACE, 0);
    let kept = house(&s, TERRACE, 1);
    let mut ok = true;
    for b in [plain, kept] {
        ok &= s.submit(paint(b, Part::Door, "mustard", false)).is_ok();
        ok &= s
            .submit(paint(b, Part::Roof, "purple-grey slate", false))
            .is_ok();
        ok &= wear_out(&mut s, b, Fabric::Windows) && wear_out(&mut s, b, Fabric::Roof);
    }
    ok &= s
        .submit(Command::ProtectBuilding {
            building: kept,
            on: true,
        })
        .is_ok();
    let d = day_of(s.tick);
    to_day(&mut s, d + 1);
    let p = s.look_of(plain);
    let k = s.look_of(kept);
    let plain_reset = p.door.as_ref().map(|x| x.name) != Some("mustard")
        && p.roof.as_ref().map(|x| x.name) == Some("blue-grey slate");
    let kept_same = k.door.as_ref().map(|x| x.name) == Some("mustard")
        && k.roof.as_ref().map(|x| x.name) == Some("purple-grey slate");
    ok &= plain_reset && kept_same;
    let detached = house(&s, DETACHED, 0);
    ok &= s
        .submit(Command::ProtectBuilding {
            building: detached,
            on: true,
        })
        .is_ok();
    ok &= s.submit(delegate(crate::delegation::EVERY_POWER)).is_ok();
    let mut a = ask(detached, WorkKind::Extend);
    a.delegate = true;
    let (r1, n1) = refused(&mut s, Command::StartProject { ask: a }, "not a delegate");
    let (r2, n2) = refused(
        &mut s,
        Command::StartProject {
            ask: ask(detached, WorkKind::Extend),
        },
        "lift its protection",
    );
    let (r3, n3) = refused(
        &mut s,
        paint(detached, Part::Door, "sage", false),
        "protected",
    );
    let forced = s.submit(paint(detached, Part::Door, "sage", true)).is_ok()
        && s.look_record(detached)
            .and_then(|l| l.notes.last())
            .is_some_and(|n| n.text.contains("override"));
    let lifted = s
        .submit(Command::ProtectBuilding {
            building: detached,
            on: false,
        })
        .is_ok()
        && s.submit(Command::StartProject {
            ask: ask(detached, WorkKind::Extend),
        })
        .is_ok();
    ok &= r1 && r2 && r3 && forced && lifted;
    check(
        &mut rep,
        "A protected building keeps its look and is changed only by you",
        ok,
        format!(
            "two council houses painted (mustard door, purple-grey slate roof), their windows, doors and roofs worn out, one protected, the night survey run: the unprotected one renewed in the usual colours ({}: door {}, roof {}), the protected one like for like ({}: door {}, roof {}); a delegate starting works on a protected house: {n1}; you: {n2}; painting it: {n3}; with the override: {}; protection lifted, works begin: {}",
            if plain_reset { "yes" } else { "NO" },
            p.door.as_ref().map_or("-", |x| x.name),
            p.roof.as_ref().map_or("-", |x| x.name),
            if kept_same { "yes" } else { "NO" },
            k.door.as_ref().map_or("-", |x| x.name),
            k.roof.as_ref().map_or("-", |x| x.name),
            if forced { "painted, the override in its history" } else { "NOT AS EXPECTED" },
            if lifted { "yes" } else { "NO" }
        ),
    );
    for l in s.look_lines(kept) {
        rep.samples.push(l);
    }
    if let Some(r) = s.condition_record(plain) {
        if let Some(e) = r
            .history
            .iter()
            .rev()
            .find(|e| e.text.contains("usual colours"))
        {
            rep.samples.push(format!("Record: {}", e.text));
        }
    }

    // 5. Mirroring.
    let mut w = small_world(SEED);
    let mut notes = Vec::new();
    let mut ok = true;
    let mut x = 180;
    for def in ["ec.shop_with_flat", "ec.pub", "ec.shop_with_flats"] {
        let front = m(x, 6);
        let r = w.submit(Command::PlaceBuilding {
            def: format!("{def}{MIRRORED}"),
            front,
            rot: 0,
        });
        let b = BuildingId(w.buildings.len() as u32 - 1);
        let plain_def = w.find_def(def).expect("catalogue");
        let flipped = r.is_ok()
            && w.mirrored(b)
            && w.buildings[b.index()]
                .accesses
                .iter()
                .zip(&plain_def.accesses)
                .all(|(a, d)| {
                    let p = w.graph.node(w.access(*a).node).pos;
                    p.x - front.x == -d.x
                });
        ok &= flipped;
        notes.push(format!(
            "{}: {}",
            plain_def.name,
            match &r {
                Ok(_) if flipped => "built mirrored, every door the other side".to_string(),
                Ok(_) => "built, but its doors are NOT mirrored".to_string(),
                Err(e) => format!("REFUSED: {e}"),
            }
        ));
        x += 40;
    }
    let symmetric: Vec<String> = crate::content::catalogue()
        .iter()
        .filter(|d| crate::looks::mirrored(d).is_err())
        .map(|d| d.id.to_string())
        .collect();
    let (r, n) = refused(
        &mut w,
        Command::PlaceBuilding {
            def: format!("ec.terrace_pair{MIRRORED}"),
            front: m(40, -10),
            rot: 0,
        },
        "nothing to mirror",
    );
    ok &= r;
    let d = day_of(w.tick);
    w.run_until(ec_sim_core::time::at(d + 2, 12, 0));
    let inv = w.check_invariants();
    ok &= inv.is_empty();
    check(
        &mut rep,
        "Buildings that are not the same both ways round can be built mirrored",
        ok,
        format!(
            "{}; {} catalogue buildings are the same both ways round and refused (the terrace pair: {n}); lived in for two days, every check holds: {}",
            notes.join("; "),
            symmetric.len(),
            if inv.is_empty() { "yes".to_string() } else { format!("NO {inv:?}") }
        ),
    );

    // 6. Saves.
    let mut g = regiongen::generate(SEED).expect("seed 52");
    let mut painted = 0;
    let homes: Vec<BuildingId> =
        g.w.places
            .iter()
            .filter(|p| p.kind == crate::model::PlaceKind::Home)
            .map(|p| p.building)
            .collect();
    let mut seen = std::collections::BTreeSet::new();
    for b in homes {
        if painted >= PAINTED || !seen.insert(b) {
            continue;
        }
        let cur = g.w.look_of(b).door.map(|d| d.name);
        let colour = if cur == Some("burgundy") {
            "sage"
        } else {
            "burgundy"
        };
        if g.w.submit(paint(b, Part::Door, colour, false)).is_ok() {
            painted += 1;
        }
    }
    let first = g.w.looks.list[0].building;
    let _ = g.w.submit(Command::ProtectBuilding {
        building: first,
        on: true,
    });
    let save = g.w.save_string();
    let chunk = crate::looks::save_chunk(&g.w).len();
    let back = World::load_string(&save);
    let round = back
        .as_ref()
        .is_ok_and(|b| b.looks == g.w.looks && b.state_hash() == g.w.state_hash());
    let mut bad = g.w.clone();
    bad.looks.list[0].door = Some(COLOURS.len() as u32);
    let damaged = World::load_string(&bad.save_string()).is_err();
    let none = !base.w.save_string().contains("\nlooks");
    let ok = round && damaged && none && chunk <= CHUNK_BYTES && painted == PAINTED;
    check(
        &mut rep,
        "Looks are saved small and come back the same",
        ok,
        format!(
            "seed {SEED} with {painted} doors painted and one building protected: opened {}; the looks part is {chunk} bytes (budget {CHUNK_BYTES}) of {} KB; a damaged one (an unknown colour) is {}; a world with nothing chosen saves no looks part: {}",
            if round { "the same" } else { "DIFFERENT" },
            save.len() / 1024,
            if damaged { "refused" } else { "ACCEPTED" },
            if none { "yes" } else { "NO" }
        ),
    );

    // 7. The journal.
    let mut j = small_world(SEED);
    let semi = by_def(&j, "ec.semi_house");
    let shop = by_def(&j, "ec.shop_with_flat");
    let ok1 = j.submit(paint(semi, Part::Walls, "ochre", false)).is_ok()
        && j.submit(Command::ProtectBuilding {
            building: shop,
            on: true,
        })
        .is_ok()
        && j.submit(Command::PlaceBuilding {
            def: format!("ec.pub{MIRRORED}"),
            front: m(60, -6),
            rot: 2,
        })
        .is_ok();
    let again = crate::regiongen_report::replay(SEED, &j);
    let ok = ok1 && again.looks == j.looks && again.state_hash() == j.state_hash();
    check(
        &mut rep,
        "The journal paints, protects and mirrors the same again",
        ok,
        format!(
            "a village painted, protected and a pub built mirrored, played again from its journal on a blank map: the same looks and the same world: {}",
            if ok { "yes" } else { "NO" }
        ),
    );

    // 8. Protection changes nothing else.
    let mut a = regiongen::generate(SEED).expect("seed 52");
    let b0 = regiongen::generate(SEED).expect("seed 52");
    let mut b = b0;
    let n = a.w.buildings.len();
    let mut protected = 0;
    for i in (0..n).step_by(5) {
        if a.w
            .submit(Command::ProtectBuilding {
                building: BuildingId(i as u32),
                on: true,
            })
            .is_ok()
        {
            protected += 1;
        }
    }
    let end = a.w.tick + 2 * TICKS_PER_DAY;
    a.w.run_until(end);
    b.w.run_until(end);
    let skip = ["looks", "journal", "condition"];
    let twin =
        a.w.hash_without(&skip) == b.w.hash_without(&skip) && a.w.state_hash() != b.w.state_hash();
    check(
        &mut rep,
        "Protecting buildings changes nothing else",
        twin,
        format!(
            "seed {SEED} with {protected} buildings protected and its twin with none, both lived in for two days: every part of the world but the looks, the journal and the buildings' records {} ({:016x} / {:016x})",
            if twin { "is the same" } else { "DIFFERS" },
            a.w.hash_without(&skip),
            b.w.hash_without(&skip)
        ),
    );

    // 9. The panels.
    let joined = rep.samples.join(" | ");
    let ok = !rep.samples.is_empty()
        && rep.samples.iter().any(|l| l.starts_with("Look: "))
        && rep.samples.iter().any(|l| l.starts_with("Protected"));
    check(
        &mut rep,
        "The panels say how a building looks and whether it is protected",
        ok,
        joined,
    );

    // 10. Quick and small.
    let w = &g.w;
    let t0 = Instant::now();
    let mut k = 0usize;
    for _ in 0..5 {
        for b in &w.buildings {
            k += w.look_of(b.id).walls.rgb[0] as usize;
        }
    }
    let per = t0.elapsed().as_nanos() / (5 * w.buildings.len().max(1)) as u128;
    std::hint::black_box(k);
    let ok = per <= LOOK_NS;
    check(
        &mut rep,
        "Quick and small (this container)",
        ok,
        format!(
            "one building's look, read {} times over seed {SEED}: {per} ns (budget {LOOK_NS}); {} colours in the palettes",
            5 * w.buildings.len(),
            COLOURS.len()
        ),
    );
    rep
}

/// A blank village of commands only: a street, a terrace pair, a shop
/// with a flat, a cottage and a semi, in Creative.
pub fn small_world(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(300, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("the street");
    for (def, x) in [
        ("ec.terrace_pair", 20),
        ("ec.shop_with_flat", 60),
        ("ec.cottage", 100),
        ("ec.semi_house", 140),
    ] {
        w.submit(Command::PlaceBuilding {
            def: def.into(),
            front: m(x, 6),
            rot: 0,
        })
        .unwrap_or_else(|e| panic!("{def}: {e}"));
    }
    w
}

/// The street for the game's pictures: `small_world`, a terrace of
/// three pairs with their doors painted, a mirrored shop beside the
/// plain one's twin, a pub re-roofed, and the cottage protected.
pub fn show_street() -> World {
    let mut w = small_world(52);
    let put = |w: &mut World, def: String, x: i64| -> BuildingId {
        w.submit(Command::PlaceBuilding {
            def,
            front: m(x, 6),
            rot: 0,
        })
        .unwrap_or_else(|e| panic!("{x}: {e}"));
        BuildingId(w.buildings.len() as u32 - 1)
    };
    let plain = put(&mut w, "ec.shop_with_flat".into(), 175);
    let mirrored = put(&mut w, format!("ec.shop_with_flat{MIRRORED}"), 195);
    let pub_ = put(&mut w, "ec.pub".into(), 230);
    let paint = |w: &mut World, b: BuildingId, part: Part, colour: &str| {
        let colour = colour_named(colour).expect("a colour");
        // Already that colour as built is fine.
        if let Err(e) = w.submit(Command::PaintBuilding {
            building: b,
            part,
            colour,
            force: false,
        }) {
            assert!(e.contains("already"), "{e}");
        }
    };
    let pair = by_def(&w, "ec.terrace_pair");
    paint(&mut w, pair, Part::Door, "Oxford blue");
    paint(&mut w, pair, Part::Walls, "buff brick");
    paint(&mut w, plain, Part::Door, "deep green");
    paint(&mut w, mirrored, Part::Door, "pillar-box red");
    paint(&mut w, mirrored, Part::Windows, "black");
    paint(&mut w, pub_, Part::Door, "burgundy");
    paint(&mut w, pub_, Part::Roof, "grey stone slate");
    let semi = by_def(&w, "ec.semi_house");
    paint(&mut w, semi, Part::Door, "sage");
    paint(&mut w, semi, Part::Windows, "anthracite grey");
    let cottage = by_def(&w, "ec.cottage");
    w.submit(Command::ProtectBuilding {
        building: cottage,
        on: true,
    })
    .expect("protected");
    w
}

pub fn by_def(w: &World, def: &str) -> BuildingId {
    BuildingId(
        w.building_defs
            .iter()
            .position(|d| d == def)
            .unwrap_or_else(|| panic!("no {def}")) as u32,
    )
}

pub fn markdown(r: &LooksReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 74: each building its own (register L1: colours, mirroring, protection)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str(&format!(
        "\n## Seed {SEED} as built\n\n| Walls and roof | Buildings |\n|---|---|\n"
    ));
    for (k, n) in &r.made {
        s.push_str(&format!("| {k} | {n} |\n"));
    }
    s.push_str("\n| Front door (homes) | Homes |\n|---|---|\n");
    for (k, n) in &r.doors {
        s.push_str(&format!("| {k} | {n} |\n"));
    }
    s.push_str("\n## The palettes\n\n| Colour | Suits |\n|---|---|\n");
    for c in COLOURS {
        let fits: Vec<&str> = c.fits.iter().map(|f| f.label()).collect();
        s.push_str(&format!("| {} | {} |\n", c.name, fits.join(", ")));
    }
    s.push_str("\n## What the panels say\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
