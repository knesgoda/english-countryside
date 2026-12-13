//! Section 58 report: a keep built from pieces, and the map's ruined castle
//! restored (T-03 at G4): `ec_headless castles`.

use crate::acceptance::Check;
use crate::castle::{Design, Job, Kind, Plan, Spec, Work, PHASES, STARTER_NAME};
use crate::geo::EdgeKind;
use crate::placement::EditHistory;
use crate::playtest::Preset;
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

/// Where the ruin stands: north of the hamlet's road, its gate 24 m from it.
pub const RUIN_AT: PosMm = PosMm::new(240_000, 50_000, 0);
/// The new keep's door, south of the road.
pub const KEEP_DOOR: PosMm = PosMm::new(330_000, -8_000, 0);

#[derive(Clone, Debug, Default)]
pub struct CastleReport {
    pub checks: Vec<Check>,
    /// Panels shown in the report.
    pub panels: Vec<(String, Vec<String>)>,
}

impl CastleReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut CastleReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

fn mm(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The hamlet at the G3 session's start, in a preset.
pub fn hamlet(preset: Preset) -> World {
    crate::t11g3::start(preset).0.w
}

/// The new keep: 14 by 12 m, 18 m high, its door to the road; battlements.
pub fn keep_design() -> Design {
    Design {
        name: "Mill Hill Keep".into(),
        pieces: vec![
            Spec::new(
                Kind::Keep,
                KEEP_DOOR,
                PosMm::new(KEEP_DOOR.x, KEEP_DOOR.y - 14_000, 0),
                12_000,
                18_000,
            ),
            Spec::battlements(0, 1_800),
        ],
    }
}

/// A tower beside the new keep, and its battlements.
pub fn keep_tower() -> Spec {
    Spec::new(
        Kind::Tower,
        PosMm::new(KEEP_DOOR.x + 10_000, KEEP_DOOR.y - 10_000, 0),
        PosMm::new(KEEP_DOOR.x + 10_000, KEEP_DOOR.y - 10_000, 0),
        6_000,
        15_000,
    )
}

/// The plan: make safe what stands, repair the north wall, restore the
/// keep and the gatehouse with their battlements.
pub fn plan(w: &World) -> Plan {
    let c = &w.castles.list[0];
    let restore = [0u32, 9, 11, 12];
    let jobs = (0..c.pieces.len() as u32)
        .filter_map(|i| {
            let work = if restore.contains(&i) {
                Work::Restore
            } else if i == 7 {
                Work::Repair
            } else if c.pieces[i as usize].standing_mm() > 0 {
                Work::Consolidate
            } else {
                return None;
            };
            Some(Job { piece: i, work })
        })
        .collect();
    Plan {
        castle: 0,
        jobs,
        instant: false,
    }
}

/// The hamlet with its ruin and a footpath through the gatehouse.
pub fn ruin_world(preset: Preset) -> World {
    let mut w = hamlet(preset);
    w.submit(Command::FoundRuin { at: RUIN_AT })
        .expect("the ruin");
    w
}

/// Runs until the castle's works are done (or `days` days pass).
pub fn run_works(w: &mut World, days: u64) {
    let end = w.tick + days * TICKS_PER_DAY;
    while w.tick < end && w.castles.list.iter().any(|c| c.works.is_some()) {
        let t = w.tick;
        w.run_until(t + TICKS_PER_DAY / 4);
    }
}

fn refused(w: &World, c: Command, want: &str) -> (bool, String) {
    let mut t = w.clone();
    let h = w.state_hash();
    let r = t.submit(c);
    t.journal.clear();
    let mut u = w.clone();
    u.journal.clear();
    let same = t.save_string() == u.save_string();
    match r {
        Err(why) => (why.contains(want) && same && w.state_hash() == h, why),
        Ok(m) => (false, format!("accepted: {m}")),
    }
}

pub fn run() -> CastleReport {
    let mut r = CastleReport::default();

    // 1. A keep built from pieces, then a tower and battlements added.
    let mut w = hamlet(Preset::Creative);
    let built = w.submit(Command::BuildCastle {
        design: keep_design(),
    });
    let tower = w.submit(Command::AddCastlePiece {
        castle: 0,
        piece: keep_tower(),
    });
    let crown = w.submit(Command::AddCastlePiece {
        castle: 0,
        piece: Spec::battlements(2, 1_800),
    });
    let names: Vec<String> = w
        .castles
        .list
        .first()
        .map(|c| c.pieces.iter().map(|p| p.spec.name.clone()).collect())
        .unwrap_or_default();
    let ok = built.is_ok()
        && tower.is_ok()
        && crown.is_ok()
        && names
            == [
                "the keep",
                "battlements on the keep",
                "the tower",
                "battlements on the tower",
            ];
    check(
        &mut r,
        "A keep is built from pieces, and a tower and its battlements added to it, each paid as public works",
        ok,
        format!("{built:?}; {tower:?}; {crown:?}; pieces {names:?}"),
    );
    let hist = w.castle_history(0);
    check(
        &mut r,
        "A new keep's record says when it was really built: the style is a look, not a claim to age",
        hist.first()
            .is_some_and(|h| h.contains("built new, in a medieval style"))
            && w.castles.list[0].new_build,
        hist.join(" | "),
    );
    r.panels
        .push(("Mill Hill Keep (built new)".into(), w.castle_survey(0)));

    // 2. Pieces that cannot be built are refused, and say why.
    let base = hamlet(Preset::Creative);
    let d = |pieces: Vec<Spec>| Command::BuildCastle {
        design: Design {
            name: "Test".into(),
            pieces,
        },
    };
    let k = |a: PosMm, b: PosMm| Spec::new(Kind::Keep, a, b, 12_000, 18_000);
    let t = |c: PosMm, d_mm: i64| Spec::new(Kind::Tower, c, c, d_mm, 12_000);
    let wall = |a: PosMm, b: PosMm, th: i64, h: i64| Spec::new(Kind::Wall, a, b, th, h);
    let hall = Spec::new(Kind::Hall, mm(330, -8), mm(330, -26), 8_000, 9_000);
    let cases: Vec<(&str, Command, &str)> = vec![
        (
            "battlements on a hall",
            d(vec![hall.clone(), Spec::battlements(0, 1_800)]),
            "has a pitched roof",
        ),
        (
            "a curtain wall with a free end",
            d(vec![
                t(mm(330, -15), 8_000),
                wall(mm(330, -15), mm(355, -15), 2_500, 8_000),
            ]),
            "end stands free",
        ),
        (
            "a curtain wall too tall for its thickness",
            d(vec![
                t(mm(330, -15), 8_000),
                t(mm(360, -15), 8_000),
                wall(mm(330, -15), mm(360, -15), 1_500, 12_000),
            ]),
            "a curtain wall 1.5 m thick stands at most 9 m high",
        ),
        (
            "a keep taller than twice its width",
            d(vec![Spec::new(
                Kind::Keep,
                KEEP_DOOR,
                mm(330, -22),
                12_000,
                30_000,
            )]),
            "a keep 12 m across stands at most 24 m high",
        ),
        (
            "a gatehouse in no wall",
            d(vec![
                k(KEEP_DOOR, mm(330, -22)),
                Spec::new(Kind::Gatehouse, mm(350, -8), mm(350, -20), 10_000, 10_000),
            ]),
            "stands in no curtain wall",
        ),
        (
            "walls with no gatehouse",
            d(vec![
                t(mm(330, -15), 8_000),
                t(mm(360, -15), 8_000),
                wall(mm(330, -15), mm(360, -15), 2_500, 8_000),
            ]),
            "the walls have no way in",
        ),
        (
            "a hall that runs into the keep",
            d(vec![
                k(KEEP_DOOR, mm(330, -22)),
                Spec::new(Kind::Hall, mm(336, -10), mm(336, -30), 8_000, 9_000),
            ]),
            "The keep runs into the hall",
        ),
        (
            "a tower too wide",
            d(vec![t(mm(330, -15), 20_000)]),
            "a tower is 5 m to 16 m across; this one is 20 m",
        ),
        (
            "a keep nobody could get into",
            d(vec![k(mm(330, -120), mm(330, -134))]),
            "nobody could get in",
        ),
        (
            "battlements on a tower that is not there",
            d(vec![
                k(KEEP_DOOR, mm(330, -22)),
                Spec::battlements(5, 1_800),
            ]),
            "battlements need a piece under them",
        ),
    ];
    let mut bad = Vec::new();
    let mut said = Vec::new();
    for (what, c, want) in cases {
        let (ok, why) = refused(&base, c, want);
        said.push(format!("{what}: {why}"));
        if !ok {
            bad.push(format!("{what}: {why}"));
        }
    }
    // On a house.
    let house = base.graph.footprints[0].clone();
    let mid = PosMm::new((house.min.x + house.max.x) / 2, house.max.y, 0);
    let (ok, why) = refused(
        &base,
        d(vec![k(mid, PosMm::new(mid.x, mid.y - 14_000, 0))]),
        &format!(
            "would stand on {}",
            base.buildings[house.building.index()].name
        ),
    );
    said.push(format!("a keep on a house: {why}"));
    if !ok {
        bad.push(why);
    }
    check(
        &mut r,
        "Invalid pieces are refused with the rule they break, and nothing changes",
        bad.is_empty(),
        if bad.is_empty() {
            format!(
                "{} refusals, each naming the piece and its rule",
                said.len()
            )
        } else {
            bad.join(" | ")
        },
    );
    r.panels.push(("Refusals".into(), said));

    // 3. The ruin, surveyed.
    let mut w = ruin_world(Preset::Management);
    let survey = w.castle_survey(0);
    let c = &w.castles.list[0];
    let unsafe_n = c.pieces.iter().filter(|p| p.unsafe_).count();
    let ok = survey.iter().any(|l| l.contains("built about 1280"))
        && survey.iter().any(|l| l.contains("unsafe: loose masonry"))
        && survey
            .iter()
            .any(|l| l.contains("Way in: the gatehouse") && l.contains("nobody can be let in"))
        && survey.iter().any(|l| l.starts_with("Uses:"))
        && survey.iter().any(|l| l.contains("restore £"))
        && c.original_pm() == 1000
        && unsafe_n == 3;
    check(
        &mut r,
        "The ruin's survey gives each piece's condition, what survives, the way in, the uses it could take and what each kind of work would cost and take",
        ok,
        format!(
            "{}% of the design stands, all original; {unsafe_n} pieces unsafe",
            c.standing_pm() / 10
        ),
    );
    r.panels
        .push((format!("{STARTER_NAME}: the survey"), survey));

    // 4. Nothing may be built through it; a footpath may enter by the gate.
    let road = w.clone().submit(Command::BuildRoad {
        a: mm(200, 50),
        b: mm(280, 50),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    });
    let path = w.submit(Command::BuildRoad {
        a: mm(240, 0),
        b: mm(240, 40),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    });
    check(
        &mut r,
        "A street through the castle is refused; a footpath may enter by the gatehouse",
        road.as_ref()
            .is_err_and(|e| e.contains("would run through") && e.contains(STARTER_NAME))
            && path.is_ok(),
        format!("street: {road:?}; footpath: {path:?}"),
    );

    // 5. The preview changes nothing; a plan the parish cannot pay is
    // refused; the chosen plan is previewed.
    let whole = Plan {
        castle: 0,
        jobs: (0..w.castles.list[0].pieces.len() as u32)
            .map(|i| Job {
                piece: i,
                work: Work::Restore,
            })
            .collect(),
        instant: false,
    };
    let before = w.save_string();
    let pv_whole = w.restoration_preview(&whole);
    let p = plan(&w);
    let pv = w.restoration_preview(&p);
    let unchanged = w.save_string() == before;
    let whole_refused = w.clone().submit(Command::RestoreCastle {
        plan: whole.clone(),
    });
    check(
        &mut r,
        "A preview changes nothing; restoring it all is refused in Management because the parish cannot pay, and says so with the figures",
        unchanged
            && pv_whole
                .refusal
                .as_ref()
                .is_some_and(|x| x.contains("cannot afford it: the plan costs"))
            && whole_refused.as_ref().is_err_and(|e| Some(e) == pv_whole.refusal.as_ref())
            && pv.refusal.is_none(),
        format!("{:?}; chosen plan {}", pv_whole.refusal, w.pounds_of_day(pv.total_p())),
    );
    r.panels
        .push(("The plan's preview".into(), pv.lines.clone()));

    // 6. Phase by phase over days, each paid as it begins.
    let start = w.submit(Command::RestoreCastle { plan: p.clone() });
    let mut seen = Vec::new();
    let mut mid_save = None;
    let end = w.tick + 80 * TICKS_PER_DAY;
    while w.tick < end && w.castles.list[0].works.is_some() {
        let ph = w.castles.list[0]
            .works
            .as_ref()
            .map(|x| x.phase)
            .unwrap_or(9);
        if seen.last() != Some(&ph) {
            seen.push(ph);
        }
        if ph == 1 && mid_save.is_none() {
            mid_save = Some(w.save_string());
        }
        let t = w.tick;
        w.run_until(t + TICKS_PER_DAY / 4);
    }
    let paid: Vec<(String, i64)> = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == ec_sim_economy::ledger::Ledger::Money
                && e.to == ec_sim_economy::ledger::Account::External
                && e.reason
                    .starts_with(&format!("public works: {STARTER_NAME}"))
        })
        .map(|e| (e.reason.clone(), e.amount))
        .collect();
    let spent: i64 = paid.iter().map(|x| x.1).sum();
    let paid_from_parish = w
        .ledger
        .iter()
        .filter(|e| {
            e.reason
                .starts_with(&format!("public works: {STARTER_NAME}"))
        })
        .all(|e| e.from == ec_sim_economy::ledger::Account::Parish);
    let ok = start.is_ok()
        && seen == [0, 1, 2]
        && w.castles.list[0].works.is_none()
        && paid.len() == 3
        && (0..3).all(|k| paid[k].0.ends_with(PHASES[k]) && paid[k].1 == pv.costs[k])
        && spent == pv.total_p()
        && w.castles.list[0].spent_p == spent
        && paid_from_parish;
    check(
        &mut r,
        "The works run phase by phase (making safe, repairs, restoring), each paid from the parish as it begins, exactly as the preview said",
        ok,
        format!(
            "{start:?}; phases {seen:?}; paid {}",
            paid.iter()
                .map(|(r, p)| format!("{r} {}", crate::works::pounds(*p)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );

    // 7. Its history is kept: built about 1280, slighted 1646, restored.
    let c = &w.castles.list[0];
    let hist = w.castle_history(0);
    let keep = &c.pieces[0];
    let ok = c.founded == "about 1280"
        && hist[0].starts_with("about 1280: built")
        && hist[1].starts_with("1646: slighted")
        && hist.iter().any(|h| h.contains("made safe:"))
        && hist
            .iter()
            .any(|h| h.contains("repaired:") && h.contains("the north curtain wall"))
        && hist.iter().any(|h| h.contains("restored: the keep"))
        && hist.iter().any(|h| h.contains("works finished: restored"))
        && keep.old_mm == 15_400
        && keep.new_mm == 4_600
        && keep.roofed
        && c.original_pm() == pv.original_after_pm
        && c.pieces.iter().filter(|p| p.unsafe_).count() == 0;
    check(
        &mut r,
        "Restoration keeps the castle's history and original fabric: built about 1280, slighted 1646, each phase dated; the keep keeps its 15.4 m of old stone under 4.6 m of new",
        ok,
        format!(
            "{}% of what stands is original (preview said {}%)",
            c.original_pm() / 10,
            pv.original_after_pm / 10
        ),
    );
    r.panels.push((format!("{STARTER_NAME}: its record"), hist));
    r.panels
        .push((format!("{STARTER_NAME}: restored"), w.castle_survey(0)));

    // 8. Saved halfway and reopened, it goes on exactly as it would have.
    let ok = match &mid_save {
        Some(s) => {
            let mut a = World::load_string(s).expect("reopened");
            let mut b = World::load_string(s).expect("reopened again");
            let t = w.tick;
            a.run_until(t);
            b.run_until(t);
            a.state_hash() == w.state_hash() && b.state_hash() == a.state_hash()
        }
        None => false,
    };
    check(
        &mut r,
        "Saved during the repairs and reopened, the works go on exactly as they would have",
        ok,
        format!("final hash {:016x}", w.state_hash()),
    );

    // 9. A phase the parish can no longer pay for waits, and says why.
    let mut v = ruin_world(Preset::Management);
    v.submit(Command::RestoreCastle { plan: plan(&v) })
        .expect("begin");
    let left = v.balance(ec_sim_economy::ledger::Account::Parish);
    let costs = v.castles.list[0]
        .works
        .as_ref()
        .expect("works")
        .costs
        .clone();
    // Spend the parish down below the repairs with a second, new keep.
    let big = Design {
        name: "Second Keep".into(),
        pieces: vec![Spec::new(
            Kind::Keep,
            mm(370, -8),
            mm(370, -22),
            16_000,
            20_000,
        )],
    };
    let spend = v.submit(Command::BuildCastle { design: big });
    let after = v.balance(ec_sim_economy::ledger::Account::Parish);
    // On to the repairs, and three days more.
    let end = v.tick + 60 * TICKS_PER_DAY;
    while v.tick < end
        && v.castles.list[0]
            .works
            .as_ref()
            .is_some_and(|x| x.phase == 0)
    {
        let t = v.tick;
        v.run_until(t + TICKS_PER_DAY / 4);
    }
    let t = v.tick;
    v.run_until(t + 3 * TICKS_PER_DAY);
    let waits = v.castles.list[0]
        .works
        .as_ref()
        .is_some_and(|x| x.phase == 1 && !x.paid && x.waiting.contains("the repairs need"));
    let noted = v
        .castle_history(0)
        .iter()
        .any(|h| h.contains("the repairs wait:"));
    let held = v.castles.list[0].pieces[7].repaired.is_none();
    // The money comes (Creative pays), and the works go on.
    v.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("Creative");
    run_works(&mut v, 80);
    let done = v.castles.list[0].works.is_none() && v.castles.list[0].pieces[0].restored.is_some();
    check(
        &mut r,
        "A phase the parish can no longer pay for waits and says why; once it can be paid, the works go on",
        spend.is_ok() && after < costs[1] && waits && noted && held && done,
        format!(
            "{spend:?}; parish {} after the first phase, {} after the new keep; repairs need {}; waited: {waits}; then finished: {done}",
            v.pounds_of_day(left),
            v.pounds_of_day(after),
            v.pounds_of_day(costs[1])
        ),
    );

    // 10. Creative may do it at once; Management may not.
    let mut cr = ruin_world(Preset::Creative);
    let mut quick = plan(&cr);
    quick.instant = true;
    let pvq = cr.restoration_preview(&quick);
    let sub0 = cr.works.total.subsidy_p;
    let now = cr.submit(Command::RestoreCastle {
        plan: quick.clone(),
    });
    let ok_c = now.is_ok()
        && cr.castles.list[0].works.is_none()
        && cr.castles.list[0].pieces[0].restored.is_some()
        && cr.works.total.subsidy_p - sub0 == pvq.total_p();
    let mg = ruin_world(Preset::Management);
    let mut q2 = plan(&mg);
    q2.instant = true;
    let (ok_m, why) = refused(
        &mg,
        Command::RestoreCastle { plan: q2 },
        "only in Creative can the works be done at once",
    );
    check(
        &mut r,
        "In Creative the works may be done at once, paid by the subsidy; in Management they may not",
        ok_c && ok_m,
        format!("{now:?}; Management: {why}"),
    );

    // 11. The same commands give the same castle, and invariants hold.
    let twin = |preset: Preset| {
        let mut w = ruin_world(preset);
        w.submit(Command::RestoreCastle { plan: plan(&w) })
            .expect("begin");
        run_works(&mut w, 80);
        w.state_hash()
    };
    let (a, b) = (twin(Preset::Management), twin(Preset::Management));
    let inv = w.check_invariants();
    check(
        &mut r,
        "Determinism and invariants: two runs give the same castle; every invariant holds",
        a == b && inv.is_empty(),
        format!("{a:016x} / {b:016x}; {} violations", inv.len()),
    );

    // 12. Undo takes a castle build back exactly; worlds with no castle
    // save as before.
    let mut u = hamlet(Preset::Creative);
    let mut h = EditHistory::new();
    let before = u.save_string();
    let b = h.submit(
        &mut u,
        Command::BuildCastle {
            design: keep_design(),
        },
    );
    let undone = h.undo(&mut u);
    let plain = hamlet(Preset::Management);
    let no_chunk = !crate::persist::chunks(&plain)
        .iter()
        .any(|(n, _)| *n == "castles");
    check(
        &mut r,
        "Undo takes a castle back exactly, and a world with no castle saves as it did before",
        b.is_ok() && undone.is_ok() && u.save_string() == before && no_chunk,
        format!("{b:?}; {undone:?}; no castle part in other saves: {no_chunk}"),
    );
    r
}

pub fn markdown(r: &CastleReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 58: a keep built from pieces, and a ruined castle restored (T-03)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    for (title, lines) in &r.panels {
        s.push_str(&format!("\n## {title}\n\n```\n{}\n```\n", lines.join("\n")));
    }
    s
}
