//! T-11 at G3: the high-street session again, with the integrated tools
//! (SYS-16, 17). PRD T-11: "G3 requires an unaided successful run in each
//! preset with the integrated tools, including save/reopen, and verifies
//! that switching to constrained settings uses a preview and consistent
//! state." G3 gate: "Fresh players complete the high-street session with
//! the integrated tools and reopen the same save."
//!
//! Like the G1 rehearsal (`t11.rs`) this is a script issuing the commands a
//! player would; fresh players need the kit (docs/playtest/T-11_G3_kit.md).
//! What is new at G3:
//!
//! - the presets now also set who pays: Creative's works are priced and paid
//!   by the Creative subsidy; Management's parish pays from the county's
//!   start-up grant, so the player's street costs the parish money;
//! - the high street is curved and named, the shop is placed at an exact
//!   position facing the street, nudged, and the placement undone and redone
//!   (Section 50), all with the game paused;
//! - the street has an inspection panel (Section 56), and in Management the
//!   held crate's cause shows on the closed street's own panel;
//! - the game is saved as a checked file and opened again (Section 55): in
//!   Management at the hold, in Creative at the end ("save and reopen the
//!   finished layout");
//! - Creative then switches to Management (the constrained preset for who
//!   pays) through the preview, and the switch does exactly what the preview
//!   showed (`modeswitch.rs`).

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::modeswitch::ModePreview;
use crate::paired;
use crate::placement::{nudged, EditHistory};
use crate::playtest::{self, clock, Preset, Session};
use crate::savefile;
use crate::t11::{FAST_SPEED, SESSION_MAX_MIN, THINK_DIAGNOSE, THINK_PER_BUILD, WATCH_SPEED};
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{command_label, Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::ledger::{Account, Ledger};

pub const T11G3_NAME: &str = "t11-g3-high-street-session";
pub const T11G3_VERSION: u32 = 1;
/// Real seconds the scripted player spends on each adjustment, look or save.
pub const THINK_PER_ADJUST: f64 = 20.0;
/// The high street's name.
pub const HIGH_STREET: &str = "High Street";
/// The build the save files name, and the time they say they were made.
const BUILD: &str = "t11g3 rehearsal";
const CREATED: u64 = 1_765_584_000;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// Both presets' start at G3: the G1 hamlet, then who pays for public works.
pub fn start(preset: Preset) -> (playtest::Start, u64) {
    let mut st = playtest::start(preset);
    let hamlet = st.w.state_hash();
    let (mode, grant_p) = match preset {
        Preset::Creative => (WorksMode::Creative, 0),
        Preset::Management => (WorksMode::Management, START_GRANT_P),
    };
    st.w.submit(Command::SetPublicWorks { mode, grant_p })
        .expect("T-11 G3: public works");
    st.base = playtest::Baseline::of(&st.w);
    st.gate = "G3";
    (st, hamlet)
}

/// The curved high street, north off the village street.
pub fn high_street() -> Command {
    Command::BuildRoad {
        a: m(150, 0),
        b: m(150, 60),
        kind: EdgeKind::Street,
        bend: Some(m(140, 30)),
        raised: false,
    }
}

/// The village shop, its front facing the street where it bends.
pub fn shop() -> Command {
    Command::PlaceBuildingAt {
        def: "ec.shop_with_flat".into(),
        front: m(151, 29),
        face_x: -1,
        face_y: 0,
    }
}

/// The service lane behind the shop, from the village street.
pub fn lane() -> Command {
    Command::BuildRoad {
        a: m(169, 0),
        b: m(169, 40),
        kind: EdgeKind::ServiceLane,
        bend: None,
        raised: false,
    }
}

/// The way round the works (Management): a lane from the high street to
/// the north end of the lane behind the shop.
pub fn way_round() -> Command {
    Command::BuildRoad {
        a: m(147, 46),
        b: m(169, 40),
        kind: EdgeKind::ServiceLane,
        bend: None,
        raised: false,
    }
}

/// Creative switched to Management (Creative only).
#[derive(Clone, Debug, Default)]
pub struct Switch {
    pub preview: Option<ModePreview>,
    /// Previewed again just before the switch: the same?
    pub same_again: bool,
    pub result: Option<Result<String, String>>,
    pub hash_matches: bool,
    pub accounts_match: bool,
    pub invariants: Vec<String>,
    /// Back to Creative, then Management again: the second time pays no
    /// grant.
    pub back: Option<ModePreview>,
    pub again: Option<ModePreview>,
    pub parish_before_again: i64,
    pub parish_after_again: i64,
    /// A footpath built in Management: its price, and what the parish paid.
    pub footpath_price: i64,
    pub footpath_paid: i64,
    pub footpath_msg: String,
}

#[derive(Clone, Debug)]
pub struct G3Run {
    pub preset: Preset,
    pub session: Session,
    pub w: World,
    pub hamlet_hash: u64,
    pub actions: Vec<(Tick, f64, String, Result<String, String>)>,
    /// The street's road.
    pub street: Option<RoadId>,
    pub street_curved: bool,
    /// The shop as placed and adjusted: front, face.
    pub shop_at: Option<(PosMm, (i64, i64))>,
    pub undo_restored: bool,
    pub redo_restored: bool,
    pub street_panel: Vec<String>,
    /// Management: the closed street's panel at the hold.
    pub closed_panel: Vec<String>,
    pub held_panel: Option<String>,
    pub crate_on_cart_while_held: bool,
    pub shelf_before: i64,
    pub shelf_after: i64,
    pub delivery_entries: usize,
    /// Who paid for the player's public works: (what, pence, from).
    pub works_paid: Vec<(String, i64, String)>,
    pub parish_start: i64,
    pub parish_end: i64,
    /// The checked save and what opening it said.
    pub save_msg: Result<String, String>,
    pub open_msg: String,
    pub open_clean: bool,
    pub reopened_same: bool,
    /// The session played on from the reopened file: final hash.
    pub reopened_end_hash: Option<u64>,
    pub saved_text: Option<String>,
    pub end_hash: u64,
    pub replayed_hash: u64,
    pub invariants: Vec<String>,
    pub wall: f64,
    pub switch: Switch,
}

fn speed(s: &Session) -> f64 {
    if s.flat_taken.is_some() && s.crate_waiting.is_none() {
        FAST_SPEED
    } else {
        WATCH_SPEED
    }
}

struct Player {
    actions: Vec<(Tick, f64, String, Result<String, String>)>,
    hist: EditHistory,
}

impl Player {
    fn act(&mut self, w: &mut World, wall: &mut f64, think: f64, c: Command) -> bool {
        *wall += think;
        let label = command_label(&c);
        let r = self.hist.submit(w, c);
        let ok = r.is_ok();
        self.actions.push((w.tick, *wall, label, r));
        ok
    }
    fn note(&mut self, w: &World, wall: f64, what: &str, r: Result<String, String>) {
        self.actions.push((w.tick, wall, what.into(), r));
    }
}

/// A folder of its own for each save, so sessions run side by side (as
/// tests do) never share one.
fn save_dir(preset: Preset) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    std::env::temp_dir().join(format!(
        "ec_t11g3_{}_{}_{}",
        preset.label().to_lowercase(),
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ))
}

/// A save made in the session: game time, the world's hash then, what
/// saving said, the world opened from it, and the file's text.
type Saved = (
    Tick,
    u64,
    Result<String, String>,
    Option<savefile::Opened>,
    String,
);

/// Save `w` as a checked file and open it again, as F5 then F9 do.
fn save_and_open(
    w: &World,
    preset: Preset,
) -> (Result<String, String>, Option<savefile::Opened>, String) {
    let d = save_dir(preset);
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    let path = d.join("session.ecsave");
    let said = savefile::write_save(w, &path, BUILD, CREATED);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let opened = savefile::open(&path).ok();
    let _ = std::fs::remove_dir_all(&d);
    (said, opened, text)
}

/// The player's public works so far: what, price, who paid.
fn works_paid(w: &World, from: usize) -> Vec<(String, i64, String)> {
    w.works
        .projects
        .iter()
        .skip(from)
        .filter(|p| !p.levy)
        .map(|p| {
            (
                p.what.clone(),
                p.p,
                if p.subsidised {
                    "the Creative subsidy".to_string()
                } else {
                    "the parish".to_string()
                },
            )
        })
        .collect()
}

/// Play one preset through at G3.
pub fn rehearse(preset: Preset) -> G3Run {
    let (start, hamlet_hash) = start(preset);
    let mut session = Session::new(&start);
    let base = start.base;
    let mut w = start.w;
    let projects0 = w.works.projects.len();
    let parish_start = w.balance(Account::Parish);
    let mut wall = 0.0f64;
    let mut p = Player {
        actions: vec![],
        hist: EditHistory::new(),
    };
    // Building, with the game paused: the curved street, named.
    p.act(&mut w, &mut wall, THINK_PER_BUILD, high_street());
    session.observe(&w, wall);
    let street = w.roads.iter().skip(base.roads).map(|r| r.id).next();
    if let Some(road) = street {
        p.act(
            &mut w,
            &mut wall,
            THINK_PER_ADJUST,
            Command::NameStreet {
                road,
                name: HIGH_STREET.into(),
            },
        );
    }
    let street_curved = street.is_some_and(|r| {
        w.graph
            .edges
            .iter()
            .filter(|e| e.road == Some(r) && !e.removed)
            .count()
            > 1
    });
    // The shop at an exact place, nudged a metre north and back half a
    // metre, the placement undone and redone.
    let before_shop = w.state_hash();
    p.act(&mut w, &mut wall, THINK_PER_BUILD, shop());
    session.observe(&w, wall);
    for (dx, dy) in [(0, 1_000), (0, -500)] {
        wall += THINK_PER_ADJUST;
        let r = p.hist.amend(&mut w, |c| nudged(c, dx, dy));
        p.note(&w, wall, &format!("nudge the shop {dy} mm"), r);
    }
    let after_shop = w.state_hash();
    wall += THINK_PER_ADJUST;
    let r = p.hist.undo(&mut w);
    let undo_restored = r.is_ok() && w.state_hash() == before_shop;
    p.note(&w, wall, "undo", r);
    wall += THINK_PER_ADJUST;
    let r = p.hist.redo(&mut w);
    let redo_restored = r.is_ok() && w.state_hash() == after_shop;
    p.note(&w, wall, "redo", r);
    session.observe(&w, wall);
    let shop_at = w
        .placement
        .placed
        .iter()
        .find(|x| x.building.index() >= base.buildings)
        .map(|x| (x.front, x.face));
    p.act(&mut w, &mut wall, THINK_PER_BUILD, lane());
    session.observe(&w, wall);
    // A look at the shop, the flat and the new street.
    wall += THINK_PER_ADJUST;
    if let Some((b, _)) = session.shop {
        session.inspected(&w, wall, b);
    }
    let street_edge = street.and_then(|r| {
        w.graph
            .edges
            .iter()
            .find(|e| e.road == Some(r) && !e.removed)
            .map(|e| e.id)
    });
    let street_panel = street_edge.map(|e| w.way_lines(e)).unwrap_or_default();
    session.saw_panel(&w, wall, &street_panel.join("\n"));
    // Then the session runs as at G1.
    let stop = at(6, 23, 59);
    let mut held_panel = None;
    let mut closed_panel = vec![];
    let mut crate_on_cart = false;
    let mut fixed = false;
    let mut fix_at: Option<Tick> = None;
    let mut mid: Option<Saved> = None;
    let mut after_delivery: Option<Tick> = None;
    let (mut shelf_before, mut shelf_after, mut prev_shelf) = (0, 0, 0);
    let mut followed = None;
    while w.tick < stop {
        if after_delivery.is_some_and(|t| w.tick >= t) {
            break;
        }
        let pace = speed(&session);
        w.step();
        wall += 1.0 / pace;
        if let Some(cmd) = session.observe(&w, wall) {
            let label = command_label(&cmd);
            let r = w.submit(cmd);
            p.actions.push((w.tick, wall, label, r));
            session.observe(&w, wall);
        }
        if followed.is_none() && session.followed_on_new_street.is_none() {
            followed = w
                .residents
                .iter()
                .find(|r| match &r.state {
                    ResState::Walking(t) => t.route.edges.iter().any(|e| base.is_players(&w, *e)),
                    _ => false,
                })
                .map(|r| r.id);
        }
        if let Some(r) = followed {
            session.following(&w, wall, r);
            if !matches!(w.resident(r).state, ResState::Walking(_)) {
                followed = None;
            }
        }
        let Some(sid) = session.shipment else {
            continue;
        };
        let sh = w.shipments[sid.index()].clone();
        let s = session.shop.expect("shop").1;
        if session.held.is_some() && held_panel.is_none() {
            let b = session.shop.expect("shop").0;
            let mut panel = String::new();
            for pl in w.places.iter().filter(|pl| pl.building == b) {
                if let Some(biz) = w.business_at(pl.id) {
                    panel.push_str(&w.business_lines(biz).join("\n"));
                }
            }
            panel.push('\n');
            panel.push_str(&w.shortage_reason(s));
            crate_on_cart = w.payloads[sh.payload.index()].support == Support::Cart(sh.cart);
            session.saw_panel(&w, wall, &panel);
            held_panel = Some(panel);
            // The player clicks the street the cart is waiting for.
            if let Some(e) = session.works_edge {
                closed_panel = w.way_lines(e);
                session.saw_panel(&w, wall, &closed_panel.join("\n"));
            }
            // Saved and opened again (F5, F9) before doing anything.
            wall += THINK_PER_ADJUST;
            let (said, opened, text) = save_and_open(&w, preset);
            session.note(
                &w,
                wall,
                format!("saved (F5) and opened again (F9): {}", res(&said)),
            );
            mid = Some((w.tick, w.state_hash(), said, opened, text));
            fix_at = Some(w.tick + (THINK_DIAGNOSE * WATCH_SPEED) as Tick);
        }
        if preset == Preset::Management && !fixed && fix_at.is_some_and(|t| w.tick >= t) {
            fixed = true;
            let c = way_round();
            let label = command_label(&c);
            let r = w.submit(c);
            p.actions.push((w.tick, wall, label, r));
            session.observe(&w, wall);
        }
        if session.delivered.is_some() && after_delivery.is_none() {
            shelf_before = prev_shelf;
            shelf_after = w.shop(s).shelf_units;
            after_delivery = Some(w.tick + 3600);
        }
        prev_shelf = w.shop(s).shelf_units;
    }
    let end = w.tick;
    let sid = session.shipment;
    let delivery_entries = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock
                && e.reason == "delivery"
                && sid.is_some()
                && e.reference == sid
        })
        .count();
    // Creative: the finished layout saved and opened again.
    if preset == Preset::Creative {
        wall += THINK_PER_ADJUST;
        let (said, opened, text) = save_and_open(&w, preset);
        session.note(
            &w,
            wall,
            format!("saved (F5) and opened again (F9): {}", res(&said)),
        );
        mid = Some((w.tick, w.state_hash(), said, opened, text));
    }
    let (save_msg, open_msg, open_clean, reopened_same, saved_text, reopened) = match mid {
        Some((t, hash, said, opened, text)) => {
            let msg = opened
                .as_ref()
                .map_or("could not be opened".to_string(), |o| {
                    o.message("session.ecsave")
                });
            let clean = opened
                .as_ref()
                .is_some_and(|o| o.problem.is_none() && o.from != savefile::JOURNAL);
            let same = opened
                .as_ref()
                .is_some_and(|o| o.world.state_hash() == hash && o.world.tick == t);
            (
                said,
                msg,
                clean,
                same,
                Some(text),
                opened.map(|o| (t, o.world)),
            )
        }
        None => (
            Err("never saved".into()),
            String::new(),
            false,
            false,
            None,
            None,
        ),
    };
    // The rest of the session played from the reopened file.
    let reopened_end_hash = reopened.as_ref().map(|(t, b)| {
        let mut b = b.clone();
        for j in w.journal.iter().skip(b.journal.len()) {
            if j.tick < *t {
                continue;
            }
            b.run_until(j.tick);
            let _ = b.submit(j.command.clone());
        }
        b.run_until(end);
        b.state_hash()
    });
    let replayed = paired::replay(playtest::PLAYTEST_SEED, &w.journal, end);
    let mut switch = Switch::default();
    if preset == Preset::Creative {
        if let Some((_, r)) = reopened {
            switch = switch_to_management(r, &mut wall);
            session.note(
                &w,
                wall,
                format!(
                    "in the game opened from the save, switched who pays for public works to Management after its preview (F1, F1): {}",
                    switch.result.as_ref().map_or(String::new(), res)
                ),
            );
        }
    }
    G3Run {
        preset,
        hamlet_hash,
        street,
        street_curved,
        shop_at,
        undo_restored,
        redo_restored,
        street_panel,
        closed_panel,
        held_panel,
        crate_on_cart_while_held: crate_on_cart,
        shelf_before,
        shelf_after,
        delivery_entries,
        works_paid: works_paid(&w, projects0),
        parish_start,
        parish_end: w.balance(Account::Parish),
        save_msg,
        open_msg,
        open_clean,
        reopened_same,
        reopened_end_hash,
        saved_text,
        end_hash: w.state_hash(),
        replayed_hash: replayed.state_hash(),
        invariants: w.check_invariants(),
        wall,
        switch,
        actions: p.actions,
        session,
        w,
    }
}

/// The reopened Creative layout switched to Management through the
/// preview, back, and to Management again; then a footpath the parish pays
/// for.
fn switch_to_management(mut r: World, wall: &mut f64) -> Switch {
    let mut s = Switch::default();
    *wall += THINK_PER_ADJUST;
    let p1 = r
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .ok();
    *wall += THINK_PER_ADJUST;
    let p2 = r
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .ok();
    s.same_again = matches!((&p1, &p2), (Some(a), Some(b)) if a.same_as(b));
    let res = r.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    });
    if let Some(p) = &p1 {
        s.hash_matches = r.state_hash() == p.after_hash;
        let accts = r.council_accounts();
        s.accounts_match = p.accounts.len() == accts.len()
            && p.accounts
                .iter()
                .zip(&accts)
                .all(|(x, a)| x.2 == r.balance(*a));
    }
    s.invariants = r.check_invariants();
    s.result = Some(res);
    s.preview = p1;
    // Back to Creative, and to Management again: no second grant.
    s.back = r.preview_public_works(WorksMode::Creative, 0).ok();
    let _ = r.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    });
    s.again = r
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .ok();
    s.parish_before_again = r.balance(Account::Parish);
    let _ = r.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    });
    s.parish_after_again = r.balance(Account::Parish);
    // In Management the parish pays: a footpath from the high street.
    let path = Command::BuildRoad {
        a: m(146, 50),
        b: m(120, 50),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    };
    s.footpath_price = r.works_quote(&path).map_or(0, |q| q.p);
    let before = r.balance(Account::Parish);
    s.footpath_msg = r.submit(path).unwrap_or_else(|e| format!("refused: {e}"));
    s.footpath_paid = before - r.balance(Account::Parish);
    s
}

#[derive(Clone, Debug)]
pub struct T11G3Report {
    pub runs: Vec<G3Run>,
    pub checks: Vec<Check>,
}

impl T11G3Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn at_of(m: &Option<playtest::Moment>) -> String {
    m.as_ref()
        .map(|m| format!("{} ({} in)", fmt_tick(m.tick), clock(m.wall)))
        .unwrap_or_else(|| "never".into())
}

fn res(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("REFUSED: {e}"),
    }
}

pub fn run() -> T11G3Report {
    let mut rep = T11G3Report {
        runs: vec![],
        checks: vec![],
    };
    let creative = rehearse(Preset::Creative);
    let management = rehearse(Preset::Management);
    rep.check(
        "Both presets start from the same G1 hamlet; Creative's public works are paid by the subsidy, Management's by the parish",
        creative.hamlet_hash == management.hamlet_hash
            && creative.w.works.mode == WorksMode::Creative
            && management.w.works.mode == WorksMode::Management,
        format!(
            "hamlet hash {:016x} in both; parish account at the start: Creative {}, Management {}",
            creative.hamlet_hash,
            crate::economy::money(creative.parish_start),
            crate::economy::money(management.parish_start)
        ),
    );
    for r in [&creative, &management] {
        let pl = r.preset.label();
        let s = &r.session;
        let named = r
            .street
            .is_some_and(|rd| r.w.roads[rd.index()].name == HIGH_STREET);
        let built_ok = r.actions.iter().take(3).all(|a| a.3.is_ok());
        rep.check(
            &format!("{pl}: a curved high street, named, with the shop placed exactly facing it and a lane behind"),
            built_ok && r.street_curved && named && r.shop_at.is_some() && s.shop.is_some(),
            format!(
                "{}; shop front at {:?} facing {:?}",
                r.actions
                    .iter()
                    .take(5)
                    .map(|a| format!("{}: {}", a.2, res(&a.3)))
                    .collect::<Vec<_>>()
                    .join("; "),
                r.shop_at.map(|x| (x.0.x, x.0.y)),
                r.shop_at.map(|x| x.1)
            ),
        );
        let nudges: Vec<String> = r
            .actions
            .iter()
            .filter(|a| a.2.starts_with("nudge") || a.2 == "undo" || a.2 == "redo")
            .map(|a| format!("{}: {}", a.2, res(&a.3)))
            .collect();
        rep.check(
            &format!("{pl}: the shop is nudged after placing, and undo and redo put the world back exactly"),
            r.undo_restored
                && r.redo_restored
                && r.shop_at.is_some_and(|x| x.0 == PosMm::new(151_000, 29_500, 0)),
            nudges.join("; "),
        );
        let panel = r.street_panel.join(" | ");
        rep.check(
            &format!(
                "{pl}: the high street's panel names it, its length, its ends and who may use it"
            ),
            panel.contains(&format!("{HIGH_STREET} (a street)"))
                && panel.contains(" m long")
                && panel.contains("Open to: on foot"),
            panel,
        );
        rep.check(
            &format!("{pl}: the shop and the flat above it are looked at, the flat taken, the shop staffed and selling"),
            s.inspected_shop.is_some()
                && s.flat_taken.is_some()
                && s.shopkeeper.is_some()
                && s.first_sale.is_some(),
            format!(
                "looked {}; flat {} ({}); shopkeeper {}; first sale {}",
                at_of(&s.inspected_shop),
                at_of(&s.flat_taken),
                s.flat_taken.as_ref().map_or(String::new(), |m| m.what.clone()),
                at_of(&s.shopkeeper),
                at_of(&s.first_sale)
            ),
        );
        rep.check(
            &format!("{pl}: a resident is followed using the new street"),
            s.followed_on_new_street.is_some(),
            format!(
                "{} {}",
                at_of(&s.followed_on_new_street),
                s.followed_on_new_street
                    .as_ref()
                    .map_or(String::new(), |m| m.what.clone())
            ),
        );
        let units = s.shipment.map_or(0, |sid| {
            r.w.payloads[r.w.shipments[sid.index()].payload.index()].units
        });
        rep.check(
            &format!("{pl}: the first crate reaches the shelf exactly once"),
            s.delivered.is_some()
                && r.delivery_entries == 1
                && r.shelf_after - r.shelf_before == units,
            format!(
                "delivered {}; {} delivery entry; shelf {} then {} ({units} units)",
                at_of(&s.delivered),
                r.delivery_entries,
                r.shelf_before,
                r.shelf_after
            ),
        );
        let payers: Vec<String> = r
            .works_paid
            .iter()
            .map(|(w, p, by)| format!("{w}: {} by {by}", crate::economy::money(*p)))
            .collect();
        let right_payer = match r.preset {
            Preset::Creative => {
                !r.works_paid.is_empty()
                    && r.works_paid.iter().all(|x| x.2 == "the Creative subsidy")
                    && r.parish_end >= r.parish_start
            }
            Preset::Management => {
                !r.works_paid.is_empty() && r.works_paid.iter().all(|x| x.2 == "the parish")
            }
        };
        rep.check(
            &format!("{pl}: the player's street and lanes are priced and paid by {}", if r.preset == Preset::Creative { "the Creative subsidy" } else { "the parish" }),
            right_payer,
            format!(
                "{}; parish account {} at the start, {} at the end (the builders' levy on the shop and flat is paid in)",
                payers.join("; "),
                crate::economy::money(r.parish_start),
                crate::economy::money(r.parish_end)
            ),
        );
        rep.check(
            &format!("{pl}: saved as a checked file and opened again, the same world; played on from it, the same end"),
            r.save_msg.is_ok()
                && r.open_clean
                && r.reopened_same
                && r.reopened_end_hash == Some(r.end_hash),
            format!(
                "{}; {}; end hash {:016x}, from the reopened file {}",
                res(&r.save_msg),
                r.open_msg,
                r.end_hash,
                r.reopened_end_hash.map_or("none".into(), |h| format!("{h:016x}"))
            ),
        );
        rep.check(
            &format!("{pl}: the session replays from its journal to the same state, with no invariant broken"),
            r.replayed_hash == r.end_hash && r.invariants.is_empty(),
            format!(
                "replayed {:016x}, played {:016x}; {} invariant problems",
                r.replayed_hash,
                r.end_hash,
                r.invariants.len()
            ),
        );
        rep.check(
            &format!("{pl}: the session fits {SESSION_MAX_MIN} minutes at the kit's pace"),
            r.wall <= SESSION_MAX_MIN * 60.0,
            format!(
                "{} of real time, ending {}",
                clock(r.wall),
                fmt_tick(r.w.tick)
            ),
        );
    }
    // Management: the cause on the closed street's own panel, and the fix.
    {
        let r = &management;
        let s = &r.session;
        let first = r.closed_panel.first().cloned().unwrap_or_default();
        rep.check(
            "Management: when the crate is held, the closed street's panel says why first, and the crate stays on the cart",
            s.held.is_some()
                && first.starts_with(&format!("Closed for works: {}", playtest::WORKS_LABEL))
                && r.crate_on_cart_while_held,
            format!(
                "held {}; street panel: {}",
                at_of(&s.held),
                r.closed_panel.join(" | ")
            ),
        );
        rep.check(
            "Management: a way round is built, and the same cart takes the same crate on",
            s.change.is_some()
                && s.moving_again.is_some()
                && s.delivered.is_some()
                && !s.waited_out,
            format!(
                "change {} ({}); moving again {}; delivered {}",
                at_of(&s.change),
                s.change.as_ref().map_or(String::new(), |m| m.what.clone()),
                at_of(&s.moving_again),
                at_of(&s.delivered)
            ),
        );
    }
    // Creative: switching to Management through the preview.
    {
        let sw = &creative.switch;
        let p = sw.preview.as_ref();
        let lines = p.map_or(String::new(), |p| p.lines.join(" | "));
        rep.check(
            "Creative to Management: a preview first, showing the one-off grant, what starts applying and each account before and after",
            p.is_some_and(|p| {
                p.lines.iter().any(|l| l.starts_with("Once only:"))
                    && p.lines.iter().any(|l| l.starts_with("From now: a public work a council cannot pay for is refused"))
                    && p.lines.iter().any(|l| l.contains("account:"))
            }) && sw.same_again,
            lines,
        );
        rep.check(
            "Creative to Management: the switch does exactly what the preview showed, changing only the works book, the ledger, the councils' books and the journal",
            sw.result.as_ref().is_some_and(|x| x.is_ok())
                && sw.hash_matches
                && sw.accounts_match
                && p.is_some_and(|p| p.consistent())
                && sw.invariants.is_empty(),
            format!(
                "{}; hash as previewed: {}; accounts as previewed: {}; parts changed: {}; {} invariant problems",
                sw.result.as_ref().map_or(String::new(), res),
                sw.hash_matches,
                sw.accounts_match,
                p.map_or(String::new(), |p| p.changed.join(", ")),
                sw.invariants.len()
            ),
        );
        let again = sw.again.as_ref();
        rep.check(
            "Back to Creative and to Management again: the preview says the grant is not taken back, and no second grant is paid",
            sw.back.as_ref().is_some_and(|b| b.lines.iter().any(|l| l.contains("not taken back")))
                && again.is_some_and(|a| a.moves.is_empty() && !a.lines.iter().any(|l| l.starts_with("Once only:")))
                && sw.parish_after_again == sw.parish_before_again,
            format!(
                "back: {}; again: {}",
                sw.back.as_ref().map_or(String::new(), |b| b.lines.join(" | ")),
                again.map_or(String::new(), |a| a.lines.join(" | "))
            ),
        );
        rep.check(
            "After the switch the parish pays: a footpath costs it exactly its price",
            sw.footpath_price > 0 && sw.footpath_paid == sw.footpath_price,
            format!(
                "{}; price {}, the parish paid {}",
                sw.footpath_msg,
                crate::economy::money(sw.footpath_price),
                crate::economy::money(sw.footpath_paid)
            ),
        );
    }
    rep.runs = vec![creative, management];
    rep
}

pub fn markdown(rep: &T11G3Report, build: &str, wall: &str) -> String {
    let mut s = format!(
        "# T-11 at G3: the high-street session with the integrated tools (rehearsal)\n\nFixture: {T11G3_NAME} v{T11G3_VERSION} on {} v{}, seed 0x{:X}. Build {build}. Ran in {wall}.\n\nThis is the script's run, not the playtest: fresh players need the kit (`docs/playtest/T-11_G3_kit.md`).\n\n",
        playtest::PLAYTEST_NAME,
        playtest::PLAYTEST_VERSION,
        playtest::PLAYTEST_SEED
    );
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!("{pass} of {} checks pass.\n\n", rep.checks.len()));
    for c in &rep.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    for r in &rep.runs {
        s.push_str(&format!("\n## {} session\n\n", r.preset.label()));
        s.push_str("| Real time | Game time | Action | Result |\n|---|---|---|---|\n");
        for a in &r.actions {
            s.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                clock(a.1),
                fmt_tick(a.0),
                a.2,
                res(&a.3).replace('|', "/")
            ));
        }
        if r.preset == Preset::Creative {
            if let Some(p) = &r.switch.preview {
                s.push_str("\nThe preview before switching to Management:\n\n");
                for l in &p.lines {
                    s.push_str(&format!("> {l}\n>\n"));
                }
            }
        }
    }
    s
}
