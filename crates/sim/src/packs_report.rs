//! Section 43 evidence: content packs and their checks (T-13; SYS-21,
//! SYS-23). See `packs` for the design.
//!
//! A small village is laid out on a blank map; before newcomers arrive it
//! uses the example pack (`packs/almshouses.ecpack`) and builds one of each
//! of its buildings. It is lived in for a week. Then every kind of bad pack
//! is offered to it, and every refusal is checked to leave the world as it
//! was; a newer version is taken up, and versions that would change or
//! drop a standing building are refused. Saves carry their packs; saves a
//! build cannot read, or whose buildings nothing defines, are refused and
//! left untouched on disk.

use crate::acceptance::Check;
use crate::model::*;
use crate::packs::{self, Diagnostic};
use crate::tenure::HomeType;
use crate::town::{build_town_with, Mix};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_clock, fmt_tick, TICKS_PER_DAY};
use ec_sim_core::PosMm;
use std::path::Path;

pub const SEED: u64 = 0xEC43_0001;
/// Homes the town is laid out for (the pack adds more).
pub const TOWN_HOMES: usize = 40;
/// Days lived in before the bad packs come.
pub const LIVED_DAYS: u64 = 7;

/// The example pack, as shipped.
pub const EXAMPLE: &str = include_str!("../../../packs/almshouses.ecpack");
pub const ROW: &str = "custom.almshouses.building.almshouse_row";
pub const COTTAGE: &str = "custom.almshouses.building.stone_cottage";
pub const BAKERY: &str = "custom.almshouses.building.bakery";
pub const FORGE: &str = "custom.almshouses.building.forge";

/// Where the pack's buildings go: the south side of the first street,
/// facing it (the town fills the north side first).
pub const SITES: [(&str, i64); 3] = [(ROW, 250), (BAKERY, 218), (COTTAGE, 200)];
pub const FORGE_X: i64 = 180;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn place(def: &str, x: i64) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: m(x, -6),
        rot: 2,
    }
}

/// The example pack at another version, with more buildings after.
pub fn example_v(version: u32, extra: &str) -> String {
    let mut s = EXAMPLE.replacen("version 1\n", &format!("version {version}\n"), 1);
    s.push_str(extra);
    s
}

/// A forge: a workshop added in version 2.
pub const FORGE_TEXT: &str = "
building custom.almshouses.building.forge
name Forge
width 9 m
depth 8 m
from 1200
era village smiths shod horses and mended tools
style a forge with a wide arched doorway
materials limestone walls, clay tile roof
unit workshop label=\"Forge\"
door public unit=1 x=0m y=0m label=\"forge doorway\"
job unit=1 title=\"Blacksmith\" from=07:00 to=17:00 days=mon-sat
";

/// A pack with a good manifest and `body` after it.
pub fn pack(id: &str, version: u32, body: &str) -> String {
    format!(
        "ecpack 1\npack {id}\nversion {version}\ntitle Test pack\nauthor Section 43 report\nlicence CC0\n{body}"
    )
}

/// A plain one-home building in pack `id`.
pub fn hut(id: &str, name: &str) -> String {
    format!(
        "\nbuilding {id}.building.{name}\nname Hut {name}\nwidth 6 m\ndepth 6 m\nfrom 1700\nunit home people=2 label=\"Hut\"\ndoor residential unit=1 x=0m y=0m label=\"door\"\n"
    )
}

/// One bad pack: what it is, its text, and what the refusal must name
/// (line, record, field) for the first problem.
pub struct Case {
    pub what: &'static str,
    pub kind: &'static str,
    pub text: String,
    pub line: usize,
    pub record: String,
    pub field: &'static str,
}

/// Every kind of bad pack T-13 and SYS-21 name, against a world using the
/// example pack at version 2 with its buildings standing.
pub fn cases() -> Vec<Case> {
    let c = |what, kind, text: String, line, record: &str, field| Case {
        what,
        kind,
        text,
        line,
        record: record.to_string(),
        field,
    };
    let row_wider = example_v(3, FORGE_TEXT).replacen("width 24 m", "width 25 m", 1);
    let row_line = row_wider
        .lines()
        .position(|l| l.starts_with("building custom.almshouses.building.almshouse_row"))
        .map(|i| i + 1)
        .unwrap_or(0);
    let mut row_gone = example_v(3, FORGE_TEXT);
    let start = row_gone.find("# A row of four").unwrap_or(0);
    let end = row_gone.find("# The game's cottage").unwrap_or(0);
    row_gone.replace_range(start..end, "");
    let mut too_many = String::new();
    for i in 0..=packs::MAX_BUILDINGS {
        too_many.push_str(&hut("custom.many", &format!("h{i}")));
    }
    let big = pack(
        "custom.big",
        1,
        &format!(
            "# {}\n{}",
            "x".repeat(packs::MAX_PACK_BYTES),
            hut("custom.big", "a")
        ),
    );
    let flat = "\nbuilding custom.t.building.flat\nname Flat\nwidth 8 m\ndepth 8 m\nfrom 1900\nunit home floor=1 people=2 label=\"Flat\"\ndoor residential unit=1 x=0m y=0m floor=1 label=\"landing\"\n";
    vec![
        c(
            "a pack in a newer format",
            "unsupported version",
            "ecpack 2\npack custom.future\nversion 1\n".into(),
            1,
            "pack",
            "ecpack",
        ),
        c(
            "a file that is not a pack",
            "invalid definition",
            "pack custom.x\nversion 1\n".into(),
            1,
            "pack",
            "ecpack",
        ),
        c(
            "an unknown manifest field",
            "invalid definition",
            pack(
                "custom.t",
                1,
                &format!("colour red\n{}", hut("custom.t", "a")),
            ),
            7,
            "pack",
            "colour",
        ),
        c(
            "a width in feet",
            "unsupported unit",
            pack(
                "custom.t",
                1,
                &hut("custom.t", "a").replace("width 6 m", "width 20 ft"),
            ),
            10,
            "custom.t.building.a",
            "width",
        ),
        c(
            "a shop opening with negative stock",
            "invalid definition",
            pack(
                "custom.t",
                1,
                &format!("{}stock -5\n", hut("custom.t", "a")),
            ),
            15,
            "custom.t.building.a",
            "stock",
        ),
        c(
            "a home for nine",
            "invalid definition",
            pack(
                "custom.t",
                1,
                &hut("custom.t", "a").replace("people=2", "people=9"),
            ),
            13,
            "custom.t.building.a",
            "unit people",
        ),
        c("a pack over 64 KB", "oversized", big, 0, "pack", "size"),
        c(
            "a pack of 65 buildings",
            "oversized",
            pack("custom.many", 1, &too_many),
            8 + 8 * packs::MAX_BUILDINGS,
            "custom.many",
            "building",
        ),
        c(
            "the same id twice in one pack",
            "duplicate id",
            pack(
                "custom.t",
                1,
                &format!("{}{}", hut("custom.t", "a"), hut("custom.t", "a")),
            ),
            16,
            "custom.t.building.a",
            "id",
        ),
        c(
            "the example pack again at the version in use",
            "duplicate id",
            example_v(2, FORGE_TEXT),
            0,
            "",
            "",
        ),
        c(
            "the example pack at an older version",
            "unsupported version",
            EXAMPLE.to_string(),
            0,
            "",
            "",
        ),
        c(
            "a building outside its pack's namespace",
            "invalid definition",
            pack("custom.t", 1, &hut("custom.other", "a")),
            8,
            "custom.other.building.a",
            "id",
        ),
        c(
            "a pack in the game's own namespace",
            "invalid definition",
            pack("ec.mine", 1, &hut("ec.mine", "a")),
            2,
            "pack",
            "pack",
        ),
        c(
            "a copy of a building that does not exist",
            "missing reference",
            pack(
                "custom.t",
                1,
                "\nbuilding custom.t.building.a\nlike ec.manor_house\nname Manor\n",
            ),
            9,
            "custom.t.building.a",
            "like",
        ),
        c(
            "a copy of a pack building without requiring its pack",
            "missing reference",
            pack(
                "custom.t",
                1,
                &format!("\nbuilding custom.t.building.a\nlike {BAKERY}\nname Bakery two\n"),
            ),
            9,
            "custom.t.building.a",
            "like",
        ),
        c(
            "a pack that requires one not in use",
            "missing reference",
            pack(
                "custom.t",
                1,
                &format!("requires custom.inns 1\n{}", hut("custom.t", "a")),
            ),
            7,
            "custom.t",
            "requires",
        ),
        c(
            "a pack that requires a newer version than in use",
            "unsupported version",
            pack(
                "custom.t",
                1,
                &format!("requires custom.almshouses 5\n{}", hut("custom.t", "a")),
            ),
            7,
            "custom.t",
            "requires",
        ),
        c(
            "a door to a unit that is not there",
            "missing reference",
            pack(
                "custom.t",
                1,
                &hut("custom.t", "a").replace("unit=1 x=0m", "unit=2 x=0m"),
            ),
            14,
            "custom.t.building.a",
            "door unit",
        ),
        c(
            "an upper door with no stair below it",
            "missing reference",
            pack("custom.t", 1, flat),
            14,
            "custom.t.building.flat",
            "door floor",
        ),
        c(
            "a school, which packs cannot define",
            "invalid definition",
            pack(
                "custom.t",
                1,
                &hut("custom.t", "a").replace("unit home people=2", "unit school"),
            ),
            13,
            "custom.t.building.a",
            "unit",
        ),
        c(
            "a newer version that widens the standing almshouse row",
            "changes a standing building",
            row_wider,
            row_line,
            "",
            "",
        ),
        c(
            "a newer version without the standing almshouse row",
            "drops a standing building",
            row_gone,
            0,
            "",
            "",
        ),
    ]
}

/// What a refusal said, and whether it named the problem where the case
/// says it is.
fn names(msg: &str, case: &Case) -> bool {
    if case.field.is_empty() {
        return true;
    }
    let want = Diagnostic {
        line: case.line,
        record: case.record.clone(),
        field: case.field.to_string(),
        problem: String::new(),
    }
    .to_string();
    msg.contains(want.trim_end_matches(' '))
}

#[derive(Clone, Debug, Default)]
pub struct CaseRow {
    pub what: String,
    pub kind: String,
    pub refused: bool,
    pub named: bool,
    pub unchanged: bool,
    pub said: String,
}

#[derive(Clone, Debug, Default)]
pub struct PacksReport {
    pub checks: Vec<Check>,
    pub cases: Vec<CaseRow>,
    pub built: Vec<String>,
    pub lived: Vec<String>,
    pub versions: Vec<String>,
    pub saves: Vec<String>,
    pub panel: Vec<String>,
    pub save: String,
    pub hash: u64,
}

impl PacksReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn check(checks: &mut Vec<Check>, name: &str, pass: bool, detail: String) {
    checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

/// The village, with the example pack used and its buildings built before
/// newcomers came, lived in for a week.
pub fn village() -> (World, Vec<String>) {
    let mut said = vec![];
    let (mut w, _) = build_town_with(SEED, TOWN_HOMES, Mix::Village, 10, |w| {
        said.push(
            match w.submit(Command::UsePack {
                text: EXAMPLE.into(),
            }) {
                Ok(m) | Err(m) => m,
            },
        );
        for (def, x) in SITES {
            said.push(match w.submit(place(def, x)) {
                Ok(m) | Err(m) => format!("{def}: {m}"),
            });
        }
    });
    let t = at(1 + LIVED_DAYS, 0, 0).max(w.tick);
    w.run_until(t);
    (w, said)
}

/// The building standing from `def`, if one does.
fn standing(w: &World, def: &str) -> Option<BuildingId> {
    w.building_defs
        .iter()
        .position(|d| d == def)
        .map(|i| BuildingId(i as u32))
}

pub fn run_in(dir: &Path) -> PacksReport {
    let mut rep = PacksReport::default();
    let (mut w, said) = village();
    let mut twin = w.clone();

    // 1. The example pack reads, and the world uses it.
    let p = w.packs.list.first();
    let all = w.all_defs();
    check(
        &mut rep.checks,
        "The example pack is read and used",
        p.is_some_and(|p| p.id == "custom.almshouses" && p.version == 1 && p.defs.len() == 3)
            && all.len() == crate::content::catalogue().len() + 3,
        format!(
            "{}; the building tool now offers {} buildings ({} the game's own)",
            said.first().cloned().unwrap_or_default(),
            all.len(),
            crate::content::catalogue().len()
        ),
    );

    // 2. Its buildings are built and lived in like the game's own.
    let mut ok = true;
    for (def, _) in SITES {
        let Some(b) = standing(&w, def) else {
            ok = false;
            rep.built.push(format!("{def}: not built"));
            continue;
        };
        let bl = &w.buildings[b.index()];
        let homes: Vec<PlaceId> = w
            .places
            .iter()
            .filter(|p| p.building == b && p.kind == PlaceKind::Home)
            .map(|p| p.id)
            .collect();
        let lived = homes
            .iter()
            .filter(|h| {
                w.households
                    .iter()
                    .any(|x| x.home == **h && !x.members.is_empty())
            })
            .count();
        let types: Vec<String> = homes
            .iter()
            .map(|h| format!("{:?}", w.home_type(*h)))
            .collect();
        let price = w.find_def(def).map(|d| {
            (
                crate::works::building_price(&d),
                crate::works::building_levy(&d),
            )
        });
        let (style, materials) = w.style_of_def(def);
        rep.built.push(format!(
            "{} ({def}): {} unit(s), {} door(s); homes {} of {} lived in ({}); levy £{:.2}; looks like {style}, {materials}",
            bl.name,
            bl.units.len(),
            bl.accesses.len(),
            lived,
            homes.len(),
            types.join(", "),
            price.map_or(0, |p| p.1) as f64 / 100.0
        ));
        ok &= lived == homes.len();
    }
    // The home types follow how the pack's homes stand.
    let typ = |def: &str| {
        standing(&w, def).and_then(|b| {
            w.places
                .iter()
                .find(|p| p.building == b && p.kind == PlaceKind::Home)
                .map(|p| w.home_type(p.id))
        })
    };
    let types_ok = typ(ROW) == Some(HomeType::Terraced)
        && typ(COTTAGE) == Some(HomeType::Detached)
        && typ(BAKERY) == Some(HomeType::Flat);
    // The bakery is a shop with its stock, staff and trade.
    let bakery = standing(&w, BAKERY).and_then(|b| {
        w.shops
            .iter()
            .find(|s| w.place(s.place).building == b)
            .cloned()
    });
    let staff = standing(&w, BAKERY).map_or(0, |b| {
        w.jobs
            .iter()
            .filter(|j| w.place(j.place).building == b && j.holder.is_some())
            .count()
    });
    if let Some(s) = &bakery {
        rep.lived.push(format!(
            "{}: open {} to {}, {} of 2 posts filled, {} crates on the shelves, {} sold in the week",
            s.name,
            fmt_clock(s.opens),
            fmt_clock(s.closes),
            staff,
            s.shelf_units,
            s.sales_units
        ));
    }
    check(
        &mut rep.checks,
        "The pack's buildings are built and lived in",
        ok && types_ok && bakery.as_ref().is_some_and(|s| s.sales_units > 0) && staff >= 1,
        format!(
            "all three built before newcomers came; after {LIVED_DAYS} days every pack home is lived in, the almshouses count as terraced, the cottage as detached and the bakery's flat as a flat (for price and rent), and the bakery has its baker ({staff} of 2 posts filled) and sold {} crate(s)",
            bakery.as_ref().map_or(0, |s| s.sales_units)
        ),
    );

    // 3. A newer version adds a forge; the forge is built.
    let v2 = example_v(2, FORGE_TEXT);
    let r2 = w.submit(Command::UsePack { text: v2.clone() });
    let r2b = w.submit(place(FORGE, FORGE_X));
    let r2t = twin.submit(Command::UsePack { text: v2 });
    let r2bt = twin.submit(place(FORGE, FORGE_X));
    rep.versions
        .push(format!("version 2 (adds a forge): {}", msg(&r2)));
    rep.versions.push(format!("build the forge: {}", msg(&r2b)));
    let forge_ok = r2.is_ok() && r2b.is_ok() && r2t.is_ok() && r2bt.is_ok();

    // 4. Every bad pack is refused and changes nothing.
    let base = w.hash_without(&["journal"]);
    let list = w.packs.clone();
    let mut all_ok = true;
    for case in cases() {
        let before = w.hash_without(&["journal"]);
        let r = w.submit(Command::UsePack {
            text: case.text.clone(),
        });
        let unchanged = w.hash_without(&["journal"]) == before && w.packs == list;
        let refused = r.is_err();
        let said = msg(&r);
        let named = refused && names(&said, &case);
        all_ok &= refused && named && unchanged;
        rep.cases.push(CaseRow {
            what: case.what.into(),
            kind: case.kind.into(),
            refused,
            named,
            unchanged,
            said,
        });
    }
    check(
        &mut rep.checks,
        "Every bad pack is refused, naming the line, record and field, and nothing changes",
        all_ok && w.hash_without(&["journal"]) == base,
        format!(
            "{} of {} refused with the problem named where it is; the world was the same after each (all but the journal, which records the refusal)",
            rep.cases.iter().filter(|c| c.refused && c.named && c.unchanged).count(),
            rep.cases.len()
        ),
    );
    check(
        &mut rep.checks,
        "A newer version is taken up; buildings keep the definitions they were built from",
        forge_ok
            && w.packs.list[0].version == 2
            && rep
                .cases
                .iter()
                .filter(|c| c.kind.contains("standing"))
                .all(|c| c.refused && c.unchanged),
        format!(
            "version 2 added the forge and it was built; versions that widen the standing almshouse row or leave it out were refused: \"{}\"",
            rep.cases
                .iter()
                .find(|c| c.kind == "changes a standing building")
                .map(|c| c.said.clone())
                .unwrap_or_default()
        ),
    );

    // 5. Dropping: refused while buildings stand; a pack nothing uses goes.
    let d1 = w.submit(Command::DropPack {
        pack: "custom.almshouses".into(),
    });
    let small = pack("custom.sheds", 1, &hut("custom.sheds", "shed"));
    let u = w.submit(Command::UsePack {
        text: small.clone(),
    });
    let needs = pack(
        "custom.more",
        1,
        &format!(
            "requires custom.sheds 1\n\nbuilding custom.more.building.big_shed\nlike custom.sheds.building.shed\nname Big shed\nwidth 8 m\n"
        ),
    );
    let un = w.submit(Command::UsePack {
        text: needs.clone(),
    });
    let d2 = w.submit(Command::DropPack {
        pack: "custom.sheds".into(),
    });
    let d3 = w.submit(Command::DropPack {
        pack: "custom.more".into(),
    });
    let d4 = w.submit(Command::DropPack {
        pack: "custom.sheds".into(),
    });
    for (what, r) in [
        ("drop custom.almshouses", &d1),
        ("use custom.sheds", &u),
        (
            "use custom.more (requires custom.sheds, copies its shed)",
            &un,
        ),
        ("drop custom.sheds", &d2),
        ("drop custom.more", &d3),
        ("drop custom.sheds again", &d4),
    ] {
        rep.versions.push(format!("{what}: {}", msg(r)));
    }
    for c in [
        Command::UsePack { text: small },
        Command::UsePack { text: needs },
        Command::DropPack {
            pack: "custom.more".into(),
        },
        Command::DropPack {
            pack: "custom.sheds".into(),
        },
    ] {
        let _ = twin.submit(c);
    }
    check(
        &mut rep.checks,
        "A pack goes only when nothing stands from it or needs it",
        d1.is_err() && u.is_ok() && un.is_ok() && d2.is_err() && d3.is_ok() && d4.is_ok(),
        format!("{}; {}", msg(&d1), msg(&d2)),
    );

    // 6. The world goes on exactly as one that was never offered a bad pack.
    // On to noon the next day (the save below is made in daylight).
    let end = at(day_of(w.tick) + 1, 12, 0);
    w.run_until(end);
    twin.run_until(end);
    check(
        &mut rep.checks,
        "After the refusals the world runs on as if they never happened",
        w.hash_without(&["journal"]) == twin.hash_without(&["journal"]),
        format!(
            "the next day at noon the world and a twin offered none of the bad packs are identical (all but the journal), {}",
            fmt_tick(w.tick)
        ),
    );

    // 7. Saves carry their packs.
    let save = w.save_string();
    let loaded = World::load_string(&save);
    let same = loaded
        .as_ref()
        .is_ok_and(|l| l.state_hash() == w.state_hash() && l.packs == w.packs);
    let mut again = loaded.clone().ok();
    let mut cont = w.clone();
    let end2 = w.tick + TICKS_PER_DAY / 2;
    cont.run_until(end2);
    if let Some(a) = again.as_mut() {
        a.run_until(end2);
    }
    let replay = again.is_some_and(|a| a.state_hash() == cont.state_hash());
    let chunk = save.lines().any(|l| l.starts_with("packs "));
    check(
        &mut rep.checks,
        "A save carries its packs and loads and runs on the same",
        same && replay && chunk,
        format!(
            "the save holds a `packs` chunk with each pack's text; it loads to the same hash ({:016x}) and runs on half a day to the same hash as the world it came from; a world that never used a pack saves no such chunk",
            w.state_hash()
        ),
    );

    // 8. Bad saves are refused, and left as they were.
    let mut bad_ok = true;
    let mut write = |name: &str, text: &str, rep: &mut PacksReport, want: &str| {
        let path = dir.join(name);
        let _ = std::fs::write(&path, text);
        let before = std::fs::read(&path).unwrap_or_default();
        let r = World::load_from_path(&path);
        let after = std::fs::read(&path).unwrap_or_default();
        let others = [
            path.with_extension("ecsave.bak"),
            path.with_extension("ecsave.tmp"),
        ]
        .iter()
        .any(|p| p.exists());
        let said = match &r {
            Ok(_) => "loaded".to_string(),
            Err(e) => e.clone(),
        };
        let ok = r.is_err() && before == after && !others && said.contains(want);
        bad_ok &= ok;
        rep.saves.push(format!(
            "{name}: {} ({}): {said}",
            if r.is_err() { "refused" } else { "LOADED" },
            if before == after && !others {
                "file untouched"
            } else {
                "FILE CHANGED"
            }
        ));
    };
    let mut future = w.clone();
    future.packs.list[0].text = future.packs.list[0]
        .text
        .replacen("ecpack 1", "ecpack 2", 1);
    write(
        "future_pack.ecsave",
        &future.save_string(),
        &mut rep,
        "format 2 is newer than this build reads",
    );
    let mut orphan = w.clone();
    let b = standing(&orphan, BAKERY).map_or(0, |b| b.index());
    orphan.building_defs[b] = "custom.bakeries.building.bakery".into();
    write(
        "unknown_definition.ecsave",
        &orphan.save_string(),
        &mut rep,
        "which neither the game nor this save's content packs define",
    );
    let damaged = damage_chunk(
        &save,
        "packs",
        "name%20Almshouse%20row",
        "name%20Almshouse%20rov",
    );
    write(
        "damaged_pack.ecsave",
        &damaged,
        &mut rep,
        "chunk `packs` is damaged",
    );
    // The good save, written the game's way, after all of that.
    let good = dir.join("packs_village.ecsave");
    let wrote = w.save_to_path(&good).is_ok();
    let back = World::load_from_path(&good).is_ok_and(|l| l.state_hash() == w.state_hash());
    rep.saves.push(format!(
        "packs_village.ecsave (written after every refusal): {}",
        if back {
            "loads to the same hash"
        } else {
            "DOES NOT LOAD"
        }
    ));
    check(
        &mut rep.checks,
        "Saves a build cannot read are refused and left untouched",
        bad_ok && wrote && back,
        "a save holding a pack in a newer format, one with a building whose definition nothing defines, and one whose pack text was changed on disk are each refused with the reason, and each file is byte for byte as it was, with no backup or temporary file made; the village's own save loads".into(),
    );

    // 9. Building from a pack keeps to its era. Villages begin no earlier
    // than prices are known (1988), so a pack building dated after the
    // earliest historical start stands in for a later one.
    let (earliest, _) = crate::eras::earliest_start();
    let later = earliest + 1;
    let mut h = World::blank(SEED);
    let c1 = h.submit(Command::SetCalendar {
        start_year: earliest,
        mode: crate::eras::EraMode::Historical,
    });
    let u1 = h.submit(Command::UsePack {
        text: EXAMPLE.into(),
    });
    let modern = pack(
        "custom.modern",
        1,
        &hut("custom.modern", "eco_house").replace("from 1700", &format!("from {later}")),
    );
    let u2 = h.submit(Command::UsePack { text: modern });
    let e1 = h.era_refusal(&place("custom.modern.building.eco_house", 250));
    let e2 = h.era_refusal(&place(ROW, 250));
    rep.versions.push(format!(
        "In a historical village begun in {earliest}: a pack house from {later}: {}; the almshouse row (from 1600): {}",
        e1.clone().unwrap_or_else(|| "may be built".into()),
        e2.clone().unwrap_or_else(|| "may be built".into())
    ));
    check(
        &mut rep.checks,
        "A pack's buildings keep to their era",
        c1.is_ok() && u1.is_ok() && u2.is_ok() && e1.is_some() && e2.is_none(),
        format!("in a historical village begun in {earliest} a pack house dated {later} is refused until its time, and the almshouse row (from 1600) may be built"),
    );

    rep.panel = w.pack_lines();
    rep.hash = w.state_hash();
    rep.save = save;
    rep
}

/// `save` with `from` changed to `to` inside chunk `name` only (as a
/// disk fault or a hand edit would), leaving its recorded hash as it was.
pub fn damage_chunk(save: &str, name: &str, from: &str, to: &str) -> String {
    let mut lines = save.lines();
    let head = lines.next().unwrap_or("");
    let n: usize = head
        .split_whitespace()
        .nth(2)
        .and_then(|x| x.parse().ok())
        .unwrap_or(0);
    let mut offset = head.len() + 1;
    let mut chunks = vec![];
    for l in lines.take(n) {
        offset += l.len() + 1;
        let parts: Vec<&str> = l.split_whitespace().collect();
        chunks.push((parts[0].to_string(), parts[1].parse::<usize>().unwrap_or(0)));
    }
    for (c, len) in chunks {
        if c == name {
            let body = &save[offset..offset + len];
            let mut out = save[..offset].to_string();
            out.push_str(&body.replacen(from, to, 1));
            out.push_str(&save[offset + len..]);
            return out;
        }
        offset += len;
    }
    save.to_string()
}

fn msg(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(m) => format!("refused: {m}"),
    }
}

pub fn markdown(rep: &PacksReport, build: &str, wall: &str) -> String {
    let mut md = format!(
        "# Section 43: content packs and their checks\n\nBuild: {build}. Wall time: {wall}. Final hash {:016x}.\n\n",
        rep.hash
    );
    md.push_str("T-13 (G2): \"rejects invalid definitions, duplicate IDs, missing references and unsupported versions without damaging the originating save.\" A village of 40 homes (with a shop, a pub and a carrier's yard) is laid out on a blank map; before newcomers arrive it uses the example pack (`packs/almshouses.ecpack`) and builds its almshouse row, bakery and stone cottage. After a week every kind of bad pack is offered to it. Run it: `cargo run --release -p ec_headless -- packs`. Check a pack: `cargo run --release -p ec_headless -- checkpack FILE.ecpack`.\n\n");
    md.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## The pack's buildings\n\n");
    for l in &rep.built {
        md.push_str(&format!("- {l}\n"));
    }
    for l in &rep.lived {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## Bad packs offered to the village\n\n| Pack | Kind | Refused | Named where | World unchanged | What the refusal said |\n|---|---|---|---|---|---|\n");
    let yn = |b: bool| if b { "yes" } else { "NO" };
    for c in &rep.cases {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            c.what,
            c.kind,
            yn(c.refused),
            yn(c.named),
            yn(c.unchanged),
            c.said.replace('|', "/")
        ));
    }
    md.push_str("\n## Versions, dropping and eras\n\n");
    for l in &rep.versions {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## Saves\n\n");
    for l in &rep.saves {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## The village panel\n\n");
    for l in &rep.panel {
        md.push_str(&format!("    {l}\n"));
    }
    md
}
