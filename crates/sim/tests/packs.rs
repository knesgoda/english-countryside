//! Section 43: content packs and their checks (T-13; SYS-21, SYS-23).

use ec_sim::content;
use ec_sim::packs::{self, check, length_mm};
use ec_sim::packs_report::*;
use ec_sim::world::{Command, World};
use std::sync::OnceLock;

/// The report's run, once for all tests.
fn report() -> &'static PacksReport {
    static R: OnceLock<PacksReport> = OnceLock::new();
    R.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("ec_packs_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        run_in(&dir)
    })
}

fn passed(name: &str) -> bool {
    report()
        .checks
        .iter()
        .find(|c| c.name.starts_with(name))
        .unwrap_or_else(|| panic!("no check `{name}`"))
        .pass
}

#[test]
fn the_example_pack_reads_and_its_buildings_are_lived_in() {
    let p = check(EXAMPLE, &[]).unwrap_or_else(|d| panic!("{}", packs::summary(&d)));
    assert_eq!(p.id, "custom.almshouses");
    assert_eq!(p.defs.len(), 3);
    let row = &p.defs[0];
    assert_eq!(row.def.width_mm, 24_000);
    assert_eq!(row.def.units.len(), 4);
    assert_eq!(row.style, "a row of almshouses under one long roof");
    // The copy keeps the cottage's door and changes its size.
    let cottage = &p.defs[1];
    assert_eq!(cottage.def.depth_mm, 8_500);
    assert_eq!(
        cottage.def.accesses,
        content::find("ec.cottage").unwrap().accesses
    );
    assert!(passed("The example pack is read and used"));
    assert!(passed("The pack's buildings are built and lived in"));
}

#[test]
fn the_games_own_homes_shops_workshops_and_pubs_pass_the_same_checks() {
    // A pack may copy any of them: so each must meet the rules packs meet.
    for d in content::catalogue() {
        let ok = d.units.iter().all(|u| {
            matches!(
                u.place,
                ec_sim::model::PlaceKind::Home
                    | ec_sim::model::PlaceKind::Shop
                    | ec_sim::model::PlaceKind::Workshop
                    | ec_sim::model::PlaceKind::Pub
            )
        });
        let text = pack(
            "custom.copies",
            1,
            &format!(
                "\nbuilding custom.copies.building.copy\nlike {}\nname Copy\n",
                d.id
            ),
        );
        let r = check(&text, &[]);
        assert_eq!(
            r.is_ok(),
            ok,
            "{}: {:?}",
            d.id,
            r.err().map(|e| packs::summary(&e))
        );
    }
}

#[test]
fn lengths_take_metres_and_millimetres_and_refuse_feet() {
    assert_eq!(length_mm("8.5 m"), Ok(8_500));
    assert_eq!(length_mm("850cm"), Ok(8_500));
    assert_eq!(length_mm("-6000mm"), Ok(-6_000));
    assert!(length_mm("20 ft")
        .unwrap_err()
        .contains("unsupported unit `ft`"));
    assert!(length_mm("8").unwrap_err().contains("no unit"));
    assert!(length_mm("8.0005 m").unwrap_err().contains("millimetre"));
}

#[test]
fn every_kind_of_bad_pack_is_refused_where_the_problem_is() {
    let rep = report();
    assert_eq!(rep.cases.len(), cases().len());
    for c in &rep.cases {
        assert!(c.refused, "{} was used: {}", c.what, c.said);
        assert!(
            c.named,
            "{}: the refusal did not name it: {}",
            c.what, c.said
        );
    }
    let said = |what: &str| &rep.cases.iter().find(|c| c.what == what).unwrap().said;
    assert!(
        said("a pack in a newer format").contains("format 2 is newer than this build reads (1)")
    );
    assert!(said("the example pack at an older version")
        .contains("only a newer version can replace it"));
    assert!(said("a width in feet").contains("unsupported unit `ft`"));
    assert!(said("a shop opening with negative stock").contains("negative stock"));
    assert!(passed("Every bad pack is refused"));
}

#[test]
fn a_refused_pack_changes_nothing() {
    let rep = report();
    for c in &rep.cases {
        assert!(c.unchanged, "{} changed the world", c.what);
    }
    assert!(passed("After the refusals the world runs on"));
}

#[test]
fn every_problem_is_listed_in_line_order() {
    let text = pack(
        "custom.t",
        1,
        "\nbuilding custom.t.building.a\nname A\nwidth 9 ft\ndepth 2 m\nfrom 900\nunit home people=0 label=\"x\"\n",
    );
    let d = check(&text, &[]).unwrap_err();
    let fields: Vec<&str> = d.iter().map(|x| x.field.as_str()).collect();
    assert_eq!(fields, ["width", "depth", "from", "unit people"], "{d:?}");
    assert!(d.windows(2).all(|w| w[0].line <= w[1].line));
}

#[test]
fn a_pack_copies_only_from_packs_it_requires() {
    let base = pack("custom.base", 1, &hut("custom.base", "shed"));
    let b = check(&base, &[]).unwrap();
    let copy = |req: &str| {
        pack(
            "custom.next",
            1,
            &format!("{req}\nbuilding custom.next.building.big\nlike custom.base.building.shed\nname Big\n"),
        )
    };
    let without = check(&copy(""), std::slice::from_ref(&b)).unwrap_err();
    assert!(
        packs::summary(&without).contains("does not require"),
        "{without:?}"
    );
    let with = check(&copy("requires custom.base 1"), std::slice::from_ref(&b)).unwrap();
    assert_eq!(with.defs[0].def.width_mm, 6_000);
    // A pack required at a newer version than in use is refused.
    let newer = check(&copy("requires custom.base 2"), &[b]).unwrap_err();
    assert!(packs::summary(&newer).contains("version 2 or later"));
}

#[test]
fn a_newer_version_keeps_standing_buildings_as_built() {
    assert!(passed("A newer version is taken up"));
    let rep = report();
    for kind in ["changes a standing building", "drops a standing building"] {
        let c = rep.cases.iter().find(|c| c.kind == kind).unwrap();
        assert!(c.refused && c.unchanged, "{kind}: {}", c.said);
    }
}

#[test]
fn a_pack_goes_only_when_nothing_stands_from_it_or_needs_it() {
    assert!(passed(
        "A pack goes only when nothing stands from it or needs it"
    ));
}

#[test]
fn saves_carry_their_packs_and_bad_saves_are_refused_untouched() {
    assert!(passed("A save carries its packs"));
    assert!(passed(
        "Saves a build cannot read are refused and left untouched"
    ));
    let rep = report();
    assert!(
        rep.saves
            .iter()
            .filter(|s| s.contains("refused (file untouched)"))
            .count()
            == 3
    );
    // The save round trip on its own.
    let w = World::load_string(&rep.save).unwrap();
    assert_eq!(w.packs.list.len(), 1);
    assert_eq!(w.save_string(), rep.save);
}

#[test]
fn older_saves_load_as_before_with_no_packs() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v9_s40_gateway.ecsave"
    );
    let w = World::load_from_path(std::path::Path::new(path)).unwrap();
    assert!(w.packs.list.is_empty());
    assert!(!w.save_string().lines().any(|l| l.starts_with("packs ")));
}

#[test]
fn a_pack_building_keeps_to_its_era() {
    assert!(passed("A pack's buildings keep to their era"));
}

#[test]
fn using_a_pack_is_journaled_and_replays() {
    let mut a = World::blank(7);
    a.submit(Command::UsePack {
        text: EXAMPLE.into(),
    })
    .unwrap();
    let journal: Vec<Command> = a.journal.iter().map(|j| j.command.clone()).collect();
    let mut b = World::blank(7);
    for c in journal {
        let _ = b.submit(c);
    }
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(b.all_defs().len(), content::catalogue().len() + 3);
}

#[test]
fn a_unit_needs_a_door_and_a_trade_needs_staff_and_a_goods_door() {
    let refused = |body: &str, want: &str| {
        let d = check(&pack("custom.t", 1, body), &[]).unwrap_err();
        assert!(packs::summary(&d).contains(want), "{want}: {d:?}");
    };
    let b = "\nbuilding custom.t.building.a\nname A\nwidth 8 m\ndepth 8 m\nfrom 1800\n";
    refused(
        &format!("{b}unit home people=2 label=\"Home\"\n"),
        "unit 1 has no door",
    );
    refused(
        &format!("{b}unit workshop label=\"Shop\"\ndoor public unit=1 x=0m y=0m label=\"d\"\n"),
        "nobody works in unit 1",
    );
    refused(
        &format!("{b}unit shop label=\"Shop\"\ndoor public unit=1 x=0m y=0m label=\"d\"\njob unit=1 title=\"Keeper\" from=08:00 to=17:00 days=all\n"),
        "it needs a service door",
    );
    refused(
        &format!(
            "{b}unit home people=2 label=\"Home\"\ndoor public unit=1 x=0m y=0m label=\"d\"\n"
        ),
        "a home's door is residential",
    );
    refused(
        &format!(
            "{b}unit home people=2 label=\"Home\"\ndoor residential unit=1 x=0m y=8m label=\"d\"\n"
        ),
        "must be on the front",
    );
    refused(
        &format!(
            "{b}unit home people=2 label=\"Home\"\ndoor residential unit=1 x=0m y=3m label=\"d\"\n"
        ),
        "is inside the building",
    );
    refused(
        &format!(
            "{b}unit home people=2 label=\"Home\"\ndoor residential unit=1 x=5m y=0m label=\"d\"\n"
        ),
        "is off the building",
    );
}

#[test]
fn a_pack_id_written_after_a_tab_is_still_the_same_pack() {
    // The checker splits `pack<TAB>id` like `pack id`; so must the lookup
    // that decides whether a pack replaces one in use.
    let tabbed = |version: u32, body: &str| {
        pack("custom.tabbed", version, body).replacen(
            "pack custom.tabbed",
            "pack\tcustom.tabbed",
            1,
        )
    };
    assert_eq!(
        packs::declared_id(&tabbed(1, "")).as_deref(),
        Some("custom.tabbed")
    );
    let mut w = World::blank(0xEC43_7AB1);
    let shed = hut("custom.tabbed", "shed");
    w.submit(Command::UsePack {
        text: tabbed(1, &shed),
    })
    .unwrap();
    // A newer version with the same buildings replaces it.
    let r = w.submit(Command::UsePack {
        text: tabbed(2, &shed),
    });
    assert!(r.is_ok(), "{r:?}");
    // A newer version with other buildings replaces it too, not beside it.
    let barn = hut("custom.tabbed", "barn");
    w.submit(Command::UsePack {
        text: tabbed(3, &barn),
    })
    .unwrap();
    let lines = w.pack_lines().join("\n");
    assert_eq!(lines.matches("custom.tabbed v").count(), 1, "{lines}");
    assert!(lines.contains("custom.tabbed v3"), "{lines}");
    // The same version again is refused.
    let again = w
        .submit(Command::UsePack {
            text: tabbed(3, &barn),
        })
        .unwrap_err();
    assert!(again.contains("only a newer version"), "{again}");
}
