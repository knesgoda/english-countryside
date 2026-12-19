//! Village builder mode (PLACEHOLDER VIEW): start from a blank map with one
//! road to the region, lay roads, place buildings and watch households move in.
//! Every action is a validated, journaled simulation command.
//!
//! Run: cargo run --release -p ec_game -- --blank
//! With families already living there: cargo run --release -p ec_game -- --families
//! Another start year: add `--year 2019` (from 2016), or `--year 1995 --relaxed`
//!   (from 1988: today's village in an earlier year, a creative choice).
//! First-session playtest (T-11): cargo run --release -p ec_game -- --playtest creative
//!   (or management). The session record goes to out/playtest_<preset>_<time>.md
//!   whenever a task is reached, and on F10.

use crate::calendar_view;
use crate::castle_view;
use crate::damage_view;
use crate::field_view;
use crate::folk_ui;
use crate::looks_view;
use crate::placing;
use crate::region_view;
use crate::sheep_view;
use crate::sky;
use crate::street_view::{self, Mode as ViewMode, Viewer};
use crate::water_view;
use crate::wet_view;
use crate::winter_view;
use crate::works_view;
use crate::zoning_view;
use crate::{cursor_ground, to_bevy, MainCamera, SPEEDS, SPEED_NAMES};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use ec_placeholder_view::{frame, scenery, EdgeLook, PLACEHOLDER_BANNER};
use ec_sim::construction::road_points;
use ec_sim::content;
use ec_sim::defences::DefenceKind;
use ec_sim::emergency::Service;
use ec_sim::geo::{closest_on_segment, CrossingKind, EdgeKind, Sign, Turn};
use ec_sim::model::{AccessKind, Actor, Aspect, Phase, PlaceKind, ResState, Support};
use ec_sim::playtest::{self, Preset, Session};
use ec_sim::{Command, World as SimWorld};
use ec_sim_core::ids::{
    AnimalId, BuildingId, CartId, JunctionId, PlaceId, ResidentId, RoadId, ShipmentId,
};
use ec_sim_core::time::{at, day_of, fmt_hm, fmt_tick};
use ec_sim_core::{PosMm, Tick};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Instant;

const ROAD_KINDS: [EdgeKind; 3] = [EdgeKind::Street, EdgeKind::Footpath, EdgeKind::ServiceLane];
const SEED: u64 = 0x00EC_B1A2;
const MAX_HOUSEHOLDS: u32 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    None,
    Road(usize),
    Building(usize),
    Bulldoze,
    /// Drawing a field: click its corners (SYS-12).
    Field,
    /// Drawing a flood wall or bank: click along its line (SYS-13).
    Defence(DefenceKind),
    /// Extending the railway from its end (Section 35).
    Rail,
    /// Zoning a street's frontage (Section 51): the kind, by its place in
    /// `ZoneKind::ALL`. The first click is beside the street where the
    /// plots go, the second where they end.
    Zone(usize),
    /// Laying out a castle's pieces (Section 58): the kind, by its place
    /// in `Kind::ALL`.
    Castle(usize),
    /// Keeping land on the masterplan (Section 67): click its corners,
    /// then Enter (or click the first corner). The kind, by its place in
    /// `ReserveKind::ALL`.
    Reserve(usize),
    /// Placing props (Section 80): the kind, by its place in
    /// `props::KINDS`.
    Prop(usize),
    /// Painting the ground (Section 82): the material, by its place in
    /// `ground_paint::MATERIALS` (0 lifts the paint).
    Paint(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inspect {
    Village,
    Building(u32),
    Resident(u32),
    Junction(u32),
    /// A crate on its way: the shipment.
    Delivery(u32),
    /// A farm's field.
    Field(u32),
    /// A wild animal (Section 47).
    Animal(u32),
    /// The wildlife journal (F4).
    Journal,
    /// A plot along a zoned street, and its zone (Section 51).
    Plot(u32, u32),
    /// A street, footpath or lane: one piece of it (Section 56).
    Way(u32),
    /// Who pays for public works: the switch previewed (F1, Section 57).
    Switch,
    /// The masterplan, while planning (Ctrl+P, Section 67).
    Plan,
    /// A castle (Section 58).
    Castle(u32),
    /// A prop (Section 80), by number.
    Prop(u32),
}

/// What the camera follows (F).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Follow {
    Resident(u32),
    Cart(u32),
    /// A wild animal: the camera keeps to where it was last seen.
    Animal(u32),
}

/// How the builder starts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Start {
    Blank,
    /// The T-05 village: a joiner, his daughter, her grandparents and their
    /// neighbours.
    Families,
    /// T-11 first-session playtest: the hamlet, in one of the two presets.
    Playtest(Preset),
    /// T-01: the region a seed makes (Section 52).
    Region(u64),
    /// T-12: the review scene, every shot taken in turn (Section 62).
    Review,
}

/// The region the game started from, while it can still be made again
/// from another seed: until the player changes anything (the journal is
/// as it was made).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RegionSeed {
    seed: u64,
    journal: usize,
    /// How it was set up, for the next one.
    opts: RegionOptions,
}

/// The T-11 session being recorded, and where its record goes.
struct Recording {
    session: Session,
    started: Instant,
    path: PathBuf,
    /// How many tasks were reached when the record was last written.
    written: usize,
}

impl Recording {
    fn wall(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }
}

/// Everything the preview depends on; it is recomputed only when this changes.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PreviewKey {
    cursor: PosMm,
    start: Option<PosMm>,
    bend: Option<PosMm>,
    curve: bool,
    raised: bool,
    tool: Tool,
    /// The building ghost's front and facing.
    pose: Option<(PosMm, (i64, i64))>,
    journal: usize,
    road: Option<RoadId>,
    /// Only the bulldozer's preview depends on who is walking where.
    tick: Tick,
    /// The field tool's corners so far (changes count up).
    field_gen: u32,
    /// The flood defence tool's height.
    crest_mm: u32,
    /// Building tool: the next one built mirrored (Section 74).
    mirror: bool,
    /// Bulldozer clearing an area (Section 76): what it picks.
    clear: Option<u32>,
}

#[derive(Resource)]
struct Village {
    w: SimWorld,
    /// A sky shown for its look only (O), not the village's weather.
    preview_sky: Option<ec_sim::weather::Sky>,
    acc: f64,
    speed: usize,
    paused: bool,
    tool: Tool,
    /// Building tool: its heading in tenths of a degree (0: front south,
    /// 900: front east), turned with X (a quarter) or , and . (a degree;
    /// Shift: 15).
    heading: i32,
    /// The cursor snaps to whole metres (Backslash toggles: off, 10 cm).
    grid: bool,
    /// Building tool: turn to face the nearest street, the front this far
    /// from its middle (/ toggles; ; and ' change the setback).
    face_street: bool,
    setback_mm: i64,
    /// Building tool: the ghost held where Alt+arrows put it, not on the
    /// cursor (Esc lets go).
    pin: Option<PosMm>,
    /// The building ghost's pose this frame.
    ghost: Option<ec_sim::construction::Pose>,
    /// Builds Ctrl+Z can take back and Ctrl+Shift+Z can do again (while
    /// time stands still).
    hist: ec_sim::placement::EditHistory,
    /// A building just placed, and the cursor then: until the cursor moves
    /// away, Alt+arrows and , . nudge and turn it.
    just_placed: Option<PosMm>,
    road_start: Option<PosMm>,
    /// Curved road tool: the second click sets the bend, the third the end.
    curve: bool,
    road_bend: Option<PosMm>,
    /// Road tool builds on a bridge over whatever it crosses.
    raised: bool,
    /// Field tool: the corners clicked so far, and a count of changes.
    field_corners: Vec<PosMm>,
    field_gen: u32,
    /// Flood defence tool: the points clicked so far, and its height.
    defence_points: Vec<PosMm>,
    crest_mm: u32,
    /// Line tool (F12): the stations or stops chosen so far, in order.
    line_stops: Vec<PlaceId>,
    /// Delegation (F3): the change previewed, waiting for F3 again.
    delegate_pending: Option<DelegatePreview>,
    /// Naming an animal (Enter on one): its number and the name so far.
    naming: Option<(u32, String)>,
    /// The journal entry chosen with PageUp/PageDown (Section 56).
    journal_at: usize,
    /// Who pays for public works: the switch previewed, waiting for F1
    /// again (Section 57).
    mode_preview: Option<ec_sim::modeswitch::ModePreview>,
    /// The castle tool's pieces laid out, the first click of a two-click
    /// piece, and the next piece's size by kind (Section 58).
    castle_draft: Vec<ec_sim::castle::Spec>,
    castle_first: Option<PosMm>,
    castle_sizes: [(i64, i64); 6],
    /// A restoration plan drafted on a castle's panel, and which of the
    /// plans it is.
    castle_plan: Option<(ec_sim::castle::Plan, usize)>,
    /// What a castle would reopen as (Alt+5 on its panel), worked out when
    /// asked.
    castle_use: Option<castle_view::ReopenPreview>,
    /// What the castles drawn show (redrawn when it changes).
    castle_sig: u64,
    /// What the building looks drawn show (Section 74; redrawn when it
    /// changes).
    looks_sig: u64,
    /// A part of the inspected building, and a colour for it, chosen to
    /// paint (Insert, Home; End paints it).
    look_draft: Option<looks_view::Draft>,
    /// The building to rebuild as another like it, and which of its offers
    /// (Ctrl+Insert; GP-095, Section 78).
    replace_pick: Option<(u32, usize)>,
    replace_pick_shown: bool,
    /// The part of a street's cross-section the designer is on (Tab on a
    /// street's panel; GP-002, Section 79).
    road_part: usize,
    /// Which way a new prop faces, degrees clockwise from north ([ ] turn
    /// it 15 degrees; Section 80).
    prop_deg: i32,
    /// A line of props (Section 81): where it starts, its bend, and the
    /// spacing (None: the kind's usual).
    prop_line: Option<PosMm>,
    prop_bend: Option<PosMm>,
    prop_spacing: Option<i64>,
    /// Painting the ground (Section 82): where the stroke or box starts,
    /// and how wide a stroke is (mm).
    paint_start: Option<PosMm>,
    paint_width: i64,
    /// Building tool: build mirrored (Shift+Insert), where the building
    /// has a side to mirror.
    mirror: bool,
    /// Construction freedom mode (GP-001, Section 75; Shift+Backslash):
    /// buildings may tuck up to 1 m into a neighbour; the grid is off.
    free: bool,
    /// The bulldozer clears an area of these (Section 76, GP-094):
    /// buildings, roads or both; None removes one road. Its first corner
    /// is `road_start`.
    clear: Option<u32>,
    /// Naming a zoned street (F2 on a plot): its zone and the name so far.
    street_naming: Option<(u32, String)>,
    /// Naming villages grown together (Ctrl+F2 on the village panel): the
    /// conurbation and the name so far.
    metro_naming: Option<(u32, String)>,
    /// Zoning tool: the plots the frontage would get.
    zone_layout: Option<ec_sim::zoning::Layout>,
    /// Planning (Ctrl+P, Section 67): building tools draw on the
    /// masterplan; the phase and group they draw into.
    planning: Option<crate::plan_view::PlanUi>,
    /// Set by the name box when it used this frame's keys.
    keys_eaten: bool,
    /// Road under the cursor for the bulldozer.
    hover_road: Option<RoadId>,
    cursor: Option<PosMm>,
    preview: Option<Result<String, String>>,
    preview_key: Option<PreviewKey>,
    inspect: Inspect,
    /// Junction inspector: the selected arm, and the selected turn out of it.
    arm: usize,
    turn: usize,
    /// The junction editor (Section 53): the draft being edited, its
    /// preview (and when it was made), and the edits that can be undone and
    /// redone.
    jdraft: Option<ec_sim::jedit::JunctionPlan>,
    jpreview: Option<(ec_sim_core::Tick, ec_sim::jedit::JunctionPreview)>,
    jundo: Vec<JEditStep>,
    jredo: Vec<JEditStep>,
    /// The draft is "back to the automatic controls" (T).
    jauto: bool,
    /// Building works drafted on the inspected house (6, 7), shown in its
    /// panel until begun (8) (Section 54).
    works_draft: Option<ec_sim::redevelop::Ask>,
    /// The last game day autosaved (Section 55): the next autosave is the
    /// next day's at 03:00.
    autosaved: Option<u64>,
    /// This game's id, kept in its saves and autosaves (Section 55).
    game: String,
    /// Which world this is: one more each time a save is opened or another
    /// region made, so the street-level view goes back up (Section 61).
    world_no: u32,
    /// How collisions are shown (Section 63; Ctrl+F6).
    present: crate::scene_view::Presentation,
    /// Collision cases already told of, in which world (Section 63).
    cases_told: Option<(u32, usize)>,
    /// Section 64: the last wildlife journal note told on the screen (in
    /// which world), and how near a click must be to pick an animal (the
    /// marker's size from far up).
    notes_told: crate::wildlife_view::NotesTold,
    /// Section 64: where the drawn markers can be clicked (`None` up close).
    wild_hits: Option<Vec<crate::wildlife_view::MarkerHit>>,
    /// P key: the building whose people are being stepped through.
    people_of: Option<BuildingId>,
    messages: VecDeque<String>,
    /// Favourite asset groups, kept beside the settings (Section 86).
    fav: crate::favourites::Favourites,
    fav_path: PathBuf,
    /// False when the file there could not be read: left as it is.
    fav_writable: bool,
    fav_group: usize,
    fav_at: Option<usize>,
    fav_naming: Option<String>,
    /// Photos (Section 88): the album, a photo asked for (of a place, or a
    /// new one), the place being compared.
    album: crate::photos::Album,
    /// False when the album there could not be read: left as it is.
    album_writable: bool,
    photo_req: Option<Option<u32>>,
    compare: Option<u32>,
    compare_dirty: bool,
    /// Camera routes (Section 90): those kept beside the saves, the one
    /// being made, when its last key was added (seconds, real time), the
    /// one playing and the saved one last played.
    routes: crate::routes::Routes,
    routes_writable: bool,
    route_draft: crate::routes::Route,
    route_clock: Option<f32>,
    cine: Option<Playing>,
    cine_last: Option<u32>,
    /// Alt+V: add the camera as it is to the route being made (the time
    /// it was pressed, seconds).
    route_req: Option<f32>,
    /// Which metrics Alt+F5 exports (Section 91).
    stats_sel: ec_sim::stats_export::Selection,
    /// The eyedropper's building colours (door, windows, walls, roof), for
    /// the building type it took up (Section 87).
    drop_look: Option<(usize, [Option<u32>; 4])>,
    out_dir: PathBuf,
    spawned_buildings: usize,
    spawned_accesses: usize,
    spawned_residents: usize,
    /// Set after loading a save: scenery and people are rebuilt from scratch.
    reload: bool,
    defs: Vec<content::BuildingDef>,
    follow: Option<Follow>,
    recording: Option<Recording>,
    /// Started from a seed (`--region`): Shift+F10 makes the next seed's
    /// region while this one is unchanged.
    region: Option<RegionSeed>,
}

impl Village {
    /// A village view of `w` with nothing chosen yet.
    fn fresh(w: SimWorld, out_dir: PathBuf) -> Village {
        let defs = w.all_defs();
        let fav_path = crate::favourites::path(&crate::settings::path(&out_dir));
        let (fav, fav_note, fav_writable) = crate::favourites::Favourites::load(&fav_path);
        let (album, album_note, album_writable) = crate::photos::Album::open(&out_dir);
        let (routes, routes_note, routes_writable) = crate::routes::Routes::open(&out_dir);
        let w_tick = w.tick;
        Village {
            w,
            preview_sky: None,
            acc: 0.0,
            speed: 1,
            paused: false,
            tool: Tool::None,
            heading: 0,
            grid: true,
            face_street: false,
            setback_mm: 6_000,
            pin: None,
            ghost: None,
            hist: Default::default(),
            just_placed: None,
            road_start: None,
            curve: false,
            road_bend: None,
            raised: false,
            field_corners: Vec::new(),
            field_gen: 0,
            defence_points: Vec::new(),
            crest_mm: 1_000,
            line_stops: Vec::new(),
            delegate_pending: None,
            naming: None,
            journal_at: 0,
            mode_preview: None,
            castle_draft: Vec::new(),
            castle_first: None,
            castle_sizes: castle_view::SIZES,
            castle_plan: None,
            castle_use: None,
            castle_sig: 0,
            looks_sig: 0,
            look_draft: None,
            replace_pick: None,
            replace_pick_shown: false,
            road_part: 0,
            prop_deg: 180,
            prop_line: None,
            prop_bend: None,
            prop_spacing: None,
            paint_start: None,
            paint_width: 3_000,
            mirror: false,
            free: false,
            clear: None,
            street_naming: None,
            metro_naming: None,
            zone_layout: None,
            planning: None,
            keys_eaten: false,
            hover_road: None,
            cursor: None,
            preview: None,
            preview_key: None,
            inspect: Inspect::Village,
            arm: 0,
            turn: 0,
            jdraft: None,
            jpreview: None,
            jundo: Vec::new(),
            jredo: Vec::new(),
            jauto: false,
            works_draft: None,
            autosaved: Some(ec_sim_core::time::day_of(w_tick)),
            game: crate::saves::new_game_id(),
            world_no: 0,
            present: match std::env::var("EC_PRESENT").as_deref() {
                Ok("gentle") => crate::scene_view::Presentation::Gentle,
                _ => crate::scene_view::Presentation::Standard,
            },
            cases_told: None,
            notes_told: None,
            wild_hits: None,
            people_of: None,
            messages: fav_note
                .into_iter()
                .chain(album_note)
                .chain(routes_note)
                .collect(),
            fav,
            fav_path,
            fav_writable,
            fav_group: 0,
            fav_at: None,
            fav_naming: None,
            album,
            album_writable,
            routes,
            routes_writable,
            route_draft: Default::default(),
            route_clock: None,
            cine: None,
            cine_last: None,
            route_req: None,
            stats_sel: Default::default(),
            photo_req: None,
            compare: None,
            compare_dirty: false,
            drop_look: None,
            out_dir,
            spawned_buildings: 0,
            spawned_accesses: 0,
            spawned_residents: 0,
            reload: false,
            defs,
            follow: None,
            recording: None,
            region: None,
        }
    }

    /// Nothing drafted, previewed or undoable from another world carries
    /// over.
    fn forget_junction_edits(&mut self) {
        self.jdraft = None;
        self.jpreview = None;
        self.jundo.clear();
        self.jredo.clear();
        self.jauto = false;
        self.works_draft = None;
    }

    /// A name box is open: the keys are its letters.
    fn typing(&self) -> bool {
        self.naming.is_some()
            || self.street_naming.is_some()
            || self.metro_naming.is_some()
            || self.fav_naming.is_some()
    }

    fn msg(&mut self, m: impl Into<String>) {
        self.messages
            .push_front(format!("{}  {}", fmt_hm(self.w.tick), m.into()));
        self.messages.truncate(8);
    }
}

#[derive(Component)]
struct ResidentVis(usize);
#[derive(Component)]
struct SceneryVis;
/// A building in the view, and its colour when dry (SYS-13: flooded
/// buildings are drawn otherwise).
#[derive(Component)]
struct BuildingVis {
    id: BuildingId,
    base: Color,
}
/// A household's caravan on the drive while its home is repaired.
#[derive(Component)]
struct CaravanVis(ec_sim_core::ids::PlaceId);
/// A market stall or fête tent (Section 68), as drawn.
#[derive(Component)]
struct StallVis(calendar_view::StallSpot);
/// A sheep in the view (SYS-12): its number and what it is (a lamb grown
/// into a ewe would be drawn afresh).
#[derive(Component)]
struct SheepVis {
    id: u32,
    kind: ec_sim::sheep::Kind,
}
/// A wild animal out in the open (Section 47): its number and kind (after
/// a load the same number may be another kind, drawn afresh).
#[derive(Component)]
struct WildVis {
    id: u32,
    species: ec_sim::wildlife::Species,
}
/// Water standing on shaped land (Section 77): what its mesh shows now.
#[derive(Component)]
struct StandingVis(i64);
/// The painted ground (Section 82): what its mesh shows now.
#[derive(Component)]
struct PaintVis(i64);
/// Modules on public buildings (Section 83): what their mesh shows now.
#[derive(Component)]
struct ModulesVis(i64);
/// A brook's water in the view: its channel, or its meadow when flooded.
#[derive(Component)]
struct BrookVis {
    brook: usize,
    meadow: bool,
    /// What the mesh and colour show now (the meadow's signature; shade
    /// step).
    reach_mm: i64,
    shade: i64,
    /// The moving-water pattern's step shown (see `wet_view::flow_step`).
    flow: i64,
}
/// A road surface in the view (Section 60): one mesh of all the ways
/// with `paving`, or the puddles when None; what it shows now.
#[derive(Component)]
struct RoadVis {
    paving: Option<wet_view::Paving>,
    sig: u64,
    step: i64,
}
/// A field's crop in the view (or the squares worked so far), and the
/// colour step (or count of squares) it shows.
#[derive(Component)]
struct FieldVis {
    field: usize,
    worked: bool,
    shade: u32,
}
#[derive(Component)]
struct ClockText;
#[derive(Component)]
struct PanelText;
#[derive(Component)]
struct HelpText;
/// Section 71: the settings panel and the captions.
#[derive(Component)]
struct SettingsText;
#[derive(Component)]
struct CaptionText;

pub fn run(out_dir: PathBuf, start: Start) {
    let families = !matches!(start, Start::Blank | Start::Region(_));
    let mut region = None;
    let mut review = None;
    let mut region_msgs = Vec::new();
    let mut inspect = Inspect::Village;
    let mut recording = None;
    let mut w = match start {
        Start::Families => {
            let (w, r) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
            inspect = Inspect::Resident(r.parent.0);
            w
        }
        Start::Playtest(preset) => {
            // The session at G3: the hamlet, and who pays set by the
            // preset (Section 57).
            let st = ec_sim::t11g3::start(preset).0;
            let stamp = crate::stamp();
            recording = Some(Recording {
                session: Session::new(&st),
                started: Instant::now(),
                path: out_dir.join(format!(
                    "playtest_{}_{stamp}.md",
                    preset.label().to_lowercase()
                )),
                written: 0,
            });
            st.w
        }
        Start::Blank => SimWorld::blank(SEED),
        Start::Review => {
            // T-12 (Section 62): the scene in overcast daylight; wet dusk
            // waits its turn.
            let sc = ec_sim::review::scene();
            let day = ec_sim::review::world_at(&sc, ec_sim::review::Light::Overcast);
            let dusk = ec_sim::review::world_at(&sc, ec_sim::review::Light::WetDusk);
            review = Some(crate::review_run::ReviewRun::new(
                sc.shots,
                dusk,
                out_dir.join("review"),
            ));
            day
        }
        Start::Region(seed) => match region_start(seed, RegionOptions::from_args()) {
            Ok((w, r, words)) => {
                region = Some(r);
                region_msgs = words;
                w
            }
            Err(e) => {
                // Not a blank map in its place: that would be a game with
                // none of a new game's systems on.
                eprintln!("{e}; try another seed");
                std::process::exit(2);
            }
        },
    };
    let loaded = std::env::var("EC_LOAD").is_ok();
    let mut loaded_game = None;
    if let Ok(path) = std::env::var("EC_LOAD") {
        // QA: start from a saved world (for example the ten-year town the
        // headless life report saves).
        // Opened as F9 opens a save, so a damaged one is recovered.
        match crate::saves::open(std::path::Path::new(&path)) {
            (Some((saved, id)), m) => {
                w = saved;
                loaded_game = Some(id);
                inspect = Inspect::Village;
                // A save is not the region made from the seed.
                region = None;
                region_msgs.clear();
                if !m.starts_with("Loaded ") {
                    // Recovered: say from what.
                    region_msgs.push(m);
                }
            }
            (None, m) => eprintln!("EC_LOAD {path}: {m}"),
        }
    }
    w.trace_enabled = false;
    if !loaded && matches!(start, Start::Blank | Start::Families) {
        // People see a GP in a new village (SYS-11); the T-11 playtest kit
        // keeps the world its players were given.
        let _ = w.submit(Command::SetHealthcare { on: true });
        // People and dogs can be hurt in collisions, and the county's
        // ambulances, police and animal rescue answer (SYS-27 COL-06).
        let _ = w.submit(Command::SetHarm { on: true });
        // Now and then someone on foot steps out without looking, about as
        // often as in Great Britain per mile walked (Section 70).
        let _ = w.submit(Command::SetLapses {
            per_million: ec_sim::safety::LAPSE_PER_MILLION,
        });
        // Villagers can be taken ill and call 999; the county's ambulances
        // answer (SYS-11 ambulance, Section 34).
        let _ = w.submit(Command::SetMedical { on: true });
        // The weather and the seasons' daylight (SYS-13).
        let _ = w.submit(Command::SetWeather { on: true });
        // A brook along the bottom of the map, fed by the weather, that
        // floods in a wet winter and closes the fords (SYS-13 part 2).
        if let Err(e) = w.submit(start_brook()) {
            eprintln!("brook: {e}");
        }
        let _ = w.submit(Command::SetFloodHarm { on: true });
        // Ice and snow on the roads, and a parish gritting route to keep
        // (SYS-13 part 5).
        let _ = w.submit(Command::SetWinterRoads { on: true });
        // Building costs money (G1 decision 3): in Management the parish
        // pays for its public works from a county start-up grant and the
        // builders' levy; `--creative` keeps them free (an explicit
        // subsidy pays).
        let creative = std::env::args().any(|a| a == "--creative");
        let _ = w.submit(Command::SetPublicWorks {
            mode: if creative {
                ec_sim::works::WorksMode::Creative
            } else {
                ec_sim::works::WorksMode::Management
            },
            grant_p: ec_sim::works::START_GRANT_P,
        });
        // The regional economy (G1 decisions 5, 7, 9): households move in
        // on their own while the region wants homes, bringing their own
        // savings and cars, and find work in the towns at the usual rate.
        let _ = w.submit(Command::SetRegionalEconomy { on: true });
        // Heritage (G1 decision 6): those who die have a funeral, at the
        // parish church once one is built, and a grave if they are buried.
        let _ = w.submit(Command::SetFunerals { on: true });
        // Government grants (GP-040): the Department for Education, Defra
        // and the county pay toward school places, flood defences, flood
        // guards and bus shelters, with conditions.
        let _ = w.submit(Command::SetGrants { on: true });
        // Who owns the homes (GP-044 part 1, Section 39): homes are bought
        // with mortgages, let by landlords, or let by the council to those
        // the market prices out; the towns pay what jobs pay.
        let _ = w.submit(Command::SetTenure { on: true });
        // The county road keeps books of what crosses it, and can be shut
        // beyond the boundary (T-25 part 1, Section 40).
        let _ = w.submit(Command::SetGateways { on: true });
        // Friends and relatives come from the towns for the day, over the
        // county road (T-25 part 2, Section 41).
        let _ = w.submit(Command::SetVisitors { on: true });
        // Water, sewer, power, gas and broadband along the streets from the
        // county: mains break and are mended, bills are paid weekly
        // (T-22 G2 part 1, Section 45).
        let _ = w.submit(Command::SetUtilities { on: true });
        // Foxes, badgers, hedgehogs and roe deer where the ground has room
        // for them, to be named and followed in the journal (T-34,
        // Section 47).
        let _ = w.submit(Command::SetWildlife { on: true });
        // Help with housing costs, possession for arrears and the councils'
        // homelessness duty (GP-044 part 2, Section 48).
        let _ = w.submit(Command::SetHousingSupport { on: true });
        // Heritage part 2 (G1 decision 1): a calendar. The village starts
        // in 2026 (or `--year 1995`; before 2016 needs `--relaxed`, a
        // creative choice), and prices read in the money of the year.
        let year = std::env::args()
            .skip_while(|a| a != "--year")
            .nth(1)
            .and_then(|y| y.parse().ok())
            .unwrap_or(ec_sim::eras::BASE_YEAR);
        let mode = if std::env::args().any(|a| a == "--relaxed") {
            ec_sim::eras::EraMode::Relaxed
        } else {
            ec_sim::eras::EraMode::Historical
        };
        if let Err(e) = w.submit(Command::SetCalendar {
            start_year: year,
            mode,
        }) {
            eprintln!("--year {year}: {e}");
        }
        // Heritage (SYS-14): every building has a record from the day it
        // goes up, wears with the years, and is kept up by its owner.
        let _ = w.submit(Command::SetBuildingCondition {
            on: true,
            parish_repairs: true,
        });
    }
    if !loaded && recording.is_none() {
        w.run_until(w.tick.max(at(1, 7, 0)));
    }
    // The map's ruined castle (Section 58): `--castle` puts it in place.
    // QA: EC_CASTLE=ruin does the same and opens its panel; =plan drafts
    // the second restoration plan there; =restored does that plan at once
    // (with --creative); =reopen then shows it reopening as a museum, =open
    // reopens it so. Each also lays a footpath in by the gate.
    let castle_qa = std::env::var("EC_CASTLE").ok();
    let mut qa_castle_plan = None;
    let mut qa_castle_use = None;
    if !loaded && (std::env::args().any(|a| a == "--castle") || castle_qa.is_some()) {
        match found_ruin(&mut w) {
            Ok(m) => region_msgs.push(m),
            Err(e) => eprintln!("--castle: {e}"),
        }
        if let (Some(q), Some(c)) = (castle_qa.as_deref(), w.castles.list.first().cloned()) {
            let gate = c.pieces[c.entrance().unwrap_or(0)].spec.a;
            if let Err(e) = w.submit(Command::BuildRoad {
                a: PosMm::new(gate.x, gate.y - 24_000, 0),
                b: PosMm::new(gate.x, gate.y + 16_000, 0),
                kind: EdgeKind::Footpath,
                bend: None,
                raised: false,
            }) {
                eprintln!("EC_CASTLE path: {e}");
            }
            inspect = Inspect::Castle(c.id);
            let p = castle_view::plan_for(&c, 1);
            match q {
                "plan" => qa_castle_plan = Some((p, 1)),
                "restored" | "open" | "reopen" => {
                    let mut p = p;
                    p.instant = true;
                    if let Err(e) = w.submit(Command::RestoreCastle { plan: p }) {
                        eprintln!("EC_CASTLE={q}: {e}");
                    }
                    // =reopen shows the museum it would be; =open opens it.
                    if q == "reopen" {
                        qa_castle_use = Some(castle_view::ReopenPreview::new(&w, c.id, 1));
                    }
                    if q == "open" {
                        if let Err(e) = w.submit(Command::ReopenCastle {
                            castle: c.id,
                            opening: ec_sim::landmark::Use::Museum,
                            admission_p: 1_200,
                        }) {
                            eprintln!("EC_CASTLE=open: {e}");
                        }
                        // Its staff, in a cottage by the hamlet's street
                        // (the playtest hamlet's spot).
                        if let Err(e) = ec_sim::landmark_report::invite_staff(&mut w) {
                            eprintln!("EC_CASTLE=open staff: {e}");
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // QA (Section 67): EC_PLAN=1 draws the masterplan report's land and
    // plan on the region and opens the plan panel, planning, with phase 2
    // previewed; EC_PLAN=2 builds phase 1 first.
    let mut qa_plan = None;
    if let (false, Some(q)) = (loaded, std::env::var("EC_PLAN").ok()) {
        for r in ec_sim::masterplan_report::sketch(&mut w) {
            if let Err(e) = r {
                eprintln!("EC_PLAN: {e}");
            }
        }
        if q == "2" {
            if let Err(e) = w.submit(Command::BuildPhase { phase: 1 }) {
                eprintln!("EC_PLAN=2: {e}");
            }
        }
        let preview = w.plan_preview(2);
        qa_plan = Some(crate::plan_view::PlanUi {
            phase: 2,
            // Linnet Fields North, the copy.
            group: 2,
            preview: Some(crate::plan_view::Previewed {
                phase: 2,
                day: day_of(w.tick),
                draft: w.masterplan.draft.clone(),
                preview,
            }),
        });
        inspect = Inspect::Plan;
    }
    if recording.is_some() && std::env::var("EC_PLAYTEST_SCRIPT").is_ok() {
        // QA: the rehearsal's high street, shop and lane, built at once.
        for c in ec_sim::t11::build_commands() {
            if let Err(e) = w.submit(c) {
                eprintln!("EC_PLAYTEST_SCRIPT: {e}");
            }
        }
    }
    if let Some(r) = std::env::var("EC_RAIN").ok().filter(|_| w.weather.on) {
        // QA (Section 60): hold the sky for the wet-roads screenshots.
        // =heavy (or =rain, =drizzle) holds that sky from now; =after
        // rains hard for six hours, then holds a clear sky to dry; =dry
        // holds a clear sky. EC_START_HM then runs on to its time.
        let hold = |w: &mut SimWorld, sky| {
            if let Err(e) = w.submit(Command::HoldWeather { sky: Some(sky) }) {
                eprintln!("EC_RAIN: {e}");
            }
        };
        use ec_sim::weather::Sky;
        match r.as_str() {
            "heavy" => hold(&mut w, Sky::HeavyRain),
            "rain" => hold(&mut w, Sky::Rain),
            "drizzle" => hold(&mut w, Sky::Drizzle),
            "after" => {
                hold(&mut w, Sky::HeavyRain);
                let t = w.tick + 6 * 3600;
                w.run_until(t);
                hold(&mut w, Sky::Clear);
            }
            "dry" => hold(&mut w, Sky::Clear),
            other => eprintln!("EC_RAIN: {other}? (heavy, rain, drizzle, after, dry)"),
        }
    }
    if let Ok(t) = std::env::var("EC_START_HM") {
        // QA: jump to a time of day, e.g. 15:20, on day 1 or EC_START_DAY.
        let day = std::env::var("EC_START_DAY")
            .ok()
            .and_then(|d| d.parse().ok())
            .unwrap_or(1);
        // HH:MM or HH:MM:SS.
        let p: Vec<u64> = t.split(':').filter_map(|x| x.parse().ok()).collect();
        if p.len() >= 2 {
            w.run_until(at(day, p[0], p[1]) + p.get(2).copied().unwrap_or(0));
        }
    }
    if let Some(b) = std::env::var("EC_INSPECT_BUILDING")
        .ok()
        .and_then(|b| b.parse().ok())
    {
        // QA: open the building panel for building `b`.
        inspect = Inspect::Building(b);
    }
    if let Some(r) = std::env::var("EC_INSPECT_RESIDENT")
        .ok()
        .and_then(|r| r.parse().ok())
    {
        // QA: open the person panel for resident `r`.
        inspect = Inspect::Resident(r);
    }
    if let Some(d) = std::env::var("EC_INSPECT_DELIVERY")
        .ok()
        .and_then(|d| d.parse().ok())
    {
        // QA: open the delivery panel for shipment `d`.
        inspect = Inspect::Delivery(d);
    }
    if let Some(f) = std::env::var("EC_INSPECT_FIELD")
        .ok()
        .and_then(|f| f.parse().ok())
    {
        // QA: open the field panel for field `f`.
        inspect = Inspect::Field(f);
    }
    if let Some(e) = std::env::var("EC_INSPECT_WAY")
        .ok()
        .and_then(|e| e.parse::<u32>().ok())
        .filter(|e| w.graph.edges.get(*e as usize).is_some_and(|x| !x.removed))
    {
        // QA: open the panel for the way (graph edge) `e`.
        inspect = Inspect::Way(e);
    }
    if let Some(j) = std::env::var("EC_INSPECT_JUNCTION")
        .ok()
        .and_then(|j| j.parse().ok())
    {
        // QA: open the junction panel for junction `j`.
        inspect = Inspect::Junction(j);
    }
    // QA: EC_INSPECT_ANIMAL=n (or "out", "out:hedgehog": the first animal,
    // or the first of a kind, out in the open) opens its panel with the
    // camera on it; EC_NAME_ANIMAL=name
    // names it first; EC_INSPECT_JOURNAL opens the journal.
    let mut qa_follow = None;
    if let Ok(a) = std::env::var("EC_INSPECT_ANIMAL") {
        let id = match a.strip_prefix("out") {
            // "out" or "out:hedgehog": the first of that kind out.
            Some(kind) => w
                .wild_visible(w.tick)
                .into_iter()
                .find(|x| x.1.name().contains(kind.trim_start_matches(':')))
                .map(|x| x.0 .0),
            None => a.parse().ok(),
        };
        if let Some(id) = id {
            if let Ok(name) = std::env::var("EC_NAME_ANIMAL") {
                let said = name_animal(&mut w, id, &name);
                eprintln!("EC_NAME_ANIMAL: {said}");
            }
            inspect = Inspect::Animal(id);
            qa_follow = Some(Follow::Animal(id));
        }
    }
    if std::env::var("EC_INSPECT_JOURNAL").is_ok() {
        inspect = Inspect::Journal;
    }
    if std::env::var("EC_AUTOPLAY").is_ok() && !families {
        if let Some(j) = qa_village(&mut w) {
            inspect = Inspect::Junction(j.0);
        }
    }
    // QA: EC_SWITCH_PREVIEW opens the preview of switching who pays for
    // public works, as F1 does (after any autoplay set-up, so its figures
    // are the world's as it starts).
    let qa_switch = std::env::var("EC_SWITCH_PREVIEW").ok().and_then(|_| {
        use ec_sim::works::{WorksMode, START_GRANT_P};
        let (mode, grant) = if w.works.mode == WorksMode::Management {
            (WorksMode::Creative, 0)
        } else {
            (WorksMode::Management, START_GRANT_P)
        };
        w.preview_public_works(mode, grant).ok()
    });
    if qa_switch.is_some() {
        inspect = Inspect::Switch;
    }
    // QA: EC_JUNCTION_DRAFT=lights (or stop: Stop on every Give Way arm)
    // drafts that at the open junction and estimates it, as Shift+Enter
    // does.
    let mut qa_draft = None;
    if let (Ok(kind), Inspect::Junction(j)) = (std::env::var("EC_JUNCTION_DRAFT"), inspect) {
        if let Some(mut p) = w.junction_plan(JunctionId(j)) {
            match kind.as_str() {
                "lights" => p.set_lights(!p.lights),
                "stop" => {
                    for x in p.signs.iter_mut().filter(|x| x.sign == Sign::GiveWay) {
                        x.sign = Sign::Stop;
                    }
                }
                _ => {}
            }
            let pv = w.preview_junction(&p, true);
            qa_draft = Some((p, (w.tick, pv)));
        }
    }
    // QA: EC_WORKS_DRAFT=extend|shop|move drafts works on the inspected
    // building, as 6 or 7 do.
    let works_draft = match (std::env::var("EC_WORKS_DRAFT").as_deref(), inspect) {
        (Ok("extend"), Inspect::Building(b)) => {
            Some(works_view::draft_extension(BuildingId(b), None))
        }
        (Ok("shop"), Inspect::Building(b)) => Some(works_view::draft_shop(BuildingId(b), None)),
        (Ok("move"), Inspect::Building(b)) => {
            let a = works_view::draft_shop(BuildingId(b), None);
            Some(works_view::draft_shop(BuildingId(b), Some(&a)))
        }
        _ => None,
    };
    // QA: EC_USE_PACKS=1 uses the content packs in the packs folder at
    // the start, as Shift+B does.
    let mut start_msgs = region_msgs;
    // Section 71: the player's settings, from their own file (QA settings
    // from the environment over them, not written unless changed).
    let settings_path = crate::settings::path(&out_dir);
    let (mut prefs, prefs_notes) = crate::settings::load(&settings_path);
    crate::settings::qa(&mut prefs);
    start_msgs.extend(prefs_notes);
    if std::env::var("EC_USE_PACKS").is_ok() {
        // After any message about the start (a recovered save's included).
        start_msgs.extend(use_packs(&mut w, &packs_dir()));
    }
    let defs = w.all_defs();
    let start_msgs: VecDeque<String> = start_msgs
        .into_iter()
        .rev()
        .map(|m| format!("{}  {m}", fmt_hm(w.tick)))
        .collect();
    // QA: EC_TOOL_DEF=<definition id> starts with the building tool on it.
    let start_tool = std::env::var("EC_TOOL_DEF")
        .ok()
        .and_then(|id| defs.iter().position(|d| d.id == id))
        .map(Tool::Building);
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: match start {
                Start::Playtest(p) => format!(
                    "English Countryside - first-session playtest, {} (PLACEHOLDER VIEW)",
                    p.label()
                ),
                Start::Review => "English Countryside - T-12 review run (PLACEHOLDER VIEW)".into(),
                _ => "English Countryside - village from scratch (PLACEHOLDER VIEW)".into(),
            },
            resolution: WindowResolution::new(1600, 900),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.80)))
    .init_resource::<wet_view::Puddles>()
    .init_resource::<crate::scene_view::SceneAnim>()
    .init_resource::<crate::wildlife_view::WildNow>()
    // The text size and reduced motion kept in the settings (QA: EC_TEXT=1
    // or 2 starts with larger text, as Ctrl+F4).
    .insert_resource(crate::wildlife_view::TextSize(prefs.text))
    .insert_resource(crate::wildlife_view::ReducedMotion(prefs.reduced_motion))
    .init_resource::<crate::captions::Captions>()
    .insert_resource(Village {
        // QA: EC_PREVIEW_SKY=n shows sky n (0 clear .. 7 snow) for its look.
        preview_sky: std::env::var("EC_PREVIEW_SKY")
            .ok()
            .and_then(|x| x.parse::<usize>().ok())
            .and_then(|i| ec_sim::weather::Sky::ALL.get(i).copied()),
        // QA: EC_SPEED picks a speed key (0 to 3).
        speed: std::env::var("EC_SPEED")
            .ok()
            .and_then(|x| x.parse().ok())
            .filter(|x: &usize| *x < SPEEDS.len())
            .unwrap_or(1),
        // QA: start paused for a still screenshot (the review run
        // only moves the camera).
        paused: std::env::var("EC_PAUSED").is_ok() || review.is_some(),
        tool: start_tool.unwrap_or(if families { Tool::None } else { Tool::Road(0) }),
        follow: qa_follow,
        recording,
        inspect,
        mode_preview: qa_switch,
        castle_plan: qa_castle_plan,
        castle_use: qa_castle_use,
        planning: qa_plan,
        // QA: pick a junction arm and one of its turns for a screenshot.
        arm: qa_index("EC_ARM"),
        turn: qa_index("EC_TURN"),
        messages: start_msgs,
        region,
        jdraft: qa_draft.as_ref().map(|x| x.0.clone()),
        jpreview: qa_draft.map(|x| x.1),
        works_draft,
        game: loaded_game.unwrap_or_else(crate::saves::new_game_id),
        present: if prefs.gentle {
            crate::scene_view::Presentation::Gentle
        } else {
            crate::scene_view::Presentation::Standard
        },
        ..Village::fresh(w, out_dir)
    })
    .insert_resource(crate::settings::Settings::new(prefs, settings_path))
    // Section 71: moved keys are turned into the keys whose jobs they do
    // just after the keyboard is read, and back just before; the settings
    // panel reads the keyboard itself.
    .add_systems(
        PreUpdate,
        (
            keys_unmap.before(bevy::input::InputSystems),
            (keys_map, settings_panel)
                .chain()
                .after(bevy::input::InputSystems),
        ),
    )
    .add_systems(Startup, (crate::use_ui_font, setup))
    .add_systems(
        Update,
        (
            (
                review_quiet,
                name_entry,
                input,
                review_drive,
                advance,
                record,
                spawn_new,
                fit_ground,
                brook_view,
                standing_vis,
                paint_vis,
                modules_vis,
                wet_vis,
                field_vis,
                sheep_vis,
            )
                .chain(),
            (
                wild_now,
                wild_vis,
                damage_vis,
                stall_vis,
                castle_vis,
                looks_vis,
                sync,
                draw,
                camera,
                photo_system,
                wild_tags,
                text_size,
                settings_keep,
                weather_view,
                ui,
                access_ui,
            )
                .chain(),
        )
            .chain(),
    );
    // T-12 (Section 62): the review run drives the camera.
    if let Some(r) = review {
        app.insert_resource(r);
    }
    app.run();
}

/// QA only: a small index from the environment, 0 when unset.
fn qa_index(name: &str) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

/// QA only: the same commands a player would issue, for screenshots.
/// Returns the junction to show in the inspector.
fn qa_village(w: &mut SimWorld) -> Option<JunctionId> {
    let m = |x: i64, y: i64| PosMm::new(x * 1000, y * 1000, 0);
    let road = |w: &mut SimWorld, a: (i64, i64), b: (i64, i64), kind| {
        let _ = w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind,
            bend: None,
            raised: false,
        });
    };
    road(w, (300, 0), (100, 0), EdgeKind::Street);
    road(w, (200, -60), (200, 60), EdgeKind::Street);
    road(w, (200, 26), (265, 26), EdgeKind::ServiceLane);
    // A curved street round to the west and a footbridge over the main street.
    let _ = w.submit(Command::BuildRoad {
        a: m(200, 60),
        b: m(110, 60),
        kind: EdgeKind::Street,
        bend: Some(m(155, 100)),
        raised: false,
    });
    let _ = w.submit(Command::BuildRoad {
        a: m(185, -40),
        b: m(185, 40),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: true,
    });
    for x in [120, 135, 150, 165] {
        for (y, rot) in [(6, 0), (-6, 2)] {
            let _ = w.submit(Command::PlaceBuilding {
                def: "ec.cottage".into(),
                front: m(x, y),
                rot,
            });
        }
    }
    let _ = w.submit(Command::PlaceBuilding {
        def: "ec.shop_with_flat".into(),
        front: m(250, 6),
        rot: 0,
    });
    let _ = w.submit(Command::PlaceBuilding {
        def: "ec.pub".into(),
        front: m(240, -6),
        rot: 2,
    });
    // The crossroads on the main street: Stop on the north arm, a zebra on
    // the east arm.
    let jn = w
        .junctions
        .junctions
        .iter()
        .find(|j| !j.removed && w.graph.node(j.node).pos == m(200, 0))
        .cloned();
    if let Some(jn) = &jn {
        for a in &jn.approaches {
            let ap = w.junctions.approach(*a).clone();
            if ap.dir.1 > 900 {
                let _ = w.submit(Command::SetApproachSign {
                    approach: ap.id,
                    sign: Sign::Stop,
                });
            }
            if ap.dir.0 > 900 {
                let x = w
                    .junctions
                    .crossings
                    .iter()
                    .find(|x| !x.removed && x.approach == ap.id)
                    .map(|x| x.id);
                if let Some(x) = x {
                    let _ = w.submit(Command::SetCrossing {
                        crossing: x,
                        kind: CrossingKind::Zebra,
                    });
                }
            }
        }
    }
    let _ = w.submit(Command::SetSettlement {
        enabled: true,
        max_households: MAX_HOUSEHOLDS,
    });
    w.run_until(at(1, 16, 30));
    jn.map(|j| j.id)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut v: ResMut<Village>,
) {
    // QA: EC_CAM=x,y,dist looks at (x, y) metres (x east, y north).
    let qa_cam = std::env::var("EC_CAM").ok().and_then(|c| {
        let v: Vec<f32> = c.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 3).then(|| MainCamera {
            focus: Vec3::new(v[0], 0.0, -v[1]),
            dist: v[2],
            // QA: EC_YAW turns it, degrees (0 looks north).
            yaw: std::env::var("EC_YAW")
                .ok()
                .and_then(|y| y.parse::<f32>().ok())
                .unwrap_or(0.0)
                .to_radians(),
        })
    });
    // QA (Section 61): EC_VIEW=street starts at street level where EC_CAM
    // looks; =ride rides the nearest train or bus once one is on the map.
    let mut viewer = Viewer::default();
    if let Some(c) = &qa_cam {
        let w = &v.w;
        viewer.walker =
            street_view::walker_from_aerial(c.focus, c.yaw, |p| street_view::walk_blocked(w, p));
        viewer.aerial_dist = c.dist;
    }
    match std::env::var("EC_VIEW").ok().as_deref() {
        Some("street") => viewer.mode = ViewMode::Street,
        Some("ride") => viewer.want_ride = true,
        _ => {}
    }
    // QA: EC_LOOK, degrees right of ahead from a seat.
    if let Some(l) = std::env::var("EC_LOOK")
        .ok()
        .and_then(|l| l.parse::<f32>().ok())
    {
        viewer.look = l.to_radians();
    }
    commands.insert_resource(viewer);
    commands.spawn((
        Camera3d::default(),
        Transform::default(),
        if let Some(c) = qa_cam {
            c
        } else if v.recording.is_some() {
            // The playtest hamlet: the village street from the county road, with
            // open ground to the west and north for the high street.
            MainCamera {
                focus: Vec3::new(195.0, 0.0, -15.0),
                dist: 190.0,
                yaw: 0.0,
            }
        } else if v.w.residents.is_empty() {
            MainCamera {
                focus: Vec3::new(210.0, 0.0, 0.0),
                dist: 140.0,
                yaw: 0.0,
            }
        } else {
            // The families village: Main Street with Mill Lane to the north,
            // the carrier's yard and the county road to the east.
            MainCamera {
                focus: Vec3::new(40.0, 0.0, -50.0),
                dist: 380.0,
                yaw: 0.0,
            }
        },
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 600.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(60.0, 120.0, 40.0).looking_at(Vec3::ZERO, Vec3::Y),
        Sun,
    ));
    // A unit slab, stretched by `fit_ground` under everything built.
    let (hx, hy) = (
        ec_sim::blank::MAP_HALF_X as f32 / 1000.0,
        ec_sim::blank::MAP_HALF_Y as f32 / 1000.0,
    );
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 0.2, 1.0))),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.55, 0.33),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.15, 0.0).with_scale(Vec3::new(hx * 2.0, 1.0, hy * 2.0)),
        Ground,
    ));
    let text = |size: f32, top: f32, left: Option<f32>, right: Option<f32>, width: f32| {
        (
            Text::new(""),
            TextFont {
                font_size: size.into(),
                ..default()
            },
            TextColor(Color::WHITE),
            BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.8)),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(top),
                left: left.map(Val::Px).unwrap_or(Val::Auto),
                right: right.map(Val::Px).unwrap_or(Val::Auto),
                width: Val::Px(width),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
        )
    };
    // Clock above the inspector, stacked so a long preview never overlaps it.
    let stacked = |size: f32, width: f32| {
        let (t, f, c, b, mut n) = text(size, 0.0, None, None, width);
        n.position_type = PositionType::Relative;
        (t, f, c, b, n)
    };
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(8.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|p| {
            p.spawn((stacked(15.0, 560.0), ClockText));
            p.spawn((stacked(13.0, 460.0), PanelText));
        });
    commands.spawn((text(13.0, 8.0, None, Some(8.0), 340.0), HelpText));
    // Section 71: the settings panel in the middle, over everything, and
    // the captions low in the middle.
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(120.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-330.0)),
            width: Val::Px(660.0),
            padding: UiRect::all(Val::Px(14.0)),
            ..default()
        },
        Visibility::Hidden,
        ZIndex(10),
        SettingsText,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(24.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-300.0)),
            width: Val::Px(600.0),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
            ..default()
        },
        Visibility::Hidden,
        ZIndex(5),
        CaptionText,
    ));
    // Section 64: name tags over wild animals, placed each frame.
    for i in 0..crate::wildlife_view::TAGS {
        commands.spawn((
            Text::new(""),
            TextFont {
                font_size: 12.0.into(),
                ..default()
            },
            TextColor(Color::WHITE),
            BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.55)),
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(3.0), Val::Px(1.0)),
                ..default()
            },
            Visibility::Hidden,
            // Under the panels: a tag never covers their text.
            ZIndex(-1),
            crate::wildlife_view::WildTag(i),
        ));
    }
    if v.region.is_some() && std::env::var("EC_LOAD").is_err() {
        // The region's preview is already in the messages.
    } else if v.recording.is_some() && std::env::var("EC_LOAD").is_err() {
        v.msg("Monday evening in the hamlet. The county road comes in from the east onto the village street (Road 1, then Road 2), with the carrier's yard, the pub, the school, the workshop and five households along it. There is no shop.");
    } else if v.w.residents.is_empty() {
        v.msg("A blank map. The regional road comes in from the east. Build a street off it, then homes.");
    } else if v.messages.iter().any(|m| m.contains("could not be opened")) {
        // EC_LOAD recovered a damaged save: its message says from what.
    } else if let Ok(path) = std::env::var("EC_LOAD") {
        let name = std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or(path);
        let day = day_of(v.w.tick);
        let m = format!("Loaded {name}: day {day} ({}).", v.w.date_label(day));
        v.msg(m);
    } else if day_of(v.w.tick) > 1 {
        // QA start later on: the opening story no longer fits.
        let what = "The families' village".to_string();
        let m = format!(
            "{what}, {} days on ({}).",
            day_of(v.w.tick) - 1,
            v.w.date_label(day_of(v.w.tick))
        );
        v.msg(m);
    } else {
        v.msg("Four households live here. Tom takes Lily to school, works, and his parents on Mill Lane fetch her at 15:15. Try removing Mill Lane in the afternoon.");
    }
}

/// Did the player just press a key that moves the camera (which stops it
/// following someone)?
/// Alt+arrows nudge a building instead.
fn camera_keys_pressed(keys: &ButtonInput<KeyCode>) -> bool {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let wasd = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    let arrows = [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
    ];
    wasd.iter().any(|k| keys.just_pressed(*k))
        || (!alt && arrows.iter().any(|k| keys.just_pressed(*k)))
}

/// The ground point `p` (m) snapped to the grid (`grid_m` metres): the
/// grid step counted in whole millimetres so no float rounding creeps in.
fn to_mm(p: Vec2, grid_m: f32) -> PosMm {
    let step_mm = (grid_m * 1000.0).round() as i64;
    let s = |x: f32| (x / grid_m).round() as i64 * step_mm;
    PosMm::new(s(p.x), s(p.y), 0)
}

#[allow(clippy::too_many_arguments)]
fn input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut v: ResMut<Village>,
) {
    let (Ok(window), Ok(cam)) = (windows.single(), cams.single()) else {
        return;
    };
    // QA: a screenshot without panels has no tool cursor either.
    let ground = cursor_ground(window, cam).filter(|_| !qa_no_panels());
    let step = if v.grid { 1.0 } else { 0.1 };
    v.cursor = ground.map(|g| to_mm(g, step));
    // A building just placed stays in hand until the cursor moves away.
    if let (Some(at), Some(c)) = (v.just_placed, v.cursor) {
        if at.dist_mm(c) > JUST_PLACED_MM || !matches!(v.tool, Tool::Building(_)) {
            v.just_placed = None;
        }
    }
    drop_look_kept(&mut v);
    // Typing an animal's name: the keys are the name box's.
    if v.keys_eaten || v.typing() {
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        v.paused = !v.paused;
    }
    for (i, k) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .iter()
    .enumerate()
    {
        if keys.just_pressed(*k) {
            v.speed = i;
            v.paused = false;
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        v.tool = match v.tool {
            _ if shift => Tool::Rail,
            Tool::Road(i) => Tool::Road((i + 1) % ROAD_KINDS.len()),
            _ => Tool::Road(0),
        };
        v.road_start = None;
        v.road_bend = None;
        if shift {
            let m = match v.w.line_end() {
                Some(_) if v.w.rail.sections.is_empty() => {
                    "Railway: click where the line from the main line should go (yellow ball: its start)"
                }
                Some(_) => "Railway: click where the line should go next from its end",
                None => "No railway can reach this map: there is no county road",
            };
            v.msg(m);
        }
    }
    let alt_c = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if keys.just_pressed(KeyCode::KeyC) && !alt_c {
        v.curve = !v.curve;
        v.road_bend = None;
        if !matches!(v.tool, Tool::Road(_) | Tool::Rail) {
            v.tool = Tool::Road(0);
            v.road_start = None;
        }
        let m = if v.curve {
            "Curved roads: click the start, then where it bends, then the end"
        } else {
            "Straight roads"
        };
        v.msg(m);
    }
    // (Alt+V: camera routes, Section 90.)
    if keys.just_pressed(KeyCode::KeyV) && !alt_c {
        v.raised = !v.raised;
        if !matches!(v.tool, Tool::Road(_) | Tool::Rail) {
            v.tool = Tool::Road(0);
            v.road_start = None;
            v.road_bend = None;
        }
        let m = if v.raised {
            "Bridge on: the road rises 5 m and passes over what it crosses"
        } else {
            "Bridge off: roads stay on the ground and meet what they cross"
        };
        v.msg(m);
    }
    let shift_b = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl_b = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    if keys.just_pressed(KeyCode::KeyG) && ctrl_b {
        next_paint(&mut v);
        let m = ec_sim::ground_paint::MATERIALS[match v.tool {
            Tool::Paint(k) => k,
            _ => 0,
        }];
        v.msg(format!(
            "Painting the ground: {} (Ctrl+G again: the next)",
            m.name
        ));
    } else if keys.just_pressed(KeyCode::KeyB) && ctrl_b {
        next_prop_kind(&mut v);
        v.road_start = None;
        v.road_bend = None;
    } else if keys.just_pressed(KeyCode::KeyB) && shift_b {
        // Content packs (T-13): use every pack in the packs folder.
        let dir = packs_dir();
        let said = use_packs(&mut v.w, &dir);
        v.defs = v.w.all_defs();
        if let Tool::Building(i) = v.tool {
            if i >= v.defs.len() {
                v.tool = Tool::Building(0);
            }
        }
        for m in said {
            v.msg(m);
        }
    } else if keys.just_pressed(KeyCode::KeyB) {
        let n = v.defs.len();
        v.tool = match v.tool {
            Tool::Building(i) => Tool::Building((i + 1) % n),
            _ => Tool::Building(0),
        };
        v.road_start = None;
        v.road_bend = None;
    }
    if keys.just_pressed(KeyCode::KeyH)
        && !(keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
    {
        v.tool = Tool::Field;
        v.road_start = None;
        v.road_bend = None;
        v.field_corners.clear();
        v.field_gen += 1;
        if field_view::nearest_farm(&v.w, &[PosMm::default()]).is_none() {
            v.msg("Fields are worked from a farmyard: build one first (B until Farmyard)");
        } else {
            v.msg("Field: click its corners, then Enter (or click the first corner)");
        }
    }
    if v.tool == Tool::Field
        && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))
    {
        finish_field(&mut v);
    }
    zone_tool_key(&keys, &mut v);
    defence_keys(&keys, &mut v);
    placing_keys(&keys, &mut v);
    // Shift+Backspace on a plot unzones it (zone_keys), not the bulldozer.
    let unzoning = matches!(v.inspect, Inspect::Plot(..))
        && (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight));
    // Delete on the plan panel takes a group off the plan (plan_keys).
    let on_plan = v.inspect == Inspect::Plan;
    let ctrl_del = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight)
        || keys.pressed(KeyCode::SuperLeft)
        || keys.pressed(KeyCode::SuperRight);
    // (Alt+Backspace takes a camera route's last key back, Section 90.)
    let alt_del = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !unzoning
        && !on_plan
        && !alt_del
        && (keys.just_pressed(KeyCode::Backspace) || keys.just_pressed(KeyCode::Delete))
    {
        if ctrl_del {
            demolish_inspected(&mut v);
        } else {
            bulldozer_key(&mut v);
        }
    }
    escape_keys(
        // (Esc while a camera route plays only stops it: Section 90.)
        keys.just_pressed(KeyCode::Escape) && v.cine.is_none(),
        mouse.just_pressed(MouseButton::Right),
        &mut v,
    );
    junction_keys(&keys, &mut v);
    zone_keys(&keys, &mut v);
    metro_keys(&keys, &mut v);
    plan_keys(&keys, &mut v);
    works_keys(&keys, &mut v);
    field_keys(&keys, &mut v);
    animal_keys(&keys, &mut v);
    switch_keys(&keys, &mut v);
    castle_keys(&keys, &mut v);
    looks_keys(&keys, &mut v);
    road_keys(&keys, &mut v);
    prop_keys(&keys, &mut v);
    paint_keys(&keys, &mut v);
    module_keys(&keys, &mut v);
    hog_keys(&keys, &mut v);
    fav_keys(&keys, &mut v);
    photo_keys(&keys, &mut v);
    route_keys(&keys, &mut v, time.elapsed_secs());
    stats_keys(&keys, &mut v);
    unlock_keys(&keys, &mut v);
    speed_keys(&keys, &mut v);
    if keys.just_pressed(KeyCode::KeyI)
        && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
    {
        let m = eyedrop(&mut v);
        v.msg(m);
    }
    calendar_keys(&keys, &mut v);
    let ctrl_p = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight)
        || keys.pressed(KeyCode::SuperLeft)
        || keys.pressed(KeyCode::SuperRight);
    if keys.just_pressed(KeyCode::KeyP)
        && !ctrl_p
        && !(keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
    {
        next_person(&mut v);
    }
    let shift_f = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let alt_f = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if alt_f {
        // Alt+F: favourites (Section 86).
    } else if keys.just_pressed(KeyCode::KeyF) && shift_f {
        // Watch (or stop watching) the person in the panel without the
        // camera following them (T-16): they stay in full detail on the
        // watch list, however far away they are.
        if let Inspect::Resident(r) = v.inspect {
            let rid = ResidentId(r);
            let cmd = if v.w.is_watched(rid) {
                Command::Unwatch { resident: rid }
            } else {
                Command::Watch { resident: rid }
            };
            let said = match v.w.submit(cmd) {
                Ok(m) => m,
                Err(e) => e,
            };
            v.msg(&said);
        } else {
            v.msg("Click a person first, then Shift+F to watch them");
        }
    } else if keys.just_pressed(KeyCode::KeyF) {
        let target = match v.inspect {
            Inspect::Resident(r) => Some(Follow::Resident(r)),
            Inspect::Animal(a) => Some(Follow::Animal(a)),
            Inspect::Delivery(sid) => {
                v.w.shipments
                    .get(sid as usize)
                    .map(|sh| Follow::Cart(sh.cart.0))
            }
            _ => None,
        };
        if v.follow.is_some() && (target.is_none() || target == v.follow) {
            // Following someone watches them; stopping lets them go.
            if let Some(Follow::Resident(r)) = v.follow {
                if v.w.is_watched(ResidentId(r)) {
                    let _ = v.w.submit(Command::Unwatch {
                        resident: ResidentId(r),
                    });
                }
            }
            v.follow = None;
            v.msg("Stopped following");
        } else if let Some(t) = target {
            let said = match t {
                Follow::Resident(r) => follow_watch(&mut v.w, ResidentId(r)),
                Follow::Cart(_) | Follow::Animal(_) => {
                    "Following (F again, or pan, to stop)".to_string()
                }
            };
            v.follow = Some(t);
            let v2 = &mut *v;
            if let Some(rec) = v2.recording.as_mut() {
                let wall = rec.wall();
                let who = match t {
                    Follow::Resident(r) => v2.w.residents[r as usize].name.clone(),
                    Follow::Cart(c) => format!("the handcart {}", v2.w.carts[c as usize].name),
                    Follow::Animal(a) => v2.w.animal_label(AnimalId(a)),
                };
                rec.session
                    .note(&v2.w, wall, format!("started following {who} (F)"));
            }
            v.msg(said);
        } else {
            v.msg("Click a person, an animal or a handcart first, then F to follow them");
        }
    }
    if camera_keys_pressed(&keys) {
        v.follow = None;
    }
    if keys.just_pressed(KeyCode::KeyI)
        && !(keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight))
    {
        if let Inspect::Building(b) = v.inspect {
            match delivery_for_building(&v.w, BuildingId(b)) {
                Some(sid) => v.inspect = Inspect::Delivery(sid.0),
                None => v.msg("No delivery on its way here"),
            }
        }
    }
    if keys.just_pressed(KeyCode::F10)
        && region_key(
            keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            &v,
        )
    {
        let m = next_region(&mut v);
        v.msg(m);
    } else if keys.just_pressed(KeyCode::F10) {
        let v = &mut *v;
        if let Some(rec) = v.recording.as_mut() {
            write_record(rec, &v.w);
            let m = format!("Playtest record written to {}", rec.path.display());
            v.msg(m);
        }
    }
    if keys.just_pressed(KeyCode::KeyO) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        if shift {
            // Hold the village's weather as it is, or let it carry on.
            let sky = match v.w.weather.hold {
                Some(_) => None,
                None => v.w.weather_now().map(|n| n.sky),
            };
            let r = v.w.submit(Command::HoldWeather { sky });
            let m = r.unwrap_or_else(|e| format!("Cannot hold the weather: {e}"));
            v.msg(m);
        } else {
            v.preview_sky = sky::next_preview(v.preview_sky);
            let m = match v.preview_sky {
                Some(p) => format!("Sky preview: {} (look only)", p.label()),
                None => "Sky preview off: the village's own weather".to_string(),
            };
            v.msg(m);
        }
    }
    let shift_held = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if keys.just_pressed(KeyCode::KeyN) && shift_held {
        // Shut the county road beyond the boundary for a day, or open it.
        let hours = if v.w.road_shut() { 0 } else { 24 };
        let r = v.w.submit(Command::ShutCountyRoad { hours });
        let m = r.unwrap_or_else(|e| format!("Cannot shut the county road: {e}"));
        v.msg(m);
    } else if keys.just_pressed(KeyCode::KeyN) {
        let on = !v.w.settlement.enabled;
        let r = v.w.submit(Command::SetSettlement {
            enabled: on,
            max_households: MAX_HOUSEHOLDS,
        });
        let m = r.unwrap_or_else(|e| e);
        v.msg(m);
    }
    let ctrl_down = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if keys.just_pressed(KeyCode::F6) && ctrl_down {
        // Section 63: how collisions are shown (a view setting only).
        v.present = v.present.next();
        let m = format!("Collisions shown: {}", v.present.label());
        v.msg(m);
    } else if keys.just_pressed(KeyCode::F6) {
        // The road under the cursor on or off the parish gritting route.
        match v.cursor.and_then(|c| nearest_road(&v.w, c)) {
            Some(road) => {
                let on = !v.w.on_grit_route(road);
                let r = v.w.submit(Command::GritRoad { road, on });
                let m = r.unwrap_or_else(|e| format!("Cannot grit it: {e}"));
                v.msg(m);
            }
            None => {
                v.msg("Point at a road, then F6 puts it on the gritting route (or takes it off)")
            }
        }
    }
    if keys.just_pressed(KeyCode::F7) {
        // Found a new village at the cursor: with its own parish council,
        // or (Shift+F7) looked after by the first village's council.
        let own_council = !(keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight));
        match v.cursor {
            Some(centre) => {
                let name = region_view::next_name(&v.w);
                let r = v.w.submit(Command::FoundVillage {
                    name,
                    centre,
                    own_council,
                });
                let m = r.unwrap_or_else(|e| format!("Cannot found a village there: {e}"));
                v.msg(m);
            }
            None => v.msg("Point at open ground, then F7 founds a new village there"),
        }
    }
    if keys.just_pressed(KeyCode::F8) {
        // A fire station being looked at: cover the other village, or stop.
        let station = match v.inspect {
            Inspect::Building(b) => {
                v.w.places
                    .iter()
                    .find(|p| p.building.0 == b && p.kind == PlaceKind::FireStation)
                    .map(|p| p.id)
            }
            _ => None,
        };
        // The school being looked at, shared with another village (T-08).
        let school = match v.inspect {
            Inspect::Building(b) => {
                v.w.places
                    .iter()
                    .find(|p| p.building.0 == b && p.kind == PlaceKind::School)
                    .map(|p| p.id)
            }
            _ => None,
        };
        let m = match (station, school) {
            (Some(st), _) => station_share_key(&mut v.w, st),
            (None, None) => {
                "Click a school or fire station, then F8 shares it with another village".to_string()
            }
            (None, Some(s)) => {
                let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
                let ctrl =
                    keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
                school_share_key(&mut v.w, s, shift, ctrl)
            }
        };
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F3) {
        // Delegation (Section 49): F3 on a building previews handing its
        // village's council to a delegate under the region's defaults, or
        // taking it back; F3 again does it. Shift+F3 approves the oldest
        // request waiting for you, Ctrl+F3 declines it.
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        let building = match v.inspect {
            Inspect::Building(b) => Some(BuildingId(b)),
            _ => None,
        };
        let v2 = &mut *v;
        let lines = delegate_key(&mut v2.w, &mut v2.delegate_pending, building, shift, ctrl);
        for m in lines.into_iter().rev() {
            v.msg(m);
        }
    }
    if keys.just_pressed(KeyCode::F11) {
        // First responders (Section 34): for the village under the cursor's
        // council (again: wind up); Shift+F11 has that scheme cover the
        // other village's council at 40% (again: stop).
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let m = match v.cursor {
            Some(c) => responders_key(&mut v.w, c, shift),
            None => "Point at a village, then F11 sets up first responders there".to_string(),
        };
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F12) {
        // Metro and tram lines (Section 46): F12 on a station or stop adds
        // it to a new line, Ctrl+F12 opens the line; Shift+F12 stops the
        // line through the stop for 30 minutes (again: restarts it).
        let stop = match v.inspect {
            Inspect::Building(b) => {
                v.w.places
                    .iter()
                    .find(|p| {
                        p.building.0 == b
                            && matches!(p.kind, PlaceKind::MetroStation | PlaceKind::TramStop)
                    })
                    .map(|p| p.id)
            }
            _ => None,
        };
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        let v2 = &mut *v;
        let m = line_key(&mut v2.w, &mut v2.line_stops, stop, shift, ctrl);
        v.msg(m);
    }
    // (Alt+F5 exports statistics: Section 91.)
    if keys.just_pressed(KeyCode::F5) && !alt_del {
        let path = v.out_dir.join("village.ecsave");
        let m = crate::saves::save(&v.w, &path, &v.game);
        let v2 = &mut *v;
        if let Some(rec) = v2.recording.as_mut() {
            let wall = rec.wall();
            rec.session.saves.push(playtest::Moment {
                tick: v2.w.tick,
                wall,
                what: m.clone(),
            });
        }
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F9) {
        // Shift+F9: the newest autosave instead (Section 55).
        let path = if shift_held {
            ec_sim::savefile::autosave_path(&v.out_dir, 1)
        } else {
            v.out_dir.join("village.ecsave")
        };
        let m = load_save(&mut v, &path);
        v.msg(m);
    }
    v.hover_road = match (v.tool, v.cursor) {
        (Tool::Bulldoze, Some(c)) if v.clear.is_none() => nearest_road(&v.w, c),
        _ => None,
    };
    refresh_ghost(&mut v);
    // Preview, recomputed only when something relevant changes.
    let key = v.cursor.map(|c| PreviewKey {
        cursor: c,
        start: v.road_start,
        bend: v.road_bend,
        curve: v.curve,
        raised: v.raised,
        tool: v.tool,
        pose: v.ghost.map(|p| (p.front, p.face)),
        journal: v.w.journal.len(),
        road: v.hover_road,
        // Removing one road depends on who is walking where; clearing an
        // area is judged again only when the box changes (review).
        tick: if v.tool == Tool::Bulldoze && v.clear.is_none() {
            v.w.tick
        } else {
            0
        },
        field_gen: v.field_gen,
        crest_mm: v.crest_mm,
        mirror: v.mirror,
        clear: v.clear,
    });
    if key != v.preview_key {
        v.preview_key = key;
        v.zone_layout = None;
        v.preview = match (v.tool, v.cursor) {
            (Tool::Road(k), Some(c)) => match (v.road_start, v.curve, v.road_bend) {
                (Some(s), false, _) | (Some(s), true, Some(_)) => Some(
                    v.w.preview_road(s, c, ROAD_KINDS[k], v.road_bend, v.raised)
                        .map(|m| m.replacen("built ", "would build ", 1)),
                ),
                _ => None,
            },
            (Tool::Bulldoze, Some(c)) => match (v.clear, v.road_start) {
                (Some(pick), Some(s)) => Some(Ok(v.w.preview_clear(s, c, pick).line(&v.w))),
                (Some(_), None) => None,
                (None, _) => v.hover_road.map(|r| removal_text(&v.w, r)),
            },
            (Tool::Rail, Some(c)) => match (v.curve, v.road_bend) {
                (true, None) => None,
                _ => Some(v.w.preview_railway(c, v.road_bend, v.raised)),
            },
            (Tool::Building(i), Some(_)) if v.ghost.is_some() => {
                let pose = v.ghost.expect("ghost");
                let p = if v.free {
                    v.w.preview_building_free(&placing_id(&v, i), pose)
                } else {
                    v.w.preview_building_at(&placing_id(&v, i), pose)
                };
                let mut money = String::new();
                // The council of the village nearest the spot pays for it
                // (or is paid its levy).
                let council = v.w.council_at(pose.front);
                if p.cost_p > 0 {
                    money.push_str(&format!(
                        "; {}",
                        v.w.works_price_note(p.cost_p, council, p.grant.as_ref())
                    ));
                }
                if p.levy_p > 0 {
                    money.push_str(&format!(
                        "; its builder pays {} {} levy",
                        v.w.council_label(council),
                        v.w.pounds_of_day(p.levy_p)
                    ));
                }
                Some(if p.ok {
                    Ok(if p.warnings.is_empty() {
                        format!("fits here{money}")
                    } else {
                        format!("fits, but {}{money}", p.warnings.join("; "))
                    })
                } else {
                    Err(p.reason.unwrap_or_default())
                })
            }
            (Tool::Field, Some(c)) if v.field_corners.len() >= 2 => {
                let mut corners = v.field_corners.clone();
                if !closes_field(&corners, c) {
                    corners.push(c);
                }
                Some(match field_view::nearest_farm(&v.w, &corners) {
                    Some(farm) => {
                        v.w.preview_field(&field_view::next_name(&v.w), &corners, farm)
                    }
                    None => Err("fields are worked from a farmyard: build one first".into()),
                })
            }
            (Tool::Defence(kind), Some(c)) if !v.defence_points.is_empty() => {
                let mut pts = v.defence_points.clone();
                if closes_ring(&pts, c) {
                    pts.push(pts[0]);
                } else {
                    pts.push(c);
                }
                Some(v.w.preview_defence(kind, &pts, v.crest_mm))
            }
            (Tool::Zone(k), Some(c)) if v.road_start.is_some() => Some(zone_preview(&mut v, k, c)),
            _ => None,
        };
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(c) = v.cursor else { return };
    match v.tool {
        Tool::Road(k) => match (v.road_start, v.curve, v.road_bend) {
            (None, ..) => {
                let s = v.w.road_snap(c);
                v.road_start = Some(s);
            }
            (Some(_), true, None) => v.road_bend = Some(c),
            (Some(s), _, bend) => {
                let raised = v.raised;
                let r = build(
                    &mut v,
                    Command::BuildRoad {
                        a: s,
                        b: c,
                        kind: ROAD_KINDS[k],
                        bend,
                        raised,
                    },
                );
                match r {
                    Ok(m) => {
                        v.msg(m);
                        // Keep drawing from where this section ended.
                        let e = v.w.road_snap(c);
                        v.road_start = Some(e);
                        v.road_bend = None;
                    }
                    Err(e) => v.msg(format!("Not built: {e}")),
                }
            }
        },
        Tool::Bulldoze if v.clear.is_some() => clear_click(&mut v, c),
        Tool::Bulldoze => match v.hover_road {
            Some(road) => {
                let r = build(&mut v, Command::RemoveRoad { road });
                let m = r.unwrap_or_else(|e| format!("Not removed: {e}"));
                v.msg(m);
            }
            None => v.msg("Point at a road you built to remove it"),
        },
        Tool::Building(i) => place_ghost(&mut v, i, c),
        Tool::Prop(k) => {
            let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
            prop_line_click(&mut v, k, c, shift, alt)
        }
        Tool::Paint(k) => {
            let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
            paint_click(&mut v, k, c, shift, alt)
        }
        Tool::Field => {
            if closes_field(&v.field_corners, c) {
                finish_field(&mut v);
            } else if v.field_corners.len() >= 12 {
                v.msg("A field has at most 12 corners: Enter to finish it");
            } else {
                v.field_corners.push(c);
                v.field_gen += 1;
            }
        }
        Tool::Defence(kind) => {
            if closes_ring(&v.defence_points, c) {
                let first = v.defence_points[0];
                v.defence_points.push(first);
                finish_defence(&mut v, kind);
            } else if v.defence_points.len() >= ec_sim::defences::MAX_POINTS - 1 {
                v.msg("That is as many points as a defence takes: Enter to build it");
            } else {
                v.defence_points.push(c);
                v.field_gen += 1;
            }
        }
        Tool::Zone(k) => zone_click(&mut v, k, c),
        Tool::Castle(k) => castle_click(&mut v, k, c),
        Tool::Reserve(k) => {
            if closes_field(&v.field_corners, c) {
                finish_reserve(&mut v, k);
            } else if v.field_corners.len() >= ec_sim::masterplan::AREA_MAX_POINTS {
                v.msg("That is as many corners as kept land takes: Enter to keep it");
            } else {
                v.field_corners.push(c);
                v.field_gen += 1;
            }
        }
        Tool::Rail => {
            if v.curve && v.road_bend.is_none() {
                v.road_bend = Some(c);
            } else {
                let (bend, raised) = (v.road_bend, v.raised);
                let r = build(
                    &mut v,
                    Command::BuildRailway {
                        to: c,
                        bend,
                        raised,
                    },
                );
                let m = r.unwrap_or_else(|e| format!("Not built: {e}"));
                v.msg(m);
                v.road_bend = None;
            }
        }
        Tool::None => pick(&mut v, c),
    }
}

/// Shift+Z: the zoning tool (again: the next kind of house).
fn zone_tool_key(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    if !(shift && !ctrl && keys.just_pressed(KeyCode::KeyZ)) {
        return;
    }
    let k = match v.tool {
        Tool::Zone(k) => (k + 1) % ec_sim::zoning::ZoneKind::ALL.len(),
        _ => 0,
    };
    // A frontage already started keeps its start.
    if !matches!(v.tool, Tool::Zone(_)) {
        v.road_start = None;
    }
    v.tool = Tool::Zone(k);
    v.road_bend = None;
    let m = zoning_view::tool_words(k);
    v.msg(format!(
        "{m}. Click beside a street where the plots go, then where they end"
    ));
}

/// The zoning tool's preview: the plots from the first click to the
/// cursor, kept for drawing, and what zoning them would do.
fn zone_preview(v: &mut Village, k: usize, c: PosMm) -> Result<String, String> {
    let a = v.road_start.ok_or("click beside a street first")?;
    let kind = zoning_view::kind(k);
    let left = v.w.frontage_side(a, c).unwrap_or(true);
    let lay = v.w.layout_frontage(a, c, left, kind)?;
    let note = v.w.frontage_note(&lay, kind);
    v.zone_layout = Some(lay);
    Ok(format!("would zone {note}"))
}

/// A click with the zoning tool: the frontage's start, or its end (and
/// the zone is made).
fn zone_click(v: &mut Village, k: usize, c: PosMm) {
    let Some(a) = v.road_start else {
        v.road_start = Some(c);
        v.msg("Now click where the plots should end (Esc: start again)");
        return;
    };
    let kind = zoning_view::kind(k);
    // While planning, the street may still be a draft on the plan.
    let left = if v.planning.is_some() {
        v.w.plan_frontage_side(a, c)
    } else {
        v.w.frontage_side(a, c)
    }
    .unwrap_or(true);
    match build(
        v,
        Command::ZoneFrontage {
            a,
            b: c,
            left,
            kind,
        },
    ) {
        Ok(m) => {
            v.msg(m);
            v.road_start = None;
            v.zone_layout = None;
            v.preview_key = None;
            if v.planning.is_none() {
                let z = v.w.zoning.zones.len().saturating_sub(1) as u32;
                v.inspect = Inspect::Plot(z, 0);
            }
        }
        Err(e) => v.msg(format!("Not zoned: {e}")),
    }
}

/// On a plot: Enter builds its house, Shift+Enter every free plot in the
/// zone, Tab lets the zone build as homes are wanted (or stops it), F2
/// names the street, Shift+Backspace unzones its free plots. On a
/// building: PageUp and PageDown raise and lower its ground floor 15 cm
/// (Shift: 5 cm).
fn zone_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if let Inspect::Building(b) = v.inspect {
        let step = if shift { 50 } else { 150 };
        let by = if keys.just_pressed(KeyCode::PageUp) {
            step
        } else if keys.just_pressed(KeyCode::PageDown) {
            -step
        } else {
            0
        };
        if by != 0 {
            let building = BuildingId(b);
            let now = v.w.floor_raise(building);
            let mm = (now + by).clamp(0, ec_sim::zoning::RAISE_MAX_MM);
            let r = build(v, Command::SetFloorRaise { building, mm });
            let m = r.unwrap_or_else(|e| format!("Not raised: {e}"));
            v.msg(m);
        }
        return;
    }
    let Inspect::Plot(zone, plot) = v.inspect else {
        return;
    };
    if v.w.zoning.zones.get(zone as usize).is_none() {
        return;
    }
    // Enter finishes a field or a flood defence while those tools are out.
    let enter = matches!(v.tool, Tool::None | Tool::Zone(_))
        && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter));
    if enter {
        let cmd = if shift {
            Command::DevelopZone { zone }
        } else {
            Command::DevelopPlot { zone, plot }
        };
        let r = build(v, cmd);
        let m = r.unwrap_or_else(|e| format!("Not built: {e}"));
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::Tab) {
        let on = !v.w.zoning.zones[zone as usize].auto;
        let r = build(v, Command::SetZoneAuto { zone, on });
        let m = r.unwrap_or_else(|e| format!("Not changed: {e}"));
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F2) {
        let z = &v.w.zoning.zones[zone as usize];
        let name = v.w.roads[z.road.index()].name.clone();
        v.street_naming = Some((zone, name));
    }
    if shift && (keys.just_pressed(KeyCode::Backspace) || keys.just_pressed(KeyCode::Delete)) {
        let r = build(v, Command::Unzone { zone });
        let m = r.unwrap_or_else(|e| format!("Not unzoned: {e}"));
        v.msg(m);
    }
}

/// The works and plot keys (Section 54): 6 and 7 draft works on the
/// inspected house, 8 begins them (Ctrl: the delegate decides), 9 pauses
/// or resumes (Shift: cancels; Ctrl: as the delegate); 0 divides a plot,
/// Shift+0 joins one.
fn works_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let plot = match v.inspect {
        Inspect::Plot(z, p) => Some((z, p)),
        Inspect::Building(b) => {
            v.w.plot_of_building(BuildingId(b))
                .map(|(z, p)| (z as u32, p as u32))
        }
        _ => None,
    };
    if keys.just_pressed(KeyCode::Digit0) {
        let m = match plot {
            None => {
                "Click a zoned plot or a house on one first, then 0 to divide it (Shift+0 to join)"
                    .to_string()
            }
            Some((z, p)) => match works_view::plot_command(&v.w, z, p, shift) {
                Ok(c) => build(v, c).unwrap_or_else(|e| format!("Not changed: {e}")),
                Err(e) => format!("Not changed: {e}"),
            },
        };
        v.msg(m);
    }
    let Inspect::Building(b) = v.inspect else {
        return;
    };
    let b = BuildingId(b);
    if keys.just_pressed(KeyCode::Digit6) {
        let a = works_view::draft_extension(b, v.works_draft.as_ref());
        v.works_draft = Some(a);
        let m = format!(
            "Drafted a rear extension {:.1} m deep: see the panel, 8 begins it",
            a.size_mm as f64 / 1000.0
        );
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::Digit7) {
        let a = works_view::draft_shop(b, v.works_draft.as_ref());
        v.works_draft = Some(a);
        v.msg(if a.door_first {
            "Drafted a shop below, their own door first: see the panel, 8 begins it"
        } else {
            "Drafted a shop below, moving the household out meanwhile: 8 begins it"
        });
    }
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if keys.just_pressed(KeyCode::Digit8) && alt {
        let m = works_view::toggle_works_power(&mut v.w, b);
        v.msg(m);
    } else if keys.just_pressed(KeyCode::Digit8) && shift {
        let m = match v.w.project_on(b).map(|p| p.id) {
            None => "No works under way here to finish".to_string(),
            Some(project) => build(v, Command::FinishProject { project })
                .unwrap_or_else(|e| format!("Not finished: {e}")),
        };
        v.msg(m);
    } else if keys.just_pressed(KeyCode::Digit8) {
        let m = match v.works_draft.filter(|a| a.building == b) {
            None => "Draft works first: 6 a rear extension, 7 a shop below".to_string(),
            Some(mut a) => {
                a.delegate = ctrl;
                match build(v, Command::StartProject { ask: a }) {
                    Ok(m) => {
                        v.works_draft = None;
                        m
                    }
                    Err(e) => format!("Not begun: {e}"),
                }
            }
        };
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::Digit9) {
        let m = match v.w.project_on(b).map(|p| (p.id, p.state)) {
            None => "No works under way here".to_string(),
            Some((project, state)) => {
                let c = if shift {
                    Command::CancelProject {
                        project,
                        delegate: ctrl,
                    }
                } else {
                    Command::PauseProject {
                        project,
                        on: state == ec_sim::redevelop::ProjState::Running,
                        delegate: ctrl,
                    }
                };
                build(v, c).unwrap_or_else(|e| format!("Not changed: {e}"))
            }
        };
        v.msg(m);
    }
}

/// The line keys (F12): add the stop looked at to the line being made,
/// open it (Ctrl), or stop and restart the line through it (Shift).
fn line_key(
    w: &mut SimWorld,
    pending: &mut Vec<PlaceId>,
    stop: Option<PlaceId>,
    shift: bool,
    ctrl: bool,
) -> String {
    use ec_sim::lines::LineMode;
    // Only stations and stops of this world (a load replaces the world).
    pending.retain(|p| {
        p.index() < w.places.len()
            && matches!(
                w.place(*p).kind,
                PlaceKind::MetroStation | PlaceKind::TramStop
            )
    });
    if ctrl {
        if pending.len() < 2 {
            return "Choose at least two stations or stops with F12, then Ctrl+F12 opens the line"
                .into();
        }
        let mode = if w.place(pending[0]).kind == PlaceKind::MetroStation {
            LineMode::Metro
        } else {
            LineMode::Tram
        };
        let first = w.place(pending[0]).name.clone();
        let mut name = first.clone();
        let mut n = 1;
        while w.lines.lines.iter().any(|l| l.name == name) {
            n += 1;
            name = format!("{first} {n}");
        }
        let r = w.submit(Command::BuildLine {
            mode,
            name,
            stops: pending.clone(),
        });
        pending.clear();
        return match r {
            Ok(m) => format!("Opened {m}"),
            Err(e) => format!("Not opened: {e}"),
        };
    }
    let Some(s) = stop else {
        pending.clear();
        return "Click a metro station or tram stop, then F12 adds it to a new line".into();
    };
    if shift {
        let Some(l) = w.lines.lines.iter().find(|l| l.stops.contains(&s)) else {
            return format!("{} is not on a line yet", w.place(s).name);
        };
        let (id, stopped) = (l.id, l.suspended_at(w.tick));
        let minutes = if stopped { 0 } else { 30 };
        return w
            .submit(Command::SuspendLine { line: id, minutes })
            .unwrap_or_else(|e| format!("Not done: {e}"));
    }
    if pending
        .first()
        .is_some_and(|p| w.place(*p).kind != w.place(s).kind)
    {
        pending.clear();
    }
    if !pending.contains(&s) {
        pending.push(s);
    }
    let names: Vec<String> = pending.iter().map(|p| w.place(*p).name.clone()).collect();
    format!(
        "New line: {} ({} stop{}); F12 on the next, Ctrl+F12 to open it",
        names.join(", "),
        names.len(),
        if names.len() == 1 { "" } else { "s" }
    )
}

/// A click this close to the first point closes a defence into a ring.
fn closes_ring(points: &[PosMm], c: PosMm) -> bool {
    points.len() >= 3 && points[0].dist_mm(c) < 3_000
}

/// The flood defence tool's keys: J (again: wall or bank), [ and ] its
/// height, Enter to build; U fits flood guards to the building looked at.
fn defence_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if keys.just_pressed(KeyCode::KeyJ) {
        let kind = match v.tool {
            Tool::Defence(DefenceKind::Wall) => DefenceKind::Bank,
            _ => DefenceKind::Wall,
        };
        v.tool = Tool::Defence(kind);
        v.road_start = None;
        v.road_bend = None;
        v.crest_mm = v.crest_mm.min(kind.max_crest_mm() as u32);
        v.field_gen += 1;
        let m = format!(
            "{}: click along its line, Enter to build it (or click the first point to close a ring); [ and ] lower or raise it ({:.1} m); J again for a {}",
            match kind {
                DefenceKind::Wall => "Flood wall",
                DefenceKind::Bank => "Flood bank",
            },
            v.crest_mm as f64 / 1000.0,
            match kind {
                DefenceKind::Wall => "flood bank",
                DefenceKind::Bank => "flood wall",
            }
        );
        v.msg(m);
    }
    if let Tool::Defence(kind) = v.tool {
        let max = kind.max_crest_mm() as u32;
        let step = |up: bool, c: u32| -> u32 {
            if up {
                (c + 100).min(max)
            } else {
                c.saturating_sub(100)
                    .max(ec_sim::defences::MIN_CREST_MM as u32)
            }
        };
        for (key, up) in [(KeyCode::BracketLeft, false), (KeyCode::BracketRight, true)] {
            if keys.just_pressed(key) {
                v.crest_mm = step(up, v.crest_mm);
                v.field_gen += 1;
                let m = format!("{} {:.1} m high", kind.label(), v.crest_mm as f64 / 1000.0);
                v.msg(m);
            }
        }
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            finish_defence(v, kind);
        }
    }
    if keys.just_pressed(KeyCode::KeyU) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        match v.inspect {
            // Ctrl+U: the building's council lets new tenancies at
            // Affordable Rent or social rent; Ctrl+Shift+U: its
            // homelessness prevention service on or off (Section 48).
            Inspect::Building(b) if ctrl => {
                let m = housing_key(&mut v.w, b, shift);
                v.msg(m);
            }
            // Shift+U: the council buys the building's empty homes to let
            // at social rent (Section 39).
            Inspect::Building(b) if shift => {
                let r = v.w.submit(Command::BuyCouncilHomes {
                    building: BuildingId(b),
                });
                let m = r.unwrap_or_else(|e| format!("No council homes: {e}"));
                v.msg(m);
            }
            Inspect::Building(b) => {
                let r = v.w.submit(Command::FitFloodGuards {
                    building: BuildingId(b),
                });
                let m = r.unwrap_or_else(|e| format!("No flood guards: {e}"));
                v.msg(m);
            }
            _ if ctrl => v.msg(
                "Click a building first, then Ctrl+U for its council's rent rule (Ctrl+Shift+U: prevention service)",
            ),
            _ if shift => v.msg(
                "Click a building first, then Shift+U to buy its empty homes as council homes",
            ),
            _ => v.msg("Click a building first, then U to fit it with flood guards"),
        }
    }
}

/// Ctrl+U on building `b`: its council's rent rule for new lets flips
/// between social and Affordable Rent; with Shift, its homelessness
/// prevention service is started or stopped (Section 48).
fn housing_key(w: &mut SimWorld, b: u32, prevention: bool) -> String {
    let village = w.village_of_building(BuildingId(b));
    let p = w.housing_policy(w.council_of(village));
    let r = if prevention {
        w.submit(Command::SetPrevention {
            village,
            on: !p.prevention,
        })
    } else {
        w.submit(Command::SetRentRule {
            village,
            affordable: !p.affordable,
        })
    };
    r.unwrap_or_else(|e| format!("No change: {e}"))
}

/// The most preview lines shown at once (the message list keeps 8).
const DELEGATE_PREVIEW_LINES: usize = 7;

/// A preview stays good for this long (six game hours); older, F3 shows a
/// fresh one.
const DELEGATE_PREVIEW_TICKS: u64 = ec_sim_core::time::TICKS_PER_DAY / 4;

/// What the first F3 previewed: on which building, which way, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DelegatePreview {
    building: BuildingId,
    on: bool,
    at: u64,
}

/// F3 (Section 49): on building `b`, the first press previews handing its
/// village's council to a delegate under the region's defaults (or taking
/// it back) and the second does it; with Shift or Ctrl, the oldest request
/// waiting for the player is approved or declined. Lines top first.
fn delegate_key(
    w: &mut SimWorld,
    pending: &mut Option<DelegatePreview>,
    building: Option<BuildingId>,
    shift: bool,
    ctrl: bool,
) -> Vec<String> {
    let previewed = pending.take();
    if shift || ctrl {
        let Some(n) = w.waiting_request() else {
            return vec!["No delegate is waiting for your decision".into()];
        };
        let r = w.submit(Command::DecideDelegateRequest {
            request: n,
            approve: !ctrl,
        });
        return vec![r.unwrap_or_else(|e| format!("Not decided: {e}"))];
    }
    let Some(b) = building else {
        return vec![
            "Click a building first, then F3 to hand its council to a delegate (F3 again to confirm)"
                .into(),
        ];
    };
    let village = w.village_of_building(b);
    let on = w.delegate_of(w.council_of(village)).is_none();
    let fresh = previewed.is_some_and(|p| {
        p.building == b && p.on == on && w.tick.saturating_sub(p.at) <= DELEGATE_PREVIEW_TICKS
    });
    if fresh {
        let r = w.submit(Command::SetDelegate {
            village,
            on,
            assignment: None,
        });
        return vec![r.unwrap_or_else(|e| format!("No change: {e}"))];
    }
    match w.delegate_preview(village, on, None) {
        Ok(mut lines) => {
            *pending = Some(DelegatePreview {
                building: b,
                on,
                at: w.tick,
            });
            lines.truncate(DELEGATE_PREVIEW_LINES);
            lines.push(format!(
                "F3 again to {}",
                if on {
                    "hand it to a delegate"
                } else {
                    "run it yourself again"
                }
            ));
            lines
        }
        Err(e) => vec![format!("No delegate: {e}")],
    }
}

/// How far the cursor may move from a building just placed before it is
/// let go (its nudges and turns end), mm.
const JUST_PLACED_MM: i64 = 3_000;

/// The building ghost: pinned by nudges, or on the cursor; facing the
/// street if asked.
fn refresh_ghost(v: &mut Village) {
    v.ghost = match (v.tool, v.pin.or(v.cursor)) {
        (Tool::Building(_), Some(at)) => Some(placing::ghost_pose(
            &v.w.graph,
            at,
            v.heading,
            v.face_street,
            v.setback_mm,
        )),
        _ => None,
    };
}

/// A click with the building tool: builds definition `i` where the ghost
/// stands (the cursor at `c`).
fn place_ghost(v: &mut Village, i: usize, c: PosMm) {
    let Some(pose) = v.ghost else { return };
    let cmd = placing::place_command_as(&placing_id(v, i), pose, v.free);
    match build(v, cmd) {
        Ok(m) => {
            let m = m + &drop_colours(v, i);
            v.msg(m);
            // Still in hand while paused: Alt+arrows and , . nudge and
            // turn it (a building, not a draft on the plan).
            v.just_placed = (v.paused && v.planning.is_none()).then_some(c);
            v.pin = None;
        }
        Err(e) => v.msg(format!("Not built: {e}")),
    }
}

/// Submits a build: through the undo history while paused. While the
/// clock runs the next tick would end the history anyway, so the build goes
/// straight in and no copy of the world is kept.
fn build(v: &mut Village, c: Command) -> Result<String, String> {
    // Planning: roads, buildings and zones go on the masterplan instead.
    if let Some(ui) = v.planning.as_mut() {
        if ec_sim::masterplan::plannable(&c) {
            let (group, phase) = (ui.group, ui.phase);
            let r = v.w.submit(Command::PlanWork {
                group,
                phase,
                work: Box::new(c),
            });
            if r.is_ok() && group == 0 {
                ui.group = v.w.masterplan.draft.next_group;
            }
            return r;
        }
    }
    let Village {
        w, hist, paused, ..
    } = v;
    if *paused {
        hist.submit(w, c)
    } else {
        hist.clear();
        w.submit(c)
    }
}

/// How a region game is set up beyond its seed: the works mode and the
/// calendar, from `--creative`, `--year` and `--relaxed` as for `--blank`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RegionOptions {
    creative: bool,
    year: u32,
    relaxed: bool,
}

impl RegionOptions {
    fn from_args() -> RegionOptions {
        RegionOptions {
            creative: std::env::args().any(|a| a == "--creative"),
            year: std::env::args()
                .skip_while(|a| a != "--year")
                .nth(1)
                .and_then(|y| y.parse().ok())
                .unwrap_or(ec_sim::eras::BASE_YEAR),
            relaxed: std::env::args().any(|a| a == "--relaxed"),
        }
    }
}

/// The region a seed makes, ready to play: the world, what to remember
/// about it, and what to say.
fn region_start(
    seed: u64,
    opts: RegionOptions,
) -> Result<(SimWorld, RegionSeed, Vec<String>), String> {
    let mode = if opts.relaxed {
        ec_sim::eras::EraMode::Relaxed
    } else {
        ec_sim::eras::EraMode::Historical
    };
    let g = ec_sim::regiongen::generate_in(seed, opts.year, mode)
        .ok_or_else(|| format!("--region {seed}: no plan for this seed passed its checks"))?;
    let mut words = region_words(&g);
    if !g.refused.is_empty() {
        words.push(format!(
            "{} thing(s) could not be built in {}: {}",
            g.refused.len(),
            opts.year,
            g.refused.join("; ")
        ));
    }
    let mut w = g.w;
    // It is laid out in Creative (paid by the subsidy); from here the
    // parish pays for public works, as in a new game, unless --creative.
    if !opts.creative {
        if let Err(e) = w.submit(Command::SetPublicWorks {
            mode: ec_sim::works::WorksMode::Management,
            grant_p: ec_sim::works::START_GRANT_P,
        }) {
            words.push(format!("Public works stay in Creative: {e}"));
        }
    }
    let r = RegionSeed {
        seed,
        journal: w.journal.len(),
        opts,
    };
    Ok((w, r, words))
}

/// Does F10 (with `shift` held or not) mean the region key? Only in a
/// game started from a seed: in a playtest Shift+F10 is still F10.
fn region_key(shift: bool, v: &Village) -> bool {
    shift && v.region.is_some()
}

/// F9: the saved world in place of this one; a damaged save is recovered
/// (Section 55) and the message says from what.
fn load_save(v: &mut Village, path: &std::path::Path) -> String {
    match crate::saves::open(path) {
        (Some((w, game)), said) => {
            v.w = w;
            v.game = game;
            v.world_no += 1;
            forget_routes_in_hand(v);
            v.autosaved = Some(ec_sim_core::time::day_of(v.w.tick));
            // The saved world's content packs bring their buildings.
            v.defs = v.w.all_defs();
            if let Tool::Building(i) = v.tool {
                if i >= v.defs.len() {
                    v.tool = Tool::Building(0);
                }
            }
            // Everything drawn from the old world goes; spawn_new rebuilds it.
            v.reload = true;
            v.inspect = Inspect::Village;
            v.road_start = None;
            v.road_bend = None;
            v.hover_road = None;
            v.preview_key = None;
            v.follow = None;
            v.line_stops.clear();
            v.delegate_pending = None;
            // A save is not the region made from the seed: Shift+F10 no
            // longer makes the next one in its place.
            v.region = None;
            v.forget_junction_edits();
            let m = said;
            if let Some(rec) = v.recording.as_mut() {
                let wall = rec.wall();
                rec.session.saves.push(playtest::Moment {
                    tick: v.w.tick,
                    wall,
                    what: m.clone(),
                });
            }
            m
        }
        (None, said) => said,
    }
}

/// What the game says about a region it has just made: the preview, and
/// how to make another.
fn region_words(g: &ec_sim::regiongen::Generated) -> Vec<String> {
    let mut v = ec_sim::regiongen::preview(&g.plan);
    v.push(format!(
        "Shift+F10: the region from seed {} instead (only until you change anything here).",
        g.plan.seed.wrapping_add(1)
    ));
    v
}

/// Shift+F10: the region the next seed makes, in place of this one, while
/// nothing in this one has been changed (SYS-01: preview and regenerate,
/// then local edits).
fn next_region(v: &mut Village) -> String {
    let Some(r) = v.region else {
        return "Shift+F10 makes the region from the next seed: start a region with --region"
            .into();
    };
    // A change is a command the world took: one refused changed nothing.
    let Some(since) = v.w.journal.get(r.journal..) else {
        return format!(
            "This is not the region made from seed {}, so it stays: start the game again with --region {} for the next one",
            r.seed,
            r.seed.wrapping_add(1)
        );
    };
    let changes = since.iter().filter(|j| j.accepted).count();
    if changes > 0 {
        return format!(
            "This region has {changes} change(s) of yours, so it stays: start the game again with --region {} for the next one (F5 saves this one first)",
            r.seed.wrapping_add(1)
        );
    }
    let seed = r.seed.wrapping_add(1);
    let (mut w, next, words) = match region_start(seed, r.opts) {
        Ok(x) => x,
        Err(e) => return format!("{e}; this region stays"),
    };
    v.region = Some(next);
    w.trace_enabled = false;
    // The day starts where a new game's does.
    w.run_until(w.tick.max(at(1, 7, 0)));
    v.w = w;
    v.world_no += 1;
    forget_routes_in_hand(v);
    // Another region is another game: its autosaves are not this one's.
    v.game = crate::saves::new_game_id();
    v.hist.clear();
    v.inspect = Inspect::Village;
    // Nothing half drawn or chosen in the old region carries over.
    v.road_start = None;
    v.road_bend = None;
    v.follow = None;
    v.line_stops.clear();
    v.field_corners.clear();
    v.defence_points.clear();
    v.zone_layout = None;
    v.just_placed = None;
    v.pin = None;
    v.ghost = None;
    v.naming = None;
    v.street_naming = None;
    v.metro_naming = None;
    v.fav_naming = None;
    v.planning = None;
    if matches!(v.tool, Tool::Reserve(_)) {
        v.tool = Tool::None;
    }
    v.people_of = None;
    v.forget_junction_edits();
    world_swapped(v);
    let (last, rest) = words.split_last().expect("preview lines");
    for m in rest {
        v.msg(m.clone());
    }
    last.clone()
}

/// After undo, redo or a nudge the world is the one the history put back:
/// everything drawn from the old one goes.
fn world_swapped(v: &mut Village) {
    v.defs = v.w.all_defs();
    if let Tool::Building(i) = v.tool {
        if i >= v.defs.len() {
            v.tool = Tool::Building(0);
        }
    }
    v.reload = true;
    v.preview_key = None;
    v.hover_road = None;
    v.delegate_pending = None;
    v.look_draft = None;
    // The looks are drawn again for the world as it now is.
    v.looks_sig = 0;
    let places = v.w.places.len();
    v.line_stops.retain(|p| p.index() < places);
    let gone = match v.inspect {
        Inspect::Building(b) => b as usize >= v.w.buildings.len(),
        Inspect::Junction(j) => {
            v.w.junctions
                .junctions
                .get(j as usize)
                .is_none_or(|x| x.removed)
        }
        Inspect::Field(f) => !v.w.field_live(f as usize),
        Inspect::Way(e) => v.w.graph.edges.get(e as usize).is_none_or(|x| x.removed),
        Inspect::Prop(p) => v.w.prop_footprint(p).is_none(),
        Inspect::Plot(z, p) => {
            v.w.zoning
                .zones
                .get(z as usize)
                .is_none_or(|zn| p as usize >= zn.plots.len())
        }
        Inspect::Castle(k) => k as usize >= v.w.castles.list.len(),
        _ => false,
    };
    if gone {
        v.inspect = Inspect::Village;
    }
    // A plan for a castle that is not there, or that has changed since.
    let n = v.w.castles.list.len();
    if v.castle_plan
        .as_ref()
        .is_some_and(|(p, _)| p.castle as usize >= n)
    {
        v.castle_plan = None;
    }
    if v.castle_use
        .as_ref()
        .is_some_and(|u| u.castle as usize >= n)
    {
        v.castle_use = None;
    }
}

/// Undo or redo, as the player asked.
fn undo_redo(v: &mut Village, redo: bool) {
    let r = {
        let Village { w, hist, .. } = &mut *v;
        if redo {
            hist.redo(w)
        } else {
            hist.undo(w)
        }
    };
    match r {
        Ok(m) => {
            world_swapped(v);
            v.just_placed = None;
            v.msg(m);
        }
        Err(_) if !v.paused => {
            v.msg("Undo works while the clock is paused: pause (Space), then build")
        }
        Err(e) => v.msg(e),
    }
}

/// Nudges or turns the building just placed (the history takes it back and
/// places it again changed, or leaves it if the change is refused).
fn amend_last(v: &mut Village, change: impl FnOnce(&Command) -> Option<Command>, what: &str) {
    let r = {
        let Village { w, hist, .. } = &mut *v;
        hist.amend(w, change)
    };
    match r {
        Ok(_) => {
            world_swapped(v);
            v.msg(format!("{what}: {}", last_placed_words(v)));
        }
        Err(e) => v.msg(format!("Not {}: {e}", what.to_lowercase())),
    }
}

/// Where and which way the building just placed stands.
fn last_placed_words(v: &Village) -> String {
    let Some(c) = v.hist.last() else {
        return String::new();
    };
    match placing::pose_of(c) {
        Some(p) => format!(
            "front at ({:.1}, {:.1}) m, {}",
            p.front.x as f64 / 1000.0,
            p.front.y as f64 / 1000.0,
            placing::heading_words(placing::heading_of(p.face))
        ),
        None => String::new(),
    }
}

/// Backspace or Delete: the bulldozer; again, it clears an area of
/// buildings, then roads, then both, then props, then everything, then
/// removes one road again (Sections 76, 80).
fn bulldozer_key(v: &mut Village) {
    if v.tool == Tool::Bulldoze {
        v.clear = match v.clear {
            None => Some(ec_sim::demolition::PICK_BUILDINGS),
            Some(1) => Some(ec_sim::demolition::PICK_ROADS),
            Some(2) => Some(ec_sim::demolition::PICK_BUILDINGS | ec_sim::demolition::PICK_ROADS),
            // Props (Section 80), then everything.
            Some(3) => Some(ec_sim::demolition::PICK_PROPS),
            Some(4) => Some(7),
            _ => None,
        };
    } else {
        v.tool = Tool::Bulldoze;
        v.clear = None;
    }
    v.road_start = None;
    v.road_bend = None;
}

/// A click while clearing an area: the first corner, then the second
/// clears it (through the undo history while paused).
fn clear_click(v: &mut Village, c: PosMm) {
    let Some(pick) = v.clear else { return };
    match v.road_start {
        None => {
            v.road_start = Some(c);
            v.msg("First corner set: click the other corner to clear the area");
        }
        Some(a) => {
            v.road_start = None;
            let r = build(v, Command::ClearArea { a, b: c, pick });
            // What came down is drawn afresh, as after an undo, and its
            // panel closes (review).
            v.reload |= r.is_ok();
            if let Inspect::Building(b) = v.inspect {
                if v.w.demolished(ec_sim_core::ids::BuildingId(b)) {
                    v.inspect = Inspect::Village;
                }
            }
            let m = r.unwrap_or_else(|e| format!("Not cleared: {e}"));
            v.msg(m);
        }
    }
}

/// Ctrl+Backspace (Ctrl+Delete) on a building's panel: demolish it.
fn demolish_inspected(v: &mut Village) {
    if let Inspect::Prop(p) = v.inspect {
        let r = build(v, Command::RemoveProp { prop: p });
        match r {
            Ok(m) => {
                v.msg(m);
                v.inspect = Inspect::Village;
            }
            Err(e) => v.msg(format!("Not taken away: {e}")),
        }
        return;
    }
    let Inspect::Building(b) = v.inspect else {
        v.msg("Click a building first, then Ctrl+Backspace to demolish it");
        return;
    };
    let r = build(
        v,
        Command::Demolish {
            building: ec_sim_core::ids::BuildingId(b),
        },
    );
    match r {
        Ok(m) => {
            v.msg(m);
            v.inspect = Inspect::Village;
            v.reload = true;
        }
        Err(e) => v.msg(format!("Not demolished: {e}")),
    }
}

/// Rebuilding a building as another like it (GP-095, Section 78):
/// Ctrl+Insert offers the next one it could be, Ctrl+Shift+Insert rebuilds
/// it as that, Alt+Insert rebuilds every one like it within 100 m.
fn replace_key(v: &mut Village, b: BuildingId, this_one: bool, nearby: bool) {
    let offers = v.w.replacements_for(b);
    if offers.is_empty() {
        v.msg(format!(
            "Nothing like {} inside to rebuild it as (a content pack may add some: Shift+B)",
            v.w.buildings[b.index()].name
        ));
        return;
    }
    let pick = match v.replace_pick {
        // Only an offer the player has seen (review).
        Some((pb, i)) if pb == b.0 && (v.replace_pick_shown || (!this_one && !nearby)) => {
            i % offers.len()
        }
        _ => {
            v.replace_pick = Some((b.0, 0));
            v.replace_pick_shown = false;
            if this_one || nearby {
                v.msg("Ctrl+Insert first: choose what to rebuild it as");
                return;
            }
            0
        }
    };
    if !this_one && !nearby {
        let next = match v.replace_pick {
            Some((pb, i)) if pb == b.0 && v.replace_pick_shown => (i + 1) % offers.len(),
            _ => pick,
        };
        v.replace_pick = Some((b.0, next));
        v.replace_pick_shown = true;
        v.msg(format!(
            "Rebuild {} as {} ({} of {}): Ctrl+Shift+Insert this one, Alt+Insert every one like it within 100 m",
            v.w.buildings[b.index()].name,
            offers[next].1,
            next + 1,
            offers.len()
        ));
        return;
    }
    // This one: a box of just its front, which picks it alone (review: a
    // box round its footprint caught close neighbours too).
    let Some(mid) = v.w.front_of(b) else {
        return;
    };
    let half = if nearby { 100_000 } else { 0 };
    let from = v.w.building_defs[b.index()].clone();
    let to = offers[pick].0.clone();
    let r = build(
        v,
        Command::ReplaceBuildings {
            from,
            to,
            a: PosMm::new(mid.x - half, mid.y - half, 0),
            b: PosMm::new(mid.x + half, mid.y + half, 0),
        },
    );
    match r {
        Ok(m) => {
            v.msg(m);
            v.reload = true;
            v.replace_pick = None;
            v.replace_pick_shown = false;
        }
        Err(e) => v.msg(format!("Not rebuilt: {e}")),
    }
}

/// Freedom mode on or off (GP-001): on, the grid goes off with it and
/// buildings may tuck into a neighbour; off, the grid comes back.
fn toggle_freedom(v: &mut Village) {
    v.free = !v.free;
    v.grid = !v.free;
    // Facing the street is decorative snapping too (review): off with the
    // mode; / turns it back on by choice.
    if v.free {
        v.face_street = false;
    }
    v.msg(if v.free {
        format!(
            "Freedom mode on: walls may tuck up to {:.1} m into a neighbour's (eaves, a porch, a bay); doors, streets and land are still checked. Grid off",
            ec_sim::construction::FREE_OVERLAP_MM as f64 / 1000.0
        )
    } else {
        "Freedom mode off: buildings stand clear of one another. Grid on".to_string()
    });
}

/// Placing precisely (Section 50). X a quarter turn; , and . a degree left
/// or right (Shift: 15); Alt+arrows nudge 10 cm (Shift: 1 m); / face the
/// nearest street, ; and ' its setback; Backslash the 1 m grid. Ctrl+Z
/// (Cmd+Z) undo, Ctrl+Shift+Z or Ctrl+Y redo. The building just placed is
/// nudged and turned until the cursor moves away.
fn placing_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    if ctrl && keys.just_pressed(KeyCode::KeyZ) {
        if !plan_undo(v, shift) && !junction_undo(v, shift) {
            undo_redo(v, shift);
        }
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyY) {
        if !plan_undo(v, true) && !junction_undo(v, true) {
            undo_redo(v, true);
        }
        return;
    }
    if shift && keys.just_pressed(KeyCode::Backslash) {
        toggle_freedom(v);
    } else if keys.just_pressed(KeyCode::Backslash) {
        v.grid = !v.grid;
        v.msg(if v.grid {
            "Grid on: the cursor keeps to whole metres"
        } else {
            "Grid off: the cursor moves in 10 cm steps"
        });
    }
    if !matches!(v.tool, Tool::Building(_)) {
        return;
    }
    let held = v.just_placed.is_some() && v.hist.last().is_some();
    // Turning.
    let step = if shift { 150 } else { 10 };
    let by = if keys.just_pressed(KeyCode::Comma) {
        step
    } else if keys.just_pressed(KeyCode::Period) {
        -step
    } else {
        0
    };
    let quarter = keys.just_pressed(KeyCode::KeyX);
    if by != 0 || quarter {
        // From the way the building just placed faces, or else the ghost
        // (the street's way, if it faces one).
        let now = if held {
            v.hist.last().and_then(placing::pose_of)
        } else {
            v.ghost
        }
        .map_or(v.heading, |p| placing::heading_of(p.face));
        let next = if quarter {
            (now.div_euclid(placing::QUARTER) + 1) * placing::QUARTER
        } else {
            now + by
        };
        if held {
            let turn_by = next - now;
            amend_last(v, |c| placing::turned(c, turn_by), "Turned");
        } else {
            v.heading = placing::wrap(next);
            if v.face_street {
                v.face_street = false;
                v.msg("Turned from the street's line (/ to face the street again)");
            }
        }
    }
    // Nudging.
    if alt {
        let s = if shift { 1_000 } else { 100 };
        let mut d = (0, 0);
        for (k, dx, dy) in [
            (KeyCode::ArrowUp, 0, 1),
            (KeyCode::ArrowDown, 0, -1),
            (KeyCode::ArrowLeft, -1, 0),
            (KeyCode::ArrowRight, 1, 0),
        ] {
            if keys.just_pressed(k) {
                d = (d.0 + dx * s, d.1 + dy * s);
            }
        }
        if d != (0, 0) {
            if held {
                amend_last(v, |c| ec_sim::placement::nudged(c, d.0, d.1), "Nudged");
            } else if let (true, Some(g)) = (v.face_street, v.ghost) {
                // Off the street's line: held where it stood, facing the
                // same way, and moved from there.
                v.face_street = false;
                v.heading = placing::heading_of(g.face);
                v.pin = Some(PosMm::new(g.front.x + d.0, g.front.y + d.1, 0));
                v.msg("Held off the street's line (/ to face the street again)");
            } else if let Some(at) = v.pin.or(v.cursor) {
                v.pin = Some(PosMm::new(at.x + d.0, at.y + d.1, 0));
            }
        }
    }
    if keys.just_pressed(KeyCode::Slash) {
        v.face_street = !v.face_street;
        let m = if v.face_street {
            format!(
                "Facing the street: the front {:.1} m from its middle (; and ' change it)",
                v.setback_mm as f64 / 1000.0
            )
        } else {
            "Turning by hand (X, and , .)".to_string()
        };
        v.msg(m);
    }
    for (k, d) in [(KeyCode::Semicolon, -500), (KeyCode::Quote, 500)] {
        if keys.just_pressed(k) {
            v.setback_mm =
                (v.setback_mm + d).clamp(placing::SETBACK_MIN_MM, placing::SETBACK_MAX_MM);
            v.face_street = true;
            let m = format!(
                "Setback: the front {:.1} m from the middle of the street",
                v.setback_mm as f64 / 1000.0
            );
            v.msg(m);
        }
    }
}

/// Builds the defence drawn so far.
fn finish_defence(v: &mut Village, kind: DefenceKind) {
    if v.defence_points.len() < 2 {
        v.msg("A defence needs at least 2 points");
        return;
    }
    let points = v.defence_points.clone();
    let crest_mm = v.crest_mm;
    match build(
        v,
        Command::BuildFloodDefence {
            kind,
            points,
            crest_mm,
        },
    ) {
        Ok(m) => {
            v.msg(m);
            v.defence_points.clear();
            v.field_gen += 1;
        }
        Err(e) => {
            // A ring closed by the click: open it again to keep drawing.
            if v.defence_points.len() >= 4 && v.defence_points.first() == v.defence_points.last() {
                v.defence_points.pop();
            }
            v.msg(format!("Not built: {e}"))
        }
    }
}

/// A click this close to the first corner closes the field.
fn closes_field(corners: &[PosMm], c: PosMm) -> bool {
    corners.len() >= 3 && corners[0].dist_mm(c) < 4_000
}

/// Adds the field drawn so far, worked from the nearest farmyard.
fn finish_field(v: &mut Village) {
    if v.field_corners.len() < 3 {
        v.msg("A field needs at least 3 corners");
        return;
    }
    let corners = v.field_corners.clone();
    let Some(farm) = field_view::nearest_farm(&v.w, &corners) else {
        v.msg("Fields are worked from a farmyard: build one first (B until Farmyard)");
        return;
    };
    let name = field_view::next_name(&v.w);
    match build(
        v,
        Command::AddField {
            name,
            corners,
            farm,
        },
    ) {
        Ok(m) => {
            v.msg(m);
            v.field_corners.clear();
            v.field_gen += 1;
            v.inspect = Inspect::Field(v.w.farm.fields.len() as u32 - 1);
        }
        Err(e) => v.msg(format!("No field: {e}")),
    }
}

fn pick(v: &mut Village, c: PosMm) {
    v.people_of = None;
    // A handcart out on a delivery.
    let cart =
        v.w.carts
            .iter()
            .filter_map(|k| k.shipment.map(|s| (s, v.w.cart_pos(k.id).dist_mm(c))))
            .filter(|(_, d)| *d < 3_000)
            .min_by_key(|(s, d)| (*d, *s));
    if let Some((sid, _)) = cart {
        v.inspect = Inspect::Delivery(sid.0);
        return;
    }
    let w = &v.w;
    let hit = w
        .residents
        .iter()
        .filter(|r| !matches!(r.state, ResState::At(_) | ResState::Gone))
        .map(|r| (r.id.0, w.resident_pos(r.id).dist_mm(c)))
        .filter(|(_, d)| *d < 2_500)
        .min_by_key(|(_, d)| *d);
    if let Some((r, _)) = hit {
        v.inspect = Inspect::Resident(r);
        return;
    }
    // A prop (Section 80): small, so before what lies around it.
    if let Some(p) = v.w.prop_at(c, 1_000) {
        v.inspect = Inspect::Prop(p);
        return;
    }
    // Up close each animal is itself (4 m); further up only a drawn marker
    // can be clicked (an animal only counted is not drawn on its own).
    let a = match &v.wild_hits {
        None => animal_at(w, c, PICK_ANIMAL_MM),
        Some(hits) => crate::wildlife_view::pick_marker(
            hits,
            ec_placeholder_view::P3 {
                x: c.x as f32 / 1000.0,
                y: c.y as f32 / 1000.0,
                z: 0.0,
            },
        )
        .map(|a| a.0),
    };
    if let Some(a) = a {
        v.inspect = Inspect::Animal(a);
        return;
    }
    let jn = w
        .junctions
        .junctions
        .iter()
        .filter(|j| !j.removed)
        .map(|j| (j.id.0, w.graph.node(j.node).pos.dist_mm(c)))
        .filter(|(_, d)| *d < 6_000)
        .min_by_key(|(j, d)| (*d, *j));
    if let Some((j, _)) = jn {
        v.inspect = Inspect::Junction(j);
        v.arm = 0;
        v.turn = 0;
        return;
    }
    if let Some((k, _)) = castle_view::piece_at(w, c) {
        v.inspect = Inspect::Castle(k);
        return;
    }
    let hit = w
        .graph
        .footprints
        .iter()
        .find(|f| f.contains(c))
        .map(|f| f.building);
    if let Some(b) = hit {
        v.inspect = Inspect::Building(b.0);
        if let Some(rec) = v.recording.as_mut() {
            let wall = rec.wall();
            rec.session.inspected(&v.w, wall, b);
        }
        return;
    }
    let field = w
        .farm
        .fields
        .iter()
        .enumerate()
        .position(|(i, f)| w.field_live(i) && ec_sim::farm::inside(&f.corners, c));
    if let Some(i) = field {
        v.inspect = Inspect::Field(i as u32);
        return;
    }
    if let Some((z, p)) = zoning_view::plot_at(w, c) {
        v.inspect = Inspect::Plot(z, p);
        return;
    }
    // A street, footpath or lane (Section 56): within 4 m of its line.
    if let Some(e) = w.way_at(c, 4_000) {
        v.inspect = Inspect::Way(e.0);
        return;
    }
    v.inspect = Inspect::Village;
}

/// Esc or a right-click: let go of one thing (a junction draft, the
/// building just placed, a road's bend or start, a field's or wall's last
/// point), else put the tool down.
/// Ctrl+G: the paint tool (Section 82), again for the next material
/// (grass, mud, gravel, paving, brick, cobbles, then natural ground to
/// lift paint). A stroke being drawn is dropped.
fn next_paint(v: &mut Village) {
    let n = ec_sim::ground_paint::MATERIALS.len();
    v.tool = match v.tool {
        Tool::Paint(i) => Tool::Paint((i + 1) % n),
        _ => Tool::Paint(1),
    };
    v.paint_start = None;
    v.prop_line = None;
    v.prop_bend = None;
}

/// A click with the paint tool (Section 82): the first sets where it
/// starts, the next paints a band to there (Shift+click: the box between
/// the two); Alt+click paints a round dab where it is.
fn paint_click(v: &mut Village, k: usize, c: PosMm, shift: bool, alt: bool) {
    let cmd = |a: PosMm, b: PosMm, boxed: bool, width_mm: i64| Command::PaintGround {
        mat: k as u32,
        a,
        b,
        width_mm,
        boxed,
    };
    let c = match (alt, v.paint_start) {
        (true, _) => cmd(c, c, false, v.paint_width),
        (false, None) => {
            v.paint_start = Some(c);
            v.msg("Painting from here: click where the band ends (Shift+click: a box to here)");
            return;
        }
        (false, Some(a)) => cmd(a, c, shift, v.paint_width),
    };
    match build(v, c) {
        Ok(m) => {
            v.msg(m);
            v.paint_start = None;
        }
        Err(e) => v.msg(format!("Not painted: {e}")),
    }
}

/// Ctrl+B: the props tool (Section 80), again for the next kind. A line
/// being drawn is dropped and the spacing goes back to the new kind's own
/// (review: a lamp spacing carried over to fences).
fn next_prop_kind(v: &mut Village) {
    let n = ec_sim::props::KINDS.len();
    v.tool = match v.tool {
        Tool::Prop(i) => Tool::Prop((i + 1) % n),
        _ => Tool::Prop(0),
    };
    v.prop_line = None;
    v.prop_bend = None;
    v.prop_spacing = None;
}

fn escape_keys(esc: bool, right_click: bool, v: &mut Village) {
    // Esc on the switch's preview closes the preview only (switch_keys).
    if esc && v.inspect == Inspect::Switch {
        return;
    }
    if esc || right_click {
        if cancel_junction_draft(v) {
            // The junction draft is gone: nothing was changed.
        } else if v.pin.is_some() || v.just_placed.is_some() {
            // Let go of the nudged ghost (or the building just placed).
            v.pin = None;
            v.just_placed = None;
        } else if v.road_bend.is_some() {
            v.road_bend = None;
        } else if v.road_start.is_some() {
            v.road_start = None;
        } else if matches!(v.tool, Tool::Paint(_)) && v.paint_start.is_some() {
            // Drop the stroke, keep the tool.
            v.paint_start = None;
        } else if matches!(v.tool, Tool::Prop(_)) && v.prop_line.is_some() {
            // Drop the line of props, keep the tool (review).
            v.prop_line = None;
            v.prop_bend = None;
        } else if matches!(v.tool, Tool::Field | Tool::Reserve(_)) && !v.field_corners.is_empty() {
            // Back one corner.
            v.field_corners.pop();
            v.field_gen += 1;
        } else if matches!(v.tool, Tool::Defence(_)) && !v.defence_points.is_empty() {
            v.defence_points.pop();
            v.field_gen += 1;
        } else if v.castle_first.is_some() {
            v.castle_first = None;
        } else if matches!(v.tool, Tool::Castle(_)) && !v.castle_draft.is_empty() {
            // Back one piece (and any battlements on it).
            v.castle_draft.pop();
            let n = v.castle_draft.len() as u32;
            v.castle_draft.retain(|s| s.on.is_none_or(|o| o < n));
        } else if esc && v.castle_plan.is_some() {
            v.castle_plan = None;
        } else if esc && v.castle_use.is_some() {
            v.castle_use = None;
        } else {
            v.tool = Tool::None;
        }
    }
}

/// Reopening a castle (Section 59), on its panel: Alt+5 shows what it
/// would reopen as (again: the next use), Alt+Shift+5 reopens it so at the
/// usual admission; once open, [ ] lower or raise the admission by £1.
/// True when the keys were for this.
fn reopen_keys(
    keys: &ButtonInput<KeyCode>,
    v: &mut Village,
    k: u32,
    alt: bool,
    shift: bool,
) -> bool {
    use ec_sim::landmark::Use;
    if alt && keys.just_pressed(KeyCode::Digit5) {
        // Open already: only its admission changes ([ ]).
        if let Some(o) = v.w.opening_of(k) {
            let m = format!(
                "{} is open as {}: [ ] change its admission",
                v.w.castles.list[k as usize].name,
                o.opening.label()
            );
            v.castle_use = None;
            v.msg(m);
            return true;
        }
        if !shift {
            let n = match &v.castle_use {
                Some(u) if u.castle == k => (u.n + 1) % Use::ALL.len(),
                _ => 0,
            };
            let p = castle_view::ReopenPreview::new(&v.w, k, n);
            let m = match &p.lines {
                Ok(l) => l[0].clone(),
                Err(e) => format!("Cannot reopen as {}: {e}", p.opening().label()),
            };
            v.castle_use = Some(p);
            v.castle_plan = None;
            v.msg(m);
            return true;
        }
        let Some(n) = v.castle_use.as_ref().filter(|u| u.castle == k).map(|u| u.n) else {
            v.msg("Press Alt+5 first to choose what it reopens as");
            return true;
        };
        let u = Use::ALL[n % Use::ALL.len()];
        match build(
            v,
            Command::ReopenCastle {
                castle: k,
                opening: u,
                admission_p: u.usual_admission_p(),
            },
        ) {
            Ok(m) => {
                v.castle_use = None;
                v.msg(m);
            }
            Err(e) => v.msg(format!("Not reopened: {e}")),
        }
        return true;
    }
    let Some(o) = v.w.opening_of(k).cloned() else {
        return false;
    };
    for (key, up) in [(KeyCode::BracketLeft, false), (KeyCode::BracketRight, true)] {
        if !keys.just_pressed(key) {
            continue;
        }
        let p = if up {
            o.admission_p + 100
        } else {
            (o.admission_p - 100).max(0)
        };
        let r = build(
            v,
            Command::ReopenCastle {
                castle: k,
                opening: o.opening,
                admission_p: p,
            },
        );
        match r {
            Ok(m) => v.msg(m),
            Err(e) => v.msg(format!("Admission unchanged: {e}")),
        }
        return true;
    }
    false
}

/// Markets and fêtes (Section 68), with a church, school, pub, farm or
/// open castle selected: M lists a weekly Saturday market there, Shift+M a
/// fête next Saturday afternoon, Ctrl+M calls off the next one there.
fn calendar_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    // Alt+M is for modules (Section 83).
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !keys.just_pressed(KeyCode::KeyM) || v.planning.is_some() || alt {
        return;
    }
    let venue = match v.inspect {
        Inspect::Building(b) => calendar_view::venue_in(&v.w, BuildingId(b)),
        // A castle open to visitors holds them in its grounds.
        Inspect::Castle(k) => v.w.opening_of(k).map(|o| o.place),
        _ => None,
    };
    let Some(venue) = venue else {
        return;
    };
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    let r = if ctrl {
        calendar_view::call_off_next(&v.w, venue).and_then(|c| v.w.submit(c))
    } else if shift {
        let c = calendar_view::draft_fete(&v.w, venue);
        v.w.submit(c)
    } else {
        let c = calendar_view::draft_market(&v.w, venue);
        v.w.submit(c)
    };
    let m = r.unwrap_or_else(|e| format!("Not done: {e}"));
    v.msg(m);
}

/// The castle keys (Section 58): 5 takes up the castle tool (again: the
/// next kind of piece) or, on a castle's panel, drafts a restoration plan
/// (again: the next plan); Shift+5 begins the plan, Ctrl+Shift+5 does it at
/// once (Creative). With the tool out: [ ] lower or raise the next piece,
/// Shift+[ ] narrower or wider; Enter builds the pieces laid out (if they
/// join a castle, adds them to it, all or none).
fn castle_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let on_castle = match v.inspect {
        Inspect::Castle(k) => Some(k),
        _ => None,
    };
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if let (Some(k), true) = (on_castle, !matches!(v.tool, Tool::Castle(_))) {
        if reopen_keys(keys, v, k, alt, shift) {
            return;
        }
    }
    if keys.just_pressed(KeyCode::Digit5) {
        match (on_castle, shift) {
            (Some(k), false) if !matches!(v.tool, Tool::Castle(_)) => {
                let n = match &v.castle_plan {
                    Some((p, n)) if p.castle == k => n + 1,
                    _ => 0,
                };
                let Some(c) = v.w.castles.list.get(k as usize) else {
                    v.inspect = Inspect::Village;
                    return;
                };
                v.castle_plan = Some((castle_view::plan_for(c, n), n));
                v.castle_use = None;
            }
            (Some(k), true) => {
                let Some((mut p, _)) = v.castle_plan.clone().filter(|(p, _)| p.castle == k) else {
                    v.msg("Press 5 first to draft a restoration plan");
                    return;
                };
                p.instant = ctrl;
                let r = build(v, Command::RestoreCastle { plan: p });
                match r {
                    Ok(m) => {
                        v.castle_plan = None;
                        v.msg(m);
                    }
                    Err(e) => v.msg(format!("Not begun: {e}")),
                }
            }
            (_, false) => {
                let k = match v.tool {
                    Tool::Castle(k) => (k + 1) % ec_sim::castle::Kind::ALL.len(),
                    _ => 0,
                };
                v.tool = Tool::Castle(k);
                v.castle_first = None;
                let m = castle_view::tool_words(k, v.castle_sizes[k], false);
                v.msg(m);
            }
            _ => {}
        }
    }
    let Tool::Castle(k) = v.tool else {
        return;
    };
    for (key, up) in [(KeyCode::BracketLeft, false), (KeyCode::BracketRight, true)] {
        if !keys.just_pressed(key) {
            continue;
        }
        let kind = ec_sim::castle::Kind::ALL[k];
        let [(_, _), (w0, w1), (h0, h1)] = kind.limits();
        let step = if up { 500 } else { -500 };
        let size = &mut v.castle_sizes[k];
        if shift && kind != ec_sim::castle::Kind::Battlements {
            size.0 = (size.0 + step).clamp(w0, w1);
        } else {
            size.1 = (size.1 + step).clamp(h0, h1);
        }
        let first = v.castle_first.is_some();
        let m = castle_view::tool_words(k, v.castle_sizes[k], first);
        v.msg(m);
    }
    if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))
        && !v.castle_draft.is_empty()
    {
        let pieces = std::mem::take(&mut v.castle_draft);
        let r = match castle_view::draft_target(&v.w, &pieces) {
            // Added to the castle it joins, one by one; battlements on a
            // piece of the draft follow it to its place in the castle.
            // Tried whole on a copy first: added whole or not at all.
            Some(c) => {
                let base = v.w.castles.list[c as usize].pieces.len() as u32;
                let adds: Vec<Command> = pieces
                    .iter()
                    .cloned()
                    .map(|mut s| {
                        s.on = s.on.map(|o| o + base);
                        Command::AddCastlePiece {
                            castle: c,
                            piece: s,
                        }
                    })
                    .collect();
                let mut trial = v.w.clone();
                match adds
                    .iter()
                    .try_for_each(|a| trial.submit(a.clone()).map(drop))
                {
                    Err(e) => Err(e),
                    Ok(()) => {
                        let mut out = Ok(String::new());
                        for a in adds {
                            out = build(v, a);
                            if out.is_err() {
                                break;
                            }
                        }
                        out
                    }
                }
            }
            None => {
                let n = v.w.castles.list.len() + 1;
                build(
                    v,
                    Command::BuildCastle {
                        design: ec_sim::castle::Design {
                            name: format!("New Castle {n}"),
                            pieces: pieces.clone(),
                        },
                    },
                )
            }
        };
        match r {
            Ok(m) => v.msg(m),
            Err(e) => {
                // Kept, to be put right.
                v.castle_draft = pieces;
                v.msg(format!("Not built: {e}"));
            }
        }
    }
}

/// A click with the castle tool: lays out the next piece.
fn castle_click(v: &mut Village, k: usize, c: PosMm) {
    use ec_sim::castle::{Kind, Spec};
    let kind = Kind::ALL[k];
    let (w, h) = v.castle_sizes[k];
    match kind {
        Kind::Tower => v.castle_draft.push(Spec::new(kind, c, c, w, h)),
        Kind::Battlements => {
            if let Some(i) = castle_view::draft_at(&v.castle_draft, c) {
                v.castle_draft.push(Spec::battlements(i as u32, h));
            } else if let Some((castle, i)) = castle_view::piece_at(&v.w, c) {
                // On a castle already built: added now.
                let r = build(
                    v,
                    Command::AddCastlePiece {
                        castle,
                        piece: Spec::battlements(i as u32, h),
                    },
                );
                let m = r.unwrap_or_else(|e| format!("Not built: {e}"));
                v.msg(m);
                return;
            } else {
                v.msg("Battlements go on a wall, tower, keep or gatehouse: click one");
                return;
            }
        }
        _ => match v.castle_first.take() {
            None => {
                v.castle_first = Some(c);
                let m = castle_view::tool_words(k, (w, h), true);
                v.msg(m);
                return;
            }
            Some(a) => v.castle_draft.push(Spec::new(kind, a, c, w, h)),
        },
    }
    let n = v.castle_draft.len();
    v.msg(format!(
        "{n} piece{} laid out: Enter builds, Esc takes the last back",
        if n == 1 { "" } else { "s" }
    ));
}

/// Puts the map's ruined castle where it fits: north of the hamlet's road
/// first, else the first free site on a 60 m grid out from the middle.
fn found_ruin(w: &mut SimWorld) -> Result<String, String> {
    let mut sites = vec![ec_sim::castle_report::RUIN_AT];
    for r in 1..6i64 {
        for (dx, dy) in [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ] {
            sites.push(PosMm::new(dx * r * 60_000, 50_000 + dy * r * 60_000, 0));
        }
    }
    let mut last = String::new();
    for at in sites {
        // Tried on a copy, so a site that does not fit leaves no trace.
        let mut t = w.clone();
        match t.submit(Command::FoundRuin { at }) {
            Ok(m) => {
                *w = t;
                return Ok(m);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// A castle drawn in the view (redrawn whole when what it shows changes).
#[derive(Component)]
struct CastleVis;

/// Draws the castles as their pieces stand.
fn castle_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut v: ResMut<Village>,
    old: Query<Entity, With<CastleVis>>,
) {
    let sig = castle_view::signature(&v.w);
    if sig == v.castle_sig {
        return;
    }
    v.castle_sig = sig;
    for e in &old {
        commands.entity(e).despawn();
    }
    let mut cache: Vec<(Color, Handle<StandardMaterial>)> = Vec::new();
    for c in &v.w.castles.list {
        for b in castle_view::blocks(c) {
            let m = match cache.iter().find(|(c, _)| *c == b.colour) {
                Some((_, m)) => m.clone(),
                None => {
                    let m = mats.add(StandardMaterial {
                        base_color: b.colour,
                        perceptual_roughness: 0.95,
                        ..default()
                    });
                    cache.push((b.colour, m.clone()));
                    m
                }
            };
            let mesh = if b.round {
                meshes.add(Cylinder::new(b.size.x / 2.0, b.size.y))
            } else {
                meshes.add(Cuboid::from_size(b.size))
            };
            commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(m),
                Transform::from_translation(b.centre).with_rotation(Quat::from_rotation_y(b.yaw)),
                CastleVis,
            ));
        }
    }
}

/// The building looks drawn (Section 74): roofs, doors and windows,
/// merged by colour (redrawn whole when what they show changes).
#[derive(Component)]
struct LooksVis;

/// Draws every building's look, and gives its walls their colour.
fn looks_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut v: ResMut<Village>,
    old: Query<Entity, With<LooksVis>>,
    mut walls: Query<&mut BuildingVis>,
) {
    let sig = looks_view::signature(&v.w, v.world_no);
    if sig == v.looks_sig {
        return;
    }
    v.looks_sig = sig;
    for e in &old {
        commands.entity(e).despawn();
    }
    let (_, buildings, _) = scenery(&v.w);
    for mut bv in &mut walls {
        if let Some(b) = buildings.iter().find(|b| b.id == bv.id) {
            let c = looks_view::walls_colour(&v.w, b);
            if bv.base != c {
                bv.base = c;
            }
        }
    }
    for (rgb, batch) in looks_view::batches(&v.w, &buildings).0 {
        let glass = rgb == looks_view::GLASS;
        let m = mats.add(StandardMaterial {
            base_color: looks_view::colour(rgb),
            perceptual_roughness: if glass { 0.25 } else { 0.85 },
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(batch.mesh())),
            MeshMaterial3d(m),
            Transform::IDENTITY,
            LooksVis,
        ));
    }
}

/// The id the building tool places for definition `i`: mirrored when
/// asked (Shift+Insert) and it has a side to mirror.
fn placing_id(v: &Village, i: usize) -> String {
    let d = &v.defs[i];
    if v.mirror && ec_sim::looks::mirrored(d).is_ok() {
        format!("{}{}", d.id, ec_sim::looks::MIRRORED)
    } else {
        d.id.to_string()
    }
}

/// The definition the building tool places (its doors as built).
fn placing_def(v: &Village, i: usize) -> content::BuildingDef {
    let d = &v.defs[i];
    if v.mirror {
        if let Ok(m) = ec_sim::looks::mirrored(d) {
            return m;
        }
    }
    d.clone()
}

/// Section 74: on a building's panel, Insert picks the part (door,
/// windows, walls, roof), Home and Shift+Home the next and last colour it
/// could be, End paints it (Ctrl+End: over its protection), Shift+End
/// protects it or lifts the protection. With the building tool out,
/// Shift+Insert builds the next ones mirrored (again: as drawn).
/// A click with the props tool: one prop, or with Shift a line (the first
/// Shift+click starts it, Alt+click bends it, the next Shift+click ends
/// it; Section 81).
fn prop_line_click(v: &mut Village, k: usize, c: PosMm, shift: bool, alt: bool) {
    if alt && v.prop_line.is_some() {
        v.prop_bend = Some(c);
        v.msg("Bent through here: Shift+click where the line ends");
        return;
    }
    if !shift {
        if v.prop_line.is_none() {
            prop_click(v, k, c);
        } else {
            v.msg("Shift+click where the line ends (Esc drops it)");
        }
        return;
    }
    let Some(a) = v.prop_line else {
        v.prop_line = Some(c);
        v.prop_bend = None;
        v.msg("A line starts here: Shift+click where it ends (Alt+click bends it)");
        return;
    };
    let spacing = v
        .prop_spacing
        .unwrap_or_else(|| ec_sim::prop_lines::default_spacing(k as u32));
    let r = build(
        v,
        Command::PropLine {
            kind: k as u32,
            a,
            b: c,
            bend: v.prop_bend,
            spacing_mm: spacing,
        },
    );
    match r {
        Ok(m) => {
            v.msg(m);
            v.prop_line = None;
            v.prop_bend = None;
        }
        Err(e) => v.msg(format!("Not placed: {e}")),
    }
}

/// A click with the props tool places one, facing `prop_deg`.
fn prop_click(v: &mut Village, k: usize, c: PosMm) {
    let (fx, fy) = crate::prop_view::face_of(v.prop_deg);
    let r = build(
        v,
        Command::PlaceProp {
            kind: k as u32,
            at: c,
            face_x: fx,
            face_y: fy,
        },
    );
    let m = r.unwrap_or_else(|e| format!("Not placed: {e}"));
    v.msg(m);
}

/// Props (Section 80): with the props tool, [ ] turn the next one 15
/// degrees; on a prop's panel, [ ] turn it and Alt+arrows move it 50 cm
/// (Shift: 10 cm). Ctrl+Backspace takes it away.
/// On a school's, surgery's or fire station's panel (Section 83): Alt+M
/// builds the next module behind it, Alt+Shift+M takes the last one off.
/// Hedgehog highways (Section 85): Alt+H on a fence panel cuts a 13 cm
/// gap (again: fills it in); Alt+Shift+H on a house fences its street's
/// back gardens with a gap in each boundary.
fn hog_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !alt || !keys.just_pressed(KeyCode::KeyH) || v.typing() {
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let m = match v.inspect {
        Inspect::Prop(p) if !shift => {
            let on = !v.w.hog_gap(p);
            build(v, Command::HedgehogGap { prop: p, on })
                .unwrap_or_else(|e| format!("Not changed: {e}"))
        }
        Inspect::Building(b) if shift => match v.w.plot_of_building(BuildingId(b)) {
            Some((z, _)) => build(
                v,
                Command::FenceGardens {
                    zone: z as u32,
                    gaps: true,
                },
            )
            .unwrap_or_else(|e| format!("Not fenced: {e}")),
            None => "Only houses on a zoned street have back gardens to fence".to_string(),
        },
        _ => "Alt+H on a fence panel cuts a hedgehog gap; Alt+Shift+H on a house fences its street's back gardens with gaps".to_string(),
    };
    v.msg(m);
}

/// The eyedropper (Section 87, GP-087), Alt+I: takes up another of the
/// building, prop or painted ground looked at, as it is: a building's type,
/// mirroring, heading and colours; a prop's kind and turn; the ground's
/// paint. What it says.
fn eyedrop(v: &mut Village) -> String {
    use ec_sim::looks::{Part, MIRRORED};
    v.drop_look = None;
    let picked = match v.inspect {
        Inspect::Prop(p) => match v.w.props.list.get(p as usize).filter(|x| !x.removed) {
            None => return "That prop is not there now".into(),
            Some(x) => {
                v.tool = Tool::Prop(x.kind as usize);
                v.prop_deg = crate::prop_view::deg_of(x.face_x, x.face_y);
                v.prop_line = None;
                v.prop_bend = None;
                v.prop_spacing = None;
                format!(
                    "{} facing {} degrees",
                    ec_sim::props::KINDS[x.kind as usize].name,
                    v.prop_deg
                )
            }
        },
        Inspect::Building(b) => {
            let bid = BuildingId(b);
            if v.w.demolished(bid) {
                return "That building is not there now".into();
            }
            let Some(id) = v.w.building_defs.get(b as usize).cloned() else {
                return "That building's type is not known".into();
            };
            let base = id.strip_suffix(MIRRORED).unwrap_or(&id).to_string();
            let Some(i) = v.defs.iter().position(|d| d.id == base) else {
                return format!("{base} is not installed now, so another cannot be built");
            };
            if let Err(e) = v.w.available_now(&base).and_then(|_| v.w.unlocked(&base)) {
                return format!("Another {} cannot be built now: {e}", v.defs[i].name);
            }
            let face = match v.w.placement.placed.iter().find(|p| p.building == bid) {
                Some(p) => p.face,
                None => match v.w.house_quad(bid) {
                    Some(q) => (q[0].x - q[3].x, q[0].y - q[3].y),
                    None => (0, -1),
                },
            };
            let look = v.w.look_record(bid);
            let colours = [Part::Door, Part::Windows, Part::Walls, Part::Roof]
                .map(|p| look.and_then(|l| l.chosen(p)));
            v.tool = Tool::Building(i);
            v.mirror = id.ends_with(MIRRORED) || look.is_some_and(|l| l.mirrored);
            v.heading = placing::heading_of(face);
            v.face_street = false;
            v.pin = None;
            v.road_start = None;
            v.road_bend = None;
            v.drop_look = colours.iter().any(Option::is_some).then_some((i, colours));
            let n = colours.iter().flatten().count();
            format!(
                "{}{} facing {:.1} degrees{}",
                v.defs[i].name,
                if v.mirror { " (mirrored)" } else { "" },
                v.heading as f64 / 10.0,
                if n > 0 {
                    format!(", in its {n} chosen colour{}", if n == 1 { "" } else { "s" })
                } else {
                    String::new()
                }
            )
        }
        _ => match v.cursor.and_then(|c| v.w.ground_paint_at(c)) {
            Some(m) => {
                let Some(k) = ec_sim::ground_paint::MATERIALS
                    .iter()
                    .position(|x| x.id == m.id)
                else {
                    return "That paint is not known".into();
                };
                v.tool = Tool::Paint(k);
                v.paint_start = None;
                m.name.to_string()
            }
            None => {
                return "Eyedropper: click a building or prop first (or point at painted ground), then Alt+I takes up another like it".into()
            }
        },
    };
    format!("Eyedropper: {picked}")
}

/// The eyedropper's colours go with its building tool: once another tool
/// is in hand (B, a favourite, Esc), they are let go.
fn drop_look_kept(v: &mut Village) {
    if let Some((i, _)) = v.drop_look {
        if v.tool != Tool::Building(i) {
            v.drop_look = None;
        }
    }
}

/// After a building the eyedropper took up is placed: its colours too
/// (each as its own step to undo). What was done, to add to the message.
fn drop_colours(v: &mut Village, i: usize) -> String {
    use ec_sim::looks::Part;
    let Some((di, colours)) = v.drop_look else {
        return String::new();
    };
    if di != i || v.planning.is_some() {
        return String::new();
    }
    let b = BuildingId(v.w.buildings.len() as u32 - 1);
    let mut done = 0;
    let mut not = Vec::new();
    for (part, c) in [Part::Door, Part::Windows, Part::Walls, Part::Roof]
        .into_iter()
        .zip(colours)
    {
        if let Some(colour) = c {
            let cmd = Command::PaintBuilding {
                building: b,
                part,
                colour,
                force: false,
            };
            match build(v, cmd) {
                Ok(_) => done += 1,
                Err(e) => not.push(format!("{} not painted: {e}", part.label())),
            }
        }
    }
    let mut m = String::new();
    if done > 0 {
        m.push_str(&format!(
            "; painted as the one it was picked from ({done} colour{})",
            if done == 1 { "" } else { "s" }
        ));
    }
    if !not.is_empty() {
        m.push_str(&format!("; {}", not.join("; ")));
    }
    m
}

/// The tool in hand as a favourite.
fn fav_item(v: &Village) -> Option<crate::favourites::Item> {
    use crate::favourites::Item;
    match v.tool {
        Tool::Building(i) => v.defs.get(i).map(|d| Item::Building(d.id.to_string())),
        Tool::Prop(k) => ec_sim::props::KINDS
            .get(k)
            .map(|x| Item::Prop(x.id.to_string())),
        Tool::Paint(k) => ec_sim::ground_paint::MATERIALS
            .get(k)
            .map(|x| Item::Paint(x.id.to_string())),
        _ => None,
    }
}

/// The tool a favourite takes up, if it is installed now.
fn fav_tool(v: &Village, it: &crate::favourites::Item) -> Option<Tool> {
    use crate::favourites::Item;
    match it {
        Item::Building(id) => v.defs.iter().position(|d| d.id == *id).map(Tool::Building),
        Item::Prop(id) => ec_sim::props::kind_named(id).map(|k| Tool::Prop(k as usize)),
        Item::Paint(id) => ec_sim::ground_paint::MATERIALS
            .iter()
            .position(|m| m.id == id)
            .map(Tool::Paint),
        Item::Other(_) => None,
    }
}

fn fav_label(v: &Village, it: &crate::favourites::Item) -> String {
    use crate::favourites::Item;
    let name = match (it, fav_tool(v, it)) {
        (_, Some(Tool::Building(i))) => v.defs[i].name.to_string(),
        (_, Some(Tool::Prop(k))) => ec_sim::props::KINDS[k].name.to_string(),
        (_, Some(Tool::Paint(k))) => ec_sim::ground_paint::MATERIALS[k].name.to_string(),
        (Item::Building(id) | Item::Prop(id) | Item::Paint(id), _) => {
            return format!("{id} (missing: not installed now)")
        }
        (Item::Other(l), _) => return format!("{l} (not known to this game)"),
    };
    name
}

/// One line on the group in use: its name and what is in it.
fn fav_line(v: &Village) -> String {
    match v.fav.groups.get(v.fav_group) {
        None => format!("Favourites {} (empty)", v.fav_group + 1),
        Some(g) => format!(
            "{} ({}): {}",
            g.name,
            g.items.len(),
            if g.items.is_empty() {
                "empty".to_string()
            } else {
                g.items
                    .iter()
                    .map(|i| fav_label(v, i))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ),
    }
}

fn fav_save(v: &mut Village) -> String {
    if !v.fav_writable {
        return " (not kept: the favourites file could not be read, so it is left as it is)".into();
    }
    match v.fav.save(&v.fav_path) {
        Ok(()) => String::new(),
        Err(e) => format!(" (not kept: {e})"),
    }
}

fn name_fav_group(v: &mut Village, text: &str) -> String {
    let name = crate::favourites::clean_name(text);
    if name.is_empty() {
        return "A group needs a name".into();
    }
    let g = v.fav_group;
    match v.fav.group_mut(g) {
        None => "No room for another group".into(),
        Some(grp) => {
            grp.name = name.clone();
            let kept = fav_save(v);
            format!("Favourites group named {name}{kept}")
        }
    }
}

/// Favourites (Section 86): Alt+F adds the tool in hand to the group in
/// use (again: takes it out); Alt+Shift+F takes up the group's next
/// favourite (missing ones passed over); Ctrl+Alt+F the next group;
/// Ctrl+Alt+Shift+F names the group.
fn fav_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !alt || !keys.just_pressed(KeyCode::KeyF) || v.typing() {
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let m = match (ctrl, shift) {
        (false, false) => match fav_item(v) {
            None => "Take up a building, prop or ground paint first, then Alt+F keeps it in your favourites".to_string(),
            Some(it) => {
                let label = fav_label(v, &it);
                let g = v.fav_group;
                match v.fav.toggle(g, it) {
                    Ok(added) => {
                        let kept = fav_save(v);
                        let name = v.fav.groups[g].name.clone();
                        if added {
                            format!("{label} added to {name}{kept}")
                        } else {
                            format!("{label} taken out of {name}{kept}")
                        }
                    }
                    Err(e) => format!("Not added: {e}"),
                }
            }
        },
        (false, true) => {
            let g = v.fav_group;
            let found = v.fav.next_usable(g, v.fav_at, |it| fav_tool(v, it).is_some());
            match found {
                None => format!(
                    "Nothing in {} to take up (Alt+F adds the tool in hand)",
                    fav_line(v)
                ),
                Some((i, passed)) => {
                    let it = v.fav.groups[g].items[i].clone();
                    v.fav_at = Some(i);
                    v.tool = fav_tool(v, &it).expect("usable");
                    v.road_start = None;
                    v.road_bend = None;
                    v.prop_line = None;
                    v.prop_bend = None;
                    v.prop_spacing = None;
                    v.paint_start = None;
                    let mut m = format!("Favourite: {}", fav_label(v, &it));
                    if passed > 0 {
                        m.push_str(&format!(
                            " ({passed} passed over: not installed now; kept for when they are)"
                        ));
                    }
                    m
                }
            }
        }
        (true, false) => {
            let n = v.fav.groups.len();
            let empty_last = v.fav_group + 1 >= n
                && v.fav.groups.get(v.fav_group).is_none_or(|g| g.items.is_empty());
            v.fav_group = if empty_last || v.fav_group + 1 >= crate::favourites::MAX_GROUPS {
                0
            } else {
                v.fav_group + 1
            };
            v.fav_at = None;
            format!("Favourites group: {}", fav_line(v))
        }
        (true, true) => {
            let now = v
                .fav
                .groups
                .get(v.fav_group)
                .map_or(String::new(), |g| g.name.clone());
            v.fav_naming = Some(now);
            "Type the group's name, Enter keeps it (Esc lets it go)".to_string()
        }
    };
    v.msg(m);
}

fn module_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !alt || !keys.just_pressed(KeyCode::KeyM) {
        return;
    }
    let Inspect::Building(b) = v.inspect else {
        return;
    };
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    module_press(v, BuildingId(b), shift);
}

fn module_press(v: &mut Village, b: BuildingId, off: bool) {
    let c = if off {
        Command::RemoveModule { building: b }
    } else {
        Command::AddModule { building: b }
    };
    let m = match build(v, c) {
        Ok(m) => m,
        Err(e) => format!("Not done: {e}"),
    };
    v.msg(m);
}

/// With the paint tool (Section 82): , . a stroke 1 m narrower or wider.
fn paint_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if !matches!(v.tool, Tool::Paint(_)) {
        return;
    }
    let wider = keys.just_pressed(KeyCode::Period);
    if wider || keys.just_pressed(KeyCode::Comma) {
        v.paint_width = if wider {
            v.paint_width + 1_000
        } else {
            v.paint_width - 1_000
        }
        .clamp(
            ec_sim::ground_paint::MIN_WIDTH_MM,
            ec_sim::ground_paint::MAX_WIDTH_MM,
        );
        let w = v.paint_width / 1000;
        v.msg(format!("Painting a band {w} m wide"));
    }
}

fn prop_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if v.typing() {
        return;
    }
    let turn = if keys.just_pressed(KeyCode::BracketRight) {
        15
    } else if keys.just_pressed(KeyCode::BracketLeft) {
        -15
    } else {
        0
    };
    if let Tool::Prop(k) = v.tool {
        if turn != 0 {
            v.prop_deg = (v.prop_deg + turn).rem_euclid(360);
        }
        // , . the spacing of a line: a step of 10% (at least 10 cm).
        let wider = keys.just_pressed(KeyCode::Period);
        if wider || keys.just_pressed(KeyCode::Comma) {
            let now = v
                .prop_spacing
                .unwrap_or_else(|| ec_sim::prop_lines::default_spacing(k as u32));
            let step = (now / 10).max(100);
            let next = if wider { now + step } else { now - step }.clamp(
                ec_sim::prop_lines::MIN_SPACING_MM,
                ec_sim::prop_lines::MAX_SPACING_MM,
            );
            v.prop_spacing = Some(next);
            v.msg(format!(
                "Lines of props: one every {:.1} m",
                next as f64 / 1000.0
            ));
        }
        return;
    }
    // Only with no tool taken up (review: [ ] and Alt+arrows belong to
    // the flood wall, castle and building tools while they are in use).
    if v.tool != Tool::None {
        return;
    }
    let Inspect::Prop(p) = v.inspect else {
        return;
    };
    let Some(x) = v.w.props.list.get(p as usize).cloned() else {
        return;
    };
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let step = if shift { 100 } else { 500 };
    let mut d = (0, 0);
    if alt {
        for (k, dx, dy) in [
            (KeyCode::ArrowUp, 0, 1),
            (KeyCode::ArrowDown, 0, -1),
            (KeyCode::ArrowLeft, -1, 0),
            (KeyCode::ArrowRight, 1, 0),
        ] {
            if keys.just_pressed(k) {
                d = (d.0 + dx * step, d.1 + dy * step);
            }
        }
    }
    if d == (0, 0) && turn == 0 {
        return;
    }
    let (fx, fy) = if turn != 0 {
        let deg = crate::prop_view::deg_of(x.face_x, x.face_y) + turn;
        crate::prop_view::face_of(deg)
    } else {
        (x.face_x, x.face_y)
    };
    let r = build(
        v,
        Command::MoveProp {
            prop: p,
            at: PosMm::new(x.at.x + d.0, x.at.y + d.1, 0),
            face_x: fx,
            face_y: fy,
        },
    );
    match r {
        Ok(m) => v.msg(m),
        Err(e) => v.msg(format!("Not moved: {e}")),
    }
}

/// The street a way is part of, if it is a street's.
fn street_of_way(w: &SimWorld, e: u32) -> Option<RoadId> {
    let ed = w.graph.edges.get(e as usize).filter(|x| !x.removed)?;
    let r = ed.road?;
    (w.roads[r.index()].kind == ec_sim::geo::EdgeKind::Street).then_some(r)
}

/// On a street's panel: Tab steps to the next part of its cross-section,
/// PageUp and PageDown change it (GP-002, Section 79).
fn road_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if v.typing() {
        return;
    }
    let Inspect::Way(e) = v.inspect else {
        return;
    };
    let Some(r) = street_of_way(&v.w, e) else {
        return;
    };
    let n = ec_sim::road_design::PARTS.len();
    if keys.just_pressed(KeyCode::Tab) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        v.road_part = if shift {
            (v.road_part + n - 1) % n
        } else {
            (v.road_part + 1) % n
        };
        let l = crate::road_view::designer_line(&v.w, r, v.road_part);
        v.msg(l);
    }
    let up = keys.just_pressed(KeyCode::PageUp);
    if !up && !keys.just_pressed(KeyCode::PageDown) {
        return;
    }
    let now = v.w.road_section(r);
    let mut s = ec_sim::road_design::step(&now, v.road_part, up);
    // Some choices cannot stand: step on past them (a median on a single
    // track, trees with no verge, bays under double yellow lines).
    for _ in 0..8 {
        if s.problem().is_none() || s == now {
            break;
        }
        s = ec_sim::road_design::step(&s, v.road_part, up);
    }
    let r2 = build(
        v,
        Command::DesignRoad {
            road: r,
            section: s,
        },
    );
    match r2 {
        Ok(m) => {
            v.msg(m);
            v.reload = true;
        }
        Err(e) => v.msg(format!("Not changed: {e}")),
    }
}

fn looks_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if v.typing() {
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if keys.just_pressed(KeyCode::Insert) && (ctrl || alt) {
        // Rebuild as another like it (GP-095).
        if let Inspect::Building(b) = v.inspect {
            if (b as usize) < v.w.buildings.len() {
                replace_key(v, BuildingId(b), ctrl && shift, alt);
            }
        }
        return;
    }
    if shift && keys.just_pressed(KeyCode::Insert) {
        let Tool::Building(i) = v.tool else {
            v.msg("Shift+Insert mirrors a building as you place it: take up the building tool (B)");
            return;
        };
        v.mirror = !v.mirror;
        let m = match (v.mirror, ec_sim::looks::mirrored(&v.defs[i])) {
            (false, _) => "Building as drawn".to_string(),
            (true, Ok(_)) => format!(
                "Building {} mirrored: its doors on the other side",
                v.defs[i].name
            ),
            (true, Err(e)) => format!("Mirrored where it can be; {e}"),
        };
        v.msg(m);
        return;
    }
    let Inspect::Building(b) = v.inspect else {
        return;
    };
    let b = BuildingId(b);
    if b.index() >= v.w.buildings.len() {
        return;
    }
    let here = v.look_draft.filter(|d| d.building == b);
    if keys.just_pressed(KeyCode::Insert) {
        let part = here.map_or(ec_sim::looks::Part::Door, |d| looks_view::next_part(d.part));
        v.look_draft = Some(looks_view::Draft {
            building: b,
            part,
            colour: None,
        });
        let m = match v.w.paint_choices(b, part) {
            Ok(_) => format!("Look: its {} (Home chooses a colour)", part.label()),
            Err(e) => format!("Look: its {}: {e}", part.label()),
        };
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::Home) {
        let d = here.unwrap_or(looks_view::Draft {
            building: b,
            part: ec_sim::looks::Part::Door,
            colour: None,
        });
        match looks_view::step_colour(&v.w, &d, shift) {
            Ok(c) => {
                v.look_draft = Some(looks_view::Draft {
                    colour: Some(c),
                    ..d
                });
                let name = ec_sim::looks::COLOURS[c as usize].name;
                v.msg(format!(
                    "Look: its {} in {name} (End paints it)",
                    d.part.label()
                ));
            }
            Err(e) => {
                v.look_draft = Some(d);
                v.msg(format!("Cannot paint: {e}"));
            }
        }
    }
    if keys.just_pressed(KeyCode::End) {
        if shift {
            let on = !v.w.protected(b);
            let r = build(v, Command::ProtectBuilding { building: b, on });
            let m = r.unwrap_or_else(|e| format!("Not changed: {e}"));
            v.msg(m);
            return;
        }
        let Some((d, colour)) = here.and_then(|d| d.colour.map(|c| (d, c))) else {
            v.msg("Choose a colour first: Insert picks the part, Home its colour");
            return;
        };
        let r = build(
            v,
            Command::PaintBuilding {
                building: b,
                part: d.part,
                colour,
                force: ctrl,
            },
        );
        match r {
            Ok(m) => {
                v.msg(m);
                v.look_draft = Some(looks_view::Draft { colour: None, ..d });
            }
            Err(e) => {
                let hint = if v.w.protected(b) && !ctrl {
                    " (Ctrl+End paints it anyway)"
                } else {
                    ""
                };
                v.msg(format!("Not painted: {e}{hint}"));
            }
        }
    }
}

/// The switch of who pays for public works, as previewed.
fn switch_text(p: Option<&ec_sim::modeswitch::ModePreview>) -> String {
    let Some(p) = p else {
        return "F1 who pays for public works\n".into();
    };
    let mut s = p.lines.join("\n");
    s.push_str("\n\nF1 again to switch   Esc keep it as it is\n");
    s
}

/// F1: who pays for public works, Creative or Management (SYS-16; T-11 at
/// G3: switching uses a preview and leaves the state consistent). The
/// first press shows what the switch would do; F1 again switches, if the
/// figures still hold (else the new figures are shown); Esc keeps things as
/// they are.
fn switch_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    if v.inspect == Inspect::Switch && keys.just_pressed(KeyCode::Escape) {
        v.inspect = Inspect::Village;
        v.mode_preview = None;
        v.msg("Who pays for public works: kept as it is");
        return;
    }
    // (Alt+F1: unlocks, Section 92.)
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !keys.just_pressed(KeyCode::F1) || v.typing() || alt {
        return;
    }
    use ec_sim::works::{WorksMode, START_GRANT_P};
    let (mode, grant_p) = if v.w.works.mode == WorksMode::Management {
        (WorksMode::Creative, 0)
    } else {
        (WorksMode::Management, START_GRANT_P)
    };
    let fresh = match v.w.preview_public_works(mode, grant_p) {
        Ok(p) => p,
        Err(e) => {
            v.msg(format!("Who pays for public works cannot change: {e}"));
            return;
        }
    };
    let shown = v.mode_preview.take();
    match shown {
        Some(p) if v.inspect == Inspect::Switch && p.same_as(&fresh) => {
            v.inspect = Inspect::Village;
            let (m, note) = match v.w.submit(Command::SetPublicWorks { mode, grant_p }) {
                Ok(m) if v.w.state_hash() == fresh.after_hash => (
                    format!("Switched: {m}"),
                    format!(
                        "switched who pays for public works to {} after its preview (F1)",
                        mode.label()
                    ),
                ),
                Ok(m) => (
                    format!("Switched, but not as the preview showed: {m}"),
                    format!(
                        "switched who pays for public works to {}, but not as its preview showed",
                        mode.label()
                    ),
                ),
                Err(e) => (
                    format!("Not switched: {e}"),
                    format!("tried to switch who pays for public works; refused: {e}"),
                ),
            };
            let v2 = &mut *v;
            if let Some(rec) = v2.recording.as_mut() {
                let wall = rec.wall();
                rec.session.note(&v2.w, wall, note);
            }
            v.msg(m);
        }
        Some(_) if v.inspect == Inspect::Switch => {
            v.mode_preview = Some(fresh);
            v.msg("The figures changed since the preview: here it is again (F1 to switch)");
        }
        _ => {
            v.mode_preview = Some(fresh);
            v.inspect = Inspect::Switch;
        }
    }
}

/// The panel for a street, footpath or lane (Section 56): why it is
/// closed first, then what it is, what it joins and who may use it.
fn way_text(w: &SimWorld, e: u32) -> String {
    let mut s = w.way_lines(ec_sim_core::ids::EdgeId(e)).join("\n");
    s.push_str("\nClick elsewhere to inspect something else\n");
    s
}

/// The crate on its way to (or held for) the shop in `b`, or the one the
/// yard in `b` is carrying or will carry next.
fn delivery_for_building(w: &SimWorld, b: BuildingId) -> Option<ShipmentId> {
    let places: Vec<_> = w
        .places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect();
    let open = |s: &&ec_sim::model::Shipment| s.phase != Phase::Done && s.committed_at.is_none();
    if let Some(s) = w
        .shops
        .iter()
        .find(|s| places.contains(&s.place))
        .and_then(|shop| w.shipments.iter().filter(open).find(|s| s.shop == shop.id))
    {
        return Some(s.id);
    }
    let cart = w.carts.iter().find(|c| places.contains(&c.depot))?;
    cart.shipment.or_else(|| {
        w.shipments
            .iter()
            .filter(open)
            .find(|s| s.cart == cart.id)
            .map(|s| s.id)
    })
}

/// The delivery panel: one crate, where it is, and why it is waiting.
fn delivery_text(w: &SimWorld, sid: u32) -> String {
    let Some(sh) = w.shipments.get(sid as usize) else {
        return village_text(w);
    };
    let p = &w.payloads[sh.payload.index()];
    let cart = &w.carts[sh.cart.index()];
    let mut s = format!(
        "DELIVERY {}  {}
{} units for {}
Now: {}
",
        sh.id,
        p.label,
        p.units,
        w.shop(sh.shop).name,
        if sh.phase == Phase::Done {
            "delivered; the cart is home"
        } else {
            sh.phase.label()
        }
    );
    if let Some(b) = &sh.blocked {
        s.push_str(&format!(
            "Held: {b}
"
        ));
    }
    let carter = sh
        .carter
        .map(|r| format!(", with {}", w.resident(r).name))
        .unwrap_or_default();
    s.push_str(&format!(
        "{} {}{carter}
",
        cart.name,
        w.where_cart_is(cart.node)
    ));
    if let Some(leg) = cart.leg.as_ref().filter(|_| cart.shipment == Some(sh.id)) {
        let mut ahead: Vec<String> = vec![];
        for e in &leg.route.edges[leg.idx as usize..] {
            let l = w.graph.edge(*e).label.clone();
            if ahead.last() != Some(&l) {
                ahead.push(l);
            }
        }
        s.push_str(&format!(
            "Way ahead: {}
",
            ahead.join(" > ")
        ));
    }
    s.push_str(
        "What happened:
",
    );
    let n = sh.history.len();
    for (t, m) in &sh.history[n.saturating_sub(8)..] {
        s.push_str(&format!(
            " {} {m}
",
            fmt_hm(*t)
        ));
    }
    s.push_str(
        "F follow the handcart
",
    );
    s
}

/// T-11: look at the world for the session record, start the Management
/// preset's road works when their moment comes, and keep the record file up
/// to date (it is rewritten whenever another task is reached).
fn record(mut v: ResMut<Village>) {
    let v = &mut *v;
    let Some(rec) = v.recording.as_mut() else {
        return;
    };
    let wall = rec.wall();
    // Following someone: the camera on them (F), or their panel open while
    // they are on their way somewhere.
    let watched = match (v.follow, v.inspect) {
        (Some(Follow::Resident(r)), _) => Some(r),
        (_, Inspect::Resident(r))
            if v.w.residents.get(r as usize).is_some_and(|x| {
                matches!(x.state, ResState::Walking(_) | ResState::Driving(_))
            }) =>
        {
            Some(r)
        }
        _ => None,
    };
    if let Some(r) = watched {
        rec.session.following(&v.w, wall, ResidentId(r));
    }
    let mut news = None;
    if let Some(cmd) = rec.session.observe(&v.w, wall) {
        let r = v.w.submit(cmd);
        rec.session.observe(&v.w, wall);
        news = Some(r.unwrap_or_else(|e| e));
    }
    let reached = rec.session.tasks().iter().filter(|t| t.1.is_some()).count()
        + rec.session.rejected.len()
        + rec.session.saves.len()
        + rec.session.ui.len();
    if reached != rec.written {
        rec.written = reached;
        write_record(rec, &v.w);
    }
    if let Some(m) = news {
        v.msg(m);
    }
}

fn write_record(rec: &Recording, w: &SimWorld) {
    let md = playtest::record_markdown(&rec.session, w, &crate::build_id(), rec.wall());
    if let Err(e) = std::fs::write(&rec.path, md) {
        eprintln!("playtest record {}: {e}", rec.path.display());
    }
}

/// P: step through the people of the inspected building, or the family of
/// the inspected person.
fn next_person(v: &mut Village) {
    let w = &v.w;
    let (list, cur) = match (v.inspect, v.people_of) {
        (Inspect::Building(b), _) => {
            v.people_of = Some(BuildingId(b));
            (folk_ui::people_here(w, BuildingId(b)), None)
        }
        (Inspect::Resident(r), Some(b)) => (folk_ui::people_here(w, b), Some(ResidentId(r))),
        (Inspect::Resident(r), None) => {
            let Some(p) = w.residents.get(r as usize) else {
                return;
            };
            (
                w.households[p.household.index()].members.clone(),
                Some(ResidentId(r)),
            )
        }
        _ => return,
    };
    if list.is_empty() {
        v.msg("Nobody lives or is inside here");
        return;
    }
    let i = cur
        .and_then(|c| list.iter().position(|x| *x == c))
        .map(|i| (i + 1) % list.len())
        .unwrap_or(0);
    v.inspect = Inspect::Resident(list[i].0);
}

/// The player-built road nearest the cursor, within 6 m.
fn nearest_road(w: &SimWorld, c: PosMm) -> Option<RoadId> {
    let flat = |p: PosMm| PosMm::new(p.x, p.y, 0);
    w.graph
        .edges
        .iter()
        .filter(|e| !e.removed)
        .filter_map(|e| {
            let r = e.road?;
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            let (q, _, _) = closest_on_segment(c, flat(a), flat(b));
            Some((r, q.dist_mm(c)))
        })
        .filter(|(_, d)| *d < 6_000)
        .min_by_key(|(r, d)| (*d, *r))
        .map(|(r, _)| r)
}

/// The bulldozer preview: what removing this road would do.
fn removal_text(w: &SimWorld, r: RoadId) -> Result<String, String> {
    let name = w.roads[r.index()].name.clone();
    let rep = w.preview_remove_road(r)?;
    let mut s = format!("click to remove {name}");
    let names = |ids: &[ec_sim_core::ids::PlaceId]| {
        let mut v: Vec<String> = ids
            .iter()
            .take(3)
            .map(|p| w.place(*p).name.clone())
            .collect();
        if ids.len() > 3 {
            v.push(format!("and {} more", ids.len() - 3));
        }
        v.join(", ")
    };
    if rep.cut_off.is_empty() && rep.deliveries_cut.is_empty() {
        s.push_str("; everything stays reachable");
    }
    if !rep.cut_off.is_empty() {
        s.push_str(&format!(
            "\nWARNING: {} place(s) could no longer be reached on foot: {}",
            rep.cut_off.len(),
            names(&rep.cut_off)
        ));
    }
    if !rep.deliveries_cut.is_empty() {
        s.push_str(&format!(
            "\nWARNING: {} goods-in(s) would lose cart access",
            rep.deliveries_cut.len()
        ));
    }
    if !rep.rerouted.is_empty() {
        s.push_str(&format!(
            "\n{} people on it would take another way",
            rep.rerouted.len()
        ));
    }
    if !rep.turned_back.is_empty() {
        s.push_str(&format!(
            "\n{} people on it would turn back",
            rep.turned_back.len()
        ));
    }
    if !rep.commutes_lost.is_empty() {
        s.push_str(&format!(
            "\nWARNING: {} people who drive to work in the towns would have no road out and give up those posts",
            rep.commutes_lost.len()
        ));
    }
    Ok(s)
}

/// Signal plans the K key steps through: (shortest, longest green).
const PLANS: [(u32, u32); 4] = [(7, 30), (10, 45), (15, 60), (5, 20)];

/// The turns out of an arm, in a fixed order (left, ahead, right).
fn turns_from(
    w: &SimWorld,
    j: JunctionId,
    a: ec_sim_core::ids::ApproachId,
) -> Vec<ec_sim::geo::Movement> {
    let mut v: Vec<_> = w
        .junctions
        .live_movements(j)
        .filter(|m| m.from == a)
        .cloned()
        .collect();
    v.sort_by_key(|m| (m.turn as u8, m.id));
    v
}

/// One junction edit that can be undone or redone (both are whole plans).
#[derive(Clone, Debug)]
struct JEditStep {
    junction: JunctionId,
    undo: Command,
    redo: Command,
}

/// Ctrl+Z (Ctrl+Shift+Z, Ctrl+Y) with a junction open: undo (redo) the
/// last junction edit. False if there is none, so the keys go to placing.
fn junction_undo(v: &mut Village, redo: bool) -> bool {
    if !matches!(v.inspect, Inspect::Junction(_)) {
        return false;
    }
    let Inspect::Junction(j) = v.inspect else {
        return false;
    };
    // Only this junction's edits, newest first.
    let stack = if redo { &mut v.jredo } else { &mut v.jundo };
    let Some(at) = stack.iter().rposition(|s| s.junction.0 == j) else {
        return false;
    };
    let step = stack.remove(at);
    let c = if redo { &step.redo } else { &step.undo };
    match v.w.submit(c.clone()) {
        Ok(m) => {
            v.msg(format!(
                "{} {}: {}",
                if redo { "Redone at" } else { "Undone at" },
                step.junction,
                m.split_once(": ").map_or(m.as_str(), |x| x.1)
            ));
            if redo {
                v.jundo.push(step);
            } else {
                v.jredo.push(step);
            }
            v.jdraft = None;
            v.jpreview = None;
            v.jauto = false;
        }
        Err(e) => {
            v.msg(format!(
                "Can't {} that junction edit: {e}",
                if redo { "redo" } else { "undo" }
            ));
            // Kept: it may work again once the roads are as they were.
            let stack = if redo { &mut v.jredo } else { &mut v.jundo };
            stack.insert(at, step);
        }
    }
    true
}

/// The draft for junction `j`, started from its controls now.
fn draft_of(v: &mut Village, j: JunctionId) -> Option<&mut ec_sim::jedit::JunctionPlan> {
    if v.jdraft.as_ref().is_none_or(|d| d.junction != j) {
        v.jdraft = Some(v.w.junction_plan(j)?);
    }
    v.jdraft.as_mut()
}

/// Junction inspector keys (Section 53: they edit a draft; nothing changes
/// until Enter). Tab picks an arm, G changes its sign, Z its crossing, T
/// puts the draft back to the automatic controls, L traffic lights on or
/// off, K the next signal plan, M picks a turn out of the arm and Y bans or
/// allows it. Enter applies the draft (or, with none, marks the junction
/// looked at after a road edit flagged it); Esc cancels it.
fn junction_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let Inspect::Junction(j) = v.inspect else {
        return;
    };
    let Some(jn) =
        v.w.junctions
            .junctions
            .get(j as usize)
            .filter(|x| !x.removed)
            .cloned()
    else {
        return;
    };
    if jn.approaches.is_empty() {
        return;
    }
    // Ctrl+Z and Ctrl+Y are undo and redo, not the crossing and the turn.
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if keys.just_pressed(KeyCode::Tab) {
        v.arm = (v.arm + 1) % jn.approaches.len();
        v.turn = 0;
    }
    let a = jn.approaches[v.arm.min(jn.approaches.len() - 1)];
    let arm = arm_name(&v.w, a);
    let mut changed: Option<String> = None;
    // Ctrl+G is the paint tool (Section 82).
    if keys.just_pressed(KeyCode::KeyG) && !ctrl {
        if let Some(d) = draft_of(v, jn.id) {
            let sign = match d.sign(a).unwrap_or(Sign::GiveWay) {
                Sign::None => Sign::GiveWay,
                Sign::GiveWay => Sign::Stop,
                Sign::Stop => Sign::None,
            };
            d.set_sign(a, sign);
            changed = Some(format!("{arm}: {}", sign.label()));
        }
    }
    if keys.just_pressed(KeyCode::KeyZ) && !ctrl && !shift {
        let x = v.w.junctions.crossing_on(a).map(|x| x.id);
        if let (Some(c), Some(d)) = (x, draft_of(v, jn.id)) {
            let kind = match d.crossing(c).unwrap_or(CrossingKind::Unmarked) {
                CrossingKind::Unmarked => CrossingKind::Zebra,
                CrossingKind::Zebra => CrossingKind::Signal,
                CrossingKind::Signal => CrossingKind::Unmarked,
            };
            d.set_crossing(c, kind);
            changed = Some(format!("{arm}: {} crossing", crossing_label(kind)));
        }
    }
    if keys.just_pressed(KeyCode::KeyL) {
        if let Some(d) = draft_of(v, jn.id) {
            let on = !d.lights;
            d.set_lights(on);
            changed = Some(if on {
                "Traffic lights on: each arm has green in turn".into()
            } else {
                "Traffic lights off: the signs apply".into()
            });
        }
    }
    if keys.just_pressed(KeyCode::KeyK) {
        // Lights in the draft, or now if there is no draft here.
        let lit = match v.jdraft.as_ref().filter(|d| d.junction == jn.id) {
            Some(d) => d.lights,
            None => v.w.traffic.lights(jn.id).is_some(),
        };
        if !lit {
            v.msg("No traffic lights in the draft (L to put them in)");
        } else if let Some(d) = draft_of(v, jn.id) {
            {
                let now = (d.min_green, d.max_green);
                let i = PLANS.iter().position(|p| *p == now).map_or(0, |i| i + 1);
                let (min_green, max_green) = PLANS[i % PLANS.len()];
                d.min_green = min_green;
                d.max_green = max_green;
                changed = Some(format!(
                    "Signal plan: green {min_green} to {max_green} seconds"
                ));
            }
        }
    }
    let turns = turns_from(&v.w, jn.id, a);
    if keys.just_pressed(KeyCode::KeyM) && !turns.is_empty() {
        v.turn = (v.turn + 1) % turns.len();
    }
    if keys.just_pressed(KeyCode::KeyY) && !ctrl && !turns.is_empty() {
        let mv = turns[v.turn.min(turns.len() - 1)].clone();
        let to = arm_name(&v.w, mv.to);
        if let Some(d) = draft_of(v, jn.id) {
            let ban = !d.is_banned(mv.id);
            d.set_banned(mv.id, ban);
            changed = Some(if ban {
                format!("No {} turn from the {arm} into the {to}", mv.turn.label())
            } else {
                format!("{} turn into the {to} allowed again", mv.turn.label())
            });
        }
    }
    let auto = keys.just_pressed(KeyCode::KeyT);
    if auto {
        if let Some(p) = v.w.default_plan(jn.id) {
            v.jdraft = Some(p);
            changed = Some("Back to the automatic controls".into());
        }
    }
    if changed.is_some() {
        v.jauto = auto;
    }
    if let Some(what) = changed {
        // The quick preview: no traffic is run (that is Shift+Enter).
        let d = v.jdraft.clone().expect("drafted");
        let p = v.w.preview_junction(&d, false);
        v.jpreview = Some((v.w.tick, p));
        v.msg(format!(
            "Draft: {what} (Enter applies, Shift+Enter estimates, Esc cancels)"
        ));
    }
    // Enter finishes a field or a flood defence while those tools are out.
    let enter = !matches!(v.tool, Tool::Field | Tool::Defence(_))
        && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter));
    if enter && shift {
        estimate_junction_draft(v, jn.id);
    } else if enter {
        apply_junction_draft(v, jn.id);
    }
}

/// Shift+Enter with a draft: run the next half hour of the village's own
/// traffic as it is and with the draft (on copies) and show both. It can
/// take a moment in a big place, so it only runs when asked.
fn estimate_junction_draft(v: &mut Village, j: JunctionId) {
    let Some(d) = v.jdraft.clone().filter(|d| d.junction == j) else {
        v.msg("Nothing drafted to estimate: change a control first");
        return;
    };
    let p = v.w.preview_junction(&d, true);
    let said = match (&p.refused, &p.estimate) {
        (Some(r), _) => format!("No estimate: the draft would be refused ({r})"),
        (None, Some(e)) => format!(
            "Estimate for the next {} min: mean wait {}.{} s as it is, {}.{} s with the draft (see the panel)",
            e.minutes,
            e.as_is.mean_wait_tenths() / 10,
            e.as_is.mean_wait_tenths() % 10,
            e.changed.mean_wait_tenths() / 10,
            e.changed.mean_wait_tenths() % 10
        ),
        (None, None) => "No estimate".into(),
    };
    v.jpreview = Some((v.w.tick, p));
    v.msg(said);
}

/// Esc (or a right-click) with a junction drafted: drop the draft. False
/// if there was none.
fn cancel_junction_draft(v: &mut Village) -> bool {
    let Some(d) = v.jdraft.take() else {
        return false;
    };
    v.jpreview = None;
    v.jauto = false;
    if v.inspect != Inspect::Junction(d.junction.0) {
        // A draft left behind on another junction goes quietly, and Esc
        // does what it would have done.
        return false;
    }
    v.msg("Junction draft cancelled: nothing changed");
    true
}

/// Enter in the junction panel: apply the draft as one change (or, with no
/// draft, mark the junction looked at after a road edit flagged it).
fn apply_junction_draft(v: &mut Village, j: JunctionId) {
    let plan = match v.jdraft.clone() {
        Some(d) if d.junction == j => d,
        _ if !v.w.junction_reviews(j).is_empty() => match v.w.junction_plan(j) {
            Some(p) => p,
            None => return,
        },
        _ => {
            v.msg("Nothing drafted: change a control first (G, Z, L, K, Y or T)");
            return;
        }
    };
    // With no draft, or one that changes nothing, Enter only marks the
    // junction looked at: there is nothing to undo.
    let now = v.w.junction_plan(j);
    let looked = v.jdraft.as_ref().is_none_or(|d| d.junction != j) || now.as_ref() == Some(&plan);
    // T then Enter at a junction with the player's controls: back on the
    // automatic controls, even where they are the same as the defaults.
    let manual =
        v.w.junctions
            .junctions
            .get(j.index())
            .is_some_and(|x| x.manual);
    let reset = v.jauto && manual;
    // A reset that changes no control (only whose controls they are) has
    // nothing a plan could put back.
    let same = now.is_some() && now == v.w.default_plan(j);
    let undo =
        v.w.junction_restore(j)
            .filter(|_| (reset && !same) || !looked);
    let redo = if reset {
        Command::ResetJunction { junction: j }
    } else {
        Command::EditJunction { plan }
    };
    let looked = looked && !reset;
    match v.w.submit(redo.clone()) {
        Ok(m) if looked => {
            v.msg(m);
        }
        Ok(m) => {
            if let Some(undo) = undo {
                v.jundo.push(JEditStep {
                    junction: j,
                    undo,
                    redo,
                });
                v.jredo.retain(|s| s.junction != j);
            }
            v.jdraft = None;
            v.jpreview = None;
            v.jauto = false;
            v.msg(format!(
                "Applied: {}",
                m.split_once(": ").map_or(m.as_str(), |x| x.1)
            ));
        }
        Err(e) => v.msg(format!("Not applied: {e}")),
    }
}

fn crossing_label(k: CrossingKind) -> &'static str {
    match k {
        CrossingKind::Unmarked => "unmarked",
        CrossingKind::Zebra => "zebra",
        CrossingKind::Signal => "signal",
    }
}

fn compass(d: (i64, i64)) -> &'static str {
    let deg = (d.1 as f64)
        .atan2(d.0 as f64)
        .to_degrees()
        .rem_euclid(360.0);
    [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ][((deg + 22.5) / 45.0) as usize % 8]
}

fn arm_name(w: &SimWorld, a: ec_sim_core::ids::ApproachId) -> String {
    let ap = w.junctions.approach(a);
    let road = ap
        .road
        .map(|r| w.roads[r.index()].name.clone())
        .unwrap_or_else(|| w.graph.edge(ap.edge).label.clone());
    format!("{} arm ({road})", compass(ap.dir))
}

/// Keys for the field being inspected (SYS-12): G puts it down to grass
/// or ploughs it up, K buys ewes for its farm, M moves the flock onto it.
fn field_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let Inspect::Field(i) = v.inspect else {
        return;
    };
    let Some(farm) = v.w.farm.fields.get(i as usize).map(|f| f.farm) else {
        return;
    };
    // Ctrl+G is the paint tool (Section 82).
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    if keys.just_pressed(KeyCode::KeyG) && !ctrl {
        let pasture = !v.w.sheep.is_pasture(i as usize);
        let r = v.w.submit(Command::SetFieldUse { field: i, pasture });
        let m = r.unwrap_or_else(|e| format!("Not changed: {e}"));
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::KeyK) {
        let (cap, have) = sheep_view::room(&v.w, farm);
        let ewes = cap.saturating_sub(have).clamp(1, 10);
        let r = v.w.submit(Command::BuyFlock { farm, ewes });
        let m = r.unwrap_or_else(|e| format!("No sheep bought: {e}"));
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        let r = v.w.submit(Command::MoveFlock { farm, to: i });
        let m = r.unwrap_or_else(|e| format!("Not moved: {e}"));
        v.msg(m);
    }
}

/// Every live sheep drawn where it stands (see `sheep_view::spots`).
/// Flooded buildings (SYS-13): muddy with the water in, pale while drying
/// out; a caravan on the drive for each household out of its home.
fn damage_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    houses: Query<(&BuildingVis, &MeshMaterial3d<StandardMaterial>)>,
    vans: Query<(Entity, &CaravanVis)>,
) {
    let w = &v.w;
    for (b, m) in &houses {
        let want = damage_view::colour(damage_view::look(w, b.id), b.base);
        // Only touch the material when it changes (a mutable look marks it
        // changed).
        if mats.get(&m.0).is_some_and(|mat| mat.base_color != want) {
            if let Some(mut mat) = mats.get_mut(&m.0) {
                mat.base_color = want;
            }
        }
    }
    let wanted = damage_view::caravans(w);
    let mut have = Vec::new();
    for (e, c) in &vans {
        if wanted.iter().any(|x| x.home == c.0) {
            have.push(c.0);
        } else {
            commands.entity(e).despawn();
        }
    }
    for c in wanted.iter().filter(|c| !have.contains(&c.home)) {
        let (l, wd, h) = (
            damage_view::CARAVAN_LEN,
            damage_view::CARAVAN_WIDE,
            damage_view::CARAVAN_HIGH,
        );
        let size = if c.along_x {
            Vec3::new(l, h, wd)
        } else {
            Vec3::new(wd, h, l)
        };
        commands
            .spawn((
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: Color::srgb(0.93, 0.92, 0.86),
                    perceptual_roughness: 0.6,
                    ..default()
                })),
                Transform::from_translation(c.at),
                SceneryVis,
                CaravanVis(c.home),
            ))
            .with_children(|p| {
                // A stripe along its side.
                let stripe = if c.along_x {
                    Vec3::new(l + 0.02, 0.25, wd + 0.02)
                } else {
                    Vec3::new(wd + 0.02, 0.25, l + 0.02)
                };
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(stripe))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(0.30, 0.45, 0.62),
                        ..default()
                    })),
                    Transform::from_translation(Vec3::Y * 0.1),
                ));
            });
    }
}

/// Market stalls and fête tents (Section 68): a counter with a striped
/// awning for each stall trading, a white tent for a fête's teas.
fn stall_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    have: Query<(Entity, &StallVis)>,
    mut cache: Local<(u64, u32, Vec<calendar_view::StallSpot>)>,
) {
    // Laid out again once a game minute (it looks for clear ground).
    let minute = v.w.tick / 60;
    if cache.0 != minute || cache.1 != v.world_no {
        *cache = (minute, v.world_no, calendar_view::stall_spots(&v.w));
    }
    let wanted = &cache.2;
    // Anything not drawn exactly where it now stands is drawn again (a
    // row is laid out afresh as stalls come and go).
    let (ents, drawn): (Vec<Entity>, Vec<calendar_view::StallSpot>) =
        have.iter().map(|(e, s)| (e, s.0.clone())).unzip();
    let (down, up) = calendar_view::redraw(&drawn, wanted);
    for i in down {
        commands.entity(ents[i]).despawn();
    }
    for s in up.into_iter().map(|i| &wanted[i]) {
        let (wide, deep) = if s.tent {
            (calendar_view::TENT_WIDE, calendar_view::TENT_DEEP)
        } else {
            (calendar_view::STALL_WIDE, calendar_view::STALL_DEEP)
        };
        let size = |w: f32, d: f32, h: f32| {
            if s.along_x {
                Vec3::new(w, h, d)
            } else {
                Vec3::new(d, h, w)
            }
        };
        let mut mat = |c: Color| {
            mats.add(StandardMaterial {
                base_color: c,
                perceptual_roughness: 0.8,
                ..default()
            })
        };
        if s.tent {
            let tent = mat(Color::srgb(0.95, 0.95, 0.92));
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::from_size(size(wide, deep, 2.6)))),
                MeshMaterial3d(tent),
                Transform::from_translation(s.at + Vec3::Y * 1.3),
                SceneryVis,
                StallVis(s.clone()),
            ));
            continue;
        }
        let counter = mat(Color::srgb(0.55, 0.42, 0.30));
        let awning = if s.shop {
            mat(Color::srgb(0.20, 0.55, 0.30))
        } else {
            mat(Color::srgb(0.75, 0.20, 0.20))
        };
        let stripe = mat(Color::srgb(0.96, 0.96, 0.94));
        commands
            .spawn((
                Mesh3d(meshes.add(Cuboid::from_size(size(wide, deep * 0.6, 0.9)))),
                MeshMaterial3d(counter),
                Transform::from_translation(s.at + Vec3::Y * 0.45),
                SceneryVis,
                StallVis(s.clone()),
            ))
            .with_children(|p| {
                // The awning over it, a white stripe across.
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(size(wide + 0.2, deep, 0.12)))),
                    MeshMaterial3d(awning),
                    Transform::from_translation(Vec3::Y * 1.75),
                ));
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(size(0.5, deep + 0.02, 0.13)))),
                    MeshMaterial3d(stripe),
                    Transform::from_translation(Vec3::Y * 1.75),
                ));
            });
    }
}

fn sheep_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut shown: Query<(Entity, &SheepVis, &mut Transform)>,
) {
    use std::collections::BTreeMap;
    let w = &v.w;
    let spots: BTreeMap<u32, sheep_view::Spot> = sheep_view::spots(w)
        .into_iter()
        .map(|s| (s.id, s))
        .collect();
    let mut have = std::collections::BTreeSet::new();
    for (e, sv, mut t) in &mut shown {
        let s = w.sheep.sheep.get(sv.id as usize);
        match (spots.get(&sv.id), s) {
            (Some(sp), Some(s)) if s.kind == sv.kind => {
                let (len, _) = sheep_view::look(s);
                t.translation = sp.at + Vec3::Y * (field_view::FIELD_Y + len * 0.35);
                t.rotation = Quat::from_rotation_y(sp.yaw);
                have.insert(sv.id);
            }
            _ => commands.entity(e).despawn(),
        }
    }
    for (id, sp) in &spots {
        if have.contains(id) {
            continue;
        }
        let Some(s) = w.sheep.sheep.get(*id as usize) else {
            continue;
        };
        let (len, fleece) = sheep_view::look(s);
        let body = Vec3::new(len * 0.55, len * 0.5, len);
        let head = Vec3::splat(len * 0.3);
        commands
            .spawn((
                Mesh3d(meshes.add(Cuboid::from_size(body))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: fleece,
                    perceptual_roughness: 1.0,
                    ..default()
                })),
                Transform::from_translation(sp.at + Vec3::Y * (field_view::FIELD_Y + len * 0.35))
                    .with_rotation(Quat::from_rotation_y(sp.yaw)),
                SheepVis {
                    id: *id,
                    kind: s.kind,
                },
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(head))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(0.16, 0.14, 0.12),
                        perceptual_roughness: 1.0,
                        ..default()
                    })),
                    Transform::from_translation(Vec3::new(0.0, len * 0.12, len * 0.6)),
                ));
            });
    }
}

/// How near a click must be to an animal to pick it (m x 1000).
const PICK_ANIMAL_MM: i64 = 4_000;

/// The animal out in the open nearest a click, if one is near enough
/// (`within`: at least 4 m; a marker's size from further up, Section 64).
/// Animals in their homes or beyond the edge cannot be picked.
fn animal_at(w: &SimWorld, c: PosMm, within: i64) -> Option<u32> {
    w.animal_near(c, within.max(PICK_ANIMAL_MM), w.tick)
        .map(|a| a.0)
}

/// An animal's look in the view: body length (m), height (m) and colour.
/// Placeholder boxes, a little larger than life so a hedgehog can be seen
/// from the usual height.
fn wild_look(s: ec_sim::wildlife::Species) -> (f32, f32, Color) {
    use ec_sim::wildlife::Species;
    match s {
        Species::Fox => (1.0, 0.45, Color::srgb(0.80, 0.36, 0.10)),
        Species::Badger => (0.9, 0.35, Color::srgb(0.42, 0.42, 0.44)),
        Species::Hedgehog => (0.5, 0.25, Color::srgb(0.45, 0.33, 0.20)),
        Species::RoeDeer => (1.3, 0.9, Color::srgb(0.62, 0.45, 0.28)),
    }
}

/// Where an animal is and which way it faces, for the view.
fn wild_spot(w: &SimWorld, id: AnimalId, at: PosMm) -> (Vec3, f32) {
    let ahead = w.animal_pos(id, w.tick + 10).unwrap_or(at);
    let (dx, dy) = ((ahead.x - at.x) as f32, (ahead.y - at.y) as f32);
    let yaw = if dx == 0.0 && dy == 0.0 {
        0.0
    } else {
        dx.atan2(dy)
    };
    (mm3(at, 0.0), yaw)
}

/// Every animal out in the open drawn where it is; those in their homes,
/// hibernating or beyond the map's edge are not drawn (they cannot be
/// seen).
fn wild_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    now: Res<crate::wildlife_view::WildNow>,
    mut shown: Query<(Entity, &WildVis, &mut Transform)>,
) {
    use std::collections::BTreeMap;
    let w = &v.w;
    // Section 64: only those drawn as themselves (up close); from further
    // up they are markers or counts (`draw_animals`, the tags).
    let out: BTreeMap<u32, (ec_sim::wildlife::Species, PosMm)> = now
        .view
        .marks
        .iter()
        .filter(|m| m.tier == ec_placeholder_view::wildview::Tier::Body)
        .filter_map(|m| w.animal_pos(m.id, w.tick).map(|p| (m.id.0, (m.species, p))))
        .collect();
    let mut have = std::collections::BTreeSet::new();
    for (e, wv, mut t) in &mut shown {
        match out.get(&wv.id) {
            Some((s, p)) if *s == wv.species => {
                let (at, yaw) = wild_spot(w, AnimalId(wv.id), *p);
                let (_, h, _) = wild_look(*s);
                t.translation = at + Vec3::Y * h * 0.5;
                t.rotation = Quat::from_rotation_y(yaw);
                have.insert(wv.id);
            }
            _ => commands.entity(e).despawn(),
        }
    }
    for (id, (s, p)) in &out {
        if have.contains(id) {
            continue;
        }
        let (len, h, colour) = wild_look(*s);
        let (at, yaw) = wild_spot(w, AnimalId(*id), *p);
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(len * 0.4, h, len))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: colour,
                perceptual_roughness: 1.0,
                ..default()
            })),
            Transform::from_translation(at + Vec3::Y * h * 0.5)
                .with_rotation(Quat::from_rotation_y(yaw)),
            WildVis {
                id: *id,
                species: *s,
            },
        ));
    }
}

/// Section 64: the animals by how far up the eye is. Up close (drawn as
/// themselves) a ring round each from above, so the small ones can be
/// found: white for those in the journal, yellow for the one inspected (at
/// street level only the inspected one). Further up, a marker each that
/// keeps its size on the screen: a post with a ring on top in its kind's
/// colour (white in the journal, yellow inspected). A followed animal that
/// cannot be seen: a grey post where it was last seen. From far up, a ring
/// at each district's middle (its count is written beside it).
fn draw_animals(v: &Village, now: &crate::wildlife_view::WildNow, gizmos: &mut Gizmos) {
    use ec_placeholder_view::wildview::Tier;
    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let Some(eye) = now.eye else {
        return;
    };
    let size = crate::wildlife_view::marker_m(eye.dist_m);
    let at3 = |p: ec_placeholder_view::P3, up: f32| Vec3::new(p.x, p.z + up, -p.y);
    for m in &now.view.marks {
        let (_, _, colour) = wild_look(m.species);
        let picked = v.inspect == Inspect::Animal(m.id.0);
        let c = if picked {
            Color::srgb(1.0, 0.9, 0.2)
        } else if m.journal {
            Color::WHITE
        } else {
            colour
        };
        match m.tier {
            Tier::Body => {
                if !eye.street || picked {
                    gizmos.circle(Isometry3d::new(at3(m.pos, 0.15), flat), 1.8, c);
                }
            }
            Tier::Marker | Tier::Count => {
                let top = at3(m.pos, size * 3.0);
                gizmos.line(at3(m.pos, 0.1), top, c);
                gizmos.circle(Isometry3d::new(top, flat), size, c);
                gizmos.circle(Isometry3d::new(top, flat), size * 0.5, colour);
            }
        }
    }
    let grey = Color::srgb(0.7, 0.7, 0.72);
    let pin = if eye.street { 1.5 } else { size };
    for p in &now.view.last_seen {
        let top = at3(p.pos, pin * 3.0);
        gizmos.line(at3(p.pos, 0.1), top, grey);
        gizmos.circle(Isometry3d::new(top, flat), pin * 0.6, grey);
        gizmos.circle(Isometry3d::new(at3(p.pos, 0.12), flat), pin * 0.6, grey);
    }
    for c in &now.view.counts {
        gizmos.circle(Isometry3d::new(at3(c.pos, 0.2), flat), size * 1.5, grey);
    }
}

/// Section 64: what the eye sees of the animals, worked out once a frame
/// (from the camera as it was last frame), and how near a click must be.
fn wild_now(
    mut v: ResMut<Village>,
    view: Res<Viewer>,
    cams: Query<(&MainCamera, &Transform)>,
    mut now: ResMut<crate::wildlife_view::WildNow>,
) {
    let Ok((cam, t)) = cams.single() else {
        return;
    };
    let eye = crate::wildlife_view::eye(&view, cam.focus, cam.dist);
    now.view = ec_placeholder_view::wildview::wild_view(&v.w, eye);
    now.eye = Some(eye);
    v.wild_hits = crate::wildlife_view::marker_hits(&now.view, Some(eye), t.translation);
}

/// Section 64: tags, pins and counts written beside their places.
#[allow(clippy::type_complexity)]
fn wild_tags(
    now: Res<crate::wildlife_view::WildNow>,
    size: Res<crate::wildlife_view::TextSize>,
    cams: Query<(&Camera, &Transform), With<MainCamera>>,
    mut tags: Query<(
        &crate::wildlife_view::WildTag,
        &mut Text,
        &mut Node,
        &mut Visibility,
        &mut TextFont,
        &mut TextColor,
    )>,
    panels: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility),
        Or<(With<ClockText>, With<PanelText>, With<HelpText>)>,
    >,
) {
    let Ok((camera, t)) = cams.single() else {
        return;
    };
    let gt = GlobalTransform::from(*t);
    let Some(screen) = camera.logical_viewport_size() else {
        return;
    };
    let shown: Vec<Rect> = panels
        .iter()
        .filter(|(_, _, vis)| vis.get())
        .map(|(n, at, _)| {
            crate::wildlife_view::panel_rect(at.translation, n.size, n.inverse_scale_factor)
        })
        .collect();
    let ls = crate::wildlife_view::labels(&now.view);
    let scale = size.scale();
    let mut placed: Vec<(usize, Vec2, &crate::wildlife_view::Label)> = Vec::new();
    let mut taken: Vec<Rect> = Vec::new();
    for l in &ls {
        if placed.len() >= crate::wildlife_view::TAGS {
            break;
        }
        let world = Vec3::new(l.at.x, l.at.z + 1.2, -l.at.y);
        if let Ok(px) = camera.world_to_viewport(&gt, world) {
            if !crate::wildlife_view::on_screen(px, screen) {
                continue;
            }
            // To its right, else its left, else left out (under a panel).
            let width = crate::wildlife_view::label_width(&l.text, scale);
            let Some(r) = [false, true]
                .into_iter()
                .map(|left| {
                    crate::wildlife_view::place_label(px, width, 18.0 * scale, &taken, left)
                })
                .find(|r| !crate::wildlife_view::under_panel(*r, &shown))
            else {
                continue;
            };
            taken.push(r);
            placed.push((placed.len(), r.min, l));
        }
    }
    for (tag, mut text, mut node, mut vis, mut font, mut colour) in &mut tags {
        match placed.get(tag.0) {
            Some((_, px, l)) => {
                if text.0 != l.text {
                    text.0 = l.text.clone();
                }
                node.left = Val::Px(px.x);
                node.top = Val::Px(px.y);
                let fs = (12.0 * scale).into();
                if font.font_size != fs {
                    font.font_size = fs;
                }
                colour.0 = if l.bright {
                    Color::WHITE
                } else {
                    Color::srgb(0.86, 0.86, 0.8)
                };
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// Section 64: Ctrl+F4 makes all the text larger (normal, larger,
/// largest); the panels grow with it. Ctrl+Shift+F4 turns reduced motion
/// on or off for the following camera.
#[allow(clippy::type_complexity)]
fn text_size(
    keys: Res<ButtonInput<KeyCode>>,
    mut size: ResMut<crate::wildlife_view::TextSize>,
    mut motion: ResMut<crate::wildlife_view::ReducedMotion>,
    mut v: ResMut<Village>,
    mut texts: Query<
        (&mut TextFont, &mut Node, Has<ClockText>, Has<PanelText>),
        Or<(With<ClockText>, With<PanelText>, With<HelpText>)>,
    >,
) {
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if ctrl && keys.just_pressed(KeyCode::F4) && !v.typing() {
        if shift {
            motion.0 = !motion.0;
            v.msg(if motion.0 {
                "Reduced motion: the camera holds still while following and moves in one cut"
            } else {
                "Reduced motion off: the camera glides after what it follows"
            });
        } else {
            *size = size.next();
            v.msg(format!("Text size: {}", size.label()));
        }
    }
    if !size.is_changed() {
        return;
    }
    let k = size.scale();
    for (mut font, mut node, clock, panel) in &mut texts {
        let (fs, width) = match (clock, panel) {
            (true, _) => (15.0, 560.0),
            (_, true) => (13.0, 460.0),
            _ => (13.0, 340.0),
        };
        font.font_size = (fs * k).into();
        node.width = Val::Px(width * k);
    }
}

/// Section 71: before the keyboard is read, the keys held are turned back
/// into the keys pressed (see `crate::settings`).
fn keys_unmap(s: Res<crate::settings::Settings>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    let m = &s.prefs.keys;
    if !m.is_identity() {
        crate::settings::permute(&mut keys, |k| m.key_for(k));
    }
}

/// Section 71: after the keyboard is read, each key pressed becomes the key
/// whose job it does, for every system after.
fn keys_map(s: Res<crate::settings::Settings>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    let m = &s.prefs.keys;
    if !m.is_identity() {
        crate::settings::permute(&mut keys, |k| m.job_of(k));
    }
}

/// Section 71: Ctrl+, (Cmd+, on a Mac) opens the settings panel. While it
/// is open the game pauses and the panel alone has the keyboard and mouse;
/// it reads the keys themselves, never moved, so a key moved badly can
/// always be put back.
#[allow(clippy::too_many_arguments)]
fn settings_panel(
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut s: ResMut<crate::settings::Settings>,
    mut v: ResMut<Village>,
    mut size: ResMut<crate::wildlife_view::TextSize>,
    mut motion: ResMut<crate::wildlife_view::ReducedMotion>,
    run: Option<Res<crate::review_run::ReviewRun>>,
) {
    use crate::scene_view::Presentation;
    use crate::settings::{Outcome, Panel};
    use bevy::input::ButtonState;
    if run.is_some() {
        typed.clear();
        return;
    }
    let s = &mut *s;
    match s.panel.take() {
        None => {
            // Ctrl or Cmd held (or let go in this same frame).
            let mods = [
                KeyCode::ControlLeft,
                KeyCode::ControlRight,
                KeyCode::SuperLeft,
                KeyCode::SuperRight,
            ];
            let cmd = keys.any_pressed(mods) || keys.any_just_released(mods);
            let comma = typed
                .read()
                .any(|k| k.state == ButtonState::Pressed && k.key_code == KeyCode::Comma);
            if !(cmd && comma) || v.typing() || v.keys_eaten {
                return;
            }
            s.shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            s.panel = Some(Panel::default());
            s.was_paused = v.paused;
            v.paused = true;
        }
        Some(mut panel) => {
            let mut p = s.prefs.clone();
            p.text = size.0;
            p.reduced_motion = motion.0;
            p.gentle = v.present == Presentation::Gentle;
            let mut close = false;
            for k in typed.read() {
                let down = k.state == ButtonState::Pressed;
                if matches!(k.key_code, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
                    s.shift = down;
                    continue;
                }
                if !down {
                    continue;
                }
                match panel.key(&mut p, k.key_code, s.shift) {
                    Outcome::Close => {
                        close = true;
                        break;
                    }
                    Outcome::Changed(m) => v.msg(m),
                    Outcome::Said(_) | Outcome::Nothing => {}
                }
            }
            if size.0 != p.text {
                size.0 = p.text;
            }
            if motion.0 != p.reduced_motion {
                motion.0 = p.reduced_motion;
            }
            let present = if p.gentle {
                Presentation::Gentle
            } else {
                Presentation::Standard
            };
            if v.present != present {
                v.present = present;
            }
            s.prefs = p;
            if close {
                v.paused = s.was_paused;
                v.msg("Settings closed");
            } else {
                s.panel = Some(panel);
            }
        }
    }
    keys.reset_all();
    mouse.reset_all();
    scroll.delta = Vec2::ZERO;
}

/// Section 71: settings changed by their own keys (Ctrl+F4, Ctrl+F6) are
/// kept too, and any change is written to the settings file.
fn settings_keep(
    mut s: ResMut<crate::settings::Settings>,
    size: Res<crate::wildlife_view::TextSize>,
    motion: Res<crate::wildlife_view::ReducedMotion>,
    mut v: ResMut<Village>,
) {
    let gentle = v.present == crate::scene_view::Presentation::Gentle;
    let p = &s.prefs;
    if (p.text, p.reduced_motion, p.gentle) != (size.0, motion.0, gentle) {
        let p = &mut s.prefs;
        p.text = size.0;
        p.reduced_motion = motion.0;
        p.gentle = gentle;
    }
    if let Some(m) = s.keep() {
        v.msg(m);
    }
}

/// Panel backgrounds: see-through, or solid in high contrast.
pub fn panel_background(contrast: bool, tag: bool) -> Color {
    match (contrast, tag) {
        (true, _) => Color::BLACK,
        (false, true) => Color::srgba(0.05, 0.07, 0.10, 0.55),
        (false, false) => Color::srgba(0.05, 0.07, 0.10, 0.8),
    }
}

/// Gizmo line width (px): heavier in high contrast.
pub fn line_width(contrast: bool) -> f32 {
    if contrast {
        3.5
    } else {
        2.0
    }
}

/// Section 71: the settings panel and captions drawn, and high contrast
/// (solid panels with a white border, heavier lines) applied.
#[allow(clippy::too_many_arguments)]
fn access_ui(
    mut commands: Commands,
    s: Res<crate::settings::Settings>,
    size: Res<crate::wildlife_view::TextSize>,
    time: Res<Time>,
    caps: Res<crate::captions::Captions>,
    mut gizmo_store: ResMut<GizmoConfigStore>,
    mut styled: Local<Option<(bool, usize)>>,
    mut boxes: Query<
        (
            Entity,
            &mut BackgroundColor,
            &mut Node,
            Has<crate::wildlife_view::WildTag>,
            Has<SettingsText>,
            Has<CaptionText>,
        ),
        Or<(
            With<ClockText>,
            With<PanelText>,
            With<HelpText>,
            With<SettingsText>,
            With<CaptionText>,
            With<crate::wildlife_view::WildTag>,
        )>,
    >,
    mut shown: Query<
        (&mut Text, &mut TextFont, &mut Visibility, Has<SettingsText>),
        Or<(With<SettingsText>, With<CaptionText>)>,
    >,
    run: Option<Res<crate::review_run::ReviewRun>>,
) {
    let contrast = s.prefs.high_contrast;
    let k = size.scale();
    if *styled != Some((contrast, size.0)) {
        *styled = Some((contrast, size.0));
        gizmo_store
            .config_mut::<DefaultGizmoConfigGroup>()
            .0
            .line
            .width = line_width(contrast);
        for (e, mut bg, mut node, tag, settings, caption) in &mut boxes {
            bg.0 = if settings && !contrast {
                Color::srgba(0.05, 0.07, 0.10, 0.95)
            } else if caption && !contrast {
                Color::srgba(0.0, 0.0, 0.0, 0.75)
            } else {
                panel_background(contrast, tag)
            };
            let border = if contrast && !tag { 2.0 } else { 0.0 };
            node.border = UiRect::all(Val::Px(border));
            commands.entity(e).insert(BorderColor::all(Color::WHITE));
            // The panel and captions grow with the text, staying centred.
            let wide = if settings {
                Some(660.0)
            } else if caption {
                Some(600.0)
            } else {
                None
            };
            if let Some(wd) = wide {
                node.width = Val::Px(wd * k);
                node.margin = UiRect::left(Val::Px(-wd * k / 2.0));
            }
        }
    }
    let hidden = run.is_some() || qa_no_panels();
    let now = time.elapsed_secs();
    for (mut text, mut font, mut vis, settings) in &mut shown {
        let body = if hidden {
            None
        } else if settings {
            s.panel.as_ref().map(|p| p.text(&s.prefs, &s.path))
        } else if s.prefs.captions {
            let lines = caps.lines(now);
            (!lines.is_empty()).then(|| lines.join("\n"))
        } else {
            None
        };
        let want = if body.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
        if let Some(b) = body {
            if text.0 != b {
                text.0 = b;
            }
        }
        let fs = 15.0 * k;
        if font.font_size != fs.into() {
            font.font_size = fs.into();
        }
    }
}

fn advance(time: Res<Time>, mut v: ResMut<Village>) {
    if v.paused || v.typing() {
        return;
    }
    v.acc += time.delta_secs_f64().min(0.25) * SPEEDS[v.speed];
    let n = v.acc.floor() as u64;
    v.acc -= n as f64;
    let (h0, block0) = (v.w.households.len(), v.w.settlement.last_block.clone());
    let (born0, gone0, couples0) = (
        v.w.life.born.len(),
        v.w.life.archive.len(),
        v.w.life.years.iter().map(|y| y.couples).sum::<u32>(),
    );
    let target = v.w.tick + n;
    v.w.run_until(target);
    // Section 63: a short notice for each new collision (no outcome in it).
    let cases = v.w.emergency.cases.len();
    match v.cases_told {
        Some((no, told)) if no == v.world_no => {
            for i in told..cases {
                let road = v.w.emergency.cases[i].scene.road.clone();
                v.msg(crate::scene_view::notice(&road));
            }
        }
        _ => {}
    }
    v.cases_told = Some((v.world_no, cases));
    // Section 64: journal notes (births, deaths, leavings, hibernation,
    // seen again) as on-screen notices. A save just opened tells nothing
    // old; the notes are only kept when the player asked for them.
    let (due, told) = crate::wildlife_view::notices_due(&v.w, &v.notes_told, v.world_no);
    v.notes_told = told;
    for m in due {
        v.msg(m);
    }
    if let Some(day) = crate::saves::autosave_due(v.w.tick, v.autosaved) {
        // Section 55: one autosave a game day, after 03:00.
        v.autosaved = Some(day);
        let m = crate::saves::autosave(&v.w, &v.out_dir.clone(), &v.game.clone());
        v.msg(m);
    }
    for i in h0..v.w.households.len() {
        let hh = v.w.households[i].clone();
        let home = v.w.place(hh.home).name.clone();
        let from_region = hh.members.iter().any(|m| {
            matches!(&v.w.resident(*m).state, ResState::Walking(t)
                if v.w.place(t.from).kind == PlaceKind::Gateway)
        });
        let m = if from_region {
            format!(
                "{} ({} people) arrived from the region and are walking to {home}",
                hh.name,
                hh.members.len()
            )
        } else {
            let names: Vec<String> = hh
                .members
                .iter()
                .map(|m| v.w.resident(*m).name.clone())
                .collect();
            format!("{} set up home at {home}", names.join(" and "))
        };
        v.msg(m);
    }
    // Family news from the night round.
    let news: Vec<String> = v.w.life.born[born0..]
        .iter()
        .map(|(b, _)| {
            let r = v.w.resident(*b);
            format!("{} was born at {}", r.name, v.w.place(r.home).name)
        })
        .chain(v.w.life.archive[gone0..].iter().map(|a| match a.how {
            ec_sim::life::Departure::Died => {
                format!("{} died aged {} ({})", a.name, a.age, a.reason)
            }
            ec_sim::life::Departure::MovedAway => {
                format!("{} moved away: {}", a.name, a.reason)
            }
        }))
        .collect();
    for m in news {
        v.msg(m);
    }
    let couples = v.w.life.years.iter().map(|y| y.couples).sum::<u32>();
    if couples > couples0 {
        v.msg(format!(
            "{} new couple{} this week (inspect people for their story)",
            couples - couples0,
            if couples - couples0 == 1 { "" } else { "s" }
        ));
    }
    let block = v.w.settlement.last_block.clone();
    if block != block0 && v.w.settlement.enabled {
        if let Some(b) = block {
            v.msg(format!("Nobody moved in: {b}"));
        }
    }
}

fn spawn_new(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut v: ResMut<Village>,
    old: Query<Entity, Or<(With<SceneryVis>, With<ResidentVis>)>>,
) {
    if v.reload {
        for e in &old {
            commands.entity(e).despawn();
        }
        v.reload = false;
        v.spawned_buildings = 0;
        v.spawned_accesses = 0;
        v.spawned_residents = 0;
    }
    let mut mat = |c: Color| {
        mats.add(StandardMaterial {
            base_color: c,
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    let (_, buildings, accesses) = scenery(&v.w);
    for b in buildings.iter().skip(v.spawned_buildings) {
        let h = if b.platform {
            ec_placeholder_view::PLATFORM_HEIGHT_M
        } else {
            3.2 * b.storeys as f32 + 1.5
        };
        // Turned with its footprint (Section 50): a turn counter-clockwise
        // seen from above is the same turn about Bevy's up axis.
        let (wd, dp) = b.width_depth();
        let size = Vec3::new(wd, h, dp);
        let centre = to_bevy(b.centre()) + Vec3::Y * (h / 2.0);
        // Its walls' colour (Section 74), a shade off for houses in a
        // row on their plots (Section 51) so the party walls show.
        let colour = looks_view::walls_colour(&v.w, b);
        // A house fitted to a tapering plot (Section 51) stands on its own
        // four corners; any other is a turned box.
        let (mesh, at) = if zoning_view::is_rect(&b.corners) {
            (
                meshes.add(Cuboid::from_size(size)),
                Transform::from_translation(centre).with_rotation(Quat::from_rotation_y(b.yaw())),
            )
        } else {
            (
                meshes.add(zoning_view::prism(&b.corners, h)),
                Transform::IDENTITY,
            )
        };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat(colour)),
            at,
            SceneryVis,
            BuildingVis {
                id: b.id,
                base: colour,
            },
        ));
    }
    v.spawned_buildings = buildings.len();
    for a in accesses.iter().skip(v.spawned_accesses) {
        let c = match a.kind {
            AccessKind::Public => Color::srgb(0.2, 0.4, 0.95),
            AccessKind::Residential => Color::srgb(0.2, 0.8, 0.3),
            AccessKind::Service => Color::srgb(1.0, 0.55, 0.1),
        };
        // A low marker on the step (Section 74: the door itself is drawn
        // in its colour above it).
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.5, 0.25))),
            MeshMaterial3d(mat(c)),
            Transform::from_translation(to_bevy(a.pos) + Vec3::Y * 0.125),
            SceneryVis,
        ));
    }
    v.spawned_accesses = accesses.len();
    if v.w.residents.len() > v.spawned_residents {
        let person = meshes.add(Capsule3d::new(0.8, 1.4));
        let m = mat(Color::srgb(0.15, 0.2, 0.75));
        for i in v.spawned_residents..v.w.residents.len() {
            commands.spawn((
                Mesh3d(person.clone()),
                MeshMaterial3d(m.clone()),
                Transform::default(),
                Visibility::Hidden,
                ResidentVis(i),
            ));
        }
        v.spawned_residents = v.w.residents.len();
    }
}

/// The materials a figure at a collision scene is drawn in (Section 63).
struct SceneMats {
    person: Option<Handle<StandardMaterial>>,
    cover: Handle<StandardMaterial>,
    blanket: Handle<StandardMaterial>,
}

fn sync(
    v: Res<Village>,
    time: Res<Time>,
    mut anim: ResMut<crate::scene_view::SceneAnim>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: Local<Option<SceneMats>>,
    mut people: Query<(
        &ResidentVis,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    use crate::scene_view as sv;
    use ec_placeholder_view::scene::Pose;
    let f = frame(&v.w, v.acc as f32);
    // Section 63: collision scenes, read from the case record.
    // Worked out once a frame and kept for `draw`; only contacts since the
    // last frame are looked at.
    let scenes = ec_placeholder_view::scene::scenes(&v.w);
    let contacts = &v.w.contact.incidents;
    let from = anim.contacts_seen.min(contacts.len());
    let new_bumps: Vec<Actor> = contacts[from..]
        .iter()
        .filter(|i| i.harmless)
        .map(|i| i.actor)
        .collect();
    let now = time.elapsed_secs();
    let (tick, world_no, present) = (v.w.tick, v.world_no, v.present);
    anim.update(
        scenes,
        contacts.len(),
        &new_bumps,
        tick,
        world_no,
        now,
        present,
    );
    let scenes = &anim.scenes;
    let m = looks.get_or_insert_with(|| SceneMats {
        person: None,
        cover: materials.add(StandardMaterial {
            base_color: sv::COVER,
            perceptual_roughness: 0.95,
            ..default()
        }),
        blanket: materials.add(StandardMaterial {
            base_color: sv::BLANKET,
            perceptual_roughness: 0.95,
            ..default()
        }),
    });
    let at_scene: std::collections::BTreeMap<
        ResidentId,
        &ec_placeholder_view::scene::CasualtyVisual,
    > = scenes
        .iter()
        .flat_map(|s| s.casualties.iter())
        .filter_map(|x| match x.actor {
            Actor::Resident(r) => Some((r, x)),
            Actor::Dog(_) => None,
        })
        .collect();
    for (rv, mut t, mut vis, mut mat) in &mut people {
        let rid = ResidentId(rv.0 as u32);
        let actor = Actor::Resident(rid);
        if m.person.is_none() {
            m.person = Some(mat.0.clone());
        }
        // At a collision scene: life-size in their pose (no injury drawn).
        if let Some(x) = at_scene.get(&rid) {
            let (tr, under) = sv::figure(x, anim.fall(actor, now), v.present);
            *t = tr;
            let want = match (under, x.pose) {
                (true, Pose::Covered) => m.cover.clone(),
                (true, _) => m.blanket.clone(),
                _ => m.person.clone().unwrap_or_else(|| mat.0.clone()),
            };
            if mat.0 != want {
                mat.0 = want;
            }
            *vis = Visibility::Visible;
            continue;
        }
        if let Some(p) = m.person.as_ref().filter(|p| **p != mat.0) {
            mat.0 = p.clone();
        }
        let Some(r) = f.residents.get(rv.0) else {
            continue;
        };
        t.translation = to_bevy(r.pos) + Vec3::Y * 1.5;
        t.rotation = Quat::IDENTITY;
        t.scale = Vec3::ONE;
        // Helped up and on their way: getting up first.
        if let Some((t0, from, was)) = anim.getups.get(&actor) {
            let p = ((now - t0) / sv::GETUP_S).clamp(0.0, 1.0);
            *t = sv::getting_up(*was, to_bevy(r.pos), *from, p);
        }
        // A harmless bump: a stumble.
        if let Some(t0) = anim.stumbles.get(&actor) {
            t.rotation = sv::stumble(((now - t0) / sv::STUMBLE_S).clamp(0.0, 1.0));
        }
        // At work in a field: drawn where the work has got to.
        if !r.look.shown() {
            if let Some(p) =
                field_view::worker_pos(&v.w, rid).or_else(|| sheep_view::shepherd_pos(&v.w, rid))
            {
                t.translation = mm3(p, 1.5);
                *vis = Visibility::Visible;
                continue;
            }
        }
        // Indoors, in a car, in the towns, died or moved away: not drawn.
        *vis = if r.look.shown() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn mm3(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// Like mm3, but keeps the height (bridges).
fn mmz(p: PosMm, lift: f32) -> Vec3 {
    mm3(p, p.z as f32 / 1000.0 + lift)
}

/// A point `along` m out from a junction along an arm and `left` m to the
/// left of traffic coming in (we drive on the left).
/// Where a closed road's crosses go: every 10 m, at least one.
pub fn closed_marks(a: Vec3, b: Vec3) -> Vec<Vec3> {
    let n = ((b - a).length() / 10.0).floor().max(1.0) as usize;
    (0..n)
        .map(|i| a.lerp(b, (i as f32 + 0.5) / n as f32))
        .collect()
}

/// Section 71 (SYS-17): what each signal, sign and crossing shows besides
/// its colour, so none is told by colour alone. Drawn flat in white, to be
/// read from above; at street level the lamp's place on the head (red at
/// the top, green at the foot) tells it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// Red: a cross.
    Cross,
    /// Red and amber: a cross over a bar.
    CrossBar,
    /// Amber: a bar across the way.
    Bar,
    /// Green: an arrow into the junction.
    Arrow,
    /// Give way: a triangle (the sign's own shape).
    Triangle,
    /// Stop: an octagon (the sign's own shape).
    Octagon,
    /// People may cross: an arrow across the road.
    Walk,
    /// People wait: a cross at the pole.
    Wait,
}

pub fn aspect_glyph(a: Aspect) -> Glyph {
    match a {
        Aspect::Red => Glyph::Cross,
        Aspect::RedAmber => Glyph::CrossBar,
        Aspect::Amber => Glyph::Bar,
        Aspect::Green => Glyph::Arrow,
    }
}

pub fn sign_glyph(s: Sign) -> Option<Glyph> {
    match s {
        Sign::None => None,
        Sign::GiveWay => Some(Glyph::Triangle),
        Sign::Stop => Some(Glyph::Octagon),
    }
}

pub fn crossing_glyph(may_cross: bool) -> Glyph {
    if may_cross {
        Glyph::Walk
    } else {
        Glyph::Wait
    }
}

/// Draws a glyph flat at `at`: `inward` points along the arm into the
/// junction, `across` across it; `r` is its half size (m).
fn draw_glyph(gizmos: &mut Gizmos, g: Glyph, at: Vec3, inward: Vec3, across: Vec3, r: f32) {
    let c = Color::WHITE;
    let cross = |gizmos: &mut Gizmos, at: Vec3| {
        gizmos.line(at - (inward + across) * r, at + (inward + across) * r, c);
        gizmos.line(at - (inward - across) * r, at + (inward - across) * r, c);
    };
    match g {
        Glyph::Cross | Glyph::Wait => cross(gizmos, at),
        Glyph::CrossBar => {
            cross(gizmos, at);
            let b = at - inward * r * 1.6;
            gizmos.line(b - across * r, b + across * r, c);
        }
        Glyph::Bar => gizmos.line(at - across * r * 1.2, at + across * r * 1.2, c),
        Glyph::Arrow => {
            gizmos.arrow(at - inward * r * 1.2, at + inward * r * 1.2, c);
        }
        Glyph::Walk => {
            gizmos.arrow(at - across * r * 1.4, at + across * r * 1.4, c);
        }
        Glyph::Triangle => {
            // Point towards the driver, as the give way sign stands.
            let tip = at - inward * r;
            let a = at + inward * r * 0.7 - across * r;
            let b = at + inward * r * 0.7 + across * r;
            gizmos.line(tip, a, c);
            gizmos.line(a, b, c);
            gizmos.line(b, tip, c);
        }
        Glyph::Octagon => {
            gizmos
                .circle(
                    Isometry3d::new(at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    r,
                    c,
                )
                .resolution(8);
        }
    }
}

fn arm_point(node: PosMm, dir: (i64, i64), along: f32, left: f32) -> Vec3 {
    let (dx, dy) = (dir.0 as f32 / 1000.0, dir.1 as f32 / 1000.0);
    // Inbound traffic heads along -dir; its left is (dir.y, -dir.x).
    let (lx, ly) = (dy, -dx);
    let o = mm3(node, 0.0);
    Vec3::new(
        o.x + dx * along + lx * left,
        0.0,
        o.z - (dy * along + ly * left),
    )
}

/// A junction's ring on the map: its radius and colour. A planning mark,
/// so at street level and from a seat (Section 61) only the junction being
/// inspected keeps its ring (Section 62: the rings stood across the review
/// pictures like hoops).
fn junction_ring(selected: bool, manual: bool, aerial: bool) -> Option<(f32, Color)> {
    if !aerial && !selected {
        return None;
    }
    let ring = if selected {
        Color::srgb(1.0, 0.9, 0.2)
    } else if manual {
        Color::srgb(0.6, 0.8, 1.0)
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.35)
    };
    Some((if selected { 8.0 } else { 5.0 }, ring))
}

fn draw_junctions(v: &Village, aerial: bool, gizmos: &mut Gizmos) {
    let js = &v.w.junctions;
    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    // People waiting at the kerb to cross: an amber ring at their feet.
    for x in v.w.walkers.walkers.iter().filter(|x| x.held) {
        let p = v.w.resident_pos(x.who);
        gizmos.circle(
            Isometry3d::new(mm3(p, 0.3), flat),
            1.4,
            Color::srgb(1.0, 0.65, 0.1),
        );
    }
    for jn in js.junctions.iter().filter(|j| !j.removed) {
        let node = v.w.graph.node(jn.node).pos;
        let selected = v.inspect == Inspect::Junction(jn.id.0);
        if let Some((r, ring)) = junction_ring(selected, jn.manual, aerial) {
            gizmos.circle(Isometry3d::new(mm3(node, 0.25), flat), r, ring);
        }
        let lights = v.w.traffic.lights(jn.id);
        for (i, a) in jn.approaches.iter().enumerate() {
            let ap = js.approach(*a);
            let post = arm_point(node, ap.dir, 9.0, 4.5) + Vec3::Y * 1.6;
            let o = arm_point(node, ap.dir, 0.0, 0.0);
            let inward = (o - arm_point(node, ap.dir, 1.0, 0.0)).normalize_or_zero();
            let across = (arm_point(node, ap.dir, 0.0, 1.0) - o).normalize_or_zero();
            // Traffic lights: a three-lamp head on a post; the lit lamp shows.
            if let Some(l) = lights {
                let asp = l.aspect(*a);
                let base = arm_point(node, ap.dir, 8.0, 4.5);
                gizmos.line(base, base + Vec3::Y * 2.0, Color::srgb(0.2, 0.2, 0.2));
                let lamps = [
                    (
                        3.2,
                        Color::srgb(0.95, 0.1, 0.1),
                        matches!(asp, Aspect::Red | Aspect::RedAmber),
                    ),
                    (
                        2.6,
                        Color::srgb(1.0, 0.65, 0.0),
                        matches!(asp, Aspect::Amber | Aspect::RedAmber),
                    ),
                    (2.0, Color::srgb(0.1, 0.9, 0.3), asp == Aspect::Green),
                ];
                for (h, c, on) in lamps {
                    let c = if on { c } else { c.with_alpha(0.15) };
                    gizmos.sphere(Isometry3d::from_translation(base + Vec3::Y * h), 0.3, c);
                }
                // Its shape too (Section 71), above the head.
                draw_glyph(
                    gizmos,
                    aspect_glyph(asp),
                    base + Vec3::Y * 3.9,
                    inward,
                    across,
                    0.7,
                );
                // The stop line.
                let l2 = (
                    arm_point(node, ap.dir, 6.0, 0.3),
                    arm_point(node, ap.dir, 6.0, 3.5),
                );
                gizmos.line(l2.0 + Vec3::Y * 0.2, l2.1 + Vec3::Y * 0.2, Color::WHITE);
            }
            // Banned turns: a red line along the way the turn would go.
            for mv in js
                .live_movements(jn.id)
                .filter(|m| m.from == *a && !m.allowed)
            {
                let to = js.approach(mv.to);
                let p = arm_point(node, ap.dir, 8.0, 1.8) + Vec3::Y * 0.3;
                let q = arm_point(node, to.dir, 8.0, -1.8) + Vec3::Y * 0.3;
                gizmos.line(p, q, Color::srgb(0.95, 0.1, 0.1));
                let mid = (p + q) / 2.0;
                gizmos.line(
                    mid + Vec3::new(-1.0, 0.0, -1.0),
                    mid + Vec3::new(1.0, 0.0, 1.0),
                    Color::srgb(0.95, 0.1, 0.1),
                );
                gizmos.line(
                    mid + Vec3::new(-1.0, 0.0, 1.0),
                    mid + Vec3::new(1.0, 0.0, -1.0),
                    Color::srgb(0.95, 0.1, 0.1),
                );
            }
            if lights.is_some() {
                // Lights take over from the signs.
            } else {
                // The sign's own shape too (Section 71).
                if let Some(g) = sign_glyph(ap.sign) {
                    draw_glyph(gizmos, g, post + Vec3::Y * 1.2, inward, across, 0.9);
                }
                match ap.sign {
                    Sign::None => {}
                    Sign::GiveWay => {
                        gizmos.sphere(Isometry3d::from_translation(post), 0.7, Color::WHITE);
                        let l = (
                            arm_point(node, ap.dir, 7.0, 0.3),
                            arm_point(node, ap.dir, 7.0, 3.5),
                        );
                        gizmos.line(l.0 + Vec3::Y * 0.2, l.1 + Vec3::Y * 0.2, Color::WHITE);
                    }
                    Sign::Stop => {
                        gizmos.sphere(
                            Isometry3d::from_translation(post),
                            0.8,
                            Color::srgb(0.9, 0.1, 0.1),
                        );
                        let l = (
                            arm_point(node, ap.dir, 7.0, 0.3),
                            arm_point(node, ap.dir, 7.0, 3.5),
                        );
                        gizmos.line(l.0 + Vec3::Y * 0.2, l.1 + Vec3::Y * 0.2, Color::WHITE);
                        gizmos.line(l.0 + Vec3::Y * 0.25, l.1 + Vec3::Y * 0.25, Color::WHITE);
                    }
                }
            }
            if let Some(x) = js.crossings.iter().find(|x| !x.removed && x.approach == *a) {
                match x.kind {
                    CrossingKind::Unmarked => {}
                    CrossingKind::Zebra => {
                        for k in 0..6 {
                            let off = -3.0 + k as f32 * 1.2;
                            let p = arm_point(node, ap.dir, 4.5, off);
                            let q = arm_point(node, ap.dir, 6.0, off);
                            gizmos.line(p + Vec3::Y * 0.2, q + Vec3::Y * 0.2, Color::WHITE);
                        }
                    }
                    CrossingKind::Signal => {
                        for along in [4.5, 6.0] {
                            let p = arm_point(node, ap.dir, along, -3.5);
                            let q = arm_point(node, ap.dir, along, 3.5);
                            gizmos.line(p + Vec3::Y * 0.2, q + Vec3::Y * 0.2, Color::WHITE);
                        }
                        // The man on the pole: green while people may cross.
                        let pole = arm_point(node, ap.dir, 5.2, 4.5) + Vec3::Y * 2.2;
                        let walk = v.w.green_man(jn.id);
                        let man = if walk {
                            Color::srgb(0.1, 0.95, 0.3)
                        } else {
                            Color::srgb(0.95, 0.15, 0.1)
                        };
                        gizmos.sphere(Isometry3d::from_translation(pole), 0.6, man);
                        draw_glyph(
                            gizmos,
                            crossing_glyph(walk),
                            pole + Vec3::Y * 0.9,
                            inward,
                            across,
                            0.7,
                        );
                    }
                }
            }
            if selected && i == v.arm.min(jn.approaches.len() - 1) {
                let o = mm3(node, 0.5);
                let tip = arm_point(node, ap.dir, 14.0, 0.0) + Vec3::Y * 0.5;
                gizmos.arrow(o, tip, Color::srgb(0.2, 1.0, 1.0));
                // The selected turn out of this arm.
                let turns = turns_from(&v.w, jn.id, *a);
                if let Some(mv) = turns.get(v.turn.min(turns.len().saturating_sub(1))) {
                    let to = js.approach(mv.to);
                    let p = arm_point(node, ap.dir, 10.0, 1.8) + Vec3::Y * 0.6;
                    let q = arm_point(node, to.dir, 12.0, -1.8) + Vec3::Y * 0.6;
                    let c = if mv.allowed {
                        Color::srgb(0.2, 1.0, 1.0)
                    } else {
                        Color::srgb(1.0, 0.3, 0.3)
                    };
                    gizmos.arrow(p, q, c);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    v: Res<Village>,
    view: Res<Viewer>,
    time: Res<Time>,
    anim: Res<crate::scene_view::SceneAnim>,
    wild: Res<crate::wildlife_view::WildNow>,
    settings: Res<crate::settings::Settings>,
    mut caps: ResMut<crate::captions::Captions>,
    keys: Res<ButtonInput<KeyCode>>,
    mut paint_cache: Local<
        Option<(
            crate::paint_view::PreviewKey,
            Result<ec_sim::ground_paint::PaintPlan, String>,
        )>,
    >,
    mut gizmos: Gizmos,
) {
    let aerial = view.mode == ViewMode::Aerial;
    // Kept land, and the plan's drafts while planning (Section 67).
    crate::plan_view::draw(
        &v.w,
        v.planning.as_ref(),
        settings.prefs.high_contrast,
        &mut gizmos,
    );
    let (edges, _, _) = scenery(&v.w);
    for e in edges {
        let c = match e.look {
            EdgeLook::Street => Color::srgb(0.25, 0.25, 0.27),
            EdgeLook::Footpath => Color::srgb(0.6, 0.55, 0.45),
            EdgeLook::ServiceLane => Color::srgb(0.55, 0.35, 0.15),
            EdgeLook::Yard => Color::srgb(0.5, 0.45, 0.35),
            EdgeLook::Temporary => Color::srgb(1.0, 0.85, 0.1),
            EdgeLook::Stair => Color::srgb(0.85, 0.85, 0.9),
            EdgeLook::Closed => Color::srgb(0.95, 0.1, 0.1),
            EdgeLook::Removed => continue,
        };
        let c = if e.look == EdgeLook::Closed {
            c
        } else {
            winter_view::tint(&v.w, e.id, c)
        };
        let (a, b) = (to_bevy(e.a) + Vec3::Y * 0.15, to_bevy(e.b) + Vec3::Y * 0.15);
        gizmos.line(a, b, c);
        // A closed road is crossed out every 10 m, not only red (Section 71).
        if e.look == EdgeLook::Closed {
            for p in closed_marks(a, b) {
                let along = (b - a).normalize_or_zero();
                let side = along.cross(Vec3::Y);
                gizmos.line(p - (along + side) * 1.2, p + (along + side) * 1.2, c);
                gizmos.line(p - (along - side) * 1.2, p + (along - side) * 1.2, c);
            }
        }
        // Kerb lines: a street's carriageway is two lanes wide (people
        // walk on the pavement beyond them); a service lane is narrow.
        let on_street =
            v.w.graph
                .edges
                .get(e.id.index())
                .is_some_and(|x| x.road.is_some());
        let half = match e.look {
            EdgeLook::Street if on_street => None,
            EdgeLook::Street => Some(ec_sim::bodies::KERB_EDGE_MM as f32 / 1000.0),
            EdgeLook::ServiceLane => Some(0.6),
            _ => None,
        };
        if let Some(half) = half {
            let side = (b - a).cross(Vec3::Y).normalize_or_zero() * half;
            gizmos.line(a + side, b + side, c);
            gizmos.line(a - side, b - side, c);
        }
    }
    // The way in from the region.
    if let Some(g) = v.w.gateway_place() {
        let p = mm3(v.w.graph.node(v.w.place(g).node).pos, 0.5);
        gizmos.sphere(
            Isometry3d::from_translation(p),
            4.0,
            Color::srgb(0.9, 0.9, 1.0),
        );
    }
    draw_junctions(&v, aerial, &mut gizmos);
    draw_animals(&v, &wild, &mut gizmos);
    crate::site_view::draw(&v.w, &mut gizmos);
    castle_view::draw_unsafe(&mut gizmos, &v.w);
    castle_view::draw_draft(
        &mut gizmos,
        &v.castle_draft,
        v.castle_first.filter(|_| matches!(v.tool, Tool::Castle(_))),
    );
    water_view::draw(&v.w, &mut gizmos);
    winter_view::draw(&v.w, &mut gizmos);
    crate::road_view::draw(&v.w, &mut gizmos);
    if let (Tool::Paint(k), Some(c)) = (v.tool, v.cursor) {
        let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let a = v.paint_start.unwrap_or(c);
        let boxed = shift && v.paint_start.is_some();
        let plan =
            crate::paint_view::preview(&mut paint_cache, &v.w, k, a, c, v.paint_width, boxed);
        crate::paint_view::draw_tool(plan, a, c, v.paint_width, boxed, &mut gizmos);
    }
    if let (Tool::Prop(k), Some(a), Some(c)) = (v.tool, v.prop_line, v.cursor) {
        let spacing = v
            .prop_spacing
            .unwrap_or_else(|| ec_sim::prop_lines::default_spacing(k as u32));
        crate::prop_view::draw_line(&v.w, k, a, c, v.prop_bend, spacing, &mut gizmos);
    }
    crate::prop_view::draw(
        &v.w,
        match v.tool {
            Tool::Prop(k) if v.prop_line.is_none() => v.cursor.map(|c| (k, c, v.prop_deg)),
            _ => None,
        },
        match v.inspect {
            Inspect::Prop(p) => Some(p),
            _ => None,
        },
        &mut gizmos,
    );
    region_view::draw(&v.w, &mut gizmos);
    field_view::draw(&v.w, &mut gizmos);
    let looked_at = match v.inspect {
        Inspect::Plot(z, _) => Some(z as usize),
        _ => None,
    };
    let zoning = matches!(v.tool, Tool::Zone(_));
    zoning_view::draw(
        &v.w,
        &mut gizmos,
        looked_at,
        v.zone_layout.as_ref().filter(|_| zoning),
        v.road_start.filter(|_| zoning),
    );
    // Carts, and crates on their way (placeholder boxes).
    let f = frame(&v.w, v.acc as f32);
    // Section 71: what would be heard near the eye, for the captions.
    match wild.eye.filter(|_| settings.prefs.captions) {
        Some(eye) => caps.hear(
            crate::captions::heard(
                &v.w,
                eye.at,
                &f.services,
                &f.trains,
                v.present == crate::scene_view::Presentation::Gentle,
            ),
            time.elapsed_secs(),
        ),
        None => caps.clear(),
    }
    for (id, p) in &f.carts {
        // A yard demolished takes its handcart with it (Section 95).
        if yard_gone(&v.w, *id) {
            continue;
        }
        let c = to_bevy(*p) + Vec3::new(1.5, 0.7, 0.0);
        gizmos.cube(
            Transform::from_translation(c).with_scale(Vec3::new(2.4, 1.0, 1.4)),
            Color::srgb(0.45, 0.28, 0.12),
        );
    }
    // Cars (placeholder boxes): parked by the door, or on the road.
    // Each car is its real 4.2 m by 1.8 m body, turned the way it faces.
    // Amber while the driver brakes or waits for someone in the road.
    for car in &f.cars {
        let c = to_bevy(car.pos) + Vec3::new(0.0, 0.8, 0.0);
        let colour = if car.braking {
            Color::srgb(1.0, 0.65, 0.1)
        } else if car.moving {
            Color::srgb(0.85, 0.15, 0.15)
        } else {
            Color::srgb(0.55, 0.2, 0.2)
        };
        let turn = Quat::from_rotation_y(car.heading.1.atan2(car.heading.0));
        gizmos.cube(
            Transform::from_translation(c)
                .with_rotation(turn)
                .with_scale(Vec3::new(4.2, 1.4, 1.8)),
            colour,
        );
    }
    // Section 63: collision scenes (people and dogs hurt, crews, the
    // stretcher, the tape), from the case record.
    let scenes = &anim.scenes;
    crate::scene_view::draw(&mut gizmos, scenes, v.present);
    // Dogs: a small brown marker at heel, a lighter one when loose (a dog
    // hurt is drawn by its scene).
    for dog in f
        .dogs
        .iter()
        .filter(|d| crate::scene_view::dog_marker(d.down, Actor::Dog(d.id), scenes))
    {
        let colour = if dog.loose {
            Color::srgb(0.85, 0.65, 0.35)
        } else {
            Color::srgb(0.45, 0.3, 0.15)
        };
        gizmos.sphere(
            Isometry3d::from_translation(to_bevy(dog.pos) + Vec3::Y * 0.35),
            0.3,
            colour,
        );
    }
    // Where someone and a vehicle touched: a ring on the road, yellow
    // for a harmless bump at walking pace, red for an impact. A mark for
    // the map: from above only (Section 63; at eye height it stood across
    // the scene like a hoop).
    for inc in f.incidents.iter().filter(|_| aerial) {
        let colour = if inc.harmless {
            Color::srgb(1.0, 0.9, 0.2)
        } else {
            Color::srgb(1.0, 0.1, 0.1)
        };
        let at = to_bevy(inc.pos) + Vec3::Y * 0.2;
        gizmos.circle(
            Isometry3d::new(at, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            2.0,
            colour,
        );
        gizmos.line(at, at + Vec3::Y * 4.0, colour);
    }
    // The railway: two rails on a brown bed (on a bridge, at its height),
    // and its trains (placeholder boxes, a car each, 20 m long).
    for w2 in f.rail.windows(2) {
        let (a, b) = (to_bevy(w2[0]), to_bevy(w2[1]));
        let side = (b - a).cross(Vec3::Y).normalize_or_zero();
        let lift = Vec3::Y * 0.15;
        gizmos.line(a + lift, b + lift, Color::srgb(0.42, 0.33, 0.25));
        for off in [-0.75, 0.75] {
            gizmos.line(
                a + side * off + lift * 2.0,
                b + side * off + lift * 2.0,
                Color::srgb(0.55, 0.55, 0.6),
            );
        }
        if w2[0].z > 0.05 || w2[1].z > 0.05 {
            gizmos.line(a, Vec3::new(a.x, 0.0, a.z), Color::srgb(0.5, 0.5, 0.5));
        }
    }
    for train in &f.trains {
        for (k, (pos, heading)) in train.cars.iter().enumerate() {
            let c = to_bevy(*pos) + Vec3::new(0.0, 2.0, 0.0);
            let turn = Quat::from_rotation_y(heading.1.atan2(heading.0));
            let colour = if k == 0 {
                Color::srgb(0.18, 0.3, 0.55)
            } else {
                Color::srgb(0.22, 0.36, 0.62)
            };
            gizmos.cube(
                Transform::from_translation(c)
                    .with_rotation(turn)
                    .with_scale(Vec3::new(19.5, 3.6, 2.8)),
                colour,
            );
        }
    }
    // The county bus (placeholder box, a long green single-decker).
    for bus in &f.buses {
        let c = to_bevy(bus.pos) + Vec3::new(0.0, 1.6, 0.0);
        // Map (x east, y north) is Bevy (x, -z): turning about Y by
        // atan2(north, east) points the box's length along the heading.
        let turn = Quat::from_rotation_y(bus.heading.1.atan2(bus.heading.0));
        gizmos.cube(
            Transform::from_translation(c)
                .with_rotation(turn)
                .with_scale(Vec3::new(10.0, 3.0, 2.5)),
            Color::srgb(0.1, 0.5, 0.25),
        );
    }
    // The county's emergency vehicles (placeholder boxes at their real
    // size): ambulances pale yellow, the police car white with a blue band,
    // the animal rescue van green. A blue light flashes on top on blue
    // lights (and, for ambulances and police, while pulled up at a scene);
    // from above, a ring marks one pulled up at a scene.
    for sv in &f.services {
        let c = to_bevy(sv.pos) + Vec3::new(0.0, 1.2, 0.0);
        let turn = Quat::from_rotation_y(sv.heading.1.atan2(sv.heading.0));
        let colour = match sv.service {
            Service::Ambulance | Service::Medical => Color::srgb(0.95, 0.9, 0.35),
            Service::Police => Color::srgb(0.95, 0.95, 0.95),
            Service::AnimalRescue => Color::srgb(0.3, 0.6, 0.35),
            Service::Recovery => Color::srgb(0.95, 0.55, 0.1),
            Service::Fire => Color::srgb(0.8, 0.08, 0.06),
        };
        gizmos.cube(
            Transform::from_translation(c)
                .with_rotation(turn)
                .with_scale(Vec3::new(sv.size.0, 2.2, sv.size.1)),
            colour,
        );
        if sv.towing {
            // The seized car on the back of the recovery truck.
            gizmos.cube(
                Transform::from_translation(c + Vec3::new(0.0, 1.9, 0.0))
                    .with_rotation(turn)
                    .with_scale(Vec3::new(4.2, 1.4, 1.8)),
                Color::srgb(0.6, 0.6, 0.65),
            );
        }
        if sv.service == Service::Police {
            gizmos.cube(
                Transform::from_translation(c)
                    .with_rotation(turn)
                    .with_scale(Vec3::new(sv.size.0 + 0.05, 0.4, sv.size.1 + 0.05)),
                Color::srgb(0.1, 0.25, 0.9),
            );
        }
        // Blue lights flash (in real time, twice a second) on the way and
        // while pulled up at the scene; not on the way home.
        // Steady lights (Section 71): no flashing.
        if crate::scene_view::lights_on(sv.service, sv.blue, sv.at_scene)
            && (settings.prefs.steady_lights
                || ((time.elapsed_secs() * 4.0) as u32).is_multiple_of(2))
        {
            gizmos.sphere(
                Isometry3d::from_translation(c + Vec3::Y * 1.5),
                0.4,
                Color::srgb(0.1, 0.3, 1.0),
            );
        }
        if crate::scene_view::pulled_up_ring(aerial, sv.at_scene) {
            gizmos.circle(
                Isometry3d::new(
                    to_bevy(sv.pos) + Vec3::Y * 0.2,
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                sv.size.0 * 0.7,
                Color::srgb(0.2, 0.4, 1.0),
            );
        }
        // An ambulance at work: its back doors open.
        if scenes.iter().any(|s| s.doors_open.contains(&sv.id)) {
            let fwd = Vec3::new(sv.heading.0, 0.0, -sv.heading.1);
            let side = fwd.cross(Vec3::Y);
            let back = to_bevy(sv.pos) - fwd * (sv.size.0 / 2.0);
            for k in [-1.0, 1.0] {
                let hinge = back + side * (k * sv.size.1 / 2.0);
                let open = hinge + side * (k * 0.1) - fwd * 0.9;
                for y in [0.3, 2.1] {
                    gizmos.line(hinge + Vec3::Y * y, open + Vec3::Y * y, colour);
                }
                gizmos.line(open + Vec3::Y * 0.3, open + Vec3::Y * 2.1, colour);
            }
        }
    }
    for pl in f.payloads.iter().filter(|pl| !pl.committed) {
        let off = match pl.owner {
            Support::Cart(_) => Vec3::new(1.5, 1.6, 0.0),
            Support::Hands(_) => Vec3::new(0.6, 1.0, 0.0),
            _ => Vec3::new(0.0, 0.5, 0.0),
        };
        gizmos.cube(
            Transform::from_translation(to_bevy(pl.pos) + off).with_scale(Vec3::splat(0.9)),
            Color::srgb(1.0, 0.6, 0.1),
        );
    }
    let ok = matches!(v.preview, Some(Ok(_)));
    let warn = matches!(&v.preview, Some(Ok(m)) if m.contains("WARNING"));
    let colour = if warn {
        Color::srgb(1.0, 0.6, 0.1)
    } else if ok {
        Color::srgb(0.2, 1.0, 0.2)
    } else {
        Color::srgb(1.0, 0.25, 0.2)
    };
    let Some(c) = v.cursor else { return };
    match v.tool {
        Tool::Defence(kind) => {
            let k = &v.defence_points;
            let h = v.crest_mm as f32 / 1000.0;
            gizmos.sphere(
                Isometry3d::from_translation(mm3(c, 0.4)),
                0.8,
                Color::srgb(1.0, 1.0, 0.3),
            );
            let mut pts = k.clone();
            if closes_ring(k, c) {
                pts.push(k[0]);
            } else if !k.is_empty() {
                pts.push(c);
            }
            water_view::defence_lines(&mut gizmos, &pts, kind, h, colour);
        }
        Tool::Castle(_) => {
            gizmos.sphere(
                Isometry3d::from_translation(mm3(c, 0.4)),
                0.8,
                Color::srgb(1.0, 1.0, 0.3),
            );
            if let Some(a) = v.castle_first {
                gizmos.line(mm3(a, 0.4), mm3(c, 0.4), castle_view::DRAFT);
            }
        }
        Tool::Field | Tool::Reserve(_) => {
            let k = &v.field_corners;
            gizmos.sphere(
                Isometry3d::from_translation(mm3(c, 0.4)),
                1.0,
                Color::srgb(1.0, 1.0, 0.3),
            );
            for w in k.windows(2) {
                gizmos.line(mm3(w[0], 0.4), mm3(w[1], 0.4), colour);
            }
            for p in k {
                gizmos.line(mm3(*p, 0.0), mm3(*p, 1.5), colour);
            }
            if let (Some(first), Some(last)) = (k.first(), k.last()) {
                if closes_field(k, c) {
                    gizmos.line(mm3(*last, 0.4), mm3(*first, 0.4), colour);
                } else {
                    gizmos.line(mm3(*last, 0.4), mm3(c, 0.4), colour);
                    if k.len() >= 2 {
                        gizmos.line(mm3(c, 0.4), mm3(*first, 0.4), colour.with_alpha(0.4));
                    }
                }
            }
        }
        Tool::Road(_) => {
            let snapped = v.w.road_snap(c);
            gizmos.sphere(
                Isometry3d::from_translation(mm3(snapped, 0.4)),
                1.2,
                Color::srgb(1.0, 1.0, 0.3),
            );
            if let Some(s) = v.road_start {
                if v.curve && v.road_bend.is_none() {
                    // Waiting for the bend: a guide line only.
                    gizmos.line(mm3(s, 0.4), mm3(c, 0.4), Color::srgb(1.0, 1.0, 0.3));
                } else {
                    let pts = road_points(s, snapped, v.road_bend, v.raised);
                    for w in pts.windows(2) {
                        gizmos.line(mmz(w[0], 0.4), mmz(w[1], 0.4), colour);
                    }
                    if v.raised {
                        for p in &pts {
                            if p.z > 0 {
                                gizmos.line(mm3(*p, 0.0), mmz(*p, 0.4), colour);
                            }
                        }
                    }
                }
                if let Some(b) = v.road_bend {
                    gizmos.sphere(
                        Isometry3d::from_translation(mm3(b, 0.4)),
                        1.0,
                        Color::srgb(1.0, 0.6, 0.1),
                    );
                    gizmos.line(mm3(s, 0.3), mm3(b, 0.3), Color::srgba(1.0, 0.6, 0.1, 0.4));
                    gizmos.line(
                        mm3(b, 0.3),
                        mm3(snapped, 0.3),
                        Color::srgba(1.0, 0.6, 0.1, 0.4),
                    );
                }
            }
        }
        Tool::Rail => {
            if let Some(s) = v.w.line_end() {
                gizmos.sphere(
                    Isometry3d::from_translation(mm3(s, 0.6)),
                    1.6,
                    Color::srgb(1.0, 1.0, 0.3),
                );
                if v.curve && v.road_bend.is_none() {
                    gizmos.line(mm3(s, 0.4), mm3(c, 0.4), Color::srgb(1.0, 1.0, 0.3));
                } else {
                    let pts = road_points(s, c, v.road_bend, v.raised);
                    for w in pts.windows(2) {
                        gizmos.line(mmz(w[0], 0.4), mmz(w[1], 0.4), colour);
                    }
                }
                if let Some(b) = v.road_bend {
                    gizmos.sphere(
                        Isometry3d::from_translation(mm3(b, 0.4)),
                        1.0,
                        Color::srgb(1.0, 0.6, 0.1),
                    );
                }
            }
        }
        Tool::Bulldoze => {
            gizmos.sphere(
                Isometry3d::from_translation(mm3(c, 0.4)),
                1.0,
                Color::srgb(1.0, 0.4, 0.1),
            );
            // The area being cleared (Section 76).
            if let (Some(_), Some(s)) = (v.clear, v.road_start) {
                let k = [
                    PosMm::new(s.x, s.y, 0),
                    PosMm::new(c.x, s.y, 0),
                    PosMm::new(c.x, c.y, 0),
                    PosMm::new(s.x, c.y, 0),
                ];
                for i in 0..4 {
                    gizmos.line(
                        mmz(k[i], 0.6),
                        mmz(k[(i + 1) % 4], 0.6),
                        Color::srgb(1.0, 0.3, 0.1),
                    );
                }
            }
            if let Some(r) = v.hover_road {
                for e in
                    v.w.graph
                        .edges
                        .iter()
                        .filter(|e| !e.removed && e.road == Some(r))
                {
                    let (a, b) = (
                        mmz(v.w.graph.node(e.a).pos, 0.5),
                        mmz(v.w.graph.node(e.b).pos, 0.5),
                    );
                    let side = (b - a).cross(Vec3::Y).normalize_or_zero() * 1.5;
                    gizmos.line(a + side, b + side, colour);
                    gizmos.line(a - side, b - side, colour);
                }
            }
        }
        Tool::Building(i) => {
            let pose = v.ghost.unwrap_or(ec_sim::construction::Pose {
                front: c,
                face: placing::face_of(v.heading),
            });
            let corners = pose.corners(&v.defs[i]).map(|p| mm3(p, 0.3));
            for k in 0..4 {
                gizmos.line(corners[k], corners[(k + 1) % 4], colour);
                gizmos.line(corners[k], corners[k] + Vec3::Y * 4.0, colour);
            }
            // Front marker: where the doors face.
            gizmos.sphere(
                Isometry3d::from_translation(mm3(pose.front, 0.5)),
                0.8,
                colour,
            );
            // Held where nudges put it: a ring round the front.
            if v.pin.is_some() {
                gizmos.circle(
                    Isometry3d::new(
                        mm3(pose.front, 0.4),
                        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                    ),
                    1.6,
                    colour,
                );
            }
            for a in &placing_def(&v, i).accesses {
                let p = pose.access(a);
                let ac = match a.kind {
                    AccessKind::Service => Color::srgb(1.0, 0.55, 0.1),
                    _ => Color::srgb(0.2, 0.8, 0.3),
                };
                gizmos.sphere(Isometry3d::from_translation(mm3(p, 0.6)), 0.6, ac);
            }
        }
        Tool::Zone(_) => {
            gizmos.sphere(Isometry3d::from_translation(mm3(c, 0.4)), 0.6, colour);
            if let Some(a) = v.road_start {
                gizmos.line(mm3(a, 0.4), mm3(c, 0.4), colour.with_alpha(0.5));
            }
        }
        Tool::None | Tool::Prop(_) | Tool::Paint(_) => {}
    }
}

/// What the name box is naming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Naming {
    Animal,
    Street,
    Metro,
    Favourites,
}

/// The name box: letters typed while naming an animal. Enter keeps the
/// name, Esc lets it go, Backspace takes a letter back. The village waits
/// while the box is open, so the animal cannot slip away mid-name. The
/// same box names a zoned street (F2 on a plot) and villages grown
/// together (Ctrl+F2 on the village panel).
fn name_entry(
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut v: ResMut<Village>,
) {
    use bevy::input::keyboard::Key;
    use bevy::input::ButtonState;
    v.keys_eaten = false;
    metro_box_kept(&mut v);
    let (what, id, mut text) = match (
        v.naming.clone(),
        v.street_naming.clone(),
        v.metro_naming.clone(),
        v.fav_naming.clone(),
    ) {
        (Some((id, t)), _, _, _) => (Naming::Animal, id, t),
        (None, Some((z, t)), _, _) => (Naming::Street, z, t),
        (None, None, Some((c, t)), _) => (Naming::Metro, c, t),
        (None, None, None, Some(t)) => (Naming::Favourites, 0, t),
        (None, None, None, None) => {
            typed.clear();
            return;
        }
    };
    v.keys_eaten = true;
    let mut done = None;
    for k in typed.read() {
        if k.state != ButtonState::Pressed {
            continue;
        }
        match &k.logical_key {
            Key::Enter => {
                done = Some(true);
                break;
            }
            Key::Escape => {
                done = Some(false);
                break;
            }
            Key::Backspace => {
                text.pop();
            }
            _ => {
                if let Some(t) = &k.text {
                    name_typed(&mut text, t);
                }
            }
        }
    }
    match done {
        Some(true) => {
            v.naming = None;
            v.street_naming = None;
            v.metro_naming = None;
            v.fav_naming = None;
            let m = match what {
                Naming::Street => name_street(&mut v, id, &text),
                Naming::Animal => name_animal(&mut v.w, id, &text),
                Naming::Metro => name_metro(&mut v, id, &text),
                Naming::Favourites => name_fav_group(&mut v, &text),
            };
            v.msg(m);
        }
        Some(false) => {
            v.naming = None;
            v.street_naming = None;
            v.metro_naming = None;
            v.fav_naming = None;
            v.msg("Name let go");
        }
        None => match what {
            Naming::Street => v.street_naming = Some((id, text)),
            Naming::Animal => v.naming = Some((id, text)),
            Naming::Metro => v.metro_naming = Some((id, text)),
            Naming::Favourites => v.fav_naming = Some(text),
        },
    }
}

/// Names villages grown together (empty takes the name off): what the
/// village says.
fn name_metro(v: &mut Village, id: u32, name: &str) -> String {
    let r = build(
        v,
        Command::NameConurbation {
            conurbation: id,
            name: name.to_string(),
        },
    );
    r.unwrap_or_else(|e| format!("Not named: {e}"))
}

/// The box naming villages grown together is shown on the village panel
/// only: when another panel opens (a click on a building), it is let go
/// rather than left taking keys out of sight.
fn metro_box_kept(v: &mut Village) {
    if v.metro_naming.is_some() && v.inspect != Inspect::Village {
        v.metro_naming = None;
        v.msg("Name let go");
    }
}

/// Ctrl+F2 on the village panel: name the villages that have grown into
/// one built-up area (the first such, if more than one).
fn metro_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if v.inspect != Inspect::Village || !ctrl || !keys.just_pressed(KeyCode::F2) {
        return;
    }
    match v.w.live_conurbations().first().copied() {
        Some(id) => {
            let name = v.w.conurbs.list[id as usize].name.clone();
            let label = v.w.conurbation_name(id);
            v.metro_naming = Some((id, name));
            v.msg(format!(
                "Naming {label}: type, Enter keeps it (an empty name takes it off), Esc lets it go"
            ));
        }
        None => v.msg(
            "No villages have grown into one another yet: their buildings must come within 200 m",
        ),
    }
}

/// The masterplan (Section 67). Ctrl+P starts planning (the tools then
/// draw on the plan), brings the plan panel back, or on the plan panel
/// stops planning. On the plan panel: PageUp/PageDown the phase, Tab the
/// next group (Shift: a new one), Alt+arrows move the group (Shift 10 m),
/// Alt+X turn it, Alt+C copy it to the cursor, Delete take it off, Enter
/// preview (again: build), Shift+Enter build tomorrow (again: not), G keep
/// land (green belt, kept free, conservation, off), Shift+Delete lift the
/// kept land under the cursor.
fn plan_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let ctrl = [
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]
    .iter()
    .any(|k| keys.pressed(*k));
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if ctrl && !alt && keys.just_pressed(KeyCode::KeyP) {
        match (v.planning.is_some(), v.inspect == Inspect::Plan) {
            (false, _) => {
                v.planning = Some(crate::plan_view::PlanUi::default());
                v.inspect = Inspect::Plan;
                v.msg("Planning: roads, buildings and zones you draw go on the plan (nothing is built); Ctrl+P stops");
            }
            (true, false) => v.inspect = Inspect::Plan,
            (true, true) => {
                v.planning = None;
                v.inspect = Inspect::Village;
                if matches!(v.tool, Tool::Reserve(_)) {
                    v.tool = Tool::None;
                    v.field_corners.clear();
                    v.field_gen += 1;
                }
                v.msg("Stopped planning: the tools build again (the plan is kept)");
            }
        }
        return;
    }
    if v.planning.is_none() || v.inspect != Inspect::Plan || ctrl {
        return;
    }
    let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
    if keys.just_pressed(KeyCode::KeyG) {
        v.tool = match v.tool {
            Tool::Reserve(k) if k + 1 < ec_sim::masterplan::ReserveKind::ALL.len() => {
                Tool::Reserve(k + 1)
            }
            Tool::Reserve(_) => Tool::None,
            _ => Tool::Reserve(0),
        };
        v.field_corners.clear();
        v.field_gen += 1;
        v.road_start = None;
        v.road_bend = None;
        let m = match v.tool {
            Tool::Reserve(k) => format!(
                "Keeping land as {}: click its corners, then Enter (or click the first corner)",
                crate::plan_view::kind_of(k).label()
            ),
            _ => "No longer keeping land".to_string(),
        };
        v.msg(m);
        return;
    }
    if let Tool::Reserve(k) = v.tool {
        if enter {
            finish_reserve(v, k);
        }
        return;
    }
    let Some(ui) = v.planning.clone() else { return };
    let phase_step = if keys.just_pressed(KeyCode::PageUp) {
        Some(true)
    } else if keys.just_pressed(KeyCode::PageDown) {
        Some(false)
    } else {
        None
    };
    if let Some(up) = phase_step {
        let p = crate::plan_view::step_phase(ui.phase, up);
        if let Some(u) = v.planning.as_mut() {
            u.phase = p;
        }
        let left = v.w.phase_drafts(p).len();
        v.msg(format!("Phase {p}: {left} drafts to build"));
    }
    if keys.just_pressed(KeyCode::Tab) {
        let g = if shift {
            0
        } else {
            crate::plan_view::next_group(&v.w, ui.group)
        };
        if let Some(u) = v.planning.as_mut() {
            u.group = g;
        }
        let m = if g == 0 {
            "Drawing a new group".to_string()
        } else {
            format!("Group: {}", v.w.plan_group_name(g))
        };
        v.msg(m);
    }
    if v.tool == Tool::None && ui.group != 0 {
        let group = ui.group;
        let mut edit = None;
        if alt {
            let s = if shift { 10_000 } else { 1_000 };
            let mut d = (0, 0);
            for (k, dx, dy) in [
                (KeyCode::ArrowUp, 0, 1),
                (KeyCode::ArrowDown, 0, -1),
                (KeyCode::ArrowLeft, -1, 0),
                (KeyCode::ArrowRight, 1, 0),
            ] {
                if keys.just_pressed(k) {
                    d = (d.0 + dx * s, d.1 + dy * s);
                }
            }
            if d != (0, 0) {
                edit = Some(ec_sim::masterplan::PlanEdit::Move {
                    group,
                    dx: d.0,
                    dy: d.1,
                });
            } else if keys.just_pressed(KeyCode::KeyX) {
                edit = Some(ec_sim::masterplan::PlanEdit::Turn { group, quarters: 1 });
            } else if keys.just_pressed(KeyCode::KeyC) {
                match (v.cursor, crate::plan_view::group_pivot(&v.w, group)) {
                    (Some(c), Some(p)) => {
                        edit = Some(ec_sim::masterplan::PlanEdit::Copy {
                            group,
                            dx: c.x - p.x,
                            dy: c.y - p.y,
                        })
                    }
                    (None, _) => v.msg("Point at where the copy should go"),
                    (_, None) => v.msg("That group has nothing on it to copy"),
                }
            }
        } else if !shift
            && (keys.just_pressed(KeyCode::Delete) || keys.just_pressed(KeyCode::Backspace))
        {
            edit = Some(ec_sim::masterplan::PlanEdit::Remove { group });
        }
        if let Some(edit) = edit {
            let copy = matches!(edit, ec_sim::masterplan::PlanEdit::Copy { .. });
            let remove = matches!(edit, ec_sim::masterplan::PlanEdit::Remove { .. });
            match v.w.submit(Command::EditPlan { edit }) {
                Ok(m) => {
                    if let Some(u) = v.planning.as_mut() {
                        if copy {
                            // The copy is the newest group.
                            u.group = v.w.masterplan.draft.next_group;
                        } else if remove {
                            u.group = 0;
                        }
                    }
                    v.msg(m);
                }
                Err(e) => v.msg(format!("Plan not changed: {e}")),
            }
        }
    }
    if shift && (keys.just_pressed(KeyCode::Delete) || keys.just_pressed(KeyCode::Backspace)) {
        match v.cursor.and_then(|c| crate::plan_view::reserve_at(&v.w, c)) {
            Some(reserve) => {
                let r = v.w.submit(Command::LiftReserve { reserve });
                let m = r.unwrap_or_else(|e| format!("Not lifted: {e}"));
                v.msg(m);
            }
            None => v.msg("Point at the kept land to lift"),
        }
    }
    if enter && shift {
        let phase = ui.phase;
        let on = v.w.masterplan.schedules.iter().any(|s| s.phase == phase);
        let day = if on { 0 } else { day_of(v.w.tick) + 1 };
        let r = v.w.submit(Command::SchedulePhase { phase, day });
        let m = r.unwrap_or_else(|e| format!("Not set: {e}"));
        v.msg(m);
    } else if enter {
        if ui.fresh(&v.w) {
            // What was previewed: every phase with drafts up to this one,
            // in order, each whole; stopping at the first that cannot be.
            let mut said = Vec::new();
            let mut built = false;
            for phase in 1..=ui.phase {
                if v.w.phase_drafts(phase).is_empty() {
                    continue;
                }
                match v.w.submit(Command::BuildPhase { phase }) {
                    Ok(m) => {
                        built = true;
                        said.push(m);
                    }
                    Err(e) => {
                        said.push(format!("Not built: {e}"));
                        break;
                    }
                }
            }
            if built {
                // The world has moved on: the old undo steps no longer fit.
                v.hist.clear();
            }
            if let Some(u) = v.planning.as_mut() {
                u.preview = None;
            }
            for m in said {
                v.msg(m);
            }
        } else {
            let preview = v.w.plan_preview(ui.phase);
            let ok = preview.ok;
            let total = preview.total_p();
            if let Some(u) = v.planning.as_mut() {
                u.preview = Some(crate::plan_view::Previewed {
                    phase: ui.phase,
                    day: day_of(v.w.tick),
                    draft: v.w.masterplan.draft.clone(),
                    preview,
                });
            }
            v.msg(if ok {
                format!(
                    "Preview up to phase {}: {} in public works (Enter again builds {})",
                    ui.phase,
                    v.w.pounds_of_day(total),
                    if ui.phase == 1 {
                        "phase 1".to_string()
                    } else {
                        format!("each phase up to {}", ui.phase)
                    }
                )
            } else {
                format!(
                    "Preview up to phase {}: it could not all be built as it stands (see the panel)",
                    ui.phase
                )
            });
        }
    }
}

/// Ctrl+Z / Ctrl+Shift+Z on the plan panel undo and redo plan edits.
fn plan_undo(v: &mut Village, redo: bool) -> bool {
    if v.planning.is_none() || v.inspect != Inspect::Plan {
        return false;
    }
    let edit = if redo {
        ec_sim::masterplan::PlanEdit::Redo
    } else {
        ec_sim::masterplan::PlanEdit::Undo
    };
    let m = match v.w.submit(Command::EditPlan { edit }) {
        Ok(m) => m,
        Err(e) => format!("Nothing to {}: {e}", if redo { "redo" } else { "undo" }),
    };
    v.msg(m);
    if let Some(u) = v.planning.as_mut() {
        let g = u.group;
        if g != 0 && !v.w.masterplan.draft.groups.iter().any(|x| x.id == g) {
            u.group = 0;
        }
    }
    true
}

/// Keeps the land outlined with the reserve tool.
fn finish_reserve(v: &mut Village, k: usize) {
    if v.field_corners.len() < ec_sim::masterplan::AREA_MIN_POINTS {
        v.msg("Kept land needs at least 3 corners");
        return;
    }
    let r = v.w.submit(Command::Reserve {
        kind: crate::plan_view::kind_of(k),
        name: String::new(),
        area: v.field_corners.clone(),
    });
    match r {
        Ok(m) => {
            v.msg(m);
            v.field_corners.clear();
            v.field_gen += 1;
            v.tool = Tool::None;
        }
        Err(e) => v.msg(format!("Not kept: {e}")),
    }
}

/// Names the street zone `zone` fronts (its houses take their new
/// addresses): what the village says.
fn name_street(v: &mut Village, zone: u32, name: &str) -> String {
    let Some(road) = v.w.zoning.zones.get(zone as usize).map(|z| z.road) else {
        return "That zone is gone".into();
    };
    let r = build(
        v,
        Command::NameStreet {
            road,
            name: name.to_string(),
        },
    );
    r.unwrap_or_else(|e| format!("Not named: {e}"))
}

/// Letters typed into the name box (no control characters, at most the
/// journal's longest name).
fn name_typed(text: &mut String, typed: &str) {
    for c in typed.chars().filter(|c| !c.is_control()) {
        if text.chars().count() < ec_sim::wildlife::NAME_MAX {
            text.push(c);
        }
    }
}

/// Names (or renames) an animal: what the village says.
fn name_animal(w: &mut SimWorld, id: u32, name: &str) -> String {
    match w.submit(Command::NameAnimal {
        animal: AnimalId(id),
        name: name.to_string(),
    }) {
        Ok(m) => m,
        Err(e) => format!("Not named: {e}"),
    }
}

/// What the name box starts with for this animal, or why it cannot be
/// named now: an animal joins the journal only while it can be seen.
fn name_box(w: &SimWorld, id: u32) -> Result<String, String> {
    let a = AnimalId(id);
    if let Some(e) = w.journal_entry(a) {
        return Ok(e.name.clone());
    }
    if w.animal_visible(a, w.tick) {
        Ok(String::new())
    } else {
        Err(format!(
            "Only an animal out in the open can be named: {}",
            w.animal_status(a, w.tick)
        ))
    }
}

/// T on an animal: follow it in the journal, or stop following it (it
/// stays in the journal); Shift+T takes it out of the journal.
fn animal_key(w: &mut SimWorld, id: u32, forget: bool) -> String {
    let a = AnimalId(id);
    let cmd = if forget {
        Command::ForgetAnimal { animal: a }
    } else {
        Command::TrackAnimal {
            animal: a,
            on: !w.journal_entry(a).is_some_and(|e| e.tracked),
        }
    };
    match w.submit(cmd) {
        Ok(m) => m,
        Err(e) => format!("Not done: {e}"),
    }
}

/// The wildlife keys: F4 the journal (Shift+F4 notes on or off); in the
/// journal, PageUp/PageDown choose an animal and Enter opens it, the camera
/// going to where it was last seen (Section 56: every animal in the journal
/// can be reached by keyboard, out or not); on an animal, Enter names or
/// renames it, T follows it, Shift+T forgets it.
fn animal_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    // (Ctrl+F4 is the text size, Section 64.)
    if keys.just_pressed(KeyCode::F4) && !ctrl {
        if shift {
            let on = !v.w.wild_journal.notify;
            let m = match v.w.submit(Command::SetWildNotes { on }) {
                Ok(m) => m,
                Err(e) => e,
            };
            v.msg(m);
        } else {
            v.inspect = if v.inspect == Inspect::Journal {
                Inspect::Village
            } else {
                Inspect::Journal
            };
        }
    }
    let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
    if v.inspect == Inspect::Journal && v.tool == Tool::None && !v.typing() {
        let n = v.w.wild_journal.entries.len();
        if n == 0 {
            return;
        }
        let at = v.journal_at.min(n - 1);
        v.journal_at = if keys.just_pressed(KeyCode::PageDown) {
            (at + 1) % n
        } else if keys.just_pressed(KeyCode::PageUp) {
            (at + n - 1) % n
        } else {
            at
        };
        if enter {
            let a = v.w.wild_journal.entries[v.journal_at].animal.0;
            v.inspect = Inspect::Animal(a);
            // The camera keeps to where it was last seen.
            v.follow = Some(Follow::Animal(a));
        }
        // Enter opened it: it does not also open the name box.
        return;
    }
    let Inspect::Animal(a) = v.inspect else {
        return;
    };
    if v.tool == Tool::None && enter {
        match name_box(&v.w, a) {
            Ok(start) => v.naming = Some((a, start)),
            Err(e) => v.msg(e),
        }
    }
    if keys.just_pressed(KeyCode::KeyT) {
        let m = animal_key(&mut v.w, a, shift);
        v.msg(m);
    }
}

/// The animal panel: who it is, where it is (or why it cannot be seen),
/// its journal record and the keys.
fn animal_text(w: &SimWorld, id: u32, naming: Option<&(u32, String)>) -> String {
    let mut s = w.animal_lines(AnimalId(id)).join("\n");
    s.push('\n');
    match naming {
        Some((n, text)) if *n == id => {
            s.push_str(&format!(
                "Name: {text}_\n(type, Enter keeps it, Esc lets it go)\n"
            ));
        }
        _ => {
            let a = AnimalId(id);
            s.push_str(match w.journal_entry(a) {
                Some(e) if e.tracked => "Enter rename   T stop following   Shift+T forget\n",
                Some(_) => "Enter rename   T follow again   Shift+T forget\n",
                None => "Enter name it   T follow it (both only while it is out)\n",
            });
            s.push_str("F follow with the camera   F4 the journal\n");
        }
    }
    s
}

/// The journal panel (F4): every animal named or followed, where each is
/// or why it cannot be seen, the one chosen marked, and the latest notes.
fn journal_text(w: &SimWorld, at: usize) -> String {
    let lines = w.journal_lines();
    let n = lines.len().saturating_sub(1);
    let at = at.min(n.saturating_sub(1));
    let mut s = String::new();
    for (k, l) in lines.iter().enumerate() {
        if k == 0 {
            s.push_str(l);
        } else {
            // Words, not colour, say which is chosen.
            s.push_str(if k - 1 == at { "> " } else { "  " });
            s.push_str(l);
        }
        s.push('\n');
    }
    let notes = &w.wild_journal.notes;
    if !notes.is_empty() {
        s.push_str("Notes:\n");
        for n in notes.iter().rev().take(6) {
            s.push_str(&format!(" {} {}\n", fmt_tick(n.at), n.text));
        }
    }
    if n > 0 {
        s.push_str("PageUp/PageDown choose   Enter open it (the camera goes to\n  where it was last seen)\n");
    }
    s.push_str("F4 close   Shift+F4 notes on or off\n");
    s
}

/// Where the camera goes for what it follows, if anywhere.
fn follow_target(v: &Village) -> Option<PosMm> {
    match v.follow {
        Some(Follow::Resident(r)) if (r as usize) < v.w.residents.len() => {
            Some(v.w.resident_pos(ResidentId(r)))
        }
        Some(Follow::Cart(c)) if (c as usize) < v.w.carts.len() => Some(v.w.cart_pos(CartId(c))),
        // Where it was last seen: on it while it is out; in its home, past
        // the edge, dead or gone, the last place the player could have
        // seen it (so opening it from the journal goes there).
        Some(Follow::Animal(a)) => v.w.animal_last_seen(AnimalId(a), v.w.tick).map(|(_, p)| p),
        _ => None,
    }
}

/// T-12 review run (Section 62): put the camera where each shot says, wait
/// for the view to settle, take the picture and note what was drawn; dusk's
/// world after daylight's; then write the manifest and close.
#[allow(clippy::too_many_arguments)]
/// T-12 (Section 62): while the review run takes its pictures nothing
/// pressed, clicked or scrolled reaches the game (a key could start the
/// clock or move the camera mid-shot), and the panels and the clock stay
/// out of the pictures.
/// QA: EC_NO_PANELS=1 keeps the panels (not the clock) and the tool's
/// cursor out of a screenshot.
fn qa_no_panels() -> bool {
    static NO_PANELS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *NO_PANELS.get_or_init(|| std::env::var("EC_NO_PANELS").is_ok()) || clock_hidden()
}

/// Panels hidden while a photo is taken (Section 88).
static PHOTO_HIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Panels (and the clock) hidden while a camera route plays (Section 90).
static CINE_PLAYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The clock too is hidden: a photo, or a route playing.
fn clock_hidden() -> bool {
    use std::sync::atomic::Ordering;
    PHOTO_HIDE.load(Ordering::Relaxed) || CINE_PLAYING.load(Ordering::Relaxed)
}

/// The old photo shown beside the view as it is now.
#[derive(Component)]
struct PhotoInset;

/// A camera route playing (Section 90): which, how far in (seconds), and
/// the saved route's id (none: the one being made, previewed).
#[derive(Clone, Debug)]
struct Playing {
    route: crate::routes::Route,
    t: f32,
    saved: Option<u32>,
}

/// How long the last key is held before a route ends, seconds.
const ROUTE_END_HOLD_S: f32 = 1.0;

/// A photo being taken: frames counted from the ask, the entry it will
/// be, and for a panorama the frames as they come back and what to put
/// back after.
struct Taking {
    n: u32,
    e: crate::photos::Photo,
    /// The world it is of (a save opened or another region made while
    /// it is taken: dropped).
    world_no: u32,
    frames: std::sync::Arc<std::sync::Mutex<Vec<Option<Image>>>>,
    fov_was: Option<f32>,
}

/// Frames given to each quarter of a panorama (the eye turned, then the
/// picture taken on the fourth).
const PANO_STEP: u32 = 6;

/// Puts the eye where a photo was taken: above (the aerial camera) or in
/// the street (the walker, level). Not from a seat on a train or bus.
fn stand_at(
    view_mode: &mut Viewer,
    c: &mut MainCamera,
    view: crate::photos::View,
) -> Result<(), &'static str> {
    if matches!(view_mode.mode, ViewMode::Ride(_)) {
        return Err("Not from a seat: ` to step off first");
    }
    view_mode.blend = None;
    match view.street {
        Some(st) => {
            if view_mode.mode == ViewMode::Aerial {
                view_mode.aerial_dist = c.dist;
            }
            view_mode.mode = ViewMode::Street;
            view_mode.walker = street_view::Walker {
                at: Vec3::new(view.focus.0, st.y, view.focus.1),
                yaw: view.yaw,
                pitch: st.pitch,
            };
            c.focus = view_mode.walker.at;
        }
        None => {
            view_mode.mode = ViewMode::Aerial;
            c.focus = Vec3::new(view.focus.0, 0.0, view.focus.1);
            c.dist = view.dist;
            c.yaw = view.yaw;
        }
    }
    Ok(())
}

/// A photo taken and written: into the album, and said.
fn photo_kept(v: &mut Village, e: crate::photos::Photo) {
    let n_here = v.album.at_place(e.place).len() + 1;
    v.album.photos.push(e.clone());
    let out = v.out_dir.clone();
    let kept = v.album.save(&out).err();
    let what = match e.view.street {
        Some(_) => {
            let (x, y) = e.view.at_mm();
            format!(
                "Panorama taken at {:.1} m east, {:.1} m north",
                x as f64 / 1000.0,
                y as f64 / 1000.0
            )
        }
        None => "Photo taken".to_string(),
    };
    let m = match kept {
        Some(err) => format!("{what} but not kept: {err}"),
        None if n_here > 1 => format!(
            "{what} from the same spot: {} ({n_here} photos here; Alt+Shift+P compares)",
            e.date
        ),
        None => format!(
            "{what}: {} (photos/{}; Alt+Shift+P to come back and compare)",
            e.date, e.file
        ),
    };
    v.msg(m);
    v.compare_dirty = v.compare.is_some();
}

/// Before-and-after photos (Section 88) and street panoramas (Section
/// 89): takes a photo asked for (panels hidden for a few frames; at
/// street level four quarter turns joined into one picture), and shows a
/// place's first photo in a corner while comparing, the eye where it
/// stood.
#[allow(clippy::too_many_arguments)]
fn photo_system(
    mut commands: Commands,
    mut v: ResMut<Village>,
    mut view_mode: ResMut<Viewer>,
    mut cams: Query<(&mut MainCamera, &mut Projection)>,
    mut images: ResMut<Assets<Image>>,
    insets: Query<Entity, With<PhotoInset>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut taking: Local<Option<Taking>>,
) {
    use crate::photos::{self, Street, View, PANO_FRAMES};
    use std::sync::atomic::Ordering;
    // A photo asked for.
    if taking.is_none() {
        if let Some(place) = v.photo_req.take() {
            if !v.album_writable {
                v.msg("Photo not taken: the album beside the saves could not be read, so it is left as it is");
                return;
            }
            let Ok((mut c, mut proj)) = cams.single_mut() else {
                return;
            };
            let now = match view_mode.mode {
                ViewMode::Aerial => View {
                    focus: (c.focus.x, c.focus.z),
                    dist: c.dist,
                    yaw: c.yaw,
                    street: None,
                },
                ViewMode::Street => View {
                    focus: (view_mode.walker.at.x, view_mode.walker.at.z),
                    dist: 0.0,
                    yaw: view_mode.walker.yaw,
                    street: Some(Street {
                        y: view_mode.walker.at.y,
                        pitch: 0.0,
                    }),
                },
                ViewMode::Ride(_) => {
                    v.msg("Photos are taken from above or standing in the street: ` to step off first");
                    return;
                }
            };
            // Another from a place: from exactly where its first was.
            let view = v.album.view_for(place, now);
            if let Err(m) = stand_at(&mut view_mode, &mut c, view) {
                v.msg(m);
                return;
            }
            v.follow = None;
            let mut fov_was = None;
            if view.street.is_some() {
                // Level, and each frame a quarter turn across.
                view_mode.walker.pitch = 0.0;
                let aspect = windows
                    .single()
                    .map(|w| w.width() / w.height().max(1.0))
                    .unwrap_or(16.0 / 9.0);
                if let Projection::Perspective(p) = proj.as_mut() {
                    fov_was = Some(p.fov);
                    p.fov = photos::pano_vfov(aspect);
                }
            }
            let date = photo_date(&v.w);
            let out = v.out_dir.clone();
            let e = v
                .album
                .entry_in(&out, place, v.w.seed, v.w.tick, date, view);
            for i in &insets {
                commands.entity(i).despawn();
            }
            PHOTO_HIDE.store(true, Ordering::Relaxed);
            *taking = Some(Taking {
                n: 0,
                e,
                frames: std::sync::Arc::new(std::sync::Mutex::new(vec![
                    None;
                    PANO_FRAMES as usize
                ])),
                fov_was,
                world_no: v.world_no,
            });
        }
    }
    if let Some(t) = taking.as_mut() {
        if t.world_no != v.world_no {
            // Review: a save opened mid-panorama was pulled back into the
            // street at the old village's spot, and filed under it.
            PHOTO_HIDE.store(false, Ordering::Relaxed);
            put_back_fov(&mut cams, t.fov_was);
            *taking = None;
            v.msg("Photo not taken: another village was opened while it was being taken");
            return;
        }
        t.n += 1;
        let d = photos::dir(&v.out_dir);
        if t.n == 1 {
            if let Err(err) = std::fs::create_dir_all(&d) {
                PHOTO_HIDE.store(false, Ordering::Relaxed);
                put_back_fov(&mut cams, t.fov_was);
                *taking = None;
                v.msg(format!("Photo not taken: {err}"));
                return;
            }
        }
        let file = d.join(&t.e.file);
        if let Some(st) = t.e.view.street {
            // A panorama: turn a quarter, wait for it to be drawn, take
            // it; then join the four.
            let k = (t.n - 1) / PANO_STEP;
            let at = Vec3::new(t.e.view.focus.0, st.y, t.e.view.focus.1);
            if k < PANO_FRAMES {
                view_mode.mode = ViewMode::Street;
                view_mode.blend = None;
                view_mode.walker = street_view::Walker {
                    at,
                    yaw: photos::pano_yaw(t.e.view.yaw, k),
                    pitch: 0.0,
                };
                if (t.n - 1) % PANO_STEP == 3 {
                    let frames = t.frames.clone();
                    commands
                        .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                        .observe(
                            move |c: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
                                if let Ok(mut f) = frames.lock() {
                                    f[k as usize] = Some(c.image.clone());
                                }
                            },
                        );
                }
                return;
            }
            let got: Option<Vec<Image>> = t
                .frames
                .lock()
                .ok()
                .and_then(|f| f.iter().cloned().collect());
            let late = t.n >= PANO_FRAMES * PANO_STEP + 120;
            if got.is_none() && !late {
                return;
            }
            PHOTO_HIDE.store(false, Ordering::Relaxed);
            put_back_fov(&mut cams, t.fov_was);
            view_mode.walker = street_view::Walker {
                at,
                yaw: t.e.view.yaw,
                pitch: st.pitch,
            };
            let e = t.e.clone();
            *taking = None;
            let written = got
                .ok_or_else(|| "the frames did not come back".to_string())
                .and_then(|g| {
                    let rgba: Option<Vec<image::RgbaImage>> = g
                        .into_iter()
                        .map(|i| i.try_into_dynamic().ok().map(|d| d.to_rgba8()))
                        .collect();
                    rgba.and_then(|r| photos::stitch(&r))
                        .ok_or_else(|| "the frames could not be joined".to_string())
                })
                .and_then(|p| p.save(&file).map_err(|err| err.to_string()));
            match written {
                Ok(()) => photo_kept(&mut v, e),
                Err(err) => v.msg(format!("Panorama not taken: {err}")),
            }
            return;
        }
        if t.n == 3 {
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(file.clone()));
        }
        // The picture is written a few frames later: wait for it (up to
        // about two seconds), and say so if it never comes.
        let there = file.metadata().is_ok_and(|m| m.len() > 0);
        if t.n >= 120 && !there {
            PHOTO_HIDE.store(false, Ordering::Relaxed);
            *taking = None;
            v.msg(format!(
                "Photo not taken: the picture could not be written to {}",
                file.display()
            ));
            return;
        }
        if t.n >= 10 && there {
            PHOTO_HIDE.store(false, Ordering::Relaxed);
            let e = t.e.clone();
            *taking = None;
            photo_kept(&mut v, e);
        }
        return;
    }
    if !v.compare_dirty {
        return;
    }
    v.compare_dirty = false;
    for i in &insets {
        commands.entity(i).despawn();
    }
    let Some(place) = v.compare else { return };
    let here = v.album.at_place(place);
    let (Some(first), Some(last)) = (
        here.first().map(|p| (*p).clone()),
        here.last().map(|p| (*p).clone()),
    ) else {
        return;
    };
    if let Ok((mut c, _)) = cams.single_mut() {
        if let Err(m) = stand_at(&mut view_mode, &mut c, first.view) {
            v.compare = None;
            v.msg(format!("Comparing: {m}"));
            return;
        }
    }
    v.follow = None;
    let path = photos::dir(&v.out_dir).join(&first.file);
    let img = std::fs::read(&path).ok().and_then(|b| {
        Image::from_buffer(
            &b,
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::default(),
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        )
        .ok()
    });
    let caption = format!(
        "BEFORE: {}{}\nNOW: {}  (Ctrl+Alt+P photo from here; Alt+Shift+P next place)",
        first.date,
        if last.id != first.id {
            format!("  (latest photo here: {})", last.date)
        } else {
            String::new()
        },
        photo_date(&v.w)
    );
    // A panorama is wide: shown wider and shallow.
    let width = if first.view.street.is_some() {
        960.0
    } else {
        480.0
    };
    let height = img
        .as_ref()
        .map(|i| width * i.height() as f32 / i.width().max(1) as f32)
        .unwrap_or(0.0);
    let mut node = commands.spawn((
        PhotoInset,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            bottom: Val::Px(12.0),
            width: Val::Px(width),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.85)),
        GlobalZIndex(100),
    ));
    node.with_children(|p| {
        match img {
            Some(i) => {
                let h = images.add(i);
                p.spawn((
                    ImageNode::new(h),
                    Node {
                        width: Val::Px(width),
                        height: Val::Px(height),
                        ..default()
                    },
                ));
            }
            None => {
                p.spawn(Text::new(format!(
                    "(the photo {} is not there now)",
                    first.file
                )));
            }
        }
        p.spawn((Text::new(caption), TextFont::from_font_size(13.0)));
    });
}

/// The camera's own field of view back after a panorama.
fn put_back_fov(cams: &mut Query<(&mut MainCamera, &mut Projection)>, was: Option<f32>) {
    let (Some(was), Ok((_, mut proj))) = (was, cams.single_mut()) else {
        return;
    };
    if let Projection::Perspective(p) = proj.as_mut() {
        p.fov = was;
    }
}

/// The game's date and time, as the clock line shows it.
fn photo_date(w: &SimWorld) -> String {
    let mut s = fmt_tick(w.tick);
    if w.life.enabled {
        s.push_str(&format!(
            "  {}",
            w.date_label(w.tick / ec_sim_core::TICKS_PER_DAY + 1)
        ));
    }
    s
}

/// Photo keys (Section 88): Alt+P takes a photo (Section 89: at street
/// level, a panorama); Alt+Shift+P goes to the
/// next place photographed in this village and compares (past the last:
/// stops comparing); Ctrl+Alt+P takes another from the place compared.
fn photo_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !alt || !keys.just_pressed(KeyCode::KeyP) || v.typing() {
        return;
    }
    if v.cine.is_some() {
        // Review (Section 90): the route would move the camera under it.
        v.msg("Not while a camera route plays: Alt+Shift+V or Esc stops it");
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    match (ctrl, shift) {
        (false, false) => {
            v.photo_req = Some(None);
            v.compare = None;
            v.compare_dirty = true;
        }
        (true, _) => match v.compare {
            Some(place) => v.photo_req = Some(Some(place)),
            None => v.msg("Alt+Shift+P to go back to a place photographed first, then Ctrl+Alt+P takes another from there"),
        },
        (false, true) => {
            v.compare = v.album.next_place(v.w.seed, v.compare);
            v.compare_dirty = true;
            let m = match v.compare {
                Some(p) => {
                    let n = v.album.at_place(p).len();
                    format!(
                        "Comparing: the camera where it stood for the first photo here ({n} photo{} from this spot)",
                        if n == 1 { "" } else { "s" }
                    )
                }
                None if v.album.places(v.w.seed).is_empty() => {
                    "No photos of this village yet: Alt+P takes one".to_string()
                }
                None => "Comparing ended".to_string(),
            };
            v.msg(m);
        }
    }
}

/// Alt+F1 (Section 92): content opens everything at once, or as the
/// village grows.
fn unlock_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if !alt || shift || !keys.just_pressed(KeyCode::F1) || v.typing() {
        return;
    }
    use ec_sim::unlocks::UnlockMode;
    let mode = match v.w.unlocks.mode {
        UnlockMode::Immediate => UnlockMode::Progression,
        UnlockMode::Progression => UnlockMode::Immediate,
    };
    let m = v.w.submit(Command::SetUnlocks { mode });
    v.msg(m.unwrap_or_else(|e| e));
}

/// Is `cart`'s yard demolished (Section 95)?
fn yard_gone(w: &ec_sim::world::World, cart: ec_sim_core::ids::CartId) -> bool {
    w.carts
        .get(cart.index())
        .is_some_and(|c| w.place(c.depot).kind == ec_sim::model::PlaceKind::Gone)
}

/// Alt+Shift+F1 (Section 93): building works take their real days, a
/// quarter of them, or finish at once (same cost and the same homes).
fn speed_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if !alt || !shift || !keys.just_pressed(KeyCode::F1) || v.typing() {
        return;
    }
    let speed = v.w.speeds.speed.next();
    let m = v.w.submit(Command::SetBuildSpeed { speed });
    v.msg(m.unwrap_or_else(|e| e));
}

/// Statistics export keys (Section 91): Alt+F5 appends the chosen metrics,
/// dated, to this village's CSV beside the saves (with what each means
/// beside it); Alt+Shift+F5 chooses which (all, population, economy,
/// transport).
fn stats_keys(keys: &ButtonInput<KeyCode>, v: &mut Village) {
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    if !alt || !keys.just_pressed(KeyCode::F5) || v.typing() {
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if shift {
        v.stats_sel = v.stats_sel.next();
        let m = format!(
            "Statistics export: {} metrics (Alt+F5 exports)",
            v.stats_sel.name()
        );
        v.msg(m);
        return;
    }
    let m = match export_stats(&v.w, v.stats_sel, &v.out_dir, &v.game) {
        Ok((file, n)) => format!(
            "Statistics exported: {n} {} metrics, {} (stats/{file}; what each means: stats/METRICS.md)",
            v.stats_sel.name(),
            ec_sim::stats_export::date(&v.w)
        ),
        Err(e) => format!("Statistics not exported: {e}"),
    };
    v.msg(m);
}

/// Appends `sel`'s metrics now to this game's series beside the saves,
/// `stats/village_<seed>_<game>.csv` (a header when the file is new), and
/// writes `stats/METRICS.md`. A save opened from earlier than the series'
/// last row starts a series of its own (`..._from_dayD.csv`), so a series
/// never goes back in time. A file there in another format is left as it
/// is. The file's name and the rows written.
fn export_stats(
    w: &SimWorld,
    sel: ec_sim::stats_export::Selection,
    out_dir: &std::path::Path,
    game: &str,
) -> Result<(String, usize), String> {
    use ec_sim::stats_export as se;
    use std::io::Write;
    let dir = out_dir.join("stats");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // (The tick is the fourth field, after the quoted date.)
    let last_tick = |t: &str| -> Option<u64> {
        let l = t.lines().last()?;
        let after = l.rsplit_once('"').map_or(l, |x| x.1);
        after.split(',').nth(3)?.parse().ok()
    };
    let day = ec_sim_core::time::day_of(w.tick);
    let candidate = |k: u32| match k {
        0 => format!("village_{}_{game}.csv", w.seed),
        1 => format!("village_{}_{game}_from_day{day}.csv", w.seed),
        k => format!("village_{}_{game}_from_day{day}_{k}.csv", w.seed),
    };
    let mut k = 0;
    let (name, new) = loop {
        let name = candidate(k);
        match std::fs::read_to_string(dir.join(&name)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break (name, true),
            Err(e) => return Err(format!("{name} could not be read ({e}); left as it is")),
            Ok(t) if t.lines().next() != Some(se::CSV_HEADER) => {
                return Err(format!("{name} is in another format; left as it is"))
            }
            Ok(t) if last_tick(&t).is_none_or(|x| x <= w.tick) => break (name, false),
            // Later than now: a series of its own from today.
            Ok(_) if k < 1000 => k += 1,
            Ok(_) => return Err("too many series from earlier saves".into()),
        }
    };
    let path = dir.join(&name);
    let text = se::csv(w, sel, new);
    let rows = se::rows(w, sel).len();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("METRICS.md"), se::fidelity_doc()).map_err(|e| e.to_string())?;
    Ok((name, rows))
}

/// Another world (a save opened, the next region): a route being made,
/// or playing, was of the old one (review, Section 90).
fn forget_routes_in_hand(v: &mut Village) {
    v.route_draft = Default::default();
    v.route_clock = None;
    v.route_req = None;
    v.cine = None;
    v.cine_last = None;
}

/// Camera route keys (Section 90): Alt+V adds the view to the route
/// being made, Alt+Backspace takes its last key back, Alt+Shift+V previews
/// it (again, or Esc: stop), Ctrl+Alt+V keeps it beside the saves,
/// Ctrl+Alt+Shift+V plays this village's kept routes in turn.
fn route_keys(keys: &ButtonInput<KeyCode>, v: &mut Village, now_s: f32) {
    if v.typing() {
        return;
    }
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if v.cine.is_some() && keys.just_pressed(KeyCode::Escape) {
        v.cine = None;
        v.msg("Camera route stopped");
        return;
    }
    if alt && !shift && !ctrl && keys.just_pressed(KeyCode::Backspace) {
        let m = match v.route_draft.keys.pop() {
            Some(_) if v.route_draft.keys.is_empty() => {
                v.route_clock = None;
                "Camera route: its only key taken back (Alt+V starts again)".to_string()
            }
            Some(_) => {
                v.route_clock = Some(now_s);
                format!(
                    "Camera route: last key taken back ({} left, {:.0} s)",
                    v.route_draft.keys.len(),
                    v.route_draft.len_s()
                )
            }
            None => "No camera route being made: Alt+V adds the view as its first key".to_string(),
        };
        v.msg(m);
        return;
    }
    if !alt || !keys.just_pressed(KeyCode::KeyV) {
        return;
    }
    let play = |v: &mut Village, route: crate::routes::Route, saved: Option<u32>| {
        let m = format!(
            "Playing {}: {} keys, {:.0} s (Alt+Shift+V or Esc stops)",
            if saved.is_some() {
                route.name.clone()
            } else {
                "the camera route being made".to_string()
            },
            route.keys.len(),
            route.len_s()
        );
        v.cine = Some(Playing {
            route,
            t: 0.0,
            saved,
        });
        v.msg(m);
    };
    match (ctrl, shift) {
        (false, false) => v.route_req = Some(now_s),
        (false, true) => {
            if v.cine.take().is_some() {
                v.msg("Camera route stopped");
            } else if v.route_draft.keys.len() < 2 {
                v.msg("A camera route needs two keys or more: Alt+V adds the view");
            } else {
                let r = v.route_draft.clone();
                play(v, r, None);
            }
        }
        (true, false) => {
            if v.route_draft.keys.len() < 2 {
                v.msg("A camera route needs two keys or more to keep: Alt+V adds the view");
            } else if !v.routes_writable {
                v.msg("Camera route not kept: the routes file beside the saves could not be read, so it is left as it is");
            } else {
                let seed = v.w.seed;
                let draft = v.route_draft.clone();
                let id = v.routes.keep(seed, &draft);
                let out = v.out_dir.clone();
                let m = match v.routes.save(&out) {
                    Ok(()) => {
                        v.route_draft = Default::default();
                        v.route_clock = None;
                        let r = v.routes.routes.last().cloned().unwrap_or_default();
                        format!(
                            "Camera route kept as {} ({} keys, {:.0} s): Ctrl+Alt+Shift+V plays this village's routes",
                            r.name,
                            r.keys.len(),
                            r.len_s()
                        )
                    }
                    Err(e) => {
                        v.routes.routes.retain(|r| r.id != id);
                        format!("Camera route not kept: {e}")
                    }
                };
                v.msg(m);
            }
        }
        (true, true) => {
            v.cine = None;
            let seed = v.w.seed;
            match v.routes.next_of(seed, v.cine_last).cloned() {
                Some(r) => {
                    v.cine_last = Some(r.id);
                    let id = r.id;
                    play(v, r, Some(id));
                }
                None if v.routes.next_of(seed, None).is_none() => {
                    v.msg("No camera routes kept for this village yet: Alt+V adds keys, Ctrl+Alt+V keeps them")
                }
                None => {
                    v.cine_last = None;
                    v.msg("That was the last camera route: Ctrl+Alt+Shift+V again starts from the first")
                }
            }
        }
    }
}

fn review_quiet(
    run: Option<Res<crate::review_run::ReviewRun>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut ui: Query<
        (&mut Visibility, Has<ClockText>),
        Or<(With<PanelText>, With<HelpText>, With<ClockText>)>,
    >,
    mut hid: Local<bool>,
) {
    if run.is_none() {
        if qa_no_panels() {
            // A photo (Section 89) has no clock either: its date is in
            // the album, and a panorama would show it four times.
            let photo = clock_hidden();
            for (mut vis, clock) in &mut ui {
                let want = if !clock || photo {
                    Visibility::Hidden
                } else {
                    // (EC_NO_PANELS keeps the clock: back after a photo.)
                    Visibility::Inherited
                };
                if *vis != want {
                    *vis = want;
                }
            }
            *hid = true;
        } else if *hid {
            // A photo taken (Section 88): the panels (and clock) come back.
            for (mut vis, _) in &mut ui {
                *vis = Visibility::Inherited;
            }
            *hid = false;
        }
        return;
    }
    keys.reset_all();
    mouse.reset_all();
    scroll.delta = Vec2::ZERO;
    for (mut vis, _) in &mut ui {
        *vis = Visibility::Hidden;
    }
}

#[allow(clippy::too_many_arguments)]
fn review_drive(
    mut commands: Commands,
    run: Option<ResMut<crate::review_run::ReviewRun>>,
    mut v: ResMut<Village>,
    mut view: ResMut<Viewer>,
    mut cams: Query<&mut MainCamera>,
    drawn: Query<(
        &Mesh3d,
        Option<&MeshMaterial3d<StandardMaterial>>,
        &ViewVisibility,
    )>,
    meshes: Res<Assets<Mesh>>,
    mut exit: MessageWriter<AppExit>,
) {
    use crate::review_run as rr;
    let Some(mut run) = run else {
        return;
    };
    // No pointer: nothing under it is marked or previewed. The world
    // stays still: the review only moves the camera.
    v.cursor = None;
    v.hover_road = None;
    v.paused = true;
    if run.i >= run.steps.len() {
        run.frames += 1;
        // The last pictures are saved a few frames after they are taken.
        let saved = || rr::unsaved(&run.rows, &run.out).is_empty();
        if !run.closed && run.frames >= rr::CLOSE && (run.frames >= rr::CLOSE_LIMIT || saved()) {
            run.closed = true;
            match rr::finish(&run.rows, &run.out, &crate::build_id()) {
                Ok(path) => {
                    println!("Wrote {}", path.display());
                    exit.write(AppExit::Success);
                }
                Err(e) => {
                    eprintln!("The review run failed: {e}");
                    exit.write(AppExit::error());
                }
            }
        }
        return;
    }
    let (light, si) = run.steps[run.i];
    if light != run.light {
        // Wet dusk: its world in place of daylight's.
        if let Some(w) = run.dusk.take() {
            v.w = w;
            v.reload = true;
            v.world_no += 1;
        }
        run.light = light;
        run.frames = 0;
        run.wait = rr::WAIT_FIRST;
    }
    let shot = run.shots[si].clone();
    let cam = rr::camera_for(&v.w, &shot.view);
    if let Ok(mut c) = cams.single_mut() {
        rr::aim(&mut view, &mut c, v.world_no, cam);
    }
    run.frames += 1;
    if run.frames == run.wait {
        let file = rr::file_name(light, &shot);
        let when = rr::when(&v.w);
        let missing = cam
            .is_none()
            .then(|| "no train at the platform".to_string());
        let mut d = rr::Drawn::default();
        let mut mats = std::collections::HashSet::new();
        for (mesh, mat, vis) in &drawn {
            d.meshes += 1;
            if !vis.get() {
                continue;
            }
            d.in_view += 1;
            d.triangles += meshes.get(&mesh.0).map(rr::triangles).unwrap_or(0);
            if let Some(m) = mat {
                mats.insert(m.0.id());
            }
        }
        d.materials = mats.len();
        if missing.is_none() {
            if let Err(e) = std::fs::create_dir_all(&run.out) {
                eprintln!("Cannot make {}: {e}", run.out.display());
            }
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(
                    run.out.join(&file),
                ));
        }
        run.rows.push(rr::Row {
            light,
            shot,
            file,
            when,
            drawn: d,
            missing,
        });
    }
    if run.frames >= run.wait + rr::AFTER {
        run.i += 1;
        run.frames = 0;
        run.wait = rr::WAIT;
    }
}

#[allow(clippy::too_many_arguments)]
fn camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut v: ResMut<Village>,
    mut view: ResMut<Viewer>,
    mut cams: Query<(&mut MainCamera, &mut Transform)>,
    motion: Res<crate::wildlife_view::ReducedMotion>,
) {
    let Ok((mut cam, mut t)) = cams.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    // While an animal is being named the letters are the name's; while a
    // photo is taken the eye holds still (review, Section 89: a panorama's
    // quarters must meet).
    let photo = PHOTO_HIDE.load(std::sync::atomic::Ordering::Relaxed);
    // (A route playing has the camera too: Section 90.)
    let typing = v.typing() || photo || v.cine.is_some();
    let held = |k: KeyCode| !typing && keys.pressed(k);
    let pressed = |k: KeyCode| !typing && keys.just_pressed(k);
    let shift = held(KeyCode::ShiftLeft) || held(KeyCode::ShiftRight);
    // Alt+arrows nudge a building (Section 50), not the camera.
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let arrow = |k: KeyCode| !alt && held(k);
    let axis = |a: bool, b: bool| (a as i32 - b as i32) as f32;
    let fwd = axis(
        held(KeyCode::KeyW) || arrow(KeyCode::ArrowUp),
        held(KeyCode::KeyS) || arrow(KeyCode::ArrowDown),
    );
    let side = axis(
        held(KeyCode::KeyD) || arrow(KeyCode::ArrowRight),
        held(KeyCode::KeyA) || arrow(KeyCode::ArrowLeft),
    );
    let turn = axis(held(KeyCode::KeyQ), held(KeyCode::KeyE));
    let zoom = if photo || v.cine.is_some() {
        0.0
    } else {
        scroll.delta.y
    };
    let tilt = axis(
        held(KeyCode::Equal) || zoom > 0.0,
        held(KeyCode::Minus) || zoom < 0.0,
    );
    let alpha = v.acc as f32;
    // A save opened or another region made: walking and riding were in
    // the old world, so the view goes back up.
    if view.world_no != v.world_no {
        if view.mode != ViewMode::Aerial {
            cam.dist = view.aerial_dist;
        }
        view.new_world(v.world_no);
    }
    let was = *t;
    let begin = |view: &mut Viewer| view.blend = Some((was, 0.0));

    // Changing view (Section 61): ` street level (and back up; off a
    // train or bus, steps off beside it); Shift+` rides the nearest train
    // or bus (and from a seat, back up).
    let mut ride = false;
    if pressed(KeyCode::Backquote) {
        match (view.mode, shift) {
            (ViewMode::Ride(_), true) => {
                if let Some((eye, _)) = view.last_seat {
                    cam.focus = eye.with_y(0.0);
                }
                cam.dist = view.aerial_dist;
                view.mode = ViewMode::Aerial;
                begin(&mut view);
            }
            (_, true) => ride = true,
            (ViewMode::Aerial, false) => {
                view.aerial_dist = cam.dist;
                let w = &v.w;
                view.walker = street_view::walker_from_aerial(cam.focus, cam.yaw, |p| {
                    street_view::walk_blocked(w, p)
                });
                view.mode = ViewMode::Street;
                begin(&mut view);
            }
            (ViewMode::Street, false) => {
                cam.focus = view.walker.at;
                cam.yaw = view.walker.yaw;
                cam.dist = view.aerial_dist;
                view.mode = ViewMode::Aerial;
                begin(&mut view);
            }
            (ViewMode::Ride(_), false) => {
                if let Some((eye, f)) = view.last_seat {
                    let w = &v.w;
                    view.walker = street_view::step_off(eye, f, view.look, |p| {
                        street_view::walk_blocked(w, p)
                    });
                }
                view.mode = ViewMode::Street;
                begin(&mut view);
            }
        }
    }
    if ride || view.want_ride {
        let near = match view.mode {
            ViewMode::Street => view.walker.at,
            _ => cam.focus,
        };
        match street_view::nearest_vehicle(&v.w, alpha, near) {
            Some(x) => {
                if view.mode == ViewMode::Aerial {
                    view.aerial_dist = cam.dist;
                }
                view.mode = ViewMode::Ride(x);
                // (The QA start keeps its EC_LOOK.)
                if ride {
                    view.look = street_view::SEAT_LOOK;
                }
                view.want_ride = false;
                begin(&mut view);
            }
            // (The QA start waits for one.)
            None if ride => {
                let m = street_view::nothing_to_ride(&v.w);
                v.msg(m);
            }
            None => {}
        }
    }

    // Alt+V (Section 90): the camera as it is joins the route being made.
    if let Some(now_s) = v.route_req.take() {
        let m = if v.cine.is_some() {
            "Not while a route plays: Alt+Shift+V or Esc stops it".to_string()
        } else if view.mode != ViewMode::Aerial {
            "Camera routes are from above: ` to come back up first".to_string()
        } else {
            let gap = v.route_clock.map_or(0.0, |was| now_s - was);
            if v.route_draft
                .add((cam.focus.x, cam.focus.z), cam.dist, cam.yaw, gap)
            {
                v.route_clock = Some(now_s);
                let r = &v.route_draft;
                format!(
                    "Camera route: key {} at {:.0} s (Alt+V next, Alt+Shift+V preview, Ctrl+Alt+V keep, Alt+Backspace take it back)",
                    r.keys.len(),
                    r.len_s()
                )
            } else {
                format!(
                    "Camera route full: {} keys at most (Ctrl+Alt+V keeps it)",
                    crate::routes::MAX_KEYS
                )
            }
        };
        v.msg(m);
    }
    // A camera route playing (Section 90): it has the camera, from above;
    // with reduced motion it cuts from key to key.
    let playing = v.cine.as_mut().map(|p| {
        p.t += dt;
        (
            p.route.at(p.t, motion.0),
            p.t > p.route.len_s() + ROUTE_END_HOLD_S,
        )
    });
    let cine_was = CINE_PLAYING.load(std::sync::atomic::Ordering::Relaxed);
    match playing {
        Some((Some(k), done)) => {
            if view.mode != ViewMode::Aerial {
                view.mode = ViewMode::Aerial;
                view.blend = None;
            }
            cam.focus = Vec3::new(k.focus.0, 0.0, k.focus.1);
            cam.dist = k.dist;
            cam.yaw = k.yaw;
            if done {
                let m = match v.cine.take() {
                    Some(Playing {
                        saved: Some(_),
                        route,
                        ..
                    }) => format!("{} ended", route.name),
                    _ => "Preview of the camera route ended".to_string(),
                };
                v.msg(m);
            }
        }
        Some((None, _)) => v.cine = None,
        None => {}
    }
    let cine_now = v.cine.is_some();
    if cine_now != cine_was {
        CINE_PLAYING.store(cine_now, std::sync::atomic::Ordering::Relaxed);
    }
    let target = match view.mode {
        ViewMode::Aerial => {
            // (A route playing has the camera; following resumes after.)
            if let Some(p) = follow_target(&v).filter(|_| v.cine.is_none()) {
                let goal = Vec3::new(p.x as f32 / 1000.0, 0.0, -(p.y as f32) / 1000.0);
                let k = (dt * 4.0).min(1.0);
                cam.focus =
                    crate::wildlife_view::follow_step(cam.focus, goal, cam.dist, k, motion.0);
            }
            let pan = cam.dist * 0.8 * dt;
            let (s, c) = cam.yaw.sin_cos();
            let ahead = Vec3::new(-s, 0.0, -c);
            let right = Vec3::new(c, 0.0, -s);
            cam.focus += (ahead * fwd + right * side) * pan;
            cam.yaw += turn * dt * 1.2;
            // (+ and - each apply, as before Section 61.)
            if held(KeyCode::Equal) || zoom > 0.0 {
                cam.dist *= 0.97;
            }
            if held(KeyCode::Minus) || zoom < 0.0 {
                cam.dist *= 1.03;
            }
            // Out far enough to see a whole region of two settlements
            // (Section 52).
            cam.dist = cam.dist.clamp(12.0, 1_500.0);
            street_view::aerial_transform(cam.focus, cam.dist, cam.yaw)
        }
        ViewMode::Street => {
            let w = &v.w;
            view.walker = street_view::walk(view.walker, fwd, side, turn, tilt, shift, dt, |p| {
                street_view::walk_blocked(w, p)
            });
            // The rain, rings and mist are drawn round the walker.
            cam.focus = view.walker.at;
            cam.dist = street_view::NEAR_DIST;
            street_view::walker_transform(&view.walker)
        }
        ViewMode::Ride(x) => {
            view.look =
                (view.look - turn * street_view::TURN_RAD_S * dt).rem_euclid(std::f32::consts::TAU);
            view.look_pitch = (view.look_pitch + tilt * street_view::TILT_RAD_S * dt)
                .clamp(-street_view::TILT_MAX, street_view::TILT_MAX);
            match street_view::seat(&v.w, x, alpha) {
                Some((eye, f)) => {
                    view.last_seat = Some((eye, f));
                    cam.focus = eye.with_y(0.0);
                    cam.dist = street_view::NEAR_DIST;
                    street_view::seat_transform(eye, f, view.look, view.look_pitch)
                }
                None => {
                    // Gone beyond the map (or back in the towns): back up
                    // over where it left.
                    v.msg(match x {
                        street_view::Vehicle::Train(_) => {
                            "The train has gone on beyond the map; back above the line."
                        }
                        street_view::Vehicle::Bus(_) => {
                            "The bus has gone on beyond the map; back above the road."
                        }
                    });
                    if let Some((eye, _)) = view.last_seat {
                        cam.focus = eye.with_y(0.0);
                    }
                    cam.dist = view.aerial_dist;
                    view.mode = ViewMode::Aerial;
                    begin(&mut view);
                    street_view::aerial_transform(cam.focus, cam.dist, cam.yaw)
                }
            }
        }
    };
    *t = match view.blend {
        Some((from, k)) => {
            let k = k + dt / street_view::BLEND_S;
            view.blend = (k < 1.0).then_some((from, k));
            street_view::blend(&from, &target, k)
        }
        None => target,
    };
}

/// The sun by the time of day and the sky by the weather (look only).
#[derive(Component)]
struct Sun;

/// The grass the village stands on.
#[derive(Component)]
struct Ground;

/// Keep the ground under the whole map and everything built beyond it
/// (Section 37: a second village two kilometres west stood over the void),
/// with 300 m to spare. Looks again only when the road network grows.
fn fit_ground(v: Res<Village>, mut seen: Local<usize>, mut q: Query<&mut Transform, With<Ground>>) {
    let n = v.w.graph.nodes.len();
    if n == *seen {
        return;
    }
    *seen = n;
    let (mut x0, mut x1) = (-ec_sim::blank::MAP_HALF_X, ec_sim::blank::MAP_HALF_X);
    let (mut y0, mut y1) = (-ec_sim::blank::MAP_HALF_Y, ec_sim::blank::MAP_HALF_Y);
    for node in &v.w.graph.nodes {
        x0 = x0.min(node.pos.x - 300_000);
        x1 = x1.max(node.pos.x + 300_000);
        y0 = y0.min(node.pos.y - 300_000);
        y1 = y1.max(node.pos.y + 300_000);
    }
    let m = |a: i64| a as f32 / 1000.0;
    for mut t in &mut q {
        t.translation = Vec3::new(m(x0 + x1) / 2.0, -0.15, -m(y0 + y1) / 2.0);
        t.scale = Vec3::new(m(x1 - x0), 1.0, m(y1 - y0));
    }
}

/// The brook a new village starts with: Mill Brook, along the south of the
/// map below the village street, meandering a little (nothing stands in
/// it in either start, so the player decides where to cross it).
fn start_brook() -> Command {
    let m = |x: i64, y: i64| PosMm::new(x * 1000, y * 1000, 0);
    Command::AddBrook {
        name: "Mill Brook".into(),
        points: vec![
            m(-400, -175),
            m(-300, -150),
            m(-200, -140),
            m(-100, -160),
            m(0, -170),
            m(100, -150),
            m(200, -135),
            m(300, -150),
            m(400, -160),
        ],
        width_mm: 2_500,
        bank_mm: 600,
        meadow_mm: 20_000,
        catchment_ha: 1_200,
        fall_mm_per_km: 2_000,
    }
}

/// Keeps the water standing on shaped land in the view (Section 77): rain
/// in hollows and a brook beyond its valley top, one mesh, made again when
/// a level moves 5 cm.
fn standing_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut shown: Query<(&mut StandingVis, &mut Mesh3d, &mut Visibility)>,
) {
    let sig = water_view::standing_sig(&v.w);
    let Ok((mut sv, mut mesh, mut vis)) = shown.single_mut() else {
        let Some(m) = water_view::standing_mesh(&v.w) else {
            return;
        };
        commands.spawn((
            Mesh3d(meshes.add(m)),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::srgba(0.30, 0.42, 0.48, 0.9),
                perceptual_roughness: 0.15,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::default(),
            Visibility::Inherited,
            StandingVis(sig),
            SceneryVis,
        ));
        return;
    };
    if sv.0 == sig {
        return;
    }
    sv.0 = sig;
    match water_view::standing_mesh(&v.w) {
        Some(m) => {
            mesh.0 = meshes.add(m);
            *vis = Visibility::Inherited;
        }
        None => *vis = Visibility::Hidden,
    }
}

/// Keeps the painted ground in the view (Section 82): one mesh, made again
/// when the paint changes.
fn paint_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut shown: Query<(&mut PaintVis, &mut Mesh3d, &mut Visibility)>,
) {
    if !v.is_changed() {
        return;
    }
    let sig = crate::paint_view::sig(&v.w);
    let Ok((mut pv, mut mesh, mut vis)) = shown.single_mut() else {
        let Some(m) = crate::paint_view::mesh(&v.w) else {
            return;
        };
        commands.spawn((
            Mesh3d(meshes.add(m)),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::default(),
            Visibility::Inherited,
            PaintVis(sig),
            SceneryVis,
        ));
        return;
    };
    if pv.0 == sig {
        return;
    }
    pv.0 = sig;
    match crate::paint_view::mesh(&v.w) {
        Some(m) => {
            mesh.0 = meshes.add(m);
            *vis = Visibility::Inherited;
        }
        None => *vis = Visibility::Hidden,
    }
}

/// Keeps the modules on public buildings in the view (Section 83).
fn modules_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut shown: Query<(&mut ModulesVis, &mut Mesh3d, &mut Visibility)>,
) {
    if !v.is_changed() {
        return;
    }
    let sig = crate::paint_view::modules_sig(&v.w);
    let Ok((mut mv, mut mesh, mut vis)) = shown.single_mut() else {
        let Some(m) = crate::paint_view::modules_mesh(&v.w) else {
            return;
        };
        commands.spawn((
            Mesh3d(meshes.add(m)),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::srgb(0.80, 0.79, 0.74),
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::default(),
            Visibility::Inherited,
            ModulesVis(sig),
            SceneryVis,
        ));
        return;
    };
    if mv.0 == sig {
        return;
    }
    mv.0 = sig;
    match crate::paint_view::modules_mesh(&v.w) {
        Some(m) => {
            mesh.0 = meshes.add(m);
            *vis = Visibility::Inherited;
        }
        None => *vis = Visibility::Hidden,
    }
}

/// Keeps each brook's water in the view: a ribbon for the channel, coloured
/// by how full it is, and a wider one over the meadow when it floods.
#[allow(clippy::too_many_arguments)]
fn brook_view(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    v: Res<Village>,
    still: Res<crate::wildlife_view::ReducedMotion>,
    mut shown: Query<(
        Entity,
        &mut BrookVis,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let brooks = &v.w.water.brooks;
    // A still frame keeps its water where it is (as for the rain); with
    // reduced motion (Section 71) it never moves.
    let secs = if still.0 {
        0.0
    } else if v.paused {
        v.w.tick as f64
    } else {
        time.elapsed_secs_f64()
    };
    if shown.iter().count() != brooks.len() * 2 {
        // A new brook or a loaded world: start again.
        for (e, ..) in &shown {
            commands.entity(e).despawn();
        }
        // The moving-water pattern (Section 60), shared by the channels.
        let flow = images.add(wet_view::flow_image());
        for (i, b) in brooks.iter().enumerate() {
            for meadow in [false, true] {
                let (y, colour) = if meadow {
                    (water_view::MEADOW_Y, Color::srgba(0.36, 0.46, 0.52, 0.85))
                } else {
                    (water_view::CHANNEL_Y, water_view::water_colour(b))
                };
                let (mesh, reach) = if meadow {
                    (
                        water_view::meadow_mesh(&v.w, i),
                        water_view::meadow_sig(&v.w, i),
                    )
                } else {
                    (
                        water_view::ribbon(&b.points, b.width_mm as f32 / 2000.0, y),
                        b.width_mm / 2,
                    )
                };
                commands.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: colour,
                        base_color_texture: (!meadow).then(|| flow.clone()),
                        perceptual_roughness: 0.3,
                        alpha_mode: if meadow {
                            AlphaMode::Blend
                        } else {
                            AlphaMode::Opaque
                        },
                        ..default()
                    })),
                    Transform::default(),
                    if meadow && b.depth_mm <= b.bank_mm {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    },
                    BrookVis {
                        brook: i,
                        meadow,
                        reach_mm: reach,
                        shade: water_view::shade(b),
                        flow: -1,
                    },
                    SceneryVis,
                ));
            }
        }
        return;
    }
    for (_, mut bv, mesh, mat, mut vis) in &mut shown {
        let Some(b) = brooks.get(bv.brook) else {
            continue;
        };
        if bv.meadow {
            let over = b.depth_mm > b.bank_mm;
            let want = if over {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *vis != want {
                *vis = want;
            }
            // A new mesh only when the edge of the water moves 20 cm, or a
            // defence is built, taken down, held or over-run.
            let sig = water_view::meadow_sig(&v.w, bv.brook);
            if over && sig != bv.reach_mm {
                if let Some(mut m) = meshes.get_mut(&mesh.0) {
                    *m = water_view::meadow_mesh(&v.w, bv.brook);
                }
                bv.reach_mm = sig;
            }
        } else {
            let shade = water_view::shade(b);
            let offset = wet_view::flow_offset(b.channel_speed_mm_s(), secs);
            let flow = wet_view::flow_step(offset);
            // Only when it shows (a change sends the material to the GPU).
            if shade != bv.shade || flow != bv.flow {
                if let Some(mut m) = mats.get_mut(&mat.0) {
                    m.base_color = water_view::water_colour(b);
                    // The water moves downstream at the brook's own speed.
                    m.uv_transform = wet_view::flow_transform(offset);
                }
                bv.shade = shade;
                bv.flow = flow;
            }
        }
    }
}

/// Keeps the road surfaces and puddles in the view (Section 60): a mesh
/// of the tarmac and one of the gravel, rebuilt when a way changes, that
/// darken and turn glossy as the paving takes up water; and the puddles,
/// which show once the roads are wet and grow as the dips fill.
fn wet_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut roads: ResMut<wet_view::Puddles>,
    mut shown: Query<(
        &mut RoadVis,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let (edges, _, _) = scenery(&v.w);
    let wet = wet_view::shown_wet_pm(&v.w, v.preview_sky);
    let step = wet_view::wet_step(wet);
    roads.refresh(&edges, wet_view::shown_puddle_pm(&v.w, v.preview_sky));
    // The puddles' mesh: by the streets and how full (in twentieths).
    let puddle_sig =
        roads.sig.unwrap_or(0) ^ ((roads.fill * 20.0).round() as u64).wrapping_mul(0x9E37_79B9);
    if shown.is_empty() {
        for p in wet_view::Paving::ALL {
            let (colour, rough) = wet_view::surface_look(p, wet);
            commands.spawn((
                Mesh3d(meshes.add(wet_view::road_mesh(&edges, p))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: colour,
                    perceptual_roughness: rough,
                    ..default()
                })),
                Transform::default(),
                RoadVis {
                    paving: Some(p),
                    sig: wet_view::network_sig(&edges, p),
                    step,
                },
            ));
        }
        commands.spawn((
            Mesh3d(meshes.add(wet_view::puddle_mesh(&roads.dips, roads.fill))),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: Color::srgba(0.30, 0.34, 0.40, 0.85),
                perceptual_roughness: 0.05,
                reflectance: 0.9,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::default(),
            if roads.fill > 0.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            RoadVis {
                paving: None,
                sig: puddle_sig,
                step,
            },
        ));
        return;
    }
    for (mut rv, mesh, mat, mut vis) in &mut shown {
        match rv.paving {
            Some(p) => {
                let s = wet_view::network_sig(&edges, p);
                if s != rv.sig {
                    if let Some(mut m) = meshes.get_mut(&mesh.0) {
                        *m = wet_view::road_mesh(&edges, p);
                    }
                    rv.sig = s;
                }
                if step != rv.step {
                    if let Some(mut m) = mats.get_mut(&mat.0) {
                        let (colour, rough) = wet_view::surface_look(p, wet);
                        m.base_color = colour;
                        m.perceptual_roughness = rough;
                    }
                    rv.step = step;
                }
            }
            None => {
                if puddle_sig != rv.sig {
                    if let Some(mut m) = meshes.get_mut(&mesh.0) {
                        *m = wet_view::puddle_mesh(&roads.dips, roads.fill);
                    }
                    rv.sig = puddle_sig;
                }
                let want = if roads.fill > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *vis != want {
                    *vis = want;
                }
            }
        }
    }
}

/// Keeps each field's crop in the view: a flat patch of its shape,
/// coloured by where the crop is (see `field_view::crop_colour`).
fn field_vis(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    v: Res<Village>,
    mut shown: Query<(
        Entity,
        &mut FieldVis,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let fields = &v.w.farm.fields;
    // Fields that went with their farmyard are not drawn (Section 101).
    let live = (0..fields.len()).filter(|i| v.w.field_live(*i)).count();
    if shown.iter().count() != live * 2 {
        // A new field, one gone, or a loaded world: start again.
        for (e, ..) in &shown {
            commands.entity(e).despawn();
        }
        for (i, f) in fields.iter().enumerate() {
            if !v.w.field_live(i) {
                continue;
            }
            let (colour, shade) =
                sheep_view::pasture_colour(&v.w, i).unwrap_or_else(|| field_view::crop_colour(f));
            commands.spawn((
                Mesh3d(meshes.add(field_view::field_mesh(&f.corners, field_view::FIELD_Y))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: colour,
                    perceptual_roughness: 0.95,
                    ..default()
                })),
                Transform::default(),
                FieldVis {
                    field: i,
                    worked: false,
                    shade,
                },
                SceneryVis,
            ));
            // The squares sown or cut so far in the work under way.
            let done = field_view::worked(f);
            commands.spawn((
                Mesh3d(meshes.add(field_view::squares_mesh(&done, field_view::FIELD_Y + 0.005))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: field_view::worked_colour(f),
                    perceptual_roughness: 0.95,
                    ..default()
                })),
                Transform::default(),
                FieldVis {
                    field: i,
                    worked: true,
                    shade: done.len() as u32,
                },
                SceneryVis,
            ));
        }
        return;
    }
    for (_, mut fv, mesh, mat) in &mut shown {
        let Some(f) = fields.get(fv.field) else {
            continue;
        };
        if fv.worked {
            let done = field_view::worked(f);
            if done.len() as u32 != fv.shade {
                if let Some(mut m) = meshes.get_mut(&mesh.0) {
                    *m = field_view::squares_mesh(&done, field_view::FIELD_Y + 0.005);
                }
                if let Some(mut m) = mats.get_mut(&mat.0) {
                    m.base_color = field_view::worked_colour(f);
                }
                fv.shade = done.len() as u32;
            }
            continue;
        }
        let (colour, shade) = sheep_view::pasture_colour(&v.w, fv.field)
            .unwrap_or_else(|| field_view::crop_colour(f));
        if shade != fv.shade {
            if let Some(mut m) = mats.get_mut(&mat.0) {
                m.base_color = colour;
            }
            fv.shade = shade;
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn weather_view(
    time: Res<Time>,
    v: Res<Village>,
    still: Res<crate::wildlife_view::ReducedMotion>,
    roads: Res<wet_view::Puddles>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut suns: Query<&mut DirectionalLight, With<Sun>>,
    ground: Query<&MeshMaterial3d<StandardMaterial>, With<Ground>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut cams: Query<(Entity, &MainCamera)>,
    mut commands: Commands,
    mut gizmos: Gizmos,
) {
    let look = sky::look(&v.w, v.preview_sky);
    clear.0 = look.clear;
    ambient.brightness = look.ambient;
    for mut s in &mut suns {
        s.illuminance = look.sun_lux;
    }
    for m in &ground {
        // Only when it changes (a change sends the material to the GPU).
        if mats
            .get(&m.0)
            .is_some_and(|mat| mat.base_color != look.ground)
        {
            if let Some(mut mat) = mats.get_mut(&m.0) {
                mat.base_color = look.ground;
            }
        }
    }
    if let Ok((cam, mc)) = cams.single_mut() {
        match look.fog {
            Some((a, b)) => {
                commands.entity(cam).insert(DistanceFog {
                    color: look.clear,
                    falloff: FogFalloff::Linear {
                        start: mc.dist * a,
                        end: mc.dist * b,
                    },
                    ..default()
                });
            }
            None => {
                commands.entity(cam).remove::<DistanceFog>();
            }
        }
        let secs = if still.0 {
            // Reduced motion (Section 71): the rain and its rings stand
            // still.
            0.0
        } else if v.paused {
            // A still frame keeps its rain where it is.
            (v.w.tick % 600) as f32
        } else {
            time.elapsed_secs()
        };
        sky::draw_fall(&mut gizmos, mc.focus, mc.dist, secs, look.sky);
        wet_view::draw_rings(
            &mut gizmos,
            &v.w,
            &roads.dips,
            roads.fill,
            mc.focus,
            mc.dist,
            secs,
            look.sky,
        );
    }
}

fn village_text(w: &SimWorld) -> String {
    let homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    let vacant = w.vacant_homes().len();
    // Village jobs only; posts in the towns are on the cars line.
    let village_jobs = || w.jobs.iter().filter(|j| !w.is_regional_job(j.id));
    let jobs = village_jobs().count();
    let filled = village_jobs().filter(|j| j.holder.is_some()).count();
    let mut s = format!(
        "VILLAGE\nHouseholds {}   residents {}\nHomes {homes} ({vacant} empty)   village jobs {filled}/{jobs} filled\nBuildings {}   roads {}   junctions {}\n",
        w.live_households(),
        w.population(),
        w.buildings
            .len()
            .saturating_sub(1 + w.demolition.gone.len()),
        w.roads.iter().filter(|r| !r.removed).count(),
        w.junctions.junctions.iter().filter(|j| !j.removed).count(),
    );
    // The calendar: the year, its era, and the money prices are in.
    // Unlocks and authenticity (Section 92).
    for l in w.unlock_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    s.push_str(&w.build_speed_line());
    s.push('\n');
    for l in w.calendar_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    s.push_str(&format!(
        "Newcomers: {}{}\n",
        if w.settlement.enabled {
            "welcome (N to stop)"
        } else {
            "not yet invited (press N)"
        },
        w.settlement
            .last_block
            .as_ref()
            .filter(|_| w.settlement.enabled)
            .map(|b| format!("\n  waiting: {b}"))
            .unwrap_or_default()
    ));
    for sh in &w.shops {
        s.push_str(&format!(
            "{}: shelf {} units, sold {}, {} left empty-handed\n",
            sh.name, sh.shelf_units, sh.sales_units, sh.unmet_visits
        ));
    }
    for l in w.parish_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    // Building works under way (Section 54).
    for l in w.projects_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    // Heritage: the buildings' state and their upkeep.
    for l in w.condition_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    for l in folk_ui::village_folk_lines(w) {
        s.push_str(&l);
        s.push('\n');
    }
    if w.life.enabled {
        // (The calendar is on the clock and the head count above.)
        for l in w.life_lines().iter().skip(2) {
            s.push_str(l);
            s.push('\n');
        }
    }
    for l in w
        .region_lines()
        .into_iter()
        .chain(w.conurbation_lines())
        .chain(
            w.community_village_lines()
                .into_iter()
                .map(|l| format!("On the calendar: {l}")),
        )
        .chain(
            (!w.live_conurbations().is_empty())
                .then(|| "Ctrl+F2 name the villages grown together".to_string()),
        )
        .chain(w.weather_lines())
        .chain(w.water_lines())
        .chain(wet_view::panel_lines(w))
        .chain(w.defence_lines())
        .chain(w.winter_lines())
        .chain(w.damage_lines().into_iter().map(|l| format!("Flood: {l}")))
        .chain(w.farm_lines())
        .chain(w.transport_lines())
        .chain(w.regional_lines())
        .chain(w.funeral_lines())
        .chain(w.bus_lines())
        .chain(w.rail_lines())
        .chain(w.contact_lines())
        .chain(w.emergency_lines())
        .chain(w.fire_lines())
        .chain(w.medical_lines())
        .chain(w.utility_lines())
        .chain(w.line_summary_lines())
        .chain(w.wild_lines())
    {
        s.push_str(&l);
        s.push('\n');
    }
    let inv = w.check_invariants();
    s.push_str(&format!(
        "Integrity: {}\n",
        if inv.is_empty() {
            "all checks pass".to_string()
        } else {
            inv.join("; ")
        }
    ));
    s
}

/// F8 on a school: share it with the next village with its own council
/// (10 places), or propose 30 more places (10 for the partner); while one
/// waits, Shift+F8 is the partner's yes and Ctrl+F8 its no.
fn school_share_key(
    w: &mut SimWorld,
    s: ec_sim_core::ids::PlaceId,
    shift: bool,
    ctrl: bool,
) -> String {
    if let Some(i) = w
        .shared
        .expansions
        .iter()
        .position(|x| x.school == s && x.outcome == ec_sim::shared::Outcome::Waiting)
    {
        if !shift && !ctrl {
            return "An expansion waits for the other council: Shift+F8 agrees, Ctrl+F8 declines"
                .into();
        }
        return w
            .submit(Command::DecideSchoolExpansion {
                expansion: i as u32,
                approve: shift,
            })
            .unwrap_or_else(|e| format!("Cannot answer: {e}"));
    }
    let host = w.council_of_place(s);
    let shared_with = w
        .shared
        .agreements
        .iter()
        .find(|a| a.school == s)
        .map(|a| a.partner);
    if let Some(p) = shared_with {
        let partner = w
            .region
            .villages
            .iter()
            .find(|v| w.council_of(v.id) == p)
            .map(|v| v.id);
        return w
            .submit(Command::ProposeSchoolExpansion {
                school: s,
                seats: 30,
                partner,
                partner_seats: 10,
            })
            .unwrap_or_else(|e| format!("Cannot propose it: {e}"));
    }
    let Some(partner) = w
        .region
        .villages
        .iter()
        .find(|v| w.council_of(v.id) != host)
        .map(|v| v.id)
    else {
        return "No other council to share it with: found a village with its own council (F7)"
            .into();
    };
    w.submit(Command::ShareSchool {
        school: s,
        partner,
        seats: 10,
        charge_p: None,
    })
    .unwrap_or_else(|e| format!("Cannot share it: {e}"))
}

/// F8 on a fire station: cover the next village with its own council (it
/// pays 40% of the crew's pay), or, if covered, stop.
fn station_share_key(w: &mut SimWorld, st: ec_sim_core::ids::PlaceId) -> String {
    let host = w.council_of_place(st);
    let covered = w
        .fires
        .stations
        .iter()
        .find(|s| s.place == st)
        .and_then(|s| s.cover.first().map(|c| c.partner));
    let partner = w
        .region
        .villages
        .iter()
        .find(|v| match covered {
            Some(p) => w.council_of(v.id) == p,
            None => w.council_of(v.id) != host,
        })
        .map(|v| v.id);
    let Some(partner) = partner else {
        return "No other council to cover: found a village with its own council (F7)".into();
    };
    w.submit(Command::ShareStation {
        station: st,
        partner,
        share_pct: if covered.is_some() { 0 } else { 40 },
    })
    .unwrap_or_else(|e| format!("Cannot do that: {e}"))
}

/// F11 at a point: the first responder scheme of the nearest village's
/// council, set up or wound up; with Shift, its cover of the other
/// village's council at 40% (again: stop).
fn responders_key(w: &mut SimWorld, at: ec_sim_core::PosMm, shift: bool) -> String {
    let here = w
        .region
        .villages
        .iter()
        .min_by_key(|v| (v.centre.dist_mm(at), v.id))
        .map(|v| v.id)
        .unwrap_or(ec_sim::region::FIRST);
    let council = w.council_of(here);
    let running = w
        .medical
        .schemes
        .iter()
        .find(|s| s.council == council)
        .cloned();
    if !shift {
        return w
            .submit(Command::SetFirstResponders {
                village: here,
                on: running.is_none(),
            })
            .unwrap_or_else(|e| format!("Cannot do that: {e}"));
    }
    let covered = running
        .as_ref()
        .and_then(|s| s.cover.first().map(|c| c.partner));
    let partner = w
        .region
        .villages
        .iter()
        .find(|v| match covered {
            Some(p) => w.council_of(v.id) == p,
            None => w.council_of(v.id) != council,
        })
        .map(|v| v.id);
    let Some(partner) = partner else {
        return "No other council to cover: found a village with its own council (F7)".into();
    };
    w.submit(Command::ShareResponders {
        village: here,
        partner,
        share_pct: if covered.is_some() { 0 } else { 40 },
    })
    .unwrap_or_else(|e| format!("Cannot do that: {e}"))
}

fn building_text(w: &SimWorld, b: u32) -> String {
    let Some(b) = w.buildings.get(b as usize) else {
        return village_text(w);
    };
    let def = w
        .building_defs
        .get(b.id.index())
        .cloned()
        .unwrap_or_default();
    let mut s = format!("BUILDING {}  {}\nDefinition {def}\n", b.id, b.name);
    if let Some(p) = w.packs.pack_of(&def) {
        s.push_str(&format!(
            " from content pack {} v{} by {} ({})\n",
            p.id, p.version, p.author, p.licence
        ));
    }
    if let Some(l) = w.building_village_line(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Its address and raised floor (Section 51).
    s.push_str(&zoning_view::building_lines(w, b.id));
    // Its look (Section 74).
    for l in w.look_lines(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Tucked into a neighbour in freedom mode (Section 75).
    if let Some(l) = w.overlaps_line(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Heritage: when it was built, its condition and its history.
    for l in w.record_lines(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Its water, power and the rest (Section 45).
    for l in w.supply_lines(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    for p in w.places.iter().filter(|p| p.building == b.id) {
        let hh = w
            .households
            .iter()
            .find(|h| h.home == p.id && !h.members.is_empty());
        s.push_str(&format!(
            " {}: {}\n",
            p.name,
            match (p.kind, hh) {
                (PlaceKind::Home, Some(h)) => format!(
                    "{} ({} people){}",
                    h.name,
                    h.members.len(),
                    w.fires
                        .fires
                        .iter()
                        .rfind(|f| f.place == p.id && !f.done)
                        .map(|f| format!("\n  {}", w.fire_line(f)))
                        .unwrap_or_default()
                ),
                (PlaceKind::Home, None) => "empty".into(),
                (PlaceKind::BusStop, _) => format!("\n  {}", w.stop_lines(p.id).join("\n  ")),
                (PlaceKind::Station, _) => {
                    format!("\n  {}", w.rail_station_lines(p.id).join("\n  "))
                }
                (PlaceKind::MetroStation | PlaceKind::TramStop, _) => {
                    format!("\n  {}", w.line_stop_lines(p.id).join("\n  "))
                }
                (PlaceKind::Surgery, _) => {
                    format!("\n  {}", w.surgery_lines(p.id).join("\n  "))
                }
                (PlaceKind::FireStation, _) => {
                    format!("\n  {}", w.station_lines(p.id).join("\n  "))
                }
                _ => {
                    let jobs: Vec<String> = w
                        .jobs
                        .iter()
                        .filter(|j| j.place == p.id)
                        .map(|j| {
                            format!(
                                "{} ({})",
                                j.title,
                                j.holder
                                    .map(|r| w.residents[r.index()].name.clone())
                                    .unwrap_or_else(|| "vacant".into())
                            )
                        })
                        .collect();
                    let mut out = jobs.join(", ");
                    // A church: its funerals and churchyard (heritage).
                    if p.kind == PlaceKind::Church {
                        for l in w.church_lines(p.id) {
                            out.push_str(&format!("\n  {l}"));
                        }
                    }
                    // A school shared with another village (T-08).
                    if p.kind == PlaceKind::School {
                        for l in w.school_share_lines(p.id) {
                            out.push_str(&format!("\n  {l}"));
                        }
                    }
                    out
                }
            }
        ));
    }
    if let Some(l) = w.guards_line(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Modules (Section 83).
    for l in w.module_lines(b.id) {
        s.push_str(&format!(" {l}\n"));
    }
    // Markets and fêtes (Section 68).
    if let Some(venue) = calendar_view::venue_in(w, b.id) {
        for l in calendar_view::panel_lines(w, venue) {
            s.push_str(&format!(" {l}\n"));
        }
    }
    for p in w.places.iter().filter(|p| p.building == b.id) {
        let lines = damage_view::place_lines(w, p.id);
        if !lines.is_empty() {
            s.push_str(&format!(" {} after the flood:\n", p.name));
            for l in lines {
                s.push_str(&l);
                s.push('\n');
            }
        }
    }
    for l in folk_ui::household_lines(w, b.id) {
        s.push_str(&l);
        s.push('\n');
    }
    for p in w.places.iter().filter(|p| p.building == b.id) {
        if let Some(biz) = w.business_at(p.id) {
            for l in w.business_lines(biz) {
                s.push_str(&format!(" {l}\n"));
            }
        }
    }
    let n = folk_ui::people_here(w, b.id).len();
    if n > 0 {
        s.push_str(&format!(" P to look at the {n} people here\n"));
    }
    for a in &b.accesses {
        let a = w.access(*a);
        let joined = w.graph.is_network_node(a.node);
        s.push_str(&format!(
            " {}: {}\n",
            a.label,
            if joined {
                "connected"
            } else {
                "not connected to any road"
            }
        ));
    }
    s
}

fn junction_text(
    w: &SimWorld,
    j: u32,
    arm: usize,
    turn: usize,
    draft: Option<&ec_sim::jedit::JunctionPlan>,
    preview: Option<&(ec_sim_core::Tick, ec_sim::jedit::JunctionPreview)>,
) -> String {
    let Some(jn) = w.junctions.junctions.get(j as usize).filter(|x| !x.removed) else {
        return format!("That junction is gone.\n{}", village_text(w));
    };
    let js = &w.junctions;
    // The draft only shows on its own junction.
    let draft = draft.filter(|d| d.junction == jn.id);
    let mut s = format!(
        "JUNCTION {}  {} arms, {}{}\n",
        jn.id,
        jn.approaches.len(),
        if jn.manual {
            "your controls"
        } else {
            "automatic controls"
        },
        if draft.is_some() {
            "  (DRAFT: * not applied yet)"
        } else {
            ""
        }
    );
    for (i, a) in jn.approaches.iter().enumerate() {
        let ap = js.approach(*a);
        let sign = draft.and_then(|d| d.sign(*a)).unwrap_or(ap.sign);
        let x = js.crossings.iter().find(|x| !x.removed && x.approach == *a);
        let (xing, xdraft) = match x {
            Some(x) => {
                let k = draft.and_then(|d| d.crossing(x.id)).unwrap_or(x.kind);
                (crossing_label(k), k != x.kind)
            }
            None => ("no", false),
        };
        // Section 71: what the lights and the crossing show now, in words.
        let lights_now = w
            .traffic
            .lights(jn.id)
            .map(|l| format!(", lights {} now", l.aspect(*a).label()))
            .unwrap_or_default();
        let walk_now = match x {
            Some(x) if x.kind == CrossingKind::Signal => {
                if w.green_man(jn.id) {
                    " (people may cross now)"
                } else {
                    " (people wait now)"
                }
            }
            _ => "",
        };
        s.push_str(&format!(
            "{} {}: {}{}{lights_now}, {xing} crossing{}{walk_now}\n",
            if i == arm.min(jn.approaches.len() - 1) {
                ">"
            } else {
                " "
            },
            arm_name(w, *a),
            sign.label(),
            if sign != ap.sign { "*" } else { "" },
            if xdraft { "*" } else { "" }
        ));
    }
    if let Some(d) = draft {
        let lit = w.traffic.lights(jn.id).is_some();
        let now = w.junction_plan(jn.id);
        let plan_changed = now
            .as_ref()
            .is_some_and(|p| (p.min_green, p.max_green) != (d.min_green, d.max_green));
        s.push_str(&format!(
            "Traffic lights: {}{}\n",
            if d.lights {
                format!("on, green {} to {} s", d.min_green, d.max_green)
            } else {
                "off".into()
            },
            if d.lights != lit || (d.lights && plan_changed) {
                "*"
            } else {
                ""
            }
        ));
    }
    let mv: Vec<_> = js.live_movements(jn.id).collect();
    let turns = |t: Turn| mv.iter().filter(|m| m.turn == t).count();
    let conflicts = js
        .conflicts
        .iter()
        .filter(|c| js.movements[c.a.index()].junction == jn.id)
        .count();
    s.push_str(&format!(
        "Movements {} ({} left, {} ahead, {} right), {conflicts} pairs that must take turns\n",
        mv.len(),
        turns(Turn::Left),
        turns(Turn::Straight),
        turns(Turn::Right),
    ));
    let is_banned = |m: &ec_sim::geo::Movement| draft.map_or(!m.allowed, |d| d.is_banned(m.id));
    let banned: Vec<String> = mv
        .iter()
        .filter(|m| is_banned(m))
        .map(|m| {
            format!(
                "{} from the {} into the {}{}",
                m.turn.label(),
                compass(js.approach(m.from).dir),
                compass(js.approach(m.to).dir),
                if m.allowed { "*" } else { "" }
            )
        })
        .collect();
    if !banned.is_empty() {
        s.push_str(&format!("Banned turns: {}\n", banned.join(", ")));
    }
    let lifted: Vec<String> = mv
        .iter()
        .filter(|m| !m.allowed && !is_banned(m))
        .map(|m| {
            format!(
                "{} from the {} into the {}*",
                m.turn.label(),
                compass(js.approach(m.from).dir),
                compass(js.approach(m.to).dir)
            )
        })
        .collect();
    if !lifted.is_empty() {
        s.push_str(&format!("Allowed again: {}\n", lifted.join(", ")));
    }
    let sel = jn.approaches[arm.min(jn.approaches.len() - 1)];
    let turns = turns_from(w, jn.id, sel);
    if !turns.is_empty() {
        let list: Vec<String> = turns
            .iter()
            .enumerate()
            .map(|(i, m)| {
                format!(
                    "{}{} into {}{}",
                    if i == turn.min(turns.len() - 1) {
                        ">"
                    } else {
                        ""
                    },
                    m.turn.label(),
                    compass(js.approach(m.to).dir),
                    if is_banned(m) { " (BANNED)" } else { "" }
                )
            })
            .collect();
        s.push_str(&format!("Turns from this arm: {}\n", list.join(", ")));
    }
    // The keys before the long sections, so they stay on screen.
    s.push_str("Tab next arm   G sign   Z crossing   T automatic   L lights   K signal plan\nM pick a turn   Y ban/allow it   Enter apply   Shift+Enter estimate   Esc cancel\nCtrl+Z / Ctrl+Shift+Z undo/redo a junction edit\n");
    if let (Some(_), Some((at, p))) = (draft, preview) {
        s.push_str(&draft_lines(p, *at));
    }
    let edits = w.junction_edit_lines(jn.id);
    for l in edits {
        s.push_str(&l);
        s.push('\n');
    }
    // With a draft open the preview takes the room of the all-time counts.
    let traffic = if draft.is_some() {
        vec![]
    } else {
        w.junction_traffic_lines(jn.id)
    };
    if !traffic.is_empty() {
        s.push_str("Traffic (since the junction was made):\n");
        for l in traffic {
            s.push_str(&l);
            s.push('\n');
        }
    }
    let foot = if draft.is_some() {
        vec![]
    } else {
        w.crossing_lines(jn.id)
    };
    if !foot.is_empty() {
        s.push_str("People on foot:\n");
        for l in foot {
            s.push_str(&l);
            s.push('\n');
        }
    }
    let crashes = w.junction_incident_lines(jn.id);
    if !crashes.is_empty() {
        s.push_str("Collisions here:\n");
        for l in crashes {
            s.push_str(&l);
            s.push('\n');
        }
    }
    if let Some(l) = w.works_price_line() {
        s.push_str(&l);
        s.push('\n');
    }
    s
}

/// The draft's preview in the junction panel.
fn draft_lines(p: &ec_sim::jedit::JunctionPreview, at: ec_sim_core::Tick) -> String {
    let mut s = String::from("DRAFT PREVIEW\n");
    if let Some(r) = &p.refused {
        s.push_str(&format!("Would be refused: {r}\n"));
    }
    let mut section = |head: &str, lines: &[String]| {
        if !lines.is_empty() {
            s.push_str(head);
            s.push_str(&lines.join("; "));
            s.push('\n');
        }
    };
    section("Changes: ", &p.changes);
    section("Movements: ", &p.movements);
    section("On foot: ", &p.crossings);
    section("Drives: ", &p.routes);
    section("Note: ", &p.warnings);
    if let Some(c) = &p.cost {
        s.push_str(&format!("Cost: {c}\n"));
    }
    if let Some(e) = &p.estimate {
        s.push_str(&format!(
            "ESTIMATE, the next {} min of traffic run both ways from {} (people's plans can change):\n  as it is: {}\n  with the draft: {}\n",
            e.minutes,
            ec_sim_core::time::fmt_tick(at),
            e.as_is.line(),
            e.changed.line()
        ));
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn ui(
    mut v: ResMut<Village>,
    view: Res<Viewer>,
    wild: Res<crate::wildlife_view::WildNow>,
    settings: Res<crate::settings::Settings>,
    mut clock: Query<&mut Text, (With<ClockText>, Without<PanelText>, Without<HelpText>)>,
    mut panel: Query<&mut Text, (With<PanelText>, Without<ClockText>, Without<HelpText>)>,
    mut help: Query<&mut Text, (With<HelpText>, Without<ClockText>, Without<PanelText>)>,
) {
    let v = &mut *v;
    let w = &v.w;
    if let Ok(mut t) = clock.single_mut() {
        let speed = if v.paused {
            "PAUSED"
        } else {
            SPEED_NAMES[v.speed]
        };
        let tool = match v.tool {
            Tool::None => "TOOL: none (click to inspect)".to_string(),
            Tool::Paint(k) => format!(
                "TOOL: paint {} (Ctrl+G next; {}; , . width {} m; Alt+click a dab){}",
                ec_sim::ground_paint::MATERIALS[k].name,
                if v.paint_start.is_some() {
                    "click where the band ends, Shift+click a box, Esc drops it"
                } else {
                    "click where it starts"
                },
                v.paint_width / 1000,
                match v.cursor.and_then(|c| v.w.ground_paint_at(c)) {
                    Some(m) => format!("; here: {}", m.name),
                    None => String::new(),
                }
            ),
            Tool::Prop(k) => format!(
                "TOOL: {} facing {} degrees ([ ] turn 15; Ctrl+B next kind; click to place; {})",
                ec_sim::props::KINDS[k].name.to_lowercase(),
                v.prop_deg,
                match v.prop_line {
                    None => format!(
                        "Shift+click to start a line, one every {:.1} m (, . spacing)",
                        v.prop_spacing
                            .unwrap_or_else(|| ec_sim::prop_lines::default_spacing(k as u32))
                            as f64
                            / 1000.0
                    ),
                    Some(_) => "Shift+click where the line ends, Alt+click to bend it, Esc drops it".into(),
                }
            ),
            Tool::Road(k) => format!(
                "TOOL: {}{}{} ({})",
                if v.curve { "curved " } else { "" },
                ROAD_KINDS[k].label(),
                if v.raised { " on a bridge" } else { "" },
                match (v.road_start, v.curve, v.road_bend) {
                    (None, ..) => "click to start",
                    (Some(_), true, None) => "click where it should bend",
                    _ => "click to finish this section, right-click to stop",
                }
            ),
            Tool::Bulldoze => match (v.clear, v.road_start) {
                (None, _) => "TOOL: bulldozer (click a road you built to remove it; Backspace again: clear an area)".to_string(),
                (Some(pick), None) => format!(
                    "TOOL: clear an area of {} (click one corner, then the other; Backspace again: {})",
                    ec_sim::demolition::pick_label(pick),
                    match pick {
                        1 => "roads",
                        2 => "buildings and roads",
                        _ => "the road bulldozer",
                    }
                ),
                (Some(pick), Some(_)) => format!(
                    "TOOL: clear an area of {} (click the other corner; Esc starts again)",
                    ec_sim::demolition::pick_label(pick)
                ),
            },
            Tool::Castle(k) => format!(
                "TOOL: castle, a {} next ({} laid out; 5 next kind, Enter builds)",
                ec_sim::castle::Kind::ALL[k].label(),
                v.castle_draft.len()
            ),
            Tool::Zone(k) => format!(
                "TOOL: zone {} ({}; Shift+Z next kind)",
                ec_sim::zoning::spec(zoning_view::kind(k)).name,
                if v.road_start.is_none() {
                    "click beside a street where the plots go"
                } else {
                    "click where the plots end; Esc starts again"
                }
            ),
            Tool::Rail => format!(
                "TOOL: {}railway{} ({})",
                if v.curve { "curved " } else { "" },
                if v.raised { " on a bridge" } else { "" },
                if v.curve && v.road_bend.is_none() {
                    "click where it should bend"
                } else {
                    "click where the next section ends"
                }
            ),
            Tool::Reserve(k) => format!(
                "TOOL: keep land as {}, {} corners ({}; G next kind)",
                crate::plan_view::kind_of(k).label(),
                v.field_corners.len(),
                if v.field_corners.len() < 3 {
                    "click its corners"
                } else {
                    "click the next corner; Enter or the first corner to finish"
                }
            ),
            Tool::Field => format!(
                "TOOL: field, {} corners ({})",
                v.field_corners.len(),
                if v.field_corners.len() < 3 {
                    "click its corners"
                } else {
                    "click the next corner; Enter or the first corner to finish"
                }
            ),
            Tool::Defence(kind) => format!(
                "TOOL: {}, {:.1} m high, {} points ({})",
                kind.label(),
                v.crest_mm as f64 / 1000.0,
                v.defence_points.len(),
                if v.defence_points.len() < 2 {
                    "click along its line"
                } else {
                    "click the next point; Enter to build, or the first point for a ring"
                }
            ),
            Tool::Building(i) => {
                let facing = match v.ghost {
                    Some(p) if v.face_street => format!(
                        "facing the street, {:.1} m back ({})",
                        v.setback_mm as f64 / 1000.0,
                        placing::heading_words(placing::heading_of(p.face))
                    ),
                    _ => placing::heading_words(v.heading),
                };
                let held = if v.just_placed.is_some() {
                    "\nJust placed: Alt+arrows nudge it, , . turn it, Ctrl+Z take it back"
                } else if v.pin.is_some() {
                    "\nHeld where nudged (Esc lets go)"
                } else {
                    ""
                };
                format!(
                    "TOOL: {} ({}x{} m, {facing}){}{}{held}",
                    v.defs[i].name,
                    v.defs[i].width_mm / 1000,
                    v.defs[i].depth_mm / 1000,
                    match (v.free, v.grid) {
                        (true, _) => ", freedom mode",
                        (false, true) => "",
                        (false, false) => ", grid off",
                    },
                    match (
                        v.mirror,
                        placing_id(v, i).ends_with(ec_sim::looks::MIRRORED)
                    ) {
                        (true, true) => ", mirrored",
                        (true, false) => ", the same both ways round",
                        _ => "",
                    },
                )
            }
        };
        // Favourites (Section 86): the group in use, with a tool in hand
        // that can be kept in it.
        let tool = if fav_item(&v).is_some() || v.fav_naming.is_some() {
            format!(
                "{tool}\nFAVOURITES: {}{} (Alt+F keep/drop, Alt+Shift+F next, Ctrl+Alt+F group)",
                fav_line(&v),
                v.fav_naming
                    .as_ref()
                    .map_or(String::new(), |t| format!("; naming: {t}_"))
            )
        } else {
            tool
        };
        let pv = match &v.preview {
            Some(Ok(m)) => format!("\nOK: {m}"),
            Some(Err(e)) => format!("\nCannot build: {e}"),
            // Pointing at a road with no tool: its surface and gritting.
            None if v.tool == Tool::None => v
                .cursor
                .and_then(|c| nearest_road(w, c))
                .and_then(|r| {
                    w.road_winter_line(r)
                        .map(|l| format!("\n{}: {l}", w.roads[r.index()].name))
                })
                .unwrap_or_default(),
            None => String::new(),
        };
        let season = if w.life.enabled {
            format!(
                "   {}",
                w.date_label(w.tick / ec_sim_core::TICKS_PER_DAY + 1)
            )
        } else {
            String::new()
        };
        let playtest = v
            .recording
            .as_ref()
            .map(|r| {
                format!(
                    "\nPLAYTEST ({}): F10 writes the session record",
                    r.session.preset.label()
                )
            })
            .unwrap_or_default();
        let wx = sky::clock_line(w, v.preview_sky) + &wet_view::roads_words(w, v.preview_sky);
        // Walking or riding (Section 61): what one is doing and the keys,
        // above the tool's own line (clicks still use the tool).
        let mode = match view.mode {
            ViewMode::Aerial => String::new(),
            ViewMode::Street => street_view::mode_help(view.mode).to_string(),
            ViewMode::Ride(x) => format!(
                "{}\n{}",
                street_view::ride_line(w, x),
                street_view::mode_help(view.mode)
            ),
        };
        // Section 64: where the followed animals are, from here.
        let mut mode = mode;
        for l in crate::wildlife_view::whereabouts_lines(w, wild.eye, &wild.view) {
            mode.push('\n');
            mode.push_str(&l);
        }
        let tool = match (mode.is_empty(), tool.is_empty()) {
            (true, _) => tool,
            (false, true) => mode,
            (false, false) => format!("{mode}\n{tool}"),
        };
        t.0 = format!(
            "{}{season}{wx}   speed {speed}{playtest}\n{PLACEHOLDER_BANNER}\n{tool}{pv}",
            fmt_tick(w.tick)
        );
    }
    if let Ok(mut t) = panel.single_mut() {
        let mut s = match v.inspect {
            Inspect::Village => match &v.metro_naming {
                Some((id, text)) => format!(
                    "Naming {}: {text}_\n(Enter keeps it, Esc lets it go)\n{}",
                    w.conurbation_name(*id),
                    village_text(w)
                ),
                None => village_text(w),
            },
            Inspect::Building(b) => {
                building_text(w, b)
                    + &looks_view::draft_text(w, BuildingId(b), v.look_draft.as_ref())
                    + &works_view::works_text(w, BuildingId(b), v.works_draft.as_ref())
            }
            Inspect::Resident(r) => {
                let mut s = folk_ui::person_text(w, ResidentId(r));
                if w.is_watched(ResidentId(r)) {
                    s.push_str("WATCHED (Shift+F to stop)\n");
                    // The panel already lists today's plan above, so
                    // only the position lines are added here.
                    for l in w
                        .watch_detail(ResidentId(r))
                        .iter()
                        .skip(2)
                        .take_while(|l| !l.starts_with("Today ("))
                    {
                        s.push_str(l);
                        s.push('\n');
                    }
                } else {
                    s.push_str("Shift+F watch in full detail\n");
                }
                s.push_str(if v.people_of.is_some() {
                    "P next person here\n"
                } else {
                    "P next in the household\n"
                });
                s
            }
            Inspect::Junction(j) => {
                junction_text(w, j, v.arm, v.turn, v.jdraft.as_ref(), v.jpreview.as_ref())
            }
            Inspect::Delivery(sid) => delivery_text(w, sid),
            Inspect::Field(i) => {
                field_view::field_text(w, i as usize) + &sheep_view::flock_text(w, i as usize)
            }
            Inspect::Animal(a) => animal_text(w, a, v.naming.as_ref()),
            Inspect::Journal => journal_text(w, v.journal_at),
            Inspect::Prop(p) => crate::prop_view::prop_text(w, p),
            Inspect::Way(e) => {
                let mut t = way_text(w, e);
                if let Some(r) = street_of_way(w, e) {
                    t.push_str(&crate::road_view::designer_line(w, r, v.road_part));
                    t.push('\n');
                }
                t
            }
            Inspect::Switch => switch_text(v.mode_preview.as_ref()),
            Inspect::Plan => match &v.planning {
                Some(ui) => crate::plan_view::panel_text(w, ui),
                None => village_text(w),
            },
            Inspect::Castle(k) => castle_view::castle_text(
                w,
                k,
                v.castle_plan.as_ref().map(|(p, n)| (p, *n)),
                v.castle_use.as_ref(),
            ),
            Inspect::Plot(z, p) => {
                let naming = v
                    .street_naming
                    .as_ref()
                    .filter(|(n, _)| *n == z)
                    .map(|(_, t)| t.as_str());
                let mut s = zoning_view::zone_text(w, z, p, naming);
                for h in w.parcel_history(z as usize, p as usize) {
                    s.push_str(&format!("Plot: {h}\n"));
                }
                s.push_str("0 divide this plot in half, Shift+0 join it with one beside it\n");
                s
            }
        };
        s.push_str("\nMessages:\n");
        for m in &v.messages {
            s.push_str(&format!(" {m}\n"));
        }
        if let Some(rec) = v.recording.as_mut() {
            let wall = rec.wall();
            rec.session.saw_panel(&v.w, wall, &s);
        }
        t.0 = s;
    }
    if let Ok(mut t) = help.single_mut() {
        t.0 = crate::settings::help_head(&settings.prefs.keys) + "BUILD A VILLAGE\nR road tool (again: street,\n  footpath, service lane)\nC curved road on/off\nV bridge on/off\nShift+R railway: click where the\n  line goes next (C curve, V bridge)\nB building tool (again: next type)\nShift+B use the content packs in\n  the packs folder (their buildings\n  join the B list)\nX turn building a quarter; , . a\n  degree (Shift: 15); / face the\n  street, ; ' its setback\nAlt+arrows nudge 10 cm (Shift: 1 m);\n  just placed: nudges and turns\n  move it; Backslash 1 m grid\nShift+Backslash freedom mode: walls\n  may tuck 1 m into a neighbour's\n  (doors and streets still checked)\nCtrl+Z undo, Ctrl+Shift+Z redo\n  (while paused: time moving on\n  ends the undo history)\nEsc/right-click stop\nBackspace bulldozer (remove a road;\n  again: clear an area of buildings,\n  roads, both, props or everything:\n  click two corners)\nCtrl+Backspace on a building: demolish\n  it (empty homes, shops, pubs,\n  workshops, carriers' yards, post\n  offices, churches without graves,\n  schools, surgeries, fire stations\n  (engine in), stations and stops\n  (none due, nobody waiting; a\n  line shortens, or closes at one\n  stop): a business\n  closes, staff paid and laid off;\n  pupils and patients look again)\nH field: click its corners near a\n  farmyard, Enter to finish\nField: G grass/arable, K buy ewes,\n  M move the flock there\nJ flood wall (again: bank): click\n  its line, Enter; [ ] lower/raise\nU flood guards on the building\nShift+U the council buys its\n  empty homes for social rent\nCtrl+U its council: Affordable\n  Rent or social rent on new lets\n  (Ctrl+Shift+U: homelessness\n  prevention service on/off)\nN newcomers welcome / closed\nShift+N shut the county road for\n  a day (again: open it)\nClick (no tool) inspect a building,\n  person, animal, handcart,\n  junction or street\nP people in a building / family\nF follow the person, animal or\n  handcart\n  (a person is watched: panning\n  away keeps them on the watch list)\nShift+F watch the person only\n  (again: stop watching)\nI the delivery for a shop or yard\nJunction: Tab arm, G sign,\n  Z crossing, T automatic,\n  L lights, K plan, M turn,\n  Y ban/allow turn: a draft;\n  Enter applies it, Shift+Enter\n  estimates it, Esc drops it;\n  Ctrl+Z undoes a junction edit\nO sky preview (look only)\nShift+O hold the weather / let go\nF6 grit the road you point at\n  (again: take it off the route)\nCtrl+F6 collisions shown: standard\n  or gentle (no falls; anyone lying\n  under a blanket)\nF7 found a new village here, with\n  its own council (Shift: looked\n  after by the first village's)\nF8 on a school: share 10 places\n  with the other village; again:\n  propose 30 more (Shift+F8 its\n  council agrees, Ctrl+F8 declines)\nF8 on a fire station: cover the\n  other village (it pays 40%);\n  again: stop\nF11 first responders for the\n  village you point at (again:\n  wind up); Shift+F11 they cover\n  the other village (it pays 40%)\nF12 on a metro station or tram\n  stop: add it to a new line;\n  Ctrl+F12 opens the line;\n  Shift+F12 stops it 30 min\n  (again: restarts it)\nF3 on a building: what a delegate\n  would do for its council (again:\n  hand it over, or take it back);\n  Shift+F3 approve the oldest\n  request, Ctrl+F3 decline it\nAnimal (out at night): Enter name\n  it, T follow in the journal,\n  Shift+T forget it\nF4 wildlife journal (PageUp/\n  PageDown choose, Enter open)\n  Shift+F4 journal notes on/off\n  (each note shown as it comes)\nCtrl+F4 text size: normal,\n  larger, largest\nCtrl+Shift+F4 reduced motion: the\n  camera following holds still and\n  moves in one cut\nWild animals: drawn as themselves\n  close up, as markers further up,\n  as counts from far up; named ones\n  always with their name, and a\n  pin where each followed one was\n  last seen; at street level the\n  clock says where they are\nF1 who pays for public works:\n  Creative or Management (a preview\n  first; F1 again to switch)\n5 castle tool (again: keep, tower,\n  wall, gatehouse, hall,\n  battlements); [ ] height, Shift+\n  [ ] width; Enter builds (joined\n  to a castle: adds to it)\nCastle: 5 draft a restoration plan\n  (again: the next), Shift+5 begin\n  it (Ctrl: at once, Creative)\nShift+Z zone a street's frontage\n  (again: terraced, Georgian, semi-\n  detached, detached): click beside\n  the street, then where it ends\nPlot: Enter build its house,\n  Shift+Enter every free plot, Tab\n  build as homes are wanted, F2\n  name the street, Shift+Backspace\n  unzone\nHouse on a plot: 6 draft a rear\n  extension (again: deeper), 7 a\n  shop below (again: move them out\n  instead), 8 begin the works\n  (Ctrl+8: the delegate decides;\n  Alt+8 gives it that power),\n  9 pause/resume, Shift+9 cancel,\n  Shift+8 finish it at once\n  (Creative); a site shows its\n  scaffold, kit and builders\n0 divide a plot in half, Shift+0\n  join it with one beside it\nPageUp/PageDown raise or lower a\n  building's ground floor 15 cm\nBuilding's look: Insert the part\n  (door, windows, walls, roof),\n  Home/Shift+Home its colour, End\n  paint it (Ctrl+End: though it is\n  protected), Shift+End protect it\n  (again: lift the protection)\nShift+Insert (building tool): build\n  it mirrored (again: as drawn)\nCtrl+Insert on a building: rebuild\n  it as another like it inside (again:\n  the next); Ctrl+Shift+Insert this\n  one, Alt+Insert every one like it\n  within 100 m (its people stay)\nCtrl+B props tool (again: bench,\n  bin, planter, fingerpost, fence,\n  lamp, bollard, picnic table, tree,\n  hedge); [ ] turn it 15 degrees;\n  Shift+click a line's ends (Alt+\n  click bends it), , . its spacing\nProp (click it): Alt+arrows move\n  50 cm (Shift: 10 cm), [ ] turn,\n  Ctrl+Backspace take it away\nFence panel: Alt+H cut a 13 cm\n  hedgehog gap (again: fill it);\n  house: Alt+Shift+H fence its\n  street's back gardens, a gap in\n  each (hedgehogs pass only by\n  gaps; hedges let them through)\nSchool, surgery or fire station:\n  Alt+M build a module behind it\n  (classroom block, consulting\n  room, crew room; up to 3), Alt+\n  Shift+M take the last one off\nAlt+I eyedropper: on a building or\n  prop clicked (or painted ground\n  pointed at), take up another\n  like it: type, mirroring, turn\n  and colours\nAlt+P photo of the view (dated,\n  kept with where you stood; at\n  street level a panorama all the\n  way round);\n  Alt+Shift+P back to a place\n  photographed, old photo beside\n  the view now; Ctrl+Alt+P\n  another from that spot\nAlt+F1 unlocks: everything at once\n  or as the village grows (school at\n  50 residents, fire station at 150,\n  stations at 400)\nAlt+Shift+F1 building works: real\n  days, a quarter of them, or at\n  once (same cost, same homes)\nAlt+F5 export statistics (dated,\n  with units and fidelity) to the\n  stats folder beside the saves;\n  Alt+Shift+F5 which: all,\n  population, economy, transport\nAlt+V camera route: add the view as\n  a key (timed by the pause since the\n  last); Alt+Backspace take it back;\n  Alt+Shift+V preview (again or Esc:\n  stop); Ctrl+Alt+V keep it; Ctrl+\n  Alt+Shift+V play kept routes in\n  turn (reduced motion: cuts)\nAlt+F keep the building, prop or\n  paint in hand in your favourites\n  (again: drop it); Alt+Shift+F\n  take up the next (ones not\n  installed now are passed over);\n  Ctrl+Alt+F next group, Ctrl+Alt+\n  Shift+F name it (kept between\n  games, beside the settings)\nCtrl+G paint the ground (again:\n  grass, mud, gravel, paving, brick,\n  cobbles, natural ground to lift\n  it): click, then click where the\n  band ends (Shift: a box); Alt+\n  click a dab; , . its width\nStreet (click beside it): Tab the\n  part of its cross-section (lanes,\n  pavements, verges, cycle lanes,\n  parking, trees, median, surface,\n  lines); PageUp/PageDown change it\nShift+F10 (a region started with\n  --region SEED): the next seed's\n  region, until you change this one\nSpace pause   1-4 speed\nWASD pan  Q/E rotate  wheel zoom\n` street level: walk at eye height\n  (again: back up)\nShift+` ride the nearest train or\n  bus from a window seat\nF5 save   F9 load (a damaged save\n  is recovered)   Shift+F9 the\n  newest autosave (one a day, 03:00)\n\nHow it works: the white ball in the\neast is the road to the region. New\nhouseholds arrive there on their\nown, on foot or in their own cars,\nfor an empty home they can reach.\nFront doors need a street within\n25 m. A shop's goods-in (orange)\nneeds a cart way behind it. A\nparish church holds the funerals;\nclick it to see its churchyard.";
    }
}

/// Where the game looks for content packs: EC_PACKS, else `packs` in the
/// folder the game runs from.
fn packs_dir() -> std::path::PathBuf {
    std::env::var("EC_PACKS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("packs"))
}

/// Use every `.ecpack` in `dir`, in name order (Shift+B). Each pack is
/// read whole and used or refused whole; what each one did is said.
fn use_packs(w: &mut SimWorld, dir: &std::path::Path) -> Vec<String> {
    let mut files: Vec<std::path::PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "ecpack"))
            .collect(),
        Err(_) => {
            return vec![format!(
                "No packs folder at {}: put .ecpack files there (see packs/almshouses.ecpack)",
                dir.display()
            )]
        }
    };
    files.sort();
    if files.is_empty() {
        return vec![format!("No .ecpack files in {}", dir.display())];
    }
    let mut said = Vec::new();
    for f in files {
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let text = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                said.push(format!("{name}: cannot read it: {e}"));
                continue;
            }
        };
        // A pack already in use at this version is left as it is.
        let in_use = ec_sim::packs::check(&text, &[]).ok().is_some_and(|p| {
            w.packs
                .list
                .iter()
                .any(|q| q.id == p.id && q.version == p.version && q.text == text)
        });
        if in_use {
            said.push(format!("{name}: already in use"));
            continue;
        }
        said.push(match w.submit(Command::UsePack { text }) {
            Ok(m) => format!("{name}: {m}"),
            Err(m) => format!("{name}: {m}"),
        });
    }
    said
}

/// Following a person watches them (T-16): what F says. A watch the sim
/// refuses (the list is full) is said, so the player knows panning away
/// will not keep this person on the list.
fn follow_watch(w: &mut SimWorld, rid: ResidentId) -> String {
    if w.is_watched(rid) {
        return "Following (F again, or pan, to stop)".into();
    }
    match w.submit(Command::Watch { resident: rid }) {
        Ok(_) => "Following and watching (F again, or pan, to stop)".into(),
        Err(e) => format!("Following, but not watching: {e}. F again, or pan, to stop"),
    }
}

#[cfg(test)]
mod follow_tests {
    use super::*;
    use ec_sim::town::{build_town, Mix};

    /// Codex review of PR 45: F on a ninth person said nothing of the
    /// refused watch.
    #[test]
    fn following_a_ninth_person_says_they_are_not_watched() {
        let (mut w, _) = build_town(0xEC42_0F01, 12, Mix::Village, 6);
        let people: Vec<ResidentId> = w.residents.iter().map(|r| r.id).take(9).collect();
        assert_eq!(people.len(), 9);
        for r in &people[..8] {
            w.submit(Command::Watch { resident: *r }).unwrap();
        }
        let said = follow_watch(&mut w, people[8]);
        assert!(!w.is_watched(people[8]));
        assert!(
            said.contains("not watching") && said.contains("at most 8"),
            "{said}"
        );
        // A ninth is watched once a place is free, and following says so.
        w.submit(Command::Unwatch {
            resident: people[0],
        })
        .unwrap();
        let said = follow_watch(&mut w, people[8]);
        assert!(w.is_watched(people[8]), "{said}");
        assert!(said.contains("watching"), "{said}");
    }
}

#[cfg(test)]
mod packs_tests {
    use super::*;

    /// Shift+B: every pack in the folder is used or refused, and said.
    #[test]
    fn using_the_packs_folder_says_what_each_pack_did() {
        let dir = std::env::temp_dir().join(format!("ec_game_packs_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = include_str!("../../../packs/almshouses.ecpack");
        std::fs::write(dir.join("a_good.ecpack"), good).unwrap();
        std::fs::write(dir.join("b_bad.ecpack"), "ecpack 2\npack custom.x\n").unwrap();
        std::fs::write(dir.join("notes.txt"), "not a pack").unwrap();
        let mut w = SimWorld::blank(3);
        let said = use_packs(&mut w, &dir);
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(
            said[0].starts_with("a_good.ecpack: using custom.almshouses"),
            "{said:?}"
        );
        assert!(said[1].contains("format 2 is newer"), "{said:?}");
        assert_eq!(w.all_defs().len(), content::catalogue().len() + 3);
        // Again: the pack in use is left as it is.
        let again = use_packs(&mut w, &dir);
        assert!(again[0].ends_with("already in use"), "{again:?}");
        assert_eq!(w.packs.list.len(), 1);
        let none = use_packs(&mut w, &dir.join("missing"));
        assert!(none[0].starts_with("No packs folder"), "{none:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod utilities_tests {
    use super::*;
    use ec_sim::utilities::Utility;
    use ec_sim::utilities_report::{street_of, with_utilities};

    /// Section 45: the panels say where a building's supply comes from,
    /// and which fault has cut it and how the mending is going.
    #[test]
    fn the_panels_show_the_supply_and_the_fault_cutting_it() {
        let p = with_utilities(ec_sim::paired::village());
        let mut w = p.w;
        let shop = w.shops[p.shop.index()].place;
        let b = w.place(shop).building;
        let text = building_text(&w, b.0);
        assert!(
            text.contains("Supply: water, sewer, power, gas and broadband from"),
            "{text}"
        );
        assert!(village_text(&w).contains("Utilities: 27 buildings on"));
        let e = street_of(&w, b).unwrap();
        w.submit(Command::BreakMain {
            utility: Utility::Water,
            edge: e,
        })
        .unwrap();
        let text = building_text(&w, b.0);
        assert!(text.contains("No water since"), "{text}");
        assert!(text.contains("not told yet"), "{text}");
        assert!(village_text(&w).contains("burst water main on"));
    }
}

#[cfg(test)]
mod lines_tests {
    use super::*;
    use ec_sim::lines_report::transit_city;

    /// Section 46: a station's panel gives its line, departures and
    /// changes; F12 makes a line stop by stop; Shift+F12 stops and
    /// restarts the line through a stop.
    #[test]
    fn stops_show_their_lines_and_the_line_keys_work() {
        let t = transit_city();
        let mut w = t.p.w.clone();
        let b = w.place(t.spine_north).building;
        let text = building_text(&w, b.0);
        assert!(text.contains("Westworks line (metro)"), "{text}");
        assert!(text.contains("Change for the Northfield line"), "{text}");
        assert!(village_text(&w).contains("Northfield line (tram)"));
        // Stops chosen in another world (before a load) are not used.
        let mut pending = vec![PlaceId(u32::MAX - 1), t.westworks];
        let m = line_key(&mut w, &mut pending, None, false, true);
        assert!(m.starts_with("Choose at least two"), "{m}");
        let mut pending = Vec::new();
        let m = line_key(&mut w, &mut pending, Some(t.market), false, false);
        assert!(m.starts_with("New line: Market station (1 stop)"), "{m}");
        let m = line_key(&mut w, &mut pending, Some(t.spine_north), false, false);
        assert!(m.contains("(2 stops)"), "{m}");
        // Both are on the Westworks line already.
        let m = line_key(&mut w, &mut pending, None, false, true);
        assert!(
            m.starts_with("Not opened:") && m.contains("already serves"),
            "{m}"
        );
        assert!(pending.is_empty());
        let m = line_key(&mut w, &mut pending, Some(t.market), true, false);
        assert!(m.contains("suspended for 30 minutes"), "{m}");
        let m = line_key(&mut w, &mut pending, Some(t.market), true, false);
        assert!(m.contains("running again"), "{m}");
    }
}

/// Section 57: switching who pays for public works through a preview.
#[cfg(test)]
mod switch_tests {
    use super::*;
    use ec_sim::playtest::Preset;
    use ec_sim::works::WorksMode;

    fn press(key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        k.press(key);
        k
    }

    /// Section 57 (T-11 G3): F1 previews the switch to Management, Esc keeps
    /// Creative, F1 twice switches exactly as previewed; if the figures
    /// change in between, the new preview is shown instead of switching.
    #[test]
    fn switching_who_pays_shows_a_preview_first_and_does_what_it_showed() {
        let w = ec_sim::t11g3::start(Preset::Creative).0.w;
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.tool = Tool::None;
        switch_keys(&press(KeyCode::F1), &mut v);
        assert_eq!(v.inspect, Inspect::Switch);
        let p = v.mode_preview.clone().expect("a preview");
        assert_eq!(v.w.works.mode, WorksMode::Creative, "nothing switched yet");
        let text = switch_text(v.mode_preview.as_ref());
        assert!(text.contains("Once only:"), "{text}");
        assert!(text.contains("F1 again to switch"), "{text}");
        switch_keys(&press(KeyCode::Escape), &mut v);
        assert_eq!(v.inspect, Inspect::Village);
        assert_eq!(v.w.works.mode, WorksMode::Creative, "Esc keeps Creative");
        // The figures change between the preview and F1 again: shown anew.
        switch_keys(&press(KeyCode::F1), &mut v);
        v.w.submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: PosMm::new(140_000, 6_000, 0),
            rot: 0,
        })
        .expect("a cottage (its builder pays the parish a levy)");
        switch_keys(&press(KeyCode::F1), &mut v);
        assert_eq!(v.w.works.mode, WorksMode::Creative, "not switched");
        assert_eq!(v.inspect, Inspect::Switch);
        assert!(v.messages.iter().any(|m| m.contains("figures changed")));
        let p2 = v.mode_preview.clone().expect("the new preview");
        assert!(!p2.same_as(&p));
        // F1 again: switched, exactly as previewed.
        switch_keys(&press(KeyCode::F1), &mut v);
        assert_eq!(v.w.works.mode, WorksMode::Management);
        assert_eq!(v.w.state_hash(), p2.after_hash);
        assert_eq!(v.inspect, Inspect::Village);
        assert!(
            v.messages.iter().any(|m| m.contains("  Switched: ")),
            "{:?}",
            v.messages
        );
        assert!(v.w.check_invariants().is_empty());
    }

    /// Review finding: Esc on the preview also let go of the road being
    /// drawn (the general Esc ran too). It closes the preview only.
    #[test]
    fn esc_on_the_preview_closes_it_and_nothing_else() {
        let w = ec_sim::t11g3::start(Preset::Creative).0.w;
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.tool = Tool::Road(0);
        v.road_start = Some(PosMm::new(150_000, 0, 0));
        switch_keys(&press(KeyCode::F1), &mut v);
        assert_eq!(v.inspect, Inspect::Switch);
        // The order the game runs them in.
        escape_keys(true, false, &mut v);
        switch_keys(&press(KeyCode::Escape), &mut v);
        assert_eq!(v.inspect, Inspect::Village, "the preview is closed");
        assert!(v.tool == Tool::Road(0), "the tool is kept");
        assert!(v.road_start.is_some(), "the road's start is kept");
    }
}

#[cfg(test)]
mod way_tests {
    use super::*;
    use ec_sim::redevelop_report::street_world;

    /// Section 56: a click beside a street opens its panel; review finding:
    /// a way that is not there (a QA variable, a stale id) does not panic.
    #[test]
    fn a_click_beside_a_street_opens_its_panel_and_a_missing_way_says_so() {
        let w = street_world();
        let ed = w
            .graph
            .edges
            .iter()
            .find(|e| !e.removed && e.road.is_some())
            .expect("a street")
            .clone();
        let (a, b) = (w.graph.node(ed.a).pos, w.graph.node(ed.b).pos);
        let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.tool = Tool::None;
        pick(&mut v, mid);
        // Something else may lie on the street's line (a plot, a person);
        // a street is picked when nothing else is.
        if let Inspect::Way(e) = v.inspect {
            let t = way_text(&v.w, e);
            assert!(t.contains(" m long"), "{t}");
        }
        let t = way_text(&v.w, 99_999);
        assert!(t.starts_with("That way is not there now."), "{t}");
    }
}

/// Section 56: T-34 at G3, the wildlife journal in the game, by keyboard,
/// through a save and a reload.
#[cfg(test)]
mod journal_ui_tests {
    use super::*;
    use ec_sim::wildlife::Species;
    use ec_sim::wildlife_report::{village, WILD_SEED};

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    /// Run on until one more animal of `kind` that is not in the journal is
    /// out; its id.
    fn next_out(v: &mut Village, kind: Species) -> u32 {
        let end = v.w.tick + 30 * 86_400;
        loop {
            let t = v.w.tick;
            let hit =
                v.w.wild_visible(t)
                    .into_iter()
                    .find(|(id, sp, _)| *sp == kind && v.w.journal_entry(*id).is_none());
            if let Some((id, _, _)) = hit {
                return id.0;
            }
            assert!(t < end, "no {kind:?} came out");
            v.w.run_until(t + 600);
        }
    }

    /// Review finding: Enter in the journal promised the camera would go to
    /// where the animal was last seen, but it moved only for an animal out
    /// at that moment.
    #[test]
    fn opened_from_the_journal_at_home_the_camera_goes_to_its_home() {
        let (w, _) = village(WILD_SEED);
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.tool = Tool::None;
        let hog = next_out(&mut v, Species::Hedgehog);
        name_animal(&mut v.w, hog, "Spike");
        // On until it has gone home.
        let end = v.w.tick + 3 * 86_400;
        while !matches!(
            v.w.animal_seen(AnimalId(hog), v.w.tick),
            ec_sim::wildlife::Seen::Home { .. }
        ) {
            assert!(v.w.tick < end, "Spike never went home");
            let t = v.w.tick;
            v.w.run_until(t + 600);
        }
        let home = v.w.animal(AnimalId(hog)).expect("Spike").home;
        let den = v.w.wildlife.homes[home as usize].pos;
        animal_keys(&keys(&[], KeyCode::F4), &mut v);
        animal_keys(&keys(&[], KeyCode::Enter), &mut v);
        assert_eq!(v.inspect, Inspect::Animal(hog));
        assert_eq!(follow_target(&v), Some(den), "the camera goes to its nest");
    }

    #[test]
    fn two_foxes_a_hedgehog_and_a_badger_named_renamed_found_and_kept_through_a_reload() {
        let (w, _) = village(WILD_SEED);
        let d = std::env::temp_dir().join(format!("ec_journal_ui_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut v = Village::fresh(w, d.clone());
        v.tool = Tool::None;
        // Named as each comes out: two foxes given the same name.
        let fox1 = next_out(&mut v, Species::Fox);
        assert!(name_animal(&mut v.w, fox1, "Rusty").contains("Rusty"));
        let fox2 = next_out(&mut v, Species::Fox);
        let said = name_animal(&mut v.w, fox2, "Rusty");
        assert!(
            said.contains("another animal is called Rusty too"),
            "{said}"
        );
        let hog = next_out(&mut v, Species::Hedgehog);
        name_animal(&mut v.w, hog, "Spike");
        let badger = next_out(&mut v, Species::Badger);
        name_animal(&mut v.w, badger, "Brock");
        // The journal: by keyboard, the second fox chosen and opened.
        animal_keys(&keys(&[], KeyCode::F4), &mut v);
        assert_eq!(v.inspect, Inspect::Journal);
        let j = journal_text(&v.w, v.journal_at);
        assert!(
            j.starts_with("Wildlife journal: 4 animals, 4 followed"),
            "{j}"
        );
        assert!(j.contains("> Rusty fox"), "the first is chosen: {j}");
        animal_keys(&keys(&[], KeyCode::PageDown), &mut v);
        assert_eq!(v.journal_at, 1);
        animal_keys(&keys(&[], KeyCode::Enter), &mut v);
        assert_eq!(v.inspect, Inspect::Animal(fox2));
        assert!(
            v.follow == Some(Follow::Animal(fox2)),
            "the camera goes to it"
        );
        assert!(v.naming.is_none(), "opening it does not open the name box");
        // Renamed from its panel, whether it is out or not: same id.
        animal_keys(&keys(&[], KeyCode::Enter), &mut v);
        let (id, mut text) = v.naming.take().expect("the name box");
        assert_eq!((id, text.as_str()), (fox2, "Rusty"));
        name_typed(&mut text, " the younger");
        name_animal(&mut v.w, id, &text);
        let e = v.w.journal_entry(AnimalId(fox2)).unwrap();
        assert_eq!(e.name, "Rusty the younger");
        assert_eq!(v.w.journal_entry(AnimalId(fox1)).unwrap().name, "Rusty");
        // PageUp wraps round; untrack and retrack the hedgehog.
        animal_keys(&keys(&[], KeyCode::F4), &mut v);
        assert_eq!(v.inspect, Inspect::Journal);
        v.journal_at = 0;
        animal_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.journal_at, 3);
        v.inspect = Inspect::Animal(hog);
        animal_keys(&keys(&[], KeyCode::KeyT), &mut v);
        assert!(!v.w.journal_entry(AnimalId(hog)).unwrap().tracked);
        animal_keys(&keys(&[], KeyCode::KeyT), &mut v);
        assert!(v.w.journal_entry(AnimalId(hog)).unwrap().tracked);
        // Saved while the hedgehog is out of sight; opened in a new game.
        let end = v.w.tick + 3 * 86_400;
        while v.w.animal_visible(AnimalId(hog), v.w.tick) {
            assert!(v.w.tick < end, "the hedgehog stayed out");
            let t = v.w.tick + 600;
            v.w.run_until(t);
        }
        let path = d.join("village.ecsave");
        let saved = crate::saves::save(&v.w, &path, &v.game);
        assert!(saved.starts_with("Saved"), "{saved}");
        let before: Vec<(u32, String)> =
            v.w.wild_journal
                .entries
                .iter()
                .map(|e| (e.animal.0, e.name.clone()))
                .collect();
        let mut other = Village::fresh(SimWorld::blank(1), d.clone());
        let m = load_save(&mut other, &path);
        assert!(m.starts_with("Loaded"), "{m}");
        let t = other.w.tick + 86_400;
        other.w.run_until(t);
        let after: Vec<(u32, String)> = other
            .w
            .wild_journal
            .entries
            .iter()
            .map(|e| (e.animal.0, e.name.clone()))
            .collect();
        assert_eq!(
            after, before,
            "the same animals, the same names, none twice"
        );
        // Each found again, or what is truthfully known of it.
        other.inspect = Inspect::Journal;
        other.tool = Tool::None;
        for (k, (id, name)) in before.iter().enumerate() {
            other.journal_at = k;
            other.inspect = Inspect::Journal;
            animal_keys(&keys(&[], KeyCode::Enter), &mut other);
            let Inspect::Animal(a) = other.inspect else {
                panic!("opened")
            };
            assert_eq!(a, *id);
            let panel = animal_text(&other.w, a, None);
            assert!(panel.contains(name.as_str()), "{panel}");
        }
        std::fs::remove_dir_all(&d).ok();
    }
}

#[cfg(test)]
mod wildlife_tests {
    use super::*;
    use ec_sim::wildlife::Seen;
    use ec_sim::wildlife_report::{village, WILD_SEED};

    /// A click on an animal out at night picks it (one in its home cannot
    /// be picked); the name box names it; T follows and stops following;
    /// Shift+T forgets it; F4's journal and the village panel show it.
    #[test]
    fn a_click_picks_an_animal_and_the_keys_name_follow_and_forget_it() {
        let (mut w, _) = village(WILD_SEED);
        let end = w.tick + 2 * 86_400;
        let (id, p) = loop {
            if let Some((id, _, p)) = w.wild_visible(w.tick).into_iter().next() {
                break (id, p);
            }
            assert!(w.tick < end, "nothing came out");
            let t = w.tick + 300;
            w.run_until(t);
        };
        assert_eq!(
            animal_at(&w, PosMm::new(p.x + 1_500, p.y, 0), 0),
            Some(id.0)
        );
        assert_eq!(
            animal_at(&w, PosMm::new(p.x + 60_000, p.y + 60_000, 0), 0).filter(|a| *a == id.0),
            None
        );
        // Review: from far up an animal only counted by its district (not
        // drawn on its own) is never picked, wherever the click is.
        let far = ec_placeholder_view::wildview::Eye {
            at: ec_placeholder_view::P3::default(),
            dist_m: 1_200.0,
            street: false,
        };
        let seen = ec_placeholder_view::wildview::wild_view(&w, far);
        assert!(seen.marks.iter().all(|m| m.id != id), "only counted");
        let mut v = Village::fresh(w.clone(), std::env::temp_dir());
        v.wild_hits =
            crate::wildlife_view::marker_hits(&seen, Some(far), Vec3::new(0.0, 1_000.0, 600.0));
        for dx in [0, 5_000, 10_000] {
            pick(&mut v, PosMm::new(p.x + dx, p.y, 0));
            assert_ne!(v.inspect, Inspect::Animal(id.0), "counted, {dx} mm off");
        }
        let panel = animal_text(&w, id.0, None);
        assert!(
            panel.contains("Not in the journal") && panel.contains("Enter name it"),
            "{panel}"
        );
        // The name box: typed letters, no control characters, at most 40.
        let mut text = name_box(&w, id.0).expect("it can be named while it is out");
        assert_eq!(text, "");
        name_typed(&mut text, "Bram");
        name_typed(&mut text, "\tble");
        assert_eq!(text, "Bramble");
        let boxed = animal_text(&w, id.0, Some(&(id.0, text.clone())));
        assert!(boxed.contains("Name: Bramble_"), "{boxed}");
        let said = name_animal(&mut w, id.0, &text);
        assert!(said.starts_with("Bramble: a "), "{said}");
        assert_eq!(
            name_box(&w, id.0).as_deref(),
            Ok("Bramble"),
            "a rename starts from its name"
        );
        let mut long = String::new();
        name_typed(&mut long, &"x".repeat(60));
        assert_eq!(long.chars().count(), ec_sim::wildlife::NAME_MAX);
        // T: stop following, follow again; Shift+T: forget.
        assert!(animal_key(&mut w, id.0, false).contains("no longer followed"));
        assert!(animal_text(&w, id.0, None).contains("T follow again"));
        assert!(animal_key(&mut w, id.0, false).contains("followed again"));
        let journal = journal_text(&w, 0);
        assert!(
            journal.contains("Bramble") && journal.contains("1 followed"),
            "{journal}"
        );
        assert!(
            village_text(&w).contains("Wildlife: "),
            "the village panel counts them"
        );
        assert!(animal_key(&mut w, id.0, true).contains("taken out of the journal"));
        assert!(w.journal_entry(id).is_none());
        assert!(animal_key(&mut w, id.0, true).starts_with("Not done:"));
        // By day it is in its home: not picked, not nameable.
        let noon = at(day_of(w.tick) + 1, 13, 0);
        w.run_until(noon);
        if matches!(w.animal_seen(id, w.tick), Seen::Home { .. }) {
            assert_eq!(animal_at(&w, p, 0), None);
            let e = name_box(&w, id.0).unwrap_err();
            assert!(e.starts_with("Only an animal out in the open"), "{e}");
        }
    }
}

#[cfg(test)]
mod housing_tests {
    use super::*;
    use ec_sim::housing_report::{fall_behind, pick, village, Pick, Story};
    use ec_sim_core::ids::VillageId;

    /// Section 48: Ctrl+U and Ctrl+Shift+U set the council's housing
    /// policy; the village and household panels show benefits and a case.
    #[test]
    fn the_keys_set_policy_and_the_panels_show_benefits_and_cases() {
        let mut w = village();
        let h = pick(&w, Pick::Family);
        let home = w.households[h.index()].home;
        let b = w.place(home).building.0;
        let m = housing_key(&mut w, b, false);
        assert!(m.contains("Affordable Rent"), "{m}");
        assert!(w.housing_policy(w.council_of(VillageId(0))).affordable);
        let m = housing_key(&mut w, b, true);
        assert!(m.contains("prevention service"), "{m}");
        assert!(w.housing_policy(w.council_of(VillageId(0))).prevention);
        let m = housing_key(&mut w, b, false);
        assert!(m.contains("social rent"), "{m}");
        fall_behind(&mut w, h);
        let mut s = Story::new("panel", &w, h);
        s.days(&mut w, 8, 13, |_, _, _| {});
        let text = village_text(&w);
        assert!(
            text.contains("Benefits last week: Universal Credit"),
            "{text}"
        );
        assert!(text.contains("Possession: 1 open"), "{text}");
        assert!(text.contains("prevention service"), "{text}");
        let lines = folk_ui::household_lines(&w, w.place(home).building).join("\n");
        assert!(
            lines.contains("Benefits a week: Universal Credit"),
            "{lines}"
        );
        assert!(lines.contains("notice served (Ground 8)"), "{lines}");
        // Without housing support the keys say why nothing changed.
        let mut plain = ec_sim::tenure_report::blank(true);
        let m = housing_key(&mut plain, b, false);
        assert!(m.starts_with("No change: "), "{m}");
    }
}

#[cfg(test)]
mod delegation_tests {
    use super::*;
    use ec_sim::delegation::ReqState;
    use ec_sim::delegation_report::{meet, propose, school_world};
    use ec_sim::shared_report::brookside_school;
    use ec_sim_core::ids::VillageId;

    /// Section 49: F3 previews then hands a council to a delegate, Shift+F3
    /// approves its request, and the village panel shows who runs what.
    #[test]
    fn f3_previews_then_hands_over_and_shift_f3_approves() {
        let mut w = school_world();
        propose(&mut w).expect("propose");
        let netherby = VillageId(1);
        let b = w
            .households
            .iter()
            .map(|h| w.place(h.home).building)
            .find(|b| w.village_of_building(*b) == netherby)
            .expect("a Netherby home");
        let mut pending = None;
        // No request yet.
        let m = delegate_key(&mut w, &mut pending, None, true, false);
        assert_eq!(
            m,
            vec!["No delegate is waiting for your decision".to_string()]
        );
        // Nothing clicked.
        let m = delegate_key(&mut w, &mut pending, None, false, false);
        assert!(m[0].starts_with("Click a building first"), "{m:?}");
        // First press: the preview, nothing changed yet.
        let m = delegate_key(&mut w, &mut pending, Some(b), false, false);
        assert!(m[0].contains("now run by you"), "{m:?}");
        assert!(m.last().unwrap().contains("F3 again"), "{m:?}");
        assert!(m.len() <= DELEGATE_PREVIEW_LINES + 1);
        assert!(pending.is_some_and(|p| p.building == b && p.on));
        assert_eq!(w.delegate_of(w.council_of(netherby)), None);
        // Second press: handed over.
        let m = delegate_key(&mut w, &mut pending, Some(b), false, false);
        assert!(m[0].contains("run by a delegate"), "{m:?}");
        assert!(w.delegate_of(w.council_of(netherby)).is_some());
        assert_eq!(pending, None);
        meet(&mut w);
        let text = village_text(&w);
        assert!(text.contains("run by its delegate"), "{text}");
        assert!(text.contains("Waiting for you, request 0"), "{text}");
        // Shift+F3 approves the request: the places open.
        let m = delegate_key(&mut w, &mut pending, None, true, false);
        assert!(m[0].starts_with("You approved request 0"), "{m:?}");
        assert_eq!(w.delegation.requests[0].state, ReqState::Approved);
        assert_eq!(w.school_capacity(brookside_school(&w)), 150);
        // F3 twice more takes the council back.
        delegate_key(&mut w, &mut pending, Some(b), false, false);
        let m = delegate_key(&mut w, &mut pending, Some(b), false, false);
        assert!(m[0].contains("run by you again"), "{m:?}");
        assert_eq!(w.delegate_of(w.council_of(netherby)), None);
    }

    /// Review: a preview goes stale. After Shift+F3, after a few game
    /// hours, or on another building, F3 shows a fresh preview instead of
    /// acting on the old one.
    #[test]
    fn a_stale_preview_is_shown_again_not_acted_on() {
        let mut w = school_world();
        let netherby = VillageId(1);
        let homes: Vec<BuildingId> = w
            .households
            .iter()
            .map(|h| w.place(h.home).building)
            .filter(|b| w.village_of_building(*b) == netherby)
            .collect();
        let (b, other) = (homes[0], *homes.iter().find(|x| **x != homes[0]).unwrap());
        let mut pending = None;
        delegate_key(&mut w, &mut pending, Some(b), false, false);
        delegate_key(&mut w, &mut pending, None, true, false);
        let m = delegate_key(&mut w, &mut pending, Some(b), false, false);
        assert!(m[0].contains("now run by you"), "{m:?}");
        let t = w.tick;
        w.run_until(t + ec_sim_core::time::TICKS_PER_DAY / 2);
        let m = delegate_key(&mut w, &mut pending, Some(b), false, false);
        assert!(m[0].contains("now run by you"), "{m:?}");
        let m = delegate_key(&mut w, &mut pending, Some(other), false, false);
        assert!(m[0].contains("now run by you"), "{m:?}");
        assert_eq!(w.delegate_of(w.council_of(netherby)), None);
        let m = delegate_key(&mut w, &mut pending, Some(other), false, false);
        assert!(m[0].contains("run by a delegate"), "{m:?}");
    }

    /// Ctrl+F3 declines: the council says no.
    #[test]
    fn ctrl_f3_declines() {
        let mut w = school_world();
        propose(&mut w).expect("propose");
        w.submit(Command::SetDelegate {
            village: VillageId(1),
            on: true,
            assignment: None,
        })
        .expect("delegate");
        meet(&mut w);
        let mut pending = None;
        let m = delegate_key(&mut w, &mut pending, None, false, true);
        assert!(m[0].starts_with("You declined request 0"), "{m:?}");
        assert_eq!(w.delegation.requests[0].state, ReqState::Declined);
    }
}

#[cfg(test)]
mod placing_tests {
    use super::*;
    use ec_sim::placement_report::{first_pose, streets, COTTAGE, SETBACK_MM};

    fn village() -> Village {
        let mut v = Village::fresh(streets(), PathBuf::from("/tmp"));
        let i = v
            .defs
            .iter()
            .position(|d| d.id == COTTAGE)
            .expect("cottage");
        v.tool = Tool::Building(i);
        v
    }

    fn press(v: &mut Village, held: &[KeyCode], key: KeyCode) {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        placing_keys(&k, v);
        refresh_ghost(v);
    }

    fn click(v: &mut Village) {
        let c = v.cursor.expect("cursor");
        let Tool::Building(i) = v.tool else {
            panic!("building tool")
        };
        refresh_ghost(v);
        place_ghost(v, i, c);
    }

    /// Section 75 (GP-001): Shift+Backslash turns freedom mode on (and the
    /// grid off); a cottage tucked 0.5 m into its neighbour is then built,
    /// journalled as free, undone exactly; with the mode off it is refused.
    #[test]
    fn freedom_mode_tucks_a_cottage_in_and_undo_takes_it_back() {
        use ec_sim::freedom_report as fr;
        let mut v = Village::fresh(fr::street(), PathBuf::from("/tmp"));
        let i = v
            .defs
            .iter()
            .position(|d| d.id == COTTAGE)
            .expect("cottage");
        v.tool = Tool::Building(i);
        v.paused = true;
        v.face_street = true;
        press(&mut v, &[KeyCode::ShiftLeft], KeyCode::Backslash);
        assert!(v.free && !v.grid && !v.face_street);
        let before = v.w.state_hash();
        let n = v.w.buildings.len();
        v.cursor = Some(fr::mm(57_500, 20_000));
        click(&mut v);
        assert_eq!(v.w.buildings.len(), n + 1, "{:?}", v.messages.front());
        let last = &v.w.journal[v.w.journal.len() - 1].command;
        assert!(last.placed_free(), "{last:?}");
        let b = v.w.buildings[n].id;
        assert_eq!(
            v.w.overlaps_line(b).as_deref(),
            Some("Walls run 0.5 m into Cottage 1 (freedom mode)")
        );
        // Turning it keeps the mode.
        assert!(placing::turned(last, 10).is_some_and(|c| c.placed_free()));
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert_eq!(v.w.state_hash(), before);
        press(&mut v, &[KeyCode::ShiftLeft], KeyCode::Backslash);
        assert!(!v.free && v.grid);
        click(&mut v);
        assert_eq!(v.w.buildings.len(), n);
        assert!(
            v.messages
                .front()
                .is_some_and(|m| m.ends_with("Not built: overlaps Cottage 1")),
            "{:?}",
            v.messages.front()
        );
    }

    /// Section 76 (GP-094): Backspace twice clears an area of buildings
    /// with two clicks; the lived-in houses stay; Ctrl+Z puts them back.
    /// Ctrl+Backspace on a building's panel demolishes it.
    #[test]
    fn the_bulldozer_clears_an_area_and_undo_puts_it_back() {
        use ec_sim::demolition_report as dr;
        use ec_sim::redevelop_report::{house, TERRACE};
        let mut v = Village::fresh(dr::creative_street(), PathBuf::from("/tmp"));
        v.paused = true;
        let (a, b) = dr::plots_box(&v.w, TERRACE, 5, 11);
        let before = v.w.state_hash();
        bulldozer_key(&mut v);
        assert_eq!((v.tool, v.clear), (Tool::Bulldoze, None));
        bulldozer_key(&mut v);
        assert_eq!(v.clear, Some(ec_sim::demolition::PICK_BUILDINGS));
        v.inspect = Inspect::Building(house(&v.w, TERRACE, 9).0);
        clear_click(&mut v, a);
        assert_eq!(v.road_start, Some(a));
        clear_click(&mut v, b);
        let down = (5..=11)
            .filter(|p| {
                v.w.zoning.zones[TERRACE as usize].plots[*p]
                    .building
                    .is_none()
            })
            .count();
        assert_eq!(down, 5, "{:?}", v.messages.front());
        assert_eq!(v.inspect, Inspect::Village, "its panel closed");
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert_eq!(v.w.state_hash(), before);
        // One house from its panel.
        let h = house(&v.w, TERRACE, 9);
        v.inspect = Inspect::Building(h.0);
        demolish_inspected(&mut v);
        assert!(v.w.demolished(h), "{:?}", v.messages.front());
        assert_eq!(v.inspect, Inspect::Village);
        assert!(v.reload, "drawn afresh");
        // A lived-in one is refused with the reason.
        v.inspect = Inspect::Building(house(&v.w, TERRACE, 0).0);
        demolish_inspected(&mut v);
        assert!(v
            .messages
            .front()
            .is_some_and(|m| m.ends_with("Not demolished: 4 people live at 2 Market Street")));
        // Round the filters and back.
        for want in [Some(2), Some(3), Some(4), Some(7), None, Some(1)] {
            bulldozer_key(&mut v);
            assert_eq!(v.clear, want);
        }
    }

    fn last_footprint(v: &Village) -> ec_sim::geo::Footprint {
        v.w.graph.footprints.last().cloned().expect("a footprint")
    }

    #[test]
    fn headings_turn_to_exact_facings_and_back() {
        assert_eq!(placing::face_of(0), (0, -1));
        assert_eq!(placing::face_of(900), (1, 0));
        assert_eq!(placing::face_of(-900), (-1, 0));
        for h in [0, 10, 300, 899, 900, 1234, 1800, 3590] {
            assert_eq!(placing::heading_of(placing::face_of(h)), h, "{h}");
        }
        let at = PosMm::new(1_000, 2_000, 0);
        let pose = |h| ec_sim::construction::Pose {
            front: at,
            face: placing::face_of(h),
        };
        assert!(matches!(
            placing::place_command("ec.cottage", pose(1800)),
            Command::PlaceBuilding { rot: 2, .. }
        ));
        assert!(matches!(
            placing::place_command("ec.cottage", pose(300)),
            Command::PlaceBuildingAt { .. }
        ));
        // A street's long axis facing counts as a quarter turn.
        let along = ec_sim::construction::Pose {
            front: at,
            face: (0, -250_000),
        };
        assert!(matches!(
            placing::place_command("ec.cottage", along),
            Command::PlaceBuilding { rot: 0, .. }
        ));
        let t =
            placing::turned(&placing::place_command("ec.cottage", pose(0)), 150).expect("turned");
        assert_eq!(
            placing::pose_of(&t).map(|p| p.face),
            Some(placing::face_of(150))
        );
    }

    #[test]
    fn x_and_the_turning_keys_set_the_heading() {
        let mut v = village();
        v.cursor = Some(PosMm::new(200_000, 30_000, 0));
        refresh_ghost(&mut v);
        press(&mut v, &[], KeyCode::Comma);
        assert_eq!(v.heading, 10);
        press(&mut v, &[KeyCode::ShiftLeft], KeyCode::Period);
        assert_eq!(v.heading, 3_460);
        press(&mut v, &[], KeyCode::KeyX);
        assert_eq!(v.heading, 0, "X goes on to the next quarter turn");
        press(&mut v, &[], KeyCode::KeyX);
        assert_eq!(v.heading, 900);
    }

    #[test]
    fn slash_faces_the_street_and_a_click_builds_it_turned() {
        let mut v = village();
        v.paused = true;
        let pose = first_pose(&v.w);
        // Where the report's cottage asks to be: 12 m off the side street.
        v.cursor = Some(PosMm::new(
            pose.front.x - pose.face.0 * 6_000 / 200_000,
            pose.front.y - pose.face.1 * 6_000 / 200_000,
            0,
        ));
        press(&mut v, &[], KeyCode::Slash);
        assert!(v.face_street);
        let ghost = v.ghost.expect("ghost");
        assert!(ghost.turned());
        click(&mut v);
        let f = last_footprint(&v);
        assert!(f.turn.is_some(), "{:?}", v.messages);
        assert!(v.just_placed.is_some());
        // The setback keys move the next one back from the street.
        press(&mut v, &[], KeyCode::Quote);
        assert_eq!(v.setback_mm, SETBACK_MM + 500);
    }

    #[test]
    fn the_building_just_placed_is_nudged_turned_undone_and_redone() {
        let mut v = village();
        v.paused = true;
        v.cursor = Some(PosMm::new(200_000, 12_000, 0));
        v.heading = 300;
        refresh_ghost(&mut v);
        let n = v.w.buildings.len();
        click(&mut v);
        assert_eq!(v.w.buildings.len(), n + 1, "{:?}", v.messages);
        let f0 = last_footprint(&v);
        press(&mut v, &[KeyCode::AltLeft], KeyCode::ArrowRight);
        let f1 = last_footprint(&v);
        assert_eq!(
            f1.corners()[0].x - f0.corners()[0].x,
            100,
            "{:?}",
            v.messages
        );
        assert_eq!(f1.corners()[0].y, f0.corners()[0].y);
        assert!(v.reload, "the scenery is drawn afresh");
        press(&mut v, &[], KeyCode::Comma);
        let face = v.hist.last().and_then(placing::pose_of).expect("pose").face;
        assert_eq!(placing::heading_of(face), 310);
        assert_eq!(v.w.buildings.len(), n + 1, "still one building");
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert_eq!(v.w.buildings.len(), n, "{:?}", v.messages);
        press(
            &mut v,
            &[KeyCode::ControlLeft, KeyCode::ShiftLeft],
            KeyCode::KeyZ,
        );
        assert_eq!(v.w.buildings.len(), n + 1, "{:?}", v.messages);
        // Time moves on: undo says why it cannot.
        v.w.run_until(v.w.tick + 1);
        press(&mut v, &[KeyCode::SuperLeft], KeyCode::KeyZ);
        assert_eq!(v.w.buildings.len(), n + 1);
        assert!(
            v.messages[0].contains("time has moved on"),
            "{:?}",
            v.messages
        );
    }

    #[test]
    fn building_while_the_clock_runs_keeps_no_history() {
        let mut v = village();
        v.paused = false;
        v.cursor = Some(PosMm::new(200_000, 12_000, 0));
        refresh_ghost(&mut v);
        let n = v.w.buildings.len();
        click(&mut v);
        assert_eq!(v.w.buildings.len(), n + 1, "{:?}", v.messages);
        assert_eq!(v.hist.undo_len(), 0);
        assert!(v.just_placed.is_none());
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert_eq!(v.w.buildings.len(), n + 1);
        assert!(v.messages[0].contains("pause (Space)"), "{:?}", v.messages);
    }

    #[test]
    fn x_turns_the_building_just_placed_to_the_next_quarter_exactly() {
        let mut v = village();
        v.paused = true;
        v.cursor = Some(PosMm::new(200_000, 12_000, 0));
        v.heading = 300;
        refresh_ghost(&mut v);
        click(&mut v);
        assert!(v.just_placed.is_some(), "{:?}", v.messages);
        press(&mut v, &[], KeyCode::Comma);
        let heading = |v: &Village| {
            v.hist
                .last()
                .and_then(placing::pose_of)
                .map(|p| placing::heading_of(p.face))
        };
        assert_eq!(heading(&v), Some(310));
        press(&mut v, &[], KeyCode::KeyX);
        assert_eq!(heading(&v), Some(900), "{:?}", v.messages);
    }

    #[test]
    fn alt_arrows_move_a_ghost_facing_the_street_off_its_line() {
        let mut v = village();
        let pose = first_pose(&v.w);
        v.cursor = Some(PosMm::new(
            pose.front.x - pose.face.0 * 6_000 / 200_000,
            pose.front.y - pose.face.1 * 6_000 / 200_000,
            0,
        ));
        press(&mut v, &[], KeyCode::Slash);
        let before = v.ghost.expect("ghost");
        // Up: north, partly away from the street to its south-west.
        press(&mut v, &[KeyCode::AltLeft], KeyCode::ArrowUp);
        let after = v.ghost.expect("ghost");
        assert_eq!(
            (
                after.front.x - before.front.x,
                after.front.y - before.front.y
            ),
            (0, 100),
            "{:?}",
            v.messages
        );
        assert!(!v.face_street);
        assert_eq!(
            placing::heading_of(after.face),
            placing::heading_of(before.face),
            "it keeps facing the street's way (to a tenth of a degree)"
        );
        // Released from the street, it moves on from where it was held.
        press(&mut v, &[KeyCode::AltLeft], KeyCode::ArrowRight);
        assert_eq!(
            v.ghost
                .map(|g| (g.front.x - before.front.x, g.front.y - before.front.y)),
            Some((100, 100))
        );
    }

    #[test]
    fn alt_arrows_do_not_stop_following() {
        let mut k = ButtonInput::<KeyCode>::default();
        k.press(KeyCode::ArrowUp);
        assert!(camera_keys_pressed(&k));
        k.press(KeyCode::AltLeft);
        assert!(!camera_keys_pressed(&k), "Alt+arrows nudge a building");
        let mut k = ButtonInput::<KeyCode>::default();
        k.press(KeyCode::AltRight);
        k.press(KeyCode::KeyW);
        assert!(camera_keys_pressed(&k));
    }

    #[test]
    fn the_cursor_snaps_to_exact_millimetres() {
        assert_eq!(
            to_mm(Vec2::new(7_000.1, -3.3), 0.1),
            PosMm::new(7_000_100, -3_300, 0)
        );
        assert_eq!(
            to_mm(Vec2::new(-1_234.56, 2_500.04), 0.1),
            PosMm::new(-1_234_600, 2_500_000, 0)
        );
        // Far out, where an f32 metre holds only a few millimetres.
        assert_eq!(
            to_mm(Vec2::new(-19_997.2, 19_983.2), 0.1),
            PosMm::new(-19_997_200, 19_983_200, 0)
        );
        assert_eq!(
            to_mm(Vec2::new(12.4, -12.6), 1.0),
            PosMm::new(12_000, -13_000, 0)
        );
    }

    #[test]
    fn alt_arrows_hold_the_ghost_where_nudged() {
        let mut v = village();
        v.cursor = Some(PosMm::new(200_000, 30_000, 0));
        refresh_ghost(&mut v);
        press(&mut v, &[KeyCode::AltLeft], KeyCode::ArrowUp);
        assert_eq!(v.pin, Some(PosMm::new(200_000, 30_100, 0)));
        press(
            &mut v,
            &[KeyCode::AltLeft, KeyCode::ShiftLeft],
            KeyCode::ArrowLeft,
        );
        assert_eq!(v.pin, Some(PosMm::new(199_000, 30_100, 0)));
        // The cursor moving does not move a held ghost.
        v.cursor = Some(PosMm::new(150_000, 40_000, 0));
        refresh_ghost(&mut v);
        assert_eq!(
            v.ghost.map(|p| p.front),
            Some(PosMm::new(199_000, 30_100, 0))
        );
        // Grid off: the cursor in 10 cm steps.
        press(&mut v, &[], KeyCode::Backslash);
        assert!(!v.grid);
    }
}

#[cfg(test)]
mod region_tests {
    use super::*;
    use ec_sim::regiongen;

    /// As `--region SEED` starts: the parish paying, in 2026.
    const OPTS: RegionOptions = RegionOptions {
        creative: false,
        year: ec_sim::eras::BASE_YEAR,
        relaxed: false,
    };

    fn started(seed: u64) -> Village {
        let (w, r, _) = region_start(seed, OPTS).expect("a region");
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.region = Some(r);
        v
    }

    #[test]
    fn a_new_region_puts_the_keep_land_tool_down() {
        let mut v = started(52);
        v.planning = Some(crate::plan_view::PlanUi::default());
        v.inspect = Inspect::Plan;
        v.tool = Tool::Reserve(0);
        v.field_corners = vec![PosMm::new(0, 0, 0), PosMm::new(50_000, 0, 0)];
        next_region(&mut v);
        assert!(v.planning.is_none());
        assert_eq!(v.tool, Tool::None);
        assert!(v.field_corners.is_empty());
    }

    #[test]
    fn junction_rings_are_for_the_map_not_the_street() {
        // Section 62 review pictures: at eye height the rings stood across
        // the view like hoops.
        assert!(junction_ring(false, false, true).is_some(), "on the map");
        assert!(junction_ring(false, true, true).is_some());
        assert_eq!(junction_ring(false, false, false), None, "at street level");
        assert_eq!(junction_ring(false, true, false), None);
        // The one being looked at keeps its ring anywhere.
        assert_eq!(junction_ring(true, false, false).map(|x| x.0), Some(8.0));
    }

    #[test]
    fn another_region_or_an_opened_save_is_a_new_world_for_the_view() {
        // Review finding (Section 61): the street-level view must know the
        // world changed under it, so it goes back up.
        let mut v = started(52);
        let n = v.world_no;
        next_region(&mut v);
        assert_eq!(v.world_no, n + 1);
        let d = std::env::temp_dir().join(format!("ec_world_no_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("village.ecsave");
        let saved = crate::saves::save(&v.w, &path, &v.game);
        assert!(saved.starts_with("Saved"), "{saved}");
        let m = load_save(&mut v, &path);
        assert!(m.starts_with("Loaded"), "{m}");
        assert_eq!(v.world_no, n + 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn shift_f10_makes_the_next_seeds_region_while_this_one_is_unchanged() {
        let mut v = started(52);
        let m = next_region(&mut v);
        let (mut w, r, _) = region_start(53, OPTS).unwrap();
        assert_eq!(v.region, Some(r));
        assert_eq!(r.seed, 53);
        w.run_until(at(1, 7, 0));
        assert_eq!(v.w.state_hash(), w.state_hash());
        assert!(v.reload, "everything drawn from the old region goes");
        assert!(m.contains("seed 54"), "{m}");
        let first = regiongen::preview(&regiongen::plan(53).unwrap())[0].clone();
        assert!(
            v.messages.iter().any(|x| x.ends_with(&first)),
            "{:?}",
            v.messages
        );
        // And again, from there.
        next_region(&mut v);
        assert_eq!(v.region.map(|r| r.seed), Some(54));
    }

    #[test]
    fn a_region_with_a_change_in_it_stays() {
        let mut v = started(7);
        let lane = regiongen::plan(7).unwrap().east.lanes[0].clone();
        let b = PosMm::new(lane.b.0 * 1000, lane.b.1 * 1000, 0);
        v.w.submit(Command::BuildRoad {
            a: b,
            b: PosMm::new(b.x, b.y + 40_000, 0),
            kind: EdgeKind::Footpath,
            bend: None,
            raised: false,
        })
        .expect("a footpath off a lane");
        let h = v.w.state_hash();
        let m = next_region(&mut v);
        assert!(m.starts_with("This region has 1 change(s) of yours"), "{m}");
        assert!(m.contains("--region 8"), "{m}");
        assert_eq!(v.w.state_hash(), h);
        assert_eq!(v.region.map(|r| r.seed), Some(7));
    }

    #[test]
    fn without_a_region_shift_f10_says_how_to_start_one() {
        let mut v = Village::fresh(SimWorld::blank(1), PathBuf::from("/tmp"));
        let h = v.w.state_hash();
        let m = next_region(&mut v);
        assert!(m.contains("--region"), "{m}");
        assert_eq!(v.w.state_hash(), h);
    }

    // Review of PR 56, each reproduced here before it was fixed.

    #[test]
    fn a_refused_click_is_not_a_change() {
        let mut v = started(52);
        // A road of no length: refused, and journaled as refused.
        let at = PosMm::new(100_000, 300_000, 0);
        assert!(v
            .w
            .submit(Command::BuildRoad {
                a: at,
                b: at,
                kind: EdgeKind::Street,
                bend: None,
                raised: false,
            })
            .is_err());
        let m = next_region(&mut v);
        assert_eq!(v.region.map(|r| r.seed), Some(53), "{m}");
    }

    #[test]
    fn a_save_loaded_over_a_region_is_not_that_region() {
        let mut v = started(52);
        let path = std::env::temp_dir().join("ec_region_review_load.ecsave");
        v.w.save_to_path(&path).unwrap();
        let m = load_save(&mut v, &path);
        assert!(m.starts_with("Loaded"), "{m}");
        assert_eq!(v.region, None);
        let h = v.w.state_hash();
        let m = next_region(&mut v);
        assert!(m.contains("--region"), "{m}");
        assert_eq!(v.w.state_hash(), h, "the loaded world stays");
    }

    #[test]
    fn a_region_game_keeps_the_works_mode_and_year_asked_for() {
        use ec_sim::works::WorksMode;
        let opts = |creative, year, relaxed| RegionOptions {
            creative,
            year,
            relaxed,
        };
        let (w, r, _) = region_start(52, opts(false, 2026, false)).unwrap();
        assert_eq!(w.works.mode, WorksMode::Management);
        assert_eq!(
            w.journal.len(),
            r.journal,
            "the switch is part of the made region"
        );
        let (w, _, _) = region_start(52, opts(true, 2026, false)).unwrap();
        assert_eq!(w.works.mode, WorksMode::Creative);
        let (w, _, words) = region_start(52, opts(false, 2016, false)).unwrap();
        assert_eq!(w.calendar.start_year, 2016, "{words:?}");
        // Shift+F10 makes the next one the same way.
        let (w, r, _) = region_start(52, opts(false, 2016, false)).unwrap();
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.region = Some(r);
        next_region(&mut v);
        assert_eq!(v.w.works.mode, WorksMode::Management);
        assert_eq!(v.w.calendar.start_year, 2016);
    }

    #[test]
    fn a_world_shorter_than_the_region_made_is_not_that_region() {
        let mut v = started(52);
        let mut r = v.region.unwrap();
        r.journal += 5;
        v.region = Some(r);
        let h = v.w.state_hash();
        let m = next_region(&mut v);
        assert!(
            m.starts_with("This is not the region made from seed 52"),
            "{m}"
        );
        assert_eq!(v.w.state_hash(), h);
    }

    #[test]
    fn nothing_half_drawn_carries_into_the_next_region() {
        let mut v = started(52);
        v.field_corners = vec![PosMm::new(1, 2, 0)];
        v.defence_points = vec![PosMm::new(3, 4, 0)];
        v.just_placed = Some(PosMm::new(5, 6, 0));
        v.people_of = Some(BuildingId(0));
        v.street_naming = Some((0, "Old".into()));
        next_region(&mut v);
        assert!(v.field_corners.is_empty() && v.defence_points.is_empty());
        assert_eq!((v.just_placed, v.people_of), (None, None));
        assert_eq!(v.street_naming, None);
        assert!(v.zone_layout.is_none() && v.pin.is_none() && v.naming.is_none());
    }

    #[test]
    fn shift_f10_is_the_region_key_only_in_a_region_game() {
        let v = started(52);
        assert!(region_key(true, &v));
        assert!(!region_key(false, &v));
        // In a playtest (or any other game) Shift+F10 is still F10.
        let blank = Village::fresh(SimWorld::blank(1), PathBuf::from("/tmp"));
        assert!(!region_key(true, &blank));
    }

    #[test]
    fn the_region_words_preview_it_and_say_how_to_make_another() {
        let g = regiongen::generate(52).unwrap();
        let words = region_words(&g);
        assert_eq!(words.len(), 5);
        assert!(words[0].contains("Brackford") && words[0].contains("Alderfield"));
        assert!(words[4].starts_with("Shift+F10: the region from seed 53"));
    }
}

#[cfg(test)]
mod zoning_tests {
    use super::*;
    use ec_sim::zoning::ZoneKind;
    use ec_sim::zoning_report::{crescent_world, zone_crescent};

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    /// The crescent zoned with two clicks of the Georgian tool: beside its
    /// start outside the curve, then beside its end.
    fn zoned(paused: bool) -> Village {
        let mut v = Village::fresh(crescent_world(), PathBuf::from("/tmp"));
        v.paused = paused;
        v.tool = Tool::Zone(1);
        zone_click(&mut v, 1, m(8, 0));
        assert_eq!(v.road_start, Some(m(8, 0)));
        let said = zone_preview(&mut v, 1, m(-124, 0)).expect("preview");
        assert!(
            said.starts_with(
                "would zone 30 plots for a Georgian terrace along Road 2: numbers 1 to 59 (odd)"
            ),
            "{said}"
        );
        assert_eq!(v.zone_layout.as_ref().map(|l| l.plots.len()), Some(30));
        zone_click(&mut v, 1, m(-124, 0));
        v
    }

    #[test]
    fn shift_z_takes_the_zoning_tool_and_goes_through_the_kinds() {
        let mut v = Village::fresh(crescent_world(), PathBuf::from("/tmp"));
        let mut seen = Vec::new();
        for _ in 0..5 {
            zone_tool_key(&keys(&[KeyCode::ShiftLeft], KeyCode::KeyZ), &mut v);
            let Tool::Zone(k) = v.tool else {
                panic!("zoning tool")
            };
            seen.push(zoning_view::kind(k));
        }
        assert_eq!(
            seen,
            [
                ZoneKind::Terrace,
                ZoneKind::Georgian,
                ZoneKind::Semi,
                ZoneKind::Detached,
                ZoneKind::Terrace
            ]
        );
        // Ctrl+Shift+Z is redo, Z alone a junction's crossing: not the tool.
        v.tool = Tool::None;
        zone_tool_key(
            &keys(&[KeyCode::ShiftLeft, KeyCode::ControlLeft], KeyCode::KeyZ),
            &mut v,
        );
        zone_tool_key(&keys(&[], KeyCode::KeyZ), &mut v);
        assert!(v.tool == Tool::None);
    }

    #[test]
    fn two_clicks_beside_a_curved_street_zone_the_side_clicked() {
        let v = zoned(false);
        let mut plain = crescent_world();
        plain.submit(zone_crescent()).expect("zoned");
        assert_eq!(v.w.zoning.zones, plain.zoning.zones);
        assert!(v.inspect == Inspect::Plot(0, 0));
        assert!(v.road_start.is_none() && v.zone_layout.is_none());
        // Clicked inside the curve instead: the even side.
        let mut v = Village::fresh(crescent_world(), PathBuf::from("/tmp"));
        zone_click(&mut v, 0, m(-8, 0));
        zone_click(&mut v, 0, m(-108, 0));
        let z = &v.w.zoning.zones[0];
        assert!(!z.left);
        assert_eq!(z.plots[0].number, 2);
    }

    #[test]
    fn on_a_plot_its_keys_build_it_and_the_rest_and_name_the_street() {
        let mut v = zoned(false);
        let panel = zoning_view::zone_text(&v.w, 0, 0, None);
        assert!(panel.contains("Plot 1 Road 2: free"), "{panel}");
        zone_keys(&keys(&[], KeyCode::Enter), &mut v);
        let plots = &v.w.zoning.zones[0].plots;
        assert!(plots[0].building.is_some() && plots[1].building.is_none());
        zone_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Enter), &mut v);
        assert!(v.w.zoning.zones[0]
            .plots
            .iter()
            .all(|p| p.building.is_some()));
        zone_keys(&keys(&[], KeyCode::Tab), &mut v);
        assert!(!v.w.zoning.zones[0].auto);
        zone_keys(&keys(&[], KeyCode::F2), &mut v);
        assert_eq!(v.street_naming, Some((0, "Road 2".to_string())));
        assert!(v.typing());
        v.street_naming = None;
        let said = name_street(&mut v, 0, "Royal Crescent");
        assert_eq!(said, "Road 2 is now Royal Crescent");
        let b = v.w.zoning.zones[0].plots[6].building.expect("built");
        assert_eq!(v.w.buildings[b.index()].name, "13 Royal Crescent");
        let text = building_text(&v.w, b.0);
        assert!(text.contains("Address: 13 Royal Crescent"), "{text}");
        assert!(
            text.contains("Ground floor 0.90 m above the ground"),
            "{text}"
        );
    }

    #[test]
    fn shift_backspace_on_a_plot_unzones_its_free_plots() {
        let mut v = zoned(false);
        zone_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Backspace), &mut v);
        assert!(v.w.zoning.zones[0].plots.iter().all(|p| p.removed));
    }

    #[test]
    fn page_up_and_down_raise_and_lower_an_empty_house_s_floor() {
        let mut v = zoned(false);
        zone_keys(&keys(&[], KeyCode::Enter), &mut v);
        let b = v.w.zoning.zones[0].plots[0].building.expect("built");
        v.inspect = Inspect::Building(b.0);
        zone_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.w.floor_raise(b), 1_050);
        zone_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::PageDown), &mut v);
        assert_eq!(v.w.floor_raise(b), 1_000);
        for _ in 0..20 {
            zone_keys(&keys(&[], KeyCode::PageDown), &mut v);
        }
        assert_eq!(v.w.floor_raise(b), 0);
    }

    #[test]
    fn a_click_on_a_garden_shows_its_plot() {
        let mut v = zoned(false);
        let p = &v.w.zoning.zones[0].plots[4];
        // Between the back of the house and the end of the garden.
        let (h, c) = (p.house_quad(), p.quad());
        let mid = |a: PosMm, b: PosMm| PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
        let garden = mid(mid(h[2], h[3]), mid(c[2], c[3]));
        v.tool = Tool::None;
        pick(&mut v, garden);
        assert!(v.inspect == Inspect::Plot(0, 4));
    }

    #[test]
    fn undo_takes_back_the_zone_while_paused() {
        let mut v = zoned(true);
        assert_eq!(v.w.zoning.zones.len(), 1);
        let mut k = ButtonInput::<KeyCode>::default();
        k.press(KeyCode::ControlLeft);
        k.press(KeyCode::KeyZ);
        placing_keys(&k, &mut v);
        assert!(v.w.zoning.zones.is_empty());
        assert!(v.inspect == Inspect::Village);
    }

    fn street(w: &mut SimWorld, a: PosMm, b: PosMm, bend: Option<PosMm>) -> RoadId {
        w.submit(Command::BuildRoad {
            a,
            b,
            kind: EdgeKind::Street,
            bend,
            raised: false,
        })
        .expect("street");
        w.roads.last().expect("a road").id
    }

    #[test]
    fn f2_names_the_zone_s_own_street_even_where_another_meets_its_middle() {
        use ec_sim::zoning_report::{CRESCENT_A, CRESCENT_B, CRESCENT_BEND};
        let (a, b, bend) = (
            m(CRESCENT_A.0, CRESCENT_A.1),
            m(CRESCENT_B.0, CRESCENT_B.1),
            m(CRESCENT_BEND.0, CRESCENT_BEND.1),
        );
        // A side street built first, ending where the crescent's middle
        // will be (inside the curve).
        let pts = road_points(a, b, Some(bend), false);
        let k = (pts.len() - 2) / 2;
        let mid = PosMm::new(
            (pts[k].x + pts[k + 1].x) / 2,
            (pts[k].y + pts[k + 1].y) / 2,
            0,
        );
        let mut w = SimWorld::blank(1);
        for c in ec_sim::scale::new_game_systems() {
            w.submit(c).expect("systems");
        }
        let side = street(&mut w, m(-58, 30), mid, None);
        let crescent = street(&mut w, a, b, Some(bend));
        w.submit(zone_crescent()).expect("zoned");
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        let said = name_street(&mut v, 0, "Royal Crescent");
        assert!(said.ends_with("is now Royal Crescent"), "{said}");
        assert_eq!(v.w.roads[crescent.index()].name, "Royal Crescent");
        assert_ne!(v.w.roads[side.index()].name, "Royal Crescent");
    }

    #[test]
    fn a_zone_whose_street_is_gone_cannot_name_another() {
        let mut v = zoned(false);
        // A street inside the curve, near the crescent's middle.
        let near = street(&mut v.w, m(-40, -10), m(-80, -10), None);
        let old = v.w.roads[near.index()].name.clone();
        let crescent = v.w.zoning.zones[0].road;
        v.w.submit(Command::RemoveRoad { road: crescent })
            .expect("removed");
        let said = name_street(&mut v, 0, "Mill Row");
        assert!(said.starts_with("Not named"), "{said}");
        assert_eq!(v.w.roads[near.index()].name, old);
    }

    #[test]
    fn an_unzoned_plot_does_not_claim_its_old_number() {
        let mut v = zoned(false);
        zone_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Backspace), &mut v);
        let text = zoning_view::zone_text(&v.w, 0, 3, None);
        assert!(!text.contains("7 Road 2"), "{text}");
        assert!(text.contains("unzoned"), "{text}");
    }

    #[test]
    fn a_house_on_a_tapering_plot_is_drawn_on_its_own_corners() {
        let mut v = zoned(false);
        zone_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Enter), &mut v);
        let (_, buildings, _) = scenery(&v.w);
        let house = buildings
            .iter()
            .find(|b| v.w.building_address(b.id).is_some())
            .expect("a house");
        assert!(!zoning_view::is_rect(&house.corners));
        let mesh = zoning_view::prism(&house.corners, 8.0);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions")
        };
        assert_eq!(pos.len(), 20);
        // The roof stands on the footprint's corners, 8 m up.
        for c in &house.corners {
            assert!(pos.iter().any(|p| {
                (p[0] - c.x).abs() < 1e-3 && (p[1] - 8.0).abs() < 1e-6 && (p[2] + c.y).abs() < 1e-3
            }));
        }
        // A turned rectangle is still a turned box.
        let sq = |x: f32, y: f32| ec_placeholder_view::P3 { x, y, z: 0.0 };
        let (s, c) = (0.5f32.sin(), 0.5f32.cos());
        let turned = [
            sq(0.0, 0.0),
            sq(5.0 * c, 5.0 * s),
            sq(5.0 * c - 9.0 * s, 5.0 * s + 9.0 * c),
            sq(-9.0 * s, 9.0 * c),
        ];
        assert!(zoning_view::is_rect(&turned));
        // The walls face out, the roof up.
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(n)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("normals")
        };
        assert!(n[16..].iter().all(|n| n[1] == 1.0));
        let centre = house.centre();
        for wall in 0..4 {
            let (p, nn) = (pos[wall * 4], n[wall * 4]);
            let out = Vec2::new(p[0] - centre.x, p[2] + centre.y);
            assert!(out.dot(Vec2::new(nn[0], nn[2])) > 0.0, "wall {wall}");
        }
    }
}

#[cfg(test)]
mod jedit_tests {
    use super::*;
    use ec_sim::t30;
    use ec_sim_core::time::at;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    /// Both key handlers, in the order the game runs them.
    fn press(v: &mut Village, held: &[KeyCode], key: KeyCode) {
        let k = keys(held, key);
        placing_keys(&k, v);
        junction_keys(&k, v);
    }

    /// The crossroads fixture at 03:30 with its junction open.
    fn open() -> (Village, JunctionId) {
        let f = t30::crossroads(t30::T30_SEED);
        let mut w = f.w.clone();
        w.run_until(at(1, 3, 30));
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.inspect = Inspect::Junction(f.j.0);
        (v, f.j)
    }

    fn panel(v: &Village, j: JunctionId) -> String {
        junction_text(
            &v.w,
            j.0,
            v.arm,
            v.turn,
            v.jdraft.as_ref(),
            v.jpreview.as_ref(),
        )
    }

    #[test]
    fn a_draft_changes_nothing_until_enter_and_esc_drops_it() {
        let (mut v, j) = open();
        let before = v.w.state_hash();
        press(&mut v, &[], KeyCode::KeyL);
        press(&mut v, &[], KeyCode::KeyK);
        assert!(v.jdraft.as_ref().is_some_and(|d| d.lights));
        assert_eq!(v.w.state_hash(), before, "a draft is not applied");
        assert!(v.w.traffic.lights(j).is_none());
        let p = panel(&v, j);
        assert!(p.contains("DRAFT: * not applied yet"), "{p}");
        assert!(p.contains("Traffic lights: on, green"), "{p}");
        assert!(p.contains("DRAFT PREVIEW"), "{p}");
        assert!(!p.contains("ESTIMATE"), "only on Shift+Enter: {p}");
        press(&mut v, &[KeyCode::ShiftLeft], KeyCode::Enter);
        assert_eq!(v.w.state_hash(), before, "the estimate runs on copies");
        assert!(
            v.messages[0].contains("Estimate for the next 30 min"),
            "{:?}",
            v.messages
        );
        let p = panel(&v, j);
        assert!(p.contains("ESTIMATE, the next 30 min"), "{p}");
        assert!(p.contains("with the draft:"), "{p}");
        assert!(cancel_junction_draft(&mut v));
        assert!(v.jdraft.is_none() && v.jpreview.is_none());
        assert!(!cancel_junction_draft(&mut v), "nothing left to cancel");
        // A draft left on a junction no longer open goes quietly: Esc then
        // does what it otherwise would.
        press(&mut v, &[], KeyCode::KeyL);
        v.inspect = Inspect::Village;
        assert!(!cancel_junction_draft(&mut v));
        assert!(v.jdraft.is_none());
        v.inspect = Inspect::Junction(j.0);
        assert_eq!(v.w.state_hash(), before);
        assert!(!panel(&v, j).contains("DRAFT"));
        // Enter with nothing drafted changes nothing.
        press(&mut v, &[], KeyCode::Enter);
        assert_eq!(v.w.state_hash(), before);
        assert!(
            v.messages[0].contains("Nothing drafted"),
            "{:?}",
            v.messages
        );
    }

    #[test]
    fn enter_applies_the_whole_draft_and_ctrl_z_takes_it_back() {
        let (mut v, j) = open();
        let was = v.w.junction_plan(j).unwrap();
        // Arm 0's sign, then lights, applied as one change.
        press(&mut v, &[], KeyCode::KeyG);
        press(&mut v, &[], KeyCode::KeyL);
        let drafted = v.jdraft.clone().unwrap();
        press(&mut v, &[], KeyCode::Enter);
        assert!(v.messages[0].starts_with(&format!("{}  Applied:", fmt_hm(v.w.tick))));
        assert!(v.jdraft.is_none());
        assert_eq!(v.w.junction_plan(j).unwrap(), drafted);
        assert!(v.w.traffic.lights(j).is_some());
        assert!(v.w.junctions.junctions[j.index()].manual);
        // Ctrl+Z (not Z: the crossing is not touched) puts it all back.
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert!(v.jdraft.is_none(), "Ctrl+Z is not the crossing key");
        assert_eq!(v.w.junction_plan(j).unwrap(), was);
        assert!(v.w.traffic.lights(j).is_none());
        assert!(!v.w.junctions.junctions[j.index()].manual);
        // Ctrl+Shift+Z puts it back again.
        press(
            &mut v,
            &[KeyCode::ControlLeft, KeyCode::ShiftLeft],
            KeyCode::KeyZ,
        );
        assert_eq!(v.w.junction_plan(j).unwrap(), drafted);
        // The panel shows what was seen since the edit.
        let p = panel(&v, j);
        assert!(p.contains("Last edit (3 so far)"), "{p}");
        assert!(p.contains("Seen since the last edit"), "{p}");
    }

    #[test]
    fn a_refused_draft_says_why_and_enter_leaves_the_junction_alone() {
        let (mut v, j) = open();
        // Give every arm priority: only the main road's two arms can have it.
        let n = v.w.junctions.junctions[j.index()].approaches.len();
        for _ in 0..n {
            while v
                .jdraft
                .as_ref()
                .and_then(|d| {
                    let a = v.w.junctions.junctions[j.index()].approaches[v.arm];
                    d.sign(a)
                })
                .is_none_or(|s| s != Sign::None)
            {
                press(&mut v, &[], KeyCode::KeyG);
            }
            press(&mut v, &[], KeyCode::Tab);
        }
        let p = panel(&v, j);
        assert!(
            p.contains("Would be refused: 4 arms would have priority"),
            "{p}"
        );
        press(&mut v, &[], KeyCode::Enter);
        assert!(
            v.messages[0].contains("Not applied: 4 arms"),
            "{:?}",
            v.messages
        );
        assert!(v.jdraft.is_some(), "the draft stays to be fixed");
        assert_eq!(v.w.junction_plan(j).unwrap(), v.w.default_plan(j).unwrap());
    }

    #[test]
    fn enter_with_nothing_drafted_marks_a_flagged_junction_looked_at() {
        let (mut v, j) = open();
        press(&mut v, &[], KeyCode::KeyG);
        press(&mut v, &[], KeyCode::Enter);
        // A new arm to the north-east is flagged.
        v.w.submit(Command::BuildRoad {
            a: PosMm::new(0, 0, 0),
            b: PosMm::new(150_000, 150_000, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap();
        assert_eq!(v.w.junction_reviews(j).len(), 1);
        let p = panel(&v, j);
        assert!(p.contains("Needs a look (since"), "{p}");
        assert!(p.contains("a new arm"), "{p}");
        // Undo is refused now that the arms are not the same.
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert!(
            v.messages[0].contains("Can't undo that junction edit")
                && v.messages[0].contains("has changed since this plan was made"),
            "{:?}",
            v.messages
        );
        press(&mut v, &[], KeyCode::Enter);
        assert!(v.w.junction_reviews(j).is_empty());
        assert!(v.messages[0].contains("looked at"), "{:?}", v.messages);
    }

    // Review of PR 57, finding 2: K at a junction without lights leaves no
    // draft behind; a draft that changes nothing is not an edit to undo.
    #[test]
    fn k_without_lights_drafts_nothing_and_an_unchanged_draft_is_no_edit() {
        let (mut v, j) = open();
        press(&mut v, &[], KeyCode::KeyK);
        assert!(v.jdraft.is_none(), "no draft from K without lights");
        assert!(
            v.messages[0].contains("No traffic lights"),
            "{:?}",
            v.messages
        );
        // Set it up, flag it, then draft a sign round and back to where it was.
        press(&mut v, &[], KeyCode::KeyG);
        press(&mut v, &[], KeyCode::Enter);
        v.w.submit(Command::BuildRoad {
            a: PosMm::new(0, 0, 0),
            b: PosMm::new(150_000, 150_000, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap();
        let steps = v.jundo.len();
        for _ in 0..3 {
            press(&mut v, &[], KeyCode::KeyG);
        }
        assert_eq!(v.jdraft, v.w.junction_plan(j));
        press(&mut v, &[], KeyCode::Enter);
        assert!(v.messages[0].contains("looked at"), "{:?}", v.messages);
        assert_eq!(v.jundo.len(), steps, "nothing to undo");
    }

    // Findings 3 and 4: a refused undo is kept; undo and the estimate only
    // reach the junction that is open.
    #[test]
    fn undo_and_estimate_stay_with_the_open_junction_and_a_refused_undo_is_kept() {
        let (mut v, a) = open();
        // A side road off the east arm makes a second junction.
        v.w.submit(Command::BuildRoad {
            a: PosMm::new(120_000, 0, 0),
            b: PosMm::new(120_000, 80_000, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap();
        let b =
            v.w.junctions
                .junctions
                .iter()
                .find(|x| !x.removed && x.id != a)
                .map(|x| x.id)
                .expect("a second junction");
        press(&mut v, &[], KeyCode::KeyL);
        press(&mut v, &[], KeyCode::Enter);
        assert!(v.w.traffic.lights(a).is_some());
        press(&mut v, &[], KeyCode::KeyL);
        // At the other junction: no estimate of A's draft, no undo of A.
        v.inspect = Inspect::Junction(b.0);
        let p = v.jpreview.clone();
        press(&mut v, &[KeyCode::ShiftLeft], KeyCode::Enter);
        assert!(
            v.messages[0].contains("Nothing drafted to estimate"),
            "{:?}",
            v.messages
        );
        assert_eq!(v.jpreview, p, "A's preview is left alone");
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert!(v.w.traffic.lights(a).is_some(), "A's edit not undone at B");
        assert_eq!(v.jundo.len(), 1);
        // Back at A, after a road edit there: refused, and kept.
        v.inspect = Inspect::Junction(a.0);
        cancel_junction_draft(&mut v);
        v.w.submit(Command::BuildRoad {
            a: PosMm::new(0, 0, 0),
            b: PosMm::new(150_000, 150_000, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap();
        press(&mut v, &[KeyCode::ControlLeft], KeyCode::KeyZ);
        assert!(v.messages[0].contains("Can't undo"), "{:?}", v.messages);
        assert_eq!(v.jundo.len(), 1, "kept for when the roads are back");
    }

    // Finding 10: a ban the draft lifts is shown.
    #[test]
    fn the_panel_shows_a_turn_the_draft_allows_again() {
        let (mut v, j) = open();
        let m = v.w.junctions.live_movements(j).next().unwrap().id;
        let mut p = v.w.junction_plan(j).unwrap();
        p.set_banned(m, true);
        v.w.submit(Command::EditJunction { plan: p.clone() })
            .unwrap();
        p.set_banned(m, false);
        v.jdraft = Some(p);
        let t = panel(&v, j);
        assert!(t.contains("Allowed again: "), "{t}");
    }

    // After finding 5: T then Enter at a flagged junction set up by hand,
    // with the defaults' controls, still puts it back on automatic.
    #[test]
    fn t_then_enter_puts_a_flagged_junction_back_on_automatic() {
        let (mut v, j) = open();
        let a = v.w.junctions.junctions[j.index()].approaches[1];
        for sign in [Sign::Stop, Sign::GiveWay, Sign::None] {
            let _ = v.w.submit(Command::SetApproachSign { approach: a, sign });
        }
        v.w.submit(Command::SetApproachSign {
            approach: a,
            sign: v.w.default_plan(j).unwrap().sign(a).unwrap(),
        })
        .unwrap();
        assert!(v.w.junctions.junctions[j.index()].manual);
        v.w.submit(Command::BuildRoad {
            a: PosMm::new(0, 0, 0),
            b: PosMm::new(150_000, 150_000, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap();
        assert_eq!(v.w.junction_reviews(j).len(), 1);
        press(&mut v, &[], KeyCode::KeyT);
        press(&mut v, &[], KeyCode::Enter);
        assert!(
            !v.w.junctions.junctions[j.index()].manual,
            "{:?}",
            v.messages
        );
        assert!(v.w.junction_reviews(j).is_empty());
        // No control changed, so there is no plan to put back.
        assert!(v.jundo.is_empty());
    }
}

#[cfg(test)]
mod works_tests {
    use super::*;
    use ec_sim::redevelop::{ProjState, WorkKind};
    use ec_sim::redevelop_report::{house, street_world, DETACHED, TERRACE};
    use ec_sim_core::ids::VillageId;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn on_house(plot: u32) -> (Village, BuildingId) {
        let w = street_world();
        let b = house(&w, TERRACE, plot);
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.paused = true;
        v.inspect = Inspect::Building(b.0);
        (v, b)
    }

    /// Review: Ctrl+8 could never work, as a council handed over with F3
    /// gets the default powers, without building works. Alt+8 gives its
    /// delegate that power (again: takes it away).
    #[test]
    fn alt_eight_gives_the_delegate_building_works_so_ctrl_eight_can_begin() {
        let (mut v, _) = on_house(0);
        works_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit8), &mut v);
        assert!(v.messages[0].contains("F3"), "{}", v.messages[0]);
        v.w.submit(Command::SetDelegate {
            village: VillageId(0),
            on: true,
            assignment: None,
        })
        .expect("handed over under the defaults");
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        works_keys(&keys(&[KeyCode::ControlLeft], KeyCode::Digit8), &mut v);
        assert!(
            v.messages[0].contains("not one of its powers"),
            "{}",
            v.messages[0]
        );
        works_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit8), &mut v);
        assert!(
            v.messages[0].contains("building works"),
            "{}",
            v.messages[0]
        );
        works_keys(&keys(&[KeyCode::ControlLeft], KeyCode::Digit8), &mut v);
        assert!(v.messages[0].contains("Works begun"), "{}", v.messages[0]);
        assert!(v.w.redevelop.projects[0].ask.delegate);
        // Again: taken away.
        works_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit8), &mut v);
        let a =
            v.w.delegate_of(v.w.council_of(VillageId(0)))
                .expect("delegate");
        assert_eq!(a.powers & ec_sim::delegation::REDEVELOP, 0);
    }

    #[test]
    fn six_drafts_an_extension_deeper_each_press_and_eight_begins_it() {
        let (mut v, b) = on_house(0);
        works_keys(&keys(&[], KeyCode::Digit8), &mut v);
        assert!(v.messages[0].contains("Draft works first"));
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        assert_eq!(v.works_draft.map(|a| a.size_mm), Some(3_000));
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        assert_eq!(v.works_draft.map(|a| a.size_mm), Some(3_500));
        let text = works_view::works_text(&v.w, b, v.works_draft.as_ref());
        assert!(
            text.contains("WORKS DRAFT") && text.contains("stays in service"),
            "{text}"
        );
        works_keys(&keys(&[], KeyCode::Digit8), &mut v);
        assert!(v.messages[0].contains("Works begun"), "{}", v.messages[0]);
        assert_eq!(v.works_draft, None);
        assert_eq!(v.w.redevelop.projects.len(), 1);
        assert_eq!(v.w.redevelop.projects[0].ask.size_mm, 3_500);
        // Paused, it can be undone.
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert!(v.w.redevelop.projects.is_empty());
    }

    #[test]
    fn alt_shift_h_fences_the_gardens_and_alt_h_fills_a_gap() {
        let (mut v, _) = on_house(0);
        hog_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyH),
            &mut v,
        );
        assert!(v.messages[0].contains("hedgehog gap"), "{}", v.messages[0]);
        assert!(!v.w.hog_gaps.panels.is_empty());
        // Plain H still takes up the field tool; Alt+H does not.
        let g = v.w.hog_gaps.panels[0];
        v.inspect = Inspect::Prop(g);
        hog_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyH), &mut v);
        assert!(!v.w.hog_gap(g), "{}", v.messages[0]);
        assert!(crate::prop_view::prop_text(&v.w, g).contains("Alt+H cut"));
        hog_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyH), &mut v);
        assert!(v.w.hog_gap(g));
        assert!(crate::prop_view::prop_text(&v.w, g).contains("Hedgehog highway"));
        // Undoable.
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert!(!v.w.hog_gap(g));
    }

    #[test]
    fn shift_eight_finishes_the_works_at_once_in_creative_only() {
        let (mut v, b) = on_house(0);
        works_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Digit8), &mut v);
        assert!(v.messages[0].contains("No works under way"));
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        works_keys(&keys(&[], KeyCode::Digit8), &mut v);
        let text = works_view::works_text(&v.w, b, None);
        assert!(
            text.contains("On site:") && text.contains("Shift+8"),
            "{text}"
        );
        works_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Digit8), &mut v);
        assert!(
            v.messages[0].contains("only in Creative"),
            "{}",
            v.messages[0]
        );
        v.w.submit(Command::SetPublicWorks {
            mode: ec_sim::works::WorksMode::Creative,
            grant_p: 0,
        })
        .unwrap();
        works_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Digit8), &mut v);
        assert_eq!(v.w.redevelop.projects[0].state, ProjState::Done);
        assert!(v.w.works_site(b).is_none());
        // Undoable.
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert_eq!(v.w.redevelop.projects[0].state, ProjState::Running);
    }

    #[test]
    fn seven_toggles_their_own_door_and_moving_them_out() {
        let (mut v, _) = on_house(3);
        works_keys(&keys(&[], KeyCode::Digit7), &mut v);
        let a = v.works_draft.expect("draft");
        assert!(a.work == WorkKind::ShopBelow && a.door_first && !a.rehouse);
        works_keys(&keys(&[], KeyCode::Digit7), &mut v);
        let a = v.works_draft.expect("draft");
        assert!(!a.door_first && a.rehouse);
    }

    #[test]
    fn ctrl_eight_asks_the_delegate_who_lacks_the_power() {
        let (mut v, _) = on_house(0);
        v.w.submit(ec_sim::redevelop_report::delegate(
            ec_sim::delegation::ALL_POWERS,
        ))
        .expect("delegate");
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        works_keys(&keys(&[KeyCode::ControlLeft], KeyCode::Digit8), &mut v);
        assert!(
            v.messages[0].contains("building works is not one of its powers"),
            "{}",
            v.messages[0]
        );
        assert!(v.w.redevelop.projects.is_empty());
        // The draft is kept for the player to begin.
        assert!(v.works_draft.is_some());
    }

    #[test]
    fn nine_pauses_and_resumes_and_shift_nine_cancels() {
        let (mut v, b) = on_house(0);
        works_keys(&keys(&[], KeyCode::Digit6), &mut v);
        works_keys(&keys(&[], KeyCode::Digit8), &mut v);
        works_keys(&keys(&[], KeyCode::Digit9), &mut v);
        assert_eq!(v.w.redevelop.projects[0].state, ProjState::Paused);
        works_keys(&keys(&[], KeyCode::Digit9), &mut v);
        assert_eq!(v.w.redevelop.projects[0].state, ProjState::Running);
        works_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Digit9), &mut v);
        assert_eq!(v.w.redevelop.projects[0].state, ProjState::Cancelled);
        let text = works_view::works_text(&v.w, b, None);
        assert!(
            text.contains("cancelled") && text.contains("6 draft"),
            "{text}"
        );
    }

    #[test]
    fn zero_joins_and_divides_plots_beside_a_house() {
        let w = street_world();
        let b = house(&w, DETACHED, 0);
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.paused = true;
        v.inspect = Inspect::Building(b.0);
        // No room beside a detached house on its own plot.
        works_keys(&keys(&[], KeyCode::Digit0), &mut v);
        assert!(
            v.messages[0].contains("no room beside the house"),
            "{}",
            v.messages[0]
        );
        works_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Digit0), &mut v);
        assert!(v.messages[0].contains("Joined"), "{}", v.messages[0]);
        works_keys(&keys(&[], KeyCode::Digit0), &mut v);
        assert!(v.messages[0].contains("Divided"), "{}", v.messages[0]);
        let z = &v.w.zoning.zones[DETACHED as usize];
        assert!(z.plots.last().is_some_and(|p| p.free()));
        assert!(v.w.check_invariants().is_empty());
        // A free plot: 0 divides it in half (too narrow here, said so).
        v.inspect = Inspect::Plot(DETACHED, 2);
        works_keys(&keys(&[], KeyCode::Digit0), &mut v);
        assert!(v.messages[0].contains("Not changed"), "{}", v.messages[0]);
    }
}

#[cfg(test)]
mod saves_tests {
    //! Section 55: F5, F9 and the autosave.
    use super::*;
    use ec_sim::savefile;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ec_game_saves_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// One byte changed in the middle of part `name`.
    fn damage(text: &str, name: &str) -> String {
        ec_sim::recovery_report::damage_part(text, name)
    }

    #[test]
    fn f9_opens_a_region_game_whose_save_was_damaged_rebuilt_from_its_journal() {
        let d = dir("region");
        let (w, r, _) = region_start(
            52,
            RegionOptions {
                creative: false,
                year: 2026,
                relaxed: false,
            },
        )
        .expect("a region");
        let mut v = Village::fresh(w, d.clone());
        v.region = Some(r);
        v.w.run_until(v.w.tick + 3_600);
        let path = d.join("village.ecsave");
        let said = crate::saves::save(&v.w, &path, &v.game);
        assert!(said.starts_with("Saved village.ecsave"), "{said}");
        let h = v.w.state_hash();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, damage(&text, "folk")).unwrap();
        let m = load_save(&mut v, &path);
        assert!(
            m.contains("could not be opened") && m.contains("journal"),
            "{m}"
        );
        assert_eq!(v.w.state_hash(), h);
        let diag = std::fs::read_to_string(d.join("village.ecsave.diagnostics.md")).unwrap();
        assert!(diag.contains("part folk") && !diag.contains(&d.display().to_string()));
        assert!(
            !m.contains(&d.display().to_string()),
            "messages name files only: {m}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn the_autosave_comes_once_a_day_after_three_and_shift_f9_opens_the_newest() {
        use ec_sim_core::time::at;
        assert_eq!(crate::saves::autosave_due(at(2, 2, 59), Some(1)), None);
        assert_eq!(crate::saves::autosave_due(at(2, 3, 0), Some(1)), Some(2));
        assert_eq!(crate::saves::autosave_due(at(2, 9, 0), Some(2)), None);
        let d = dir("auto");
        let mut v = Village::fresh(ec_sim::redevelop_report::street_world(), d.clone());
        for day in 2..6 {
            v.w.run_until(at(day, 3, 0));
            if let Some(n) = crate::saves::autosave_due(v.w.tick, v.autosaved) {
                v.autosaved = Some(n);
                let m = crate::saves::autosave(&v.w, &d, &v.game);
                assert!(m.starts_with("Autosaved autosave-1.ecsave"), "{m}");
            }
        }
        assert!(savefile::autosave_path(&d, 3).exists());
        assert!(!savefile::autosave_path(&d, 4).exists());
        let newest = v.w.state_hash();
        v.w.run_until(at(5, 12, 0));
        let m = load_save(&mut v, &savefile::autosave_path(&d, 1));
        assert!(m.starts_with("Loaded autosave-1.ecsave"), "{m}");
        assert_eq!(v.w.state_hash(), newest);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_save_that_cannot_be_written_whole_leaves_the_last_one() {
        let d = dir("whole");
        let v = Village::fresh(ec_sim::redevelop_report::street_world(), d.clone());
        let path = d.join("village.ecsave");
        crate::saves::save(&v.w, &path, &v.game);
        let before = std::fs::read(&path).unwrap();
        // The disk is full: the save is refused, the last one kept.
        let r = savefile::write_save_with(&v.w, &path, "test", 1, savefile::Fault::CutAt(300));
        assert!(r.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        std::fs::remove_dir_all(&d).ok();
    }

    /// Review of PR 59: every blank game starts from the same seed, so F9
    /// on a badly damaged save must not open another game's autosave.
    #[test]
    fn f9_keeps_to_its_own_game_and_never_opens_another_games_autosave() {
        use ec_sim_core::time::at;
        let d = dir("games");
        let mut a = Village::fresh(ec_sim::redevelop_report::street_world(), d.clone());
        let mut b = Village::fresh(ec_sim::redevelop_report::street_world(), d.clone());
        assert_ne!(a.game, b.game, "each game has its own id");
        a.w.run_until(at(2, 3, 0));
        let a_day2 = a.w.state_hash();
        crate::saves::autosave(&a.w, &d, &a.game);
        b.w.run_until(at(3, 3, 0));
        crate::saves::autosave(&b.w, &d, &b.game);
        a.w.run_until(at(4, 3, 0));
        let path = d.join("village.ecsave");
        crate::saves::save(&a.w, &path, &a.game);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, damage(&damage(&text, "folk"), "journal")).unwrap();
        let mut c = Village::fresh(SimWorld::blank(1), d.clone());
        let m = load_save(&mut c, &path);
        assert!(m.contains("autosave-2.ecsave"), "{m}");
        assert_eq!(c.w.state_hash(), a_day2);
        assert_eq!(c.game, a.game, "the loaded game keeps its id");
        // No save at all: nothing else opens in its place.
        let m = load_save(&mut c, &d.join("none.ecsave"));
        assert!(m.starts_with("Not loaded") && m.contains("missing"), "{m}");
        std::fs::remove_dir_all(&d).ok();
    }
}

#[cfg(test)]
mod castle_tests {
    use super::*;
    use ec_sim::castle_report::ruin_world;
    use ec_sim::playtest::Preset;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    fn at_the_ruin() -> Village {
        let mut v = Village::fresh(ruin_world(Preset::Management), PathBuf::from("/tmp"));
        v.paused = true;
        v
    }

    /// A tower west of the ruin, and a wall from its south-west tower to it.
    fn lay_tower_and_wall(v: &mut Village, wall_end: PosMm) {
        v.tool = Tool::Castle(1);
        castle_click(v, 1, m(195, 30));
        v.tool = Tool::Castle(2);
        castle_click(v, 2, m(215, 30));
        castle_click(v, 2, wall_end);
        assert_eq!(v.castle_draft.len(), 2);
    }

    /// Review: with a castle's panel open, a world without that castle
    /// (undone, or another loaded) left the panel pointing at it, and 5
    /// then failed.
    #[test]
    fn a_castle_panel_closes_when_its_castle_is_gone() {
        let mut v = at_the_ruin();
        v.inspect = Inspect::Castle(0);
        v.castle_plan = Some((castle_view::plan_for(&v.w.castles.list[0], 0), 0));
        v.w = ec_sim::castle_report::hamlet(Preset::Management);
        world_swapped(&mut v);
        assert_eq!(v.inspect, Inspect::Village);
        assert!(v.castle_plan.is_none());
        // And 5 is the castle tool again, not a plan for nothing.
        castle_keys(&keys(&[], KeyCode::Digit5), &mut v);
        assert!(v.tool == Tool::Castle(0));
    }

    /// Review: pieces laid out against a castle could never be added to it:
    /// Enter always built a new castle. A draft that joins a castle is
    /// added to it.
    #[test]
    fn pieces_laid_against_a_castle_are_added_to_it() {
        let mut v = at_the_ruin();
        lay_tower_and_wall(&mut v, m(195, 30));
        castle_keys(&keys(&[], KeyCode::Enter), &mut v);
        assert_eq!(v.w.castles.list.len(), 1, "{:?}", v.messages);
        assert_eq!(v.w.castles.list[0].pieces.len(), 16, "{:?}", v.messages);
        assert!(v.castle_draft.is_empty());
    }

    /// Review: when one piece of a draft was refused, those before it were
    /// already added, yet the whole draft came back to be added again. Now
    /// nothing is added unless every piece can be.
    #[test]
    fn a_draft_is_added_whole_or_not_at_all() {
        let mut v = at_the_ruin();
        // The wall ends in open ground: refused.
        lay_tower_and_wall(&mut v, m(205, 45));
        castle_keys(&keys(&[], KeyCode::Enter), &mut v);
        assert_eq!(v.w.castles.list[0].pieces.len(), 14, "{:?}", v.messages);
        assert_eq!(v.castle_draft.len(), 2, "kept, to be put right");
        assert!(
            v.messages.iter().any(|m| m.contains("stands free")),
            "{:?}",
            v.messages
        );
    }
}

#[cfg(test)]
mod landmark_tests {
    use super::*;
    use ec_sim::landmark::Use;
    use ec_sim::landmark_report::{invite_staff, restored_world};

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn on_restored() -> Village {
        let mut v = Village::fresh(restored_world(), PathBuf::from("/tmp"));
        v.paused = true;
        v.inspect = Inspect::Castle(0);
        v
    }

    fn panel(v: &Village) -> String {
        castle_view::castle_text(&v.w, 0, None, v.castle_use.as_ref())
    }

    /// Alt+5 goes through the uses with what each would do; Alt+Shift+5
    /// reopens it as the one shown.
    #[test]
    fn alt_5_shows_each_use_and_alt_shift_5_reopens_as_it() {
        let mut v = on_restored();
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        assert_eq!(v.castle_use.as_ref().map(|u| (u.castle, u.n)), Some((0, 0)));
        assert!(v.castle_plan.is_none(), "not a restoration plan");
        let p = panel(&v);
        assert!(p.contains("REOPEN: as an open ruin"), "{p}");
        // Only the gatehouse is restored: the rest is made safe, so an open
        // ruin is possible.
        assert!(p.contains("Reopen as an open ruin at £5"), "{p}");
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        assert_eq!(v.castle_use.as_ref().map(|u| (u.castle, u.n)), Some((0, 1)));
        let p = panel(&v);
        assert!(p.contains("Reopen as a museum at £12"), "{p}");
        assert!(
            p.contains("Posts to fill: Museum manager, 2 Visitor assistants"),
            "{p}"
        );
        assert!(p.contains("Would draw about 32,120 people a year"), "{p}");
        // Nothing has changed yet.
        assert!(v.w.opening_of(0).is_none());
        castle_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::Digit5),
            &mut v,
        );
        let o = v.w.opening_of(0).expect("reopened");
        assert_eq!(o.opening, Use::Museum);
        assert_eq!(o.admission_p, 1_200);
        assert!(v.castle_use.is_none());
        assert!(
            v.messages[0].contains("Ashendell Castle reopened as a museum"),
            "{:?}",
            v.messages
        );
        let p = panel(&v);
        assert!(p.contains("Open as a museum since"), "{p}");
        assert!(p.contains("Staff: Museum manager (vacant)"), "{p}");
        assert!(!p.contains("REOPEN"), "{p}");
    }

    #[test]
    fn alt_shift_5_before_a_use_is_chosen_asks_for_one() {
        let mut v = on_restored();
        castle_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::Digit5),
            &mut v,
        );
        assert!(v.w.opening_of(0).is_none());
        assert!(
            v.messages[0].contains("Press Alt+5 first"),
            "{:?}",
            v.messages
        );
    }

    /// A use it cannot take says why, on the panel and in the messages.
    #[test]
    fn a_use_it_cannot_take_says_why() {
        let mut v = Village::fresh(
            ec_sim::castle_report::ruin_world(ec_sim::playtest::Preset::Management),
            PathBuf::from("/tmp"),
        );
        v.inspect = Inspect::Castle(0);
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        assert!(
            v.messages[0]
                .contains("Cannot reopen as an open ruin: its way in, the gatehouse, is unsafe"),
            "{:?}",
            v.messages
        );
        let p = panel(&v);
        assert!(p.contains("Cannot reopen so: its way in"), "{p}");
    }

    /// Once open, [ ] lower or raise the admission by £1.
    #[test]
    fn brackets_change_the_admission_of_an_open_castle() {
        let mut v = on_restored();
        v.w.submit(ec_sim::landmark_report::museum()).expect("open");
        invite_staff(&mut v.w).expect("staff");
        castle_keys(&keys(&[], KeyCode::BracketRight), &mut v);
        assert_eq!(v.w.opening_of(0).expect("open").admission_p, 1_300);
        castle_keys(&keys(&[], KeyCode::BracketLeft), &mut v);
        castle_keys(&keys(&[], KeyCode::BracketLeft), &mut v);
        assert_eq!(v.w.opening_of(0).expect("open").admission_p, 1_100);
        assert!(
            v.messages[0].contains("admission at Ashendell Castle is now £11"),
            "{:?}",
            v.messages
        );
        // Not the castle tool's sizes.
        assert_eq!(v.castle_sizes, castle_view::SIZES);
        let p = panel(&v);
        assert!(p.contains("Staff: Museum manager (Ada Marsh)"), "{p}");
    }

    /// Esc puts the reopening preview away; a world without the castle
    /// drops it.
    #[test]
    fn the_preview_goes_with_esc_or_with_the_castle() {
        let mut v = on_restored();
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        assert!(v.castle_use.is_some());
        escape_keys(true, false, &mut v);
        assert!(v.castle_use.is_none());
        assert_eq!(v.inspect, Inspect::Castle(0), "the panel stays");
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        v.w = ec_sim::castle_report::hamlet(ec_sim::playtest::Preset::Management);
        world_swapped(&mut v);
        assert!(v.castle_use.is_none());
        assert_eq!(v.inspect, Inspect::Village);
    }

    /// Review: the reopening preview was worked out again, on a copy of the
    /// whole world, every frame the panel was drawn. It is worked out once,
    /// when Alt+5 is pressed, and the panel shows what was worked out.
    #[test]
    fn the_panel_shows_the_preview_worked_out_when_asked() {
        let mut v = on_restored();
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        let mut u = v.castle_use.clone().expect("a preview");
        u.lines = Ok(vec!["Worked out once".into()]);
        let p = castle_view::castle_text(&v.w, 0, None, Some(&u));
        assert!(p.contains(" Worked out once\n"), "{p}");
        assert!(!p.contains("Would draw"), "worked out again: {p}");
    }

    /// Review: on an open castle Alt+5 still went through the uses, and
    /// Alt+Shift+5 put its admission back to the usual one. Plain 5 left
    /// the reopening preview up beside a restoration plan.
    #[test]
    fn alt_5_on_an_open_castle_changes_nothing_and_5_puts_the_preview_away() {
        let mut v = on_restored();
        v.w.submit(ec_sim::landmark_report::museum()).expect("open");
        castle_keys(&keys(&[], KeyCode::BracketRight), &mut v);
        assert_eq!(v.w.opening_of(0).expect("open").admission_p, 1_300);
        for _ in 0..2 {
            castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        }
        assert!(v.castle_use.is_none());
        castle_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::Digit5),
            &mut v,
        );
        assert_eq!(v.w.opening_of(0).expect("open").admission_p, 1_300);
        assert!(
            v.messages[0].contains("Ashendell Castle is open as a museum"),
            "{:?}",
            v.messages
        );
        // Not open: 5 drafts a plan and puts the reopening preview away.
        let mut v = on_restored();
        castle_keys(&keys(&[KeyCode::AltLeft], KeyCode::Digit5), &mut v);
        assert!(v.castle_use.is_some());
        castle_keys(&keys(&[], KeyCode::Digit5), &mut v);
        assert!(v.castle_plan.is_some());
        assert!(v.castle_use.is_none());
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::mouse::MouseScrollUnit;
    use ec_sim::review::{self, Light};

    #[test]
    fn the_review_run_takes_no_keys_and_keeps_the_clock_out_of_its_pictures() {
        // Review findings: Space started the clock (the train could leave
        // before its ride shot) and the clock was left in every picture.
        let mut world = bevy::ecs::world::World::new();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Space);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        world.insert_resource(keys);
        world.insert_resource(mouse);
        world.insert_resource(AccumulatedMouseScroll {
            unit: MouseScrollUnit::Line,
            delta: Vec2::new(0.0, 3.0),
        });
        let clock = world.spawn((ClockText, Visibility::Visible)).id();
        let panel = world.spawn((PanelText, Visibility::Visible)).id();
        // Playing: nothing is touched.
        world.run_system_once(review_quiet).unwrap();
        assert!(world
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::Space));
        assert_eq!(world.get::<Visibility>(clock), Some(&Visibility::Visible));
        assert_eq!(world.get::<Visibility>(panel), Some(&Visibility::Visible));
        // The review run: no key, click or scroll reaches the game, and
        // neither the panels nor the clock are in the pictures.
        let sc = review::scene();
        let dusk = review::world_at(&sc, Light::WetDusk);
        world.insert_resource(crate::review_run::ReviewRun::new(
            sc.shots.clone(),
            dusk,
            PathBuf::from("/tmp"),
        ));
        world.run_system_once(review_quiet).unwrap();
        let k = world.resource::<ButtonInput<KeyCode>>();
        assert!(!k.pressed(KeyCode::Space) && !k.just_pressed(KeyCode::Space));
        assert!(!world
            .resource::<ButtonInput<MouseButton>>()
            .pressed(MouseButton::Left));
        assert_eq!(world.resource::<AccumulatedMouseScroll>().delta, Vec2::ZERO);
        assert_eq!(world.get::<Visibility>(clock), Some(&Visibility::Hidden));
        assert_eq!(world.get::<Visibility>(panel), Some(&Visibility::Hidden));
    }
}

#[cfg(test)]
mod metro_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    /// Brookside and Netherby (Section 31), apart.
    fn apart() -> SimWorld {
        let (mut w, _) = ec_sim::villages_report::brookside_managed();
        ec_sim::villages_report::found_netherby(&mut w);
        ec_sim::villages_report::build_netherby(&mut w);
        w
    }

    /// Cottages up the street between them until they have grown together.
    fn joined() -> SimWorld {
        let mut w = apart();
        for y in (60..=380).step_by(20) {
            let _ = w.submit(Command::PlaceBuilding {
                def: "ec.cottage".into(),
                front: PosMm::new(273_000, y * 1000, 0),
                rot: 1,
            });
            if !w.live_conurbations().is_empty() {
                break;
            }
        }
        assert_eq!(w.live_conurbations(), vec![0]);
        w
    }

    #[test]
    fn ctrl_f2_on_the_village_panel_names_the_villages_grown_together() {
        let mut v = Village::fresh(apart(), PathBuf::from("/tmp"));
        let ctrl_f2 = keys(&[KeyCode::ControlLeft], KeyCode::F2);
        metro_keys(&ctrl_f2, &mut v);
        assert_eq!(v.metro_naming, None);
        assert!(v.messages[0].contains("No villages have grown into one another yet"));
        let text = village_text(&v.w);
        assert!(text.contains("Brookside and Netherby: "), "{text}");
        assert!(text.contains("m of open land between their nearest buildings"));
        assert!(!text.contains("Ctrl+F2"));

        let mut v = Village::fresh(joined(), PathBuf::from("/tmp"));
        // Only on the village panel, and only with Ctrl.
        v.inspect = Inspect::Building(0);
        metro_keys(&ctrl_f2, &mut v);
        assert_eq!(v.metro_naming, None);
        v.inspect = Inspect::Village;
        metro_keys(&keys(&[], KeyCode::F2), &mut v);
        assert_eq!(v.metro_naming, None);
        metro_keys(&ctrl_f2, &mut v);
        assert_eq!(v.metro_naming, Some((0, String::new())));
        assert!(v.typing());
        let said = name_metro(&mut v, 0, "Brookby Vale");
        assert!(said.contains("together called Brookby Vale"), "{said}");
        let text = village_text(&v.w);
        assert!(
            text.contains("Brookby Vale (Brookside and Netherby): one built-up area since"),
            "{text}"
        );
        assert!(text.contains("Ctrl+F2 name the villages grown together"));
        // The box starts from the name it has.
        v.metro_naming = None;
        metro_keys(&ctrl_f2, &mut v);
        assert_eq!(v.metro_naming, Some((0, "Brookby Vale".to_string())));
        let refused = name_metro(&mut v, 0, &"x".repeat(41));
        assert!(refused.starts_with("Not named:"), "{refused}");
    }

    #[test]
    fn the_name_box_closes_when_the_village_panel_does() {
        let mut v = Village::fresh(joined(), PathBuf::from("/tmp"));
        metro_keys(&keys(&[KeyCode::ControlLeft], KeyCode::F2), &mut v);
        assert!(v.metro_naming.is_some());
        metro_box_kept(&mut v);
        assert!(v.metro_naming.is_some(), "still on the village panel");
        // A click on a building: the box would be out of sight, typing
        // into nothing the player can see.
        v.inspect = Inspect::Building(0);
        metro_box_kept(&mut v);
        assert_eq!(v.metro_naming, None);
        assert!(!v.typing());
        assert!(v.messages[0].contains("Name let go"), "{:?}", v.messages);
    }
}

#[cfg(test)]
mod plan_tests {
    use super::*;
    use ec_sim::masterplan::ReserveKind;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    fn planning() -> Village {
        let (w, _) = ec_sim::villages_report::brookside_managed();
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        plan_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyP), &mut v);
        assert!(v.planning.is_some());
        assert_eq!(v.inspect, Inspect::Plan);
        v
    }

    /// A lane north and two cottages on it, drawn with the tools.
    fn draw_lane(v: &mut Village) {
        let road = Command::BuildRoad {
            a: m(280, 40),
            b: m(280, 160),
            kind: ec_sim::geo::EdgeKind::Street,
            bend: None,
            raised: false,
        };
        assert!(build(v, road).unwrap().starts_with("Planned"));
        for y in [60, 72] {
            let c = Command::PlaceBuilding {
                def: "ec.cottage".into(),
                front: m(273, y),
                rot: 1,
            };
            assert!(build(v, c).unwrap().starts_with("Planned"));
        }
    }

    #[test]
    fn while_planning_the_tools_draw_and_enter_twice_builds_the_phase() {
        let mut v = planning();
        let roads = v.w.roads.len();
        let homes = v.w.graph.footprints.len();
        let hash = v.w.hash_without(&["masterplan", "journal"]);
        draw_lane(&mut v);
        // On the plan, in one new group, and nothing on the map.
        let ui = v.planning.clone().unwrap();
        assert_eq!(ui.group, 1);
        assert_eq!(v.w.masterplan.draft.items.len(), 3);
        assert!(v.w.masterplan.draft.items.iter().all(|i| i.group == 1));
        assert_eq!(v.w.roads.len(), roads);
        assert_eq!(v.w.hash_without(&["masterplan", "journal"]), hash);
        let text = crate::plan_view::panel_text(&v.w, &ui);
        assert!(text.contains("Drawing into phase 1 (3 to build)"), "{text}");

        let enter = keys(&[], KeyCode::Enter);
        plan_keys(&enter, &mut v);
        let ui = v.planning.clone().unwrap();
        assert!(ui.preview.as_ref().is_some_and(|p| p.preview.ok));
        assert!(ui.fresh(&v.w));
        assert!(
            v.messages[0].contains("Enter again builds phase 1"),
            "{:?}",
            v.messages
        );
        assert_eq!(v.w.roads.len(), roads, "a preview builds nothing");
        // A change to the plan makes the preview stale: Enter previews again.
        plan_keys(&keys(&[KeyCode::AltLeft], KeyCode::ArrowRight), &mut v);
        assert!(!v.planning.as_ref().unwrap().fresh(&v.w));
        plan_keys(&enter, &mut v);
        assert_eq!(v.w.roads.len(), roads);
        plan_keys(&enter, &mut v);
        assert_eq!(v.w.roads.len(), roads + 1, "{:?}", v.messages);
        assert_eq!(v.w.graph.footprints.len(), homes + 2);
        assert!(v.messages[0].contains("Built phase 1"), "{:?}", v.messages);
        assert!(v.planning.as_ref().unwrap().preview.is_none());
        // Moved a metre east before it was built.
        assert!(v
            .w
            .graph
            .footprints
            .iter()
            .any(|f| f.min.x < 274_000 && f.max.x >= 273_500 && f.min.y >= 59_000));

        // Ctrl+P away from the panel brings it back; on it, stops planning.
        v.inspect = Inspect::Village;
        plan_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyP), &mut v);
        assert_eq!(v.inspect, Inspect::Plan);
        assert!(v.planning.is_some());
        plan_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyP), &mut v);
        assert!(v.planning.is_none());
        assert_eq!(v.inspect, Inspect::Village);
        // Not planning: the tools build again.
        let c = Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(273, 120),
            rot: 1,
        };
        assert!(!build(&mut v, c).unwrap().starts_with("Planned"));
    }

    #[test]
    fn group_keys_move_turn_copy_and_take_off_and_ctrl_z_undoes() {
        let mut v = planning();
        draw_lane(&mut v);
        let drawn = v.w.masterplan.draft.clone();
        plan_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::ArrowUp),
            &mut v,
        );
        assert_ne!(v.w.masterplan.draft, drawn);
        assert!(
            v.messages[0].contains("0.0 m east and 10.0 m north"),
            "{:?}",
            v.messages
        );
        // Ctrl+Z on the plan panel undoes the plan edit, not a building.
        placing_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyZ), &mut v);
        assert_eq!(v.w.masterplan.draft, drawn);
        placing_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::ShiftLeft], KeyCode::KeyZ),
            &mut v,
        );
        assert_ne!(v.w.masterplan.draft, drawn);
        placing_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyZ), &mut v);
        assert_eq!(v.w.masterplan.draft, drawn);

        plan_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyX), &mut v);
        assert!(v.messages[0].contains("Turned Group 1"), "{:?}", v.messages);
        assert_ne!(v.w.masterplan.draft, drawn);
        placing_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyZ), &mut v);
        // Alt+C copies the group to the cursor, and the copy is chosen.
        v.cursor = Some(m(330, 300));
        plan_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyC), &mut v);
        let d = &v.w.masterplan.draft;
        assert_eq!(d.items.len(), 6, "{:?}", v.messages);
        let copy = v.planning.as_ref().unwrap().group;
        assert_ne!(copy, 1);
        assert_eq!(crate::plan_view::group_pivot(&v.w, copy), Some(m(330, 300)));
        // Tab goes round the groups and then a new one.
        let tab = keys(&[], KeyCode::Tab);
        plan_keys(&tab, &mut v);
        assert_eq!(v.planning.as_ref().unwrap().group, 0);
        plan_keys(&tab, &mut v);
        assert_eq!(v.planning.as_ref().unwrap().group, 1);
        // Delete takes the group off the plan, not the bulldozer's work.
        plan_keys(&keys(&[], KeyCode::Delete), &mut v);
        assert_eq!(v.w.masterplan.draft.items.len(), 3);
        assert_eq!(v.planning.as_ref().unwrap().group, 0);
        // PageUp and PageDown go round the phases.
        plan_keys(&keys(&[], KeyCode::PageDown), &mut v);
        assert_eq!(
            v.planning.as_ref().unwrap().phase,
            ec_sim::masterplan::PHASES
        );
        plan_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.planning.as_ref().unwrap().phase, 1);
    }

    #[test]
    fn g_keeps_land_each_way_and_shift_delete_lifts_it() {
        let mut v = planning();
        let g = keys(&[], KeyCode::KeyG);
        plan_keys(&g, &mut v);
        assert_eq!(v.tool, Tool::Reserve(0));
        plan_keys(&g, &mut v);
        plan_keys(&g, &mut v);
        assert_eq!(v.tool, Tool::Reserve(2));
        plan_keys(&g, &mut v);
        assert_eq!(v.tool, Tool::None);
        plan_keys(&g, &mut v);
        // Two corners are not enough.
        v.field_corners = vec![m(300, 200), m(400, 200)];
        plan_keys(&keys(&[], KeyCode::Enter), &mut v);
        assert!(v.w.masterplan.draft.reserves.is_empty());
        assert!(v.messages[0].contains("at least 3 corners"));
        v.field_corners = vec![m(300, 200), m(400, 200), m(400, 300), m(300, 300)];
        plan_keys(&keys(&[], KeyCode::Enter), &mut v);
        let r = &v.w.masterplan.draft.reserves;
        assert_eq!(r.len(), 1, "{:?}", v.messages);
        assert_eq!(r[0].kind, ReserveKind::GreenBelt);
        assert_eq!(v.tool, Tool::None);
        assert!(v.field_corners.is_empty());
        // Shift+Delete lifts the land under the cursor, if any.
        v.cursor = Some(m(100, -300));
        let lift = keys(&[KeyCode::ShiftLeft], KeyCode::Delete);
        plan_keys(&lift, &mut v);
        assert!(v.messages[0].contains("Point at the kept land"));
        v.cursor = Some(m(350, 250));
        plan_keys(&lift, &mut v);
        assert!(!v.w.masterplan.draft.reserves[0].live(), "{:?}", v.messages);
    }

    #[test]
    fn shift_enter_builds_the_phase_tomorrow_and_again_unsets_it() {
        let mut v = planning();
        draw_lane(&mut v);
        let se = keys(&[KeyCode::ShiftLeft], KeyCode::Enter);
        plan_keys(&se, &mut v);
        let tomorrow = day_of(v.w.tick) + 1;
        assert_eq!(
            v.w.masterplan
                .schedules
                .iter()
                .map(|s| (s.phase, s.day))
                .collect::<Vec<_>>(),
            vec![(1, tomorrow)]
        );
        plan_keys(&se, &mut v);
        assert!(v.w.masterplan.schedules.is_empty(), "{:?}", v.messages);
    }

    #[test]
    fn enter_builds_every_phase_up_to_the_one_previewed_and_a_refusal_keeps_undo() {
        let mut v = planning();
        draw_lane(&mut v);
        // A cottage in phase 1 that cannot stand: across Brookside's street.
        let bad = Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(150, 3),
            rot: 0,
        };
        assert!(build(&mut v, bad).unwrap().starts_with("Planned"));
        // Phase 2: a street east.
        plan_keys(&keys(&[], KeyCode::PageUp), &mut v);
        plan_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Tab), &mut v);
        let east = Command::BuildRoad {
            a: m(280, 100),
            b: m(380, 100),
            kind: ec_sim::geo::EdgeKind::Street,
            bend: None,
            raised: false,
        };
        assert!(build(&mut v, east).unwrap().starts_with("Planned"));
        assert_eq!(v.w.phase_drafts(2).len(), 1);
        // Something built by hand while paused, in the undo history.
        v.paused = true;
        {
            let Village { w, hist, .. } = &mut v;
            hist.submit(
                w,
                Command::PlaceBuilding {
                    def: "ec.cottage".into(),
                    front: m(200, -20),
                    rot: 2,
                },
            )
            .expect("by hand");
        }
        assert!(v.hist.last().is_some());
        let roads = v.w.roads.len();
        let enter = keys(&[], KeyCode::Enter);
        plan_keys(&enter, &mut v);
        assert!(
            !v.planning
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .preview
                .ok
        );
        plan_keys(&enter, &mut v);
        assert_eq!(v.w.roads.len(), roads, "nothing built");
        assert!(
            v.hist.last().is_some(),
            "a refused build keeps the undo history"
        );
        assert!(v.messages[0].contains("Not built"), "{:?}", v.messages);
        // The bad cottage off: Enter previews phases 1 and 2, and builds both.
        let bad_id = v.w.masterplan.draft.items[3].id;
        v.w.submit(Command::EditPlan {
            edit: ec_sim::masterplan::PlanEdit::RemoveItem { item: bad_id },
        })
        .unwrap();
        plan_keys(&enter, &mut v);
        assert!(
            v.planning
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .preview
                .ok
        );
        plan_keys(&enter, &mut v);
        assert_eq!(v.w.roads.len(), roads + 2, "{:?}", v.messages);
        assert!(v.w.phase_drafts(1).is_empty() && v.w.phase_drafts(2).is_empty());
        assert!(v.messages[0].contains("phase 2"), "{:?}", v.messages);
    }

    #[test]
    fn alt_c_copies_a_group_already_built_as_a_template() {
        let mut v = planning();
        draw_lane(&mut v);
        v.w.submit(Command::BuildPhase { phase: 1 }).unwrap();
        // Tab still finds the built group.
        v.planning.as_mut().unwrap().group = 0;
        plan_keys(&keys(&[], KeyCode::Tab), &mut v);
        assert_eq!(v.planning.as_ref().unwrap().group, 1);
        v.cursor = Some(m(330, 300));
        plan_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyC), &mut v);
        assert!(
            v.messages[0].contains("Copied Group 1 as Group 1 copy"),
            "{:?}",
            v.messages
        );
        let copy = v.planning.as_ref().unwrap().group;
        assert_ne!(copy, 1);
        assert_eq!(
            v.w.masterplan
                .draft
                .items
                .iter()
                .filter(|i| i.group == copy && i.built.is_none())
                .count(),
            3
        );
        assert_eq!(crate::plan_view::group_pivot(&v.w, copy), Some(m(330, 300)));
    }

    #[test]
    fn zoning_beside_a_street_still_on_the_plan_takes_the_side_clicked() {
        let mut v = planning();
        let west = Command::BuildRoad {
            a: m(400, 120),
            b: m(300, 120),
            kind: ec_sim::geo::EdgeKind::Street,
            bend: None,
            raised: false,
        };
        build(&mut v, west.clone()).unwrap();
        let mut built = v.w.clone();
        built.submit(west).unwrap();
        for y in [116, 124] {
            v.tool = Tool::Zone(0);
            zone_click(&mut v, 0, m(390, y));
            zone_click(&mut v, 0, m(310, y));
            let Some(Command::ZoneFrontage { left, .. }) =
                v.w.masterplan.draft.items.last().map(|i| i.work.clone())
            else {
                panic!("{:?}", v.messages);
            };
            assert_eq!(
                Some(left),
                built.frontage_side(m(390, y), m(310, y)),
                "y {y}"
            );
        }
    }
}

#[cfg(test)]
mod calendar_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn brookside() -> Village {
        let p = ec_sim::brookside::village_with(false);
        let mut w = p.w;
        w.run_until(ec_sim_core::time::at(3, 9, 0));
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.paused = true;
        v
    }

    fn building(v: &Village, kind: PlaceKind) -> u32 {
        v.w.places
            .iter()
            .find(|p| p.kind == kind)
            .map(|p| p.building.0)
            .expect("a place of that kind")
    }

    #[test]
    fn m_lists_a_market_shift_m_a_fete_ctrl_m_calls_off() {
        let mut v = brookside();
        // Not on a shop.
        v.inspect = Inspect::Building(building(&v, PlaceKind::Shop));
        calendar_keys(&keys(&[], KeyCode::KeyM), &mut v);
        assert!(v.w.community.list.is_empty());
        // The pub: a weekly market, then a fête.
        v.inspect = Inspect::Building(building(&v, PlaceKind::Pub));
        calendar_keys(&keys(&[], KeyCode::KeyM), &mut v);
        calendar_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::KeyM), &mut v);
        assert_eq!(v.w.community.list.len(), 2, "{:?}", v.w.community.log);
        let text = building_text(&v.w, building(&v, PlaceKind::Pub));
        assert!(text.contains("Next: "), "{text}");
        assert!(text.contains("Ctrl+M"), "{text}");
        // A second market at the same time is refused, and says why.
        calendar_keys(&keys(&[], KeyCode::KeyM), &mut v);
        assert_eq!(v.w.community.list.len(), 2);
        // Ctrl+M calls off the next (the market on Saturday morning).
        calendar_keys(&keys(&[KeyCode::ControlLeft], KeyCode::KeyM), &mut v);
        assert_eq!(v.w.community.list[0].off_days, vec![6]);
        // Plan mode keeps M to itself.
        v.planning = Some(crate::plan_view::PlanUi::default());
        calendar_keys(&keys(&[], KeyCode::KeyM), &mut v);
        assert_eq!(v.w.community.list.len(), 2);
    }
}

/// Section 71 (T-18 at G5): settings kept, keys moved, panel by keyboard,
/// shapes beside colours, words for what the lights show, captions.
#[cfg(test)]
mod access_tests {
    use super::*;
    use crate::settings::{Prefs, Settings, ITEMS};
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;
    use ec_sim::t30;
    use ec_sim_core::time::at;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ec_access_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// The keyboard and the settings systems as the game runs them, with
    /// the settings kept at `dir`.
    fn app(dir: &std::path::Path, prefs: Prefs) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin);
        app.insert_resource(Settings::new(prefs, dir.join(crate::settings::FILE_NAME)));
        app.insert_resource(Village::fresh(SimWorld::blank(1), dir.to_path_buf()));
        app.insert_resource(crate::wildlife_view::TextSize(0));
        app.insert_resource(crate::wildlife_view::ReducedMotion(false));
        app.add_systems(
            PreUpdate,
            (
                keys_unmap.before(bevy::input::InputSystems),
                (keys_map, settings_panel)
                    .chain()
                    .after(bevy::input::InputSystems),
            ),
        );
        app.add_systems(Update, settings_keep);
        app
    }

    fn key(app: &mut App, k: KeyCode, down: bool) {
        app.world_mut().write_message(KeyboardInput {
            key_code: k,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: if down {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    fn tap(app: &mut App, k: KeyCode) {
        key(app, k, true);
        app.update();
        key(app, k, false);
        app.update();
    }

    fn keys(app: &App) -> &ButtonInput<KeyCode> {
        app.world().resource::<ButtonInput<KeyCode>>()
    }

    #[test]
    fn a_moved_key_does_the_other_keys_job_and_never_sticks() {
        let d = tmp("moved");
        let mut p = Prefs::default();
        p.keys.move_job(KeyCode::KeyR, KeyCode::KeyT).unwrap();
        let mut app = app(&d, p);
        key(&mut app, KeyCode::KeyT, true);
        app.update();
        assert!(keys(&app).just_pressed(KeyCode::KeyR), "T does R's job");
        assert!(!keys(&app).pressed(KeyCode::KeyT));
        app.update();
        assert!(keys(&app).pressed(KeyCode::KeyR) && !keys(&app).just_pressed(KeyCode::KeyR));
        key(&mut app, KeyCode::KeyR, true);
        app.update();
        assert!(keys(&app).just_pressed(KeyCode::KeyT), "R does T's job");
        key(&mut app, KeyCode::KeyT, false);
        key(&mut app, KeyCode::KeyR, false);
        app.update();
        assert!(keys(&app).just_released(KeyCode::KeyR));
        assert!(keys(&app).just_released(KeyCode::KeyT));
        app.update();
        assert_eq!(keys(&app).get_pressed().count(), 0, "nothing stuck");
        // Keys not moved, and Shift, are as they were.
        key(&mut app, KeyCode::ShiftLeft, true);
        key(&mut app, KeyCode::KeyQ, true);
        app.update();
        assert!(keys(&app).pressed(KeyCode::ShiftLeft) && keys(&app).just_pressed(KeyCode::KeyQ));
    }

    #[test]
    fn the_panel_opens_on_ctrl_comma_pauses_and_keeps_what_is_changed() {
        let d = tmp("panel");
        let mut app = app(&d, Prefs::default());
        key(&mut app, KeyCode::ControlLeft, true);
        app.update();
        key(&mut app, KeyCode::Comma, true);
        app.update();
        {
            let s = app.world().resource::<Settings>();
            assert!(s.panel.is_some(), "Ctrl+, opens the settings");
            assert!(app.world().resource::<Village>().paused, "the game waits");
            assert!(
                !keys(&app).just_pressed(KeyCode::Comma),
                "the comma does not also turn a building"
            );
        }
        key(&mut app, KeyCode::Comma, false);
        key(&mut app, KeyCode::ControlLeft, false);
        app.update();
        // Down to reduced motion, Enter.
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(
            app.world()
                .resource::<ButtonInput<KeyCode>>()
                .get_pressed()
                .count(),
            0
        );
        tap(&mut app, KeyCode::Enter);
        assert!(
            app.world()
                .resource::<crate::wildlife_view::ReducedMotion>()
                .0
        );
        // Down to "move a key", R's job onto T.
        let to_move = ITEMS
            .iter()
            .position(|i| *i == crate::settings::Item::MoveKey)
            .unwrap();
        for _ in 1..to_move {
            tap(&mut app, KeyCode::ArrowDown);
        }
        tap(&mut app, KeyCode::Enter);
        tap(&mut app, KeyCode::KeyR);
        tap(&mut app, KeyCode::KeyT);
        tap(&mut app, KeyCode::Escape);
        {
            let s = app.world().resource::<Settings>();
            assert!(s.panel.is_none(), "Esc closes it");
            assert!(
                !app.world().resource::<Village>().paused,
                "the game goes on"
            );
            assert_eq!(s.prefs.keys.job_of(KeyCode::KeyT), KeyCode::KeyR);
        }
        // Kept in the file, for the next game.
        let (kept, notes) = crate::settings::load(&d.join(crate::settings::FILE_NAME));
        assert!(notes.is_empty(), "{notes:?}");
        assert!(kept.reduced_motion);
        assert_eq!(kept.keys.job_of(KeyCode::KeyT), KeyCode::KeyR);
        // And T now does R's job in the game.
        key(&mut app, KeyCode::KeyT, true);
        app.update();
        assert!(keys(&app).just_pressed(KeyCode::KeyR));
    }

    #[test]
    fn a_setting_changed_by_its_own_key_is_kept_too() {
        let d = tmp("hotkey");
        let mut app = app(&d, Prefs::default());
        app.world_mut()
            .resource_mut::<crate::wildlife_view::TextSize>()
            .0 = 2;
        app.world_mut().resource_mut::<Village>().present = crate::scene_view::Presentation::Gentle;
        app.update();
        let (kept, _) = crate::settings::load(&d.join(crate::settings::FILE_NAME));
        assert_eq!(kept.text, 2);
        assert!(kept.gentle);
    }

    #[test]
    fn every_signal_sign_and_crossing_state_has_its_own_shape() {
        let mut shapes = vec![
            aspect_glyph(Aspect::Red),
            aspect_glyph(Aspect::RedAmber),
            aspect_glyph(Aspect::Amber),
            aspect_glyph(Aspect::Green),
            sign_glyph(Sign::GiveWay).unwrap(),
            sign_glyph(Sign::Stop).unwrap(),
        ];
        let n = shapes.len();
        shapes.sort_by_key(|g| format!("{g:?}"));
        shapes.dedup();
        assert_eq!(shapes.len(), n, "no two states share a shape");
        assert_ne!(crossing_glyph(true), crossing_glyph(false));
        assert!(sign_glyph(Sign::None).is_none());
        // A closed road is crossed out every 10 m along its length.
        let marks = closed_marks(Vec3::ZERO, Vec3::new(35.0, 0.0, 0.0));
        assert_eq!(marks.len(), 3);
        assert!(closed_marks(Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0)).len() == 1);
    }

    #[test]
    fn high_contrast_panels_are_solid_and_lines_heavier() {
        assert_eq!(panel_background(true, false).alpha(), 1.0);
        assert_eq!(panel_background(true, true).alpha(), 1.0);
        assert!(panel_background(false, false).alpha() < 1.0);
        assert!(line_width(true) > line_width(false));
    }

    #[test]
    fn the_junction_panel_says_in_words_what_the_lights_and_crossing_show() {
        let f = t30::crossroads(t30::T30_SEED);
        let mut w = f.w.clone();
        w.run_until(at(1, 3, 30));
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.inspect = Inspect::Junction(f.j.0);
        let press = |v: &mut Village, k: KeyCode| {
            let mut b = ButtonInput::<KeyCode>::default();
            b.press(k);
            placing_keys(&b, v);
            junction_keys(&b, v);
        };
        press(&mut v, KeyCode::KeyL);
        for _ in 0..4 {
            let signal = v
                .jdraft
                .as_ref()
                .is_some_and(|d| d.crossings.iter().any(|c| c.kind == CrossingKind::Signal));
            if signal {
                break;
            }
            press(&mut v, KeyCode::KeyZ);
        }
        press(&mut v, KeyCode::Enter);
        assert!(v.w.traffic.lights(f.j).is_some(), "{:?}", v.messages);
        let mut seen = std::collections::BTreeSet::new();
        for m in 0..10 {
            v.w.run_until(at(1, 3, 31 + m));
            let p = junction_text(&v.w, f.j.0, 0, 0, None, None);
            for l in ["red", "green", "amber"] {
                if p.contains(&format!(", lights {l} now")) {
                    seen.insert(l);
                }
            }
            assert!(
                p.contains("(people may cross now)") || p.contains("(people wait now)"),
                "{p}"
            );
        }
        assert!(seen.contains("red") && seen.contains("green"), "{seen:?}");
    }

    #[test]
    fn captions_hear_a_collision_close_by_and_a_bell_before_a_funeral() {
        let mut w = SimWorld::blank(1);
        w.run_until(at(1, 9, 0));
        w.contact.incidents.push(ec_sim::model::Incident {
            id: ec_sim_core::ids::IncidentId(4),
            at: w.tick - 10,
            at_milli: 0,
            vehicle: ec_sim::model::MoverId::Car(ec_sim_core::ids::VehicleId(0)),
            actor: Actor::Resident(ResidentId(0)),
            pos: PosMm::new(0, 50_000, 0),
            rel_mm_s: 9_000,
            vehicle_mm_s: 9_000,
            harmless: false,
            contacts: 1,
            last: w.tick - 10,
            sampled: true,
            place: String::new(),
            cause: String::new(),
        });
        let me = ec_placeholder_view::P3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let cues = crate::captions::heard(&w, me, &[], &[], false);
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].what, "Brakes and a thud");
        assert_eq!(cues[0].dir, "north");
        let gentle = crate::captions::heard(&w, me, &[], &[], true);
        assert_eq!(gentle[0].what, "Sudden braking");
        // A minute later it is no longer heard.
        w.run_until(w.tick + crate::captions::BANG_FOR);
        assert!(crate::captions::heard(&w, me, &[], &[], false).is_empty());
        // The bell tolls in the quarter hour before a funeral, near the
        // church only.
        let mut w = ec_sim::funerals_report::town(true);
        let church = w
            .places
            .iter()
            .find(|p| p.kind == PlaceKind::Church)
            .expect("a church")
            .clone();
        let slot = w.tick + 20 * 60;
        w.funerals.open.push(ec_sim::funerals::Funeral {
            id: 9,
            who: ResidentId(0),
            name: "A. N. Other".into(),
            age: 90,
            died: w.tick,
            place: church.id,
            slot,
            burial: true,
            rest: None,
            mourners: vec![],
            cost_p: 0,
            estate_p: 0,
            others_p: 0,
            state: ec_sim::funerals::FuneralState::Arranged,
        });
        let pos = w.graph.node(church.node).pos;
        let near = ec_placeholder_view::p3(PosMm::new(pos.x + 100_000, pos.y, 0));
        let far = ec_placeholder_view::p3(PosMm::new(pos.x + 1_500_000, pos.y, 0));
        assert!(
            crate::captions::heard(&w, near, &[], &[], false).is_empty(),
            "not yet"
        );
        w.run_until(slot - 10 * 60);
        let cues = crate::captions::heard(&w, near, &[], &[], false);
        assert_eq!(cues.len(), 1, "{cues:?}");
        assert_eq!(cues[0].what, "Church bell tolling");
        assert_eq!(cues[0].dir, "west");
        assert!(
            crate::captions::heard(&w, far, &[], &[], false).is_empty(),
            "too far"
        );
    }

    #[test]
    fn no_bell_is_heard_for_a_funeral_held_in_the_towns() {
        // Review of PR 77: a village with no church holds its funerals in
        // the towns (the region place at the county boundary); no bell
        // tolls there.
        let mut w = ec_sim::funerals_report::town(false);
        assert!(!w.places.iter().any(|p| p.kind == PlaceKind::Church));
        let towns = w.region_place().expect("the towns");
        let slot = w.tick + 20 * 60;
        w.funerals.open.push(ec_sim::funerals::Funeral {
            id: 3,
            who: ResidentId(0),
            name: "A. N. Other".into(),
            age: 90,
            died: w.tick,
            place: towns,
            slot,
            burial: false,
            rest: None,
            mourners: vec![],
            cost_p: 0,
            estate_p: 0,
            others_p: 0,
            state: ec_sim::funerals::FuneralState::Arranged,
        });
        w.run_until(slot - 10 * 60);
        let pos = w.graph.node(w.place(towns).node).pos;
        let near = ec_placeholder_view::p3(PosMm::new(pos.x - 50_000, pos.y, 0));
        let cues = crate::captions::heard(&w, near, &[], &[], false);
        assert!(cues.is_empty(), "{cues:?}");
    }
}

#[cfg(test)]
mod looks_tests {
    use super::*;
    use ec_sim::looks::{Part, COLOURS, MIRRORED};
    use ec_sim::looks_report::{by_def, small_world};

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn on_the_shop() -> (Village, BuildingId) {
        let w = small_world(52);
        let b = by_def(&w, "ec.shop_with_flat");
        let mut v = Village::fresh(w, PathBuf::from("/tmp"));
        v.paused = true;
        v.inspect = Inspect::Building(b.0);
        (v, b)
    }

    /// Insert, Home and End paint the shop's door in the colour chosen;
    /// the panel shows the look, the colour chosen and its price.
    #[test]
    fn insert_home_and_end_paint_a_door() {
        let (mut v, b) = on_the_shop();
        let text = building_text(&v.w, b.0);
        assert!(text.contains("Look: "), "{text}");
        looks_keys(&keys(&[], KeyCode::End), &mut v);
        assert!(
            v.messages[0].contains("Choose a colour first"),
            "{:?}",
            v.messages
        );
        looks_keys(&keys(&[], KeyCode::Insert), &mut v);
        assert_eq!(v.look_draft.map(|d| d.part), Some(Part::Door));
        looks_keys(&keys(&[], KeyCode::Home), &mut v);
        let c = v
            .look_draft
            .and_then(|d| d.colour)
            .expect("a colour chosen");
        let panel = looks_view::draft_text(&v.w, b, v.look_draft.as_ref());
        assert!(panel.contains("End paints it"), "{panel}");
        assert!(panel.contains('£'), "{panel}");
        looks_keys(&keys(&[], KeyCode::End), &mut v);
        assert_eq!(
            v.w.look_of(b).door.and_then(|s| s.paint),
            Some(c),
            "{:?}",
            v.messages
        );
        assert!(v.messages[0].contains(COLOURS[c as usize].name));
        // Undone like any build while paused.
        undo_redo(&mut v, false);
        assert_ne!(v.w.look_of(b).door.and_then(|s| s.paint), Some(c));
    }

    /// Shift+End protects it; End then refuses and says Ctrl+End paints it
    /// anyway, which it does; Shift+End again lifts the protection.
    #[test]
    fn protection_needs_ctrl_end_to_paint_over() {
        let (mut v, b) = on_the_shop();
        looks_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::End), &mut v);
        assert!(v.w.protected(b), "{:?}", v.messages);
        looks_keys(&keys(&[], KeyCode::Insert), &mut v);
        looks_keys(&keys(&[], KeyCode::Home), &mut v);
        let c = v.look_draft.and_then(|d| d.colour).expect("a colour");
        looks_keys(&keys(&[], KeyCode::End), &mut v);
        assert!(v.messages[0].contains("Ctrl+End"), "{:?}", v.messages);
        assert_ne!(v.w.look_of(b).door.and_then(|s| s.paint), Some(c));
        looks_keys(&keys(&[KeyCode::ControlLeft], KeyCode::End), &mut v);
        assert_eq!(v.w.look_of(b).door.and_then(|s| s.paint), Some(c));
        looks_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::End), &mut v);
        assert!(!v.w.protected(b));
    }

    /// A part that cannot be painted (stone walls, thatch, no front
    /// door): Home says why.
    #[test]
    fn home_says_why_a_part_cannot_be_painted() {
        let (mut v, _) = on_the_shop();
        let (b, part, why) = (0..v.w.buildings.len() as u32)
            .flat_map(|b| ec_sim::looks::PARTS.map(|p| (BuildingId(b), p)))
            .find_map(|(b, p)| v.w.paint_choices(b, p).err().map(|e| (b, p, e)))
            .expect("something that cannot be painted");
        v.inspect = Inspect::Building(b.0);
        v.look_draft = Some(looks_view::Draft {
            building: b,
            part,
            colour: None,
        });
        looks_keys(&keys(&[], KeyCode::Home), &mut v);
        assert!(v.messages[0].contains(&why), "{:?}", v.messages);
        assert!(v.look_draft.is_some_and(|d| d.colour.is_none()));
    }

    /// Shift+Insert with the building tool out builds the next one
    /// mirrored; a building the same both ways round is built as drawn.
    #[test]
    fn shift_insert_builds_mirrored() {
        let (mut v, _) = on_the_shop();
        v.inspect = Inspect::Village;
        let i = v
            .defs
            .iter()
            .position(|d| d.id == "ec.shop_with_flat")
            .expect("shop");
        v.tool = Tool::Building(i);
        looks_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Insert), &mut v);
        assert!(v.mirror);
        assert_eq!(placing_id(&v, i), format!("ec.shop_with_flat{MIRRORED}"));
        let at = PosMm::new(200_000, 6_000, 0);
        v.ghost = Some(ec_sim::construction::Pose::quarter(at, 0));
        place_ghost(&mut v, i, at);
        let b = BuildingId(v.w.buildings.len() as u32 - 1);
        assert!(v.w.mirrored(b), "{:?}", v.messages);
        // A definition the same both ways round is placed as drawn.
        let sym = v
            .defs
            .iter()
            .position(|d| ec_sim::looks::mirrored(d).is_err())
            .expect("a symmetric building");
        assert_eq!(placing_id(&v, sym), v.defs[sym].id);
        looks_keys(&keys(&[KeyCode::ShiftLeft], KeyCode::Insert), &mut v);
        assert!(!v.mirror);
        assert_eq!(placing_id(&v, i), "ec.shop_with_flat");
    }

    /// The preview of a mirrored definition that is the same both ways
    /// round says so, rather than "unknown building".
    #[test]
    fn previewing_nothing_to_mirror_says_so() {
        let (v, _) = on_the_shop();
        let sym = v
            .defs
            .iter()
            .find(|d| ec_sim::looks::mirrored(d).is_err())
            .expect("a symmetric building");
        let p = v.w.preview_building_at(
            &format!("{}{MIRRORED}", sym.id),
            ec_sim::construction::Pose::quarter(PosMm::new(220_000, 6_000, 0), 0),
        );
        assert!(!p.ok);
        let r = p.reason.unwrap_or_default();
        assert!(r.contains("nothing to mirror"), "{r}");
    }
}

#[cfg(test)]
mod replace_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    /// GP-095: Ctrl+Insert offers what the inspected building could be
    /// rebuilt as, Ctrl+Shift+Insert rebuilds it, Alt+Insert every one
    /// like it nearby; its people stay.
    #[test]
    fn the_panel_rebuilds_a_cottage_in_stone_and_then_its_neighbours() {
        let mut v = Village::fresh(ec_sim::replace_report::lived_lane(), PathBuf::from("/tmp"));
        v.paused = true;
        v.inspect = Inspect::Building(1);
        let home = v.w.places_of_building(BuildingId(1));
        // Ctrl+Shift+Insert before choosing: it asks to choose.
        looks_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::ShiftLeft], KeyCode::Insert),
            &mut v,
        );
        assert!(v.messages.front().unwrap().contains("Ctrl+Insert first"));
        // Review: and again, still nothing rebuilt as an offer never shown.
        looks_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::ShiftLeft], KeyCode::Insert),
            &mut v,
        );
        assert!(v.messages.front().unwrap().contains("Ctrl+Insert first"));
        looks_keys(&keys(&[KeyCode::AltLeft], KeyCode::Insert), &mut v);
        assert!(v.messages.front().unwrap().contains("Ctrl+Insert first"));
        assert_eq!(v.w.building_defs[1], "ec.cottage");
        // Ctrl+Insert until the stone cottage is offered.
        let mut offered = false;
        for _ in 0..4 {
            looks_keys(&keys(&[KeyCode::ControlLeft], KeyCode::Insert), &mut v);
            if v.messages.front().unwrap().contains("as Stone cottage") {
                offered = true;
                break;
            }
        }
        assert!(offered, "{:?}", v.messages);
        looks_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::ShiftLeft], KeyCode::Insert),
            &mut v,
        );
        assert!(
            v.messages
                .front()
                .unwrap()
                .contains("Replaced 1 Cottage with Stone cottage"),
            "{:?}",
            v.messages.front()
        );
        assert_eq!(
            v.w.building_defs[1],
            ec_sim::replace_report::STONE,
            "only this one"
        );
        assert_eq!(v.w.building_defs[2], "ec.cottage");
        assert_eq!(v.w.places_of_building(BuildingId(1)), home);
        // Alt+Insert on Cottage 2: the rest within 100 m.
        v.inspect = Inspect::Building(2);
        for _ in 0..4 {
            looks_keys(&keys(&[KeyCode::ControlLeft], KeyCode::Insert), &mut v);
            if v.messages.front().unwrap().contains("as Stone cottage") {
                break;
            }
        }
        looks_keys(&keys(&[KeyCode::AltLeft], KeyCode::Insert), &mut v);
        assert!(
            v.messages.front().unwrap().contains("Replaced 5 × Cottage"),
            "{:?}",
            v.messages.front()
        );
        // Undo takes the last step back.
        let r = v.hist.undo(&mut v.w);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(v.w.building_defs[2], "ec.cottage");
        assert_eq!(v.w.building_defs[1], ec_sim::replace_report::STONE);
    }
}

/// Section 79: a street's cross-section designed from its panel.
#[cfg(test)]
mod road_design_ui_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    #[test]
    fn tab_and_page_keys_design_the_street_and_say_what_is_in_the_way() {
        let w = ec_sim::replace_report::lane();
        let e = w
            .way_at(PosMm::new(220_000, 0, 0), 2_000)
            .expect("the lane");
        let r = w.graph.edge(e).road.unwrap();
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.paused = true;
        v.inspect = Inspect::Way(e.0);
        // Tab to the left verge (lanes, lane width, left pavement, right
        // pavement, left verge).
        for _ in 0..4 {
            road_keys(&keys(&[], KeyCode::Tab), &mut v);
        }
        assert!(v.messages.front().unwrap().contains("left verge"));
        road_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.w.road_section(r).verge_l, 1_000);
        // Trees need a verge 1.5 m wide: widen it once more first.
        road_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.w.road_section(r).verge_l, 1_500);
        for _ in 0..4 {
            road_keys(&keys(&[], KeyCode::Tab), &mut v);
        }
        assert!(v.messages.front().unwrap().contains("trees"));
        road_keys(&keys(&[], KeyCode::PageUp), &mut v);
        assert_eq!(v.w.road_section(r).tree_m, 8);
        // The right verge (the cottages' side) runs into them at 3 m.
        v.road_part = 5;
        for _ in 0..4 {
            road_keys(&keys(&[], KeyCode::PageUp), &mut v);
        }
        let m = v.messages.front().unwrap().clone();
        assert!(m.contains("Not changed") && m.contains("Cottage"), "{m}");
        assert_eq!(v.w.road_section(r).verge_r, 2_000);
        // The panel shows the designer's line.
        let t = way_text(&v.w, e.0);
        assert!(t.contains("Cross-section"), "{t}");
        // Undo takes the last step back.
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert_eq!(v.w.road_section(r).verge_r, 1_500);
    }
}

/// Section 80: props placed, turned, moved and taken away from the keys.
#[cfg(test)]
mod prop_ui_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    #[test]
    fn a_bench_is_placed_turned_moved_and_taken_away() {
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.paused = true;
        v.tool = Tool::Prop(0);
        // Facing north: turn it a quarter with ] six times.
        v.prop_deg = 0;
        for _ in 0..6 {
            prop_keys(&keys(&[], KeyCode::BracketRight), &mut v);
        }
        assert_eq!(v.prop_deg, 90);
        let at = PosMm::new(220_000, -9_000, 0);
        prop_click(&mut v, 0, at);
        assert!(v.messages.front().unwrap().contains("placed Bench 1"));
        assert_eq!(v.w.props.list[0].face_x, 1000);
        // In the road: refused, saying so.
        prop_click(&mut v, 0, PosMm::new(220_000, -1_000, 0));
        assert!(v.messages.front().unwrap().contains("Not placed"));
        // Click it with no tool: its panel.
        v.tool = Tool::None;
        pick(&mut v, at);
        assert_eq!(v.inspect, Inspect::Prop(0));
        assert!(crate::prop_view::prop_text(&v.w, 0).contains("Bench 1"));
        prop_keys(&keys(&[KeyCode::AltLeft], KeyCode::ArrowRight), &mut v);
        assert_eq!(v.w.props.list[0].at.x, 220_500);
        prop_keys(&keys(&[], KeyCode::BracketLeft), &mut v);
        assert_eq!(
            crate::prop_view::deg_of(v.w.props.list[0].face_x, v.w.props.list[0].face_y),
            75
        );
        // Review: with another tool taken up, [ ] are that tool's.
        let face = (v.w.props.list[0].face_x, v.w.props.list[0].face_y);
        v.tool = Tool::Defence(ec_sim::defences::DefenceKind::Wall);
        prop_keys(&keys(&[], KeyCode::BracketRight), &mut v);
        assert_eq!((v.w.props.list[0].face_x, v.w.props.list[0].face_y), face);
        v.tool = Tool::None;
        // Undo the turn, then take it away.
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert_eq!(v.w.props.list[0].face_x, 1000);
        demolish_inspected(&mut v);
        assert!(v.w.props.list[0].removed, "{:?}", v.messages.front());
        // Ctrl+B again: the next kind.
        v.tool = Tool::Prop(0);
        assert!(matches!(v.tool, Tool::Prop(0)));
    }

    #[test]
    fn the_bulldozer_reaches_props_and_everything() {
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        let mut seen = Vec::new();
        for _ in 0..7 {
            bulldozer_key(&mut v);
            seen.push(v.clear);
        }
        assert!(seen.contains(&Some(ec_sim::demolition::PICK_PROPS)));
        assert!(seen.contains(&Some(7)));
        assert_eq!(
            ec_sim::demolition::pick_label(7),
            "buildings, roads and props"
        );
    }
}

/// Section 83: modules from a building's panel.
#[cfg(test)]
mod module_ui_tests {
    use super::*;

    #[test]
    fn alt_m_builds_a_classroom_block_and_alt_shift_m_takes_it_off() {
        let (w, school, _, _) = ec_sim::modules_report::services();
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.paused = true;
        v.inspect = Inspect::Building(school.0);
        module_press(&mut v, school, false);
        assert_eq!(v.w.modules_on(school).len(), 1);
        assert!(v.messages.front().unwrap().contains("150 places"));
        let panel = building_text(&v.w, school.0);
        assert!(panel.contains("Modules: 150 places"), "{panel}");
        module_press(&mut v, school, true);
        assert!(v.w.modules_on(school).is_empty());
    }
}

/// Section 82: painting the ground with the paint tool.
#[cfg(test)]
mod paint_ui_tests {
    use super::*;

    #[test]
    fn two_clicks_paint_a_band_shift_a_box_and_undo_lifts_it() {
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.paused = true;
        next_paint(&mut v);
        assert_eq!(v.tool, Tool::Paint(1));
        next_paint(&mut v);
        next_paint(&mut v);
        assert_eq!(v.tool, Tool::Paint(3));
        let before = v.w.state_hash();
        paint_click(&mut v, 3, PosMm::new(120_000, -30_000, 0), false, false);
        assert_eq!(v.paint_start, Some(PosMm::new(120_000, -30_000, 0)));
        assert!(v.w.ground_paint.cells.is_empty());
        paint_click(&mut v, 3, PosMm::new(140_000, -30_000, 0), false, false);
        assert_eq!(v.paint_start, None);
        // A band 3 m wide and 20 m long, round at the ends.
        let n = v.w.ground_paint.cells.len();
        assert!((60..=90).contains(&n), "{n}");
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert_eq!(v.w.state_hash(), before);
        paint_click(&mut v, 3, PosMm::new(120_000, -30_000, 0), false, false);
        paint_click(&mut v, 3, PosMm::new(130_000, -20_000, 0), true, false);
        assert_eq!(v.w.ground_paint.cells.len(), 100);
        // Alt+click: a dab, start or no start.
        paint_click(&mut v, 6, PosMm::new(150_500, -30_500, 0), false, true);
        assert_eq!(
            v.w.ground_paint_at(PosMm::new(150_500, -30_500, 0))
                .unwrap()
                .id,
            "cobble"
        );
    }

    #[test]
    fn esc_drops_the_stroke_and_keeps_the_tool() {
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.tool = Tool::Paint(2);
        v.paint_start = Some(PosMm::new(120_000, -30_000, 0));
        escape_keys(true, false, &mut v);
        assert_eq!((v.tool, v.paint_start), (Tool::Paint(2), None));
        escape_keys(true, false, &mut v);
        assert_eq!(v.tool, Tool::None);
    }
}

/// Section 81: a line of props drawn with the props tool.
#[cfg(test)]
mod prop_line_ui_tests {
    use super::*;

    #[test]
    fn shift_clicks_draw_a_curved_hedge_and_undo_takes_it_all_back() {
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.paused = true;
        let hedge = ec_sim::props::kind_named("hedge").unwrap() as usize;
        v.tool = Tool::Prop(hedge);
        let before = v.w.state_hash();
        prop_line_click(&mut v, hedge, PosMm::new(120_000, -20_000, 0), true, false);
        assert_eq!(v.prop_line, Some(PosMm::new(120_000, -20_000, 0)));
        // A plain click while a line is open does not place one.
        prop_line_click(&mut v, hedge, PosMm::new(150_000, -20_000, 0), false, false);
        assert!(v.w.props_standing().is_empty());
        prop_line_click(&mut v, hedge, PosMm::new(200_000, -40_000, 0), false, true);
        assert!(v.prop_bend.is_some());
        prop_line_click(&mut v, hedge, PosMm::new(280_000, -20_000, 0), true, false);
        let n = v.w.props_standing().len();
        assert!(n > 80, "{n}: {:?}", v.messages.front());
        assert_eq!(v.prop_line, None);
        assert!(v.hist.undo(&mut v.w).is_ok());
        assert_eq!(v.w.state_hash(), before);
    }

    #[test]
    fn esc_drops_the_line_and_keeps_the_tool() {
        // Review: Esc put the whole props tool away.
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.tool = Tool::Prop(9);
        v.prop_line = Some(PosMm::new(120_000, -20_000, 0));
        v.prop_bend = Some(PosMm::new(130_000, -25_000, 0));
        escape_keys(true, false, &mut v);
        assert_eq!(
            (v.tool, v.prop_line, v.prop_bend),
            (Tool::Prop(9), None, None)
        );
        // Again (no line open): the tool goes away as before.
        escape_keys(true, false, &mut v);
        assert_eq!(v.tool, Tool::None);
    }

    #[test]
    fn spacing_belongs_to_the_kind_it_was_set_for() {
        // Review: a lamp spacing carried over to fences.
        let mut v = Village::fresh(ec_sim::replace_report::lane(), std::env::temp_dir());
        v.tool = Tool::Prop(5);
        v.prop_spacing = Some(33_000);
        next_prop_kind(&mut v);
        assert_eq!(v.tool, Tool::Prop(6));
        assert_eq!(v.prop_spacing, None);
    }
}

#[cfg(test)]
mod fav_ui_tests {
    use super::*;
    use crate::favourites::{Favourites, Item};

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn village(tag: &str) -> Village {
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.paused = true;
        let dir = std::env::temp_dir().join(format!("ec_fav_ui_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        v.fav = Favourites::default();
        v.fav_path = dir.join(crate::favourites::FILE_NAME);
        v.fav_writable = true;
        v
    }

    #[test]
    fn alt_f_keeps_tools_and_alt_shift_f_takes_them_up_again_in_a_new_session() {
        let mut v = village("keep");
        v.tool = Tool::Prop(0);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        assert!(
            v.messages[0].contains("added to Favourites 1"),
            "{}",
            v.messages[0]
        );
        v.tool = Tool::Paint(3);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        // A building from a pack not installed now.
        v.fav.toggle(0, Item::Building("pack.gone".into())).unwrap();
        v.tool = Tool::Building(0);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        // Named.
        fav_keys(
            &keys(
                &[KeyCode::ControlLeft, KeyCode::AltLeft, KeyCode::ShiftLeft],
                KeyCode::KeyF,
            ),
            &mut v,
        );
        assert!(v.fav_naming.is_some() && v.typing());
        let m = name_fav_group(&mut v, "Garden bits");
        v.fav_naming = None;
        assert!(m.contains("Garden bits"), "{m}");
        // A new session reads it back.
        let path = v.fav_path.clone();
        let mut v2 = village("keep2");
        let (f, _, _) = Favourites::load(&path);
        v2.fav = f;
        assert_eq!(v2.fav.groups[0].name, "Garden bits");
        assert_eq!(v2.fav.groups[0].items.len(), 4);
        assert!(
            fav_line(&v2).contains("pack.gone (missing"),
            "{}",
            fav_line(&v2)
        );
        let next = |v: &mut Village| {
            fav_keys(
                &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyF),
                v,
            );
            v.messages[0].clone()
        };
        next(&mut v2);
        assert_eq!(v2.tool, Tool::Prop(0));
        next(&mut v2);
        assert_eq!(v2.tool, Tool::Paint(3));
        let m = next(&mut v2);
        assert_eq!(v2.tool, Tool::Building(0));
        assert!(m.contains("1 passed over"), "{m}");
        // The missing one is kept in the file.
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains("building pack.gone"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn taking_up_a_favourite_drops_the_last_props_spacing_and_bend() {
        // Review: a bench's 0.5 m spacing carried over to a favourite tree.
        let mut v = village("spacing");
        v.fav.toggle(0, Item::Prop("tree".into())).unwrap();
        v.tool = Tool::Prop(0);
        v.prop_spacing = Some(500);
        v.prop_bend = Some(PosMm::new(1, 1, 0));
        fav_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyF),
            &mut v,
        );
        assert_eq!(v.tool, Tool::Prop(8));
        assert_eq!(v.prop_spacing, None);
        assert_eq!(v.prop_bend, None);
    }

    #[test]
    fn alt_f_again_takes_it_out_and_ctrl_alt_f_moves_between_groups() {
        let mut v = village("groups");
        v.tool = Tool::Prop(1);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        assert!(v.messages[0].contains("taken out"), "{}", v.messages[0]);
        assert!(v.fav.groups[0].items.is_empty());
        // From an empty last group, back to the first.
        fav_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::AltLeft], KeyCode::KeyF),
            &mut v,
        );
        assert_eq!(v.fav_group, 0);
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        fav_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::AltLeft], KeyCode::KeyF),
            &mut v,
        );
        assert_eq!(v.fav_group, 1);
        v.tool = Tool::None;
        fav_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyF), &mut v);
        assert!(v.messages[0].contains("Take up"), "{}", v.messages[0]);
        let _ = std::fs::remove_dir_all(v.fav_path.parent().unwrap());
    }
}

#[cfg(test)]
mod eyedrop_tests {
    use super::*;
    use ec_sim::looks::Part;

    fn street() -> Village {
        let w = ec_sim::looks_report::show_street();
        let mut v = Village::fresh(w, std::env::temp_dir());
        v.paused = true;
        v
    }

    #[test]
    fn a_mirrored_painted_shop_is_built_again_mirrored_turned_and_painted() {
        let mut v = street();
        let src =
            v.w.looks
                .list
                .iter()
                .find(|l| l.mirrored)
                .map(|l| l.building)
                .expect("the mirrored shop");
        v.inspect = Inspect::Building(src.0);
        let m = eyedrop(&mut v);
        assert!(
            m.contains("(mirrored)") && m.contains("2 chosen colours"),
            "{m}"
        );
        assert!(v.mirror && matches!(v.tool, Tool::Building(_)));
        let Tool::Building(i) = v.tool else {
            unreachable!()
        };
        // Placed facing south (no turn): heading 0.
        assert_eq!(v.heading, 0);
        // Place it on open ground.
        let at = PosMm::new(320_000, 6_000, 0);
        v.ghost = Some(ec_sim::construction::Pose {
            front: at,
            face: placing::face_of(v.heading),
        });
        place_ghost(&mut v, i, at);
        assert!(
            v.messages[0].contains("painted as the one"),
            "{}",
            v.messages[0]
        );
        let new = BuildingId(v.w.buildings.len() as u32 - 1);
        assert_eq!(
            v.w.building_defs[new.index()],
            v.w.building_defs[src.index()]
        );
        let (a, b) = (v.w.look_record(src).unwrap(), v.w.look_record(new).unwrap());
        assert!(b.mirrored);
        let dir = |q: [PosMm; 4]| ((q[0].x - q[3].x).signum(), (q[0].y - q[3].y).signum());
        assert_eq!(
            dir(v.w.house_quad(new).unwrap()),
            dir(v.w.house_quad(src).unwrap())
        );
        for p in [Part::Door, Part::Windows, Part::Walls, Part::Roof] {
            assert_eq!(a.chosen(p), b.chosen(p), "{p:?}");
        }
    }

    #[test]
    fn colours_picked_up_are_dropped_with_the_tool() {
        // Review: after eyedropping a painted shop, then a bench, a shop
        // chosen with B was painted in the old shop's colours.
        let mut v = street();
        let src = v.w.looks.list.iter().find(|l| l.mirrored).unwrap().building;
        v.inspect = Inspect::Building(src.0);
        eyedrop(&mut v);
        assert!(v.drop_look.is_some());
        let bench = ec_sim::props::kind_named("bench").unwrap();
        v.w.submit(Command::PlaceProp {
            kind: bench,
            at: PosMm::new(300_000, -12_000, 0),
            face_x: 1,
            face_y: 0,
        })
        .unwrap();
        v.inspect = Inspect::Prop(v.w.props.list.len() as u32 - 1);
        eyedrop(&mut v);
        assert!(v.drop_look.is_none());
        // And another tool taken up (B, a favourite, Esc) lets them go too.
        v.inspect = Inspect::Building(src.0);
        eyedrop(&mut v);
        let Tool::Building(i) = v.tool else {
            unreachable!()
        };
        drop_look_kept(&mut v);
        assert!(v.drop_look.is_some());
        v.tool = Tool::Building((i + 1) % v.defs.len());
        drop_look_kept(&mut v);
        assert!(v.drop_look.is_none());
    }

    #[test]
    fn a_demolished_building_is_not_picked_up() {
        let mut v = street();
        let src = v.w.looks.list.iter().find(|l| l.mirrored).unwrap().building;
        // Empty homes only can be demolished: use a house.
        let house = ec_sim::looks_report::by_def(&v.w, "ec.cottage");
        let _ = src;
        let _ = v.w.submit(Command::ProtectBuilding {
            building: house,
            on: false,
        });
        v.w.submit(Command::Demolish { building: house }).unwrap();
        v.inspect = Inspect::Building(house.0);
        let before = v.tool;
        let m = eyedrop(&mut v);
        assert!(m.contains("not there now"), "{m}");
        assert_eq!(v.tool, before);
    }

    #[test]
    fn colours_that_could_not_be_painted_are_said_with_why() {
        // Review: a failed paint was passed over without a word.
        let mut v = street();
        let src = v.w.looks.list.iter().find(|l| l.mirrored).unwrap().building;
        v.inspect = Inspect::Building(src.0);
        eyedrop(&mut v);
        let Tool::Building(i) = v.tool else {
            unreachable!()
        };
        // A colour this shop can never take.
        v.drop_look = Some((i, [Some(u32::MAX), None, None, None]));
        let at = PosMm::new(320_000, 6_000, 0);
        v.ghost = Some(ec_sim::construction::Pose {
            front: at,
            face: placing::face_of(v.heading),
        });
        place_ghost(&mut v, i, at);
        assert!(
            v.messages[0].contains("door not painted:"),
            "{}",
            v.messages[0]
        );
    }

    #[test]
    fn a_prop_and_painted_ground_are_picked_up_as_they_are() {
        let mut v = street();
        let bench = ec_sim::props::kind_named("bench").unwrap();
        v.w.submit(Command::PlaceProp {
            kind: bench,
            at: PosMm::new(300_000, -12_000, 0),
            face_x: 1,
            face_y: 0,
        })
        .unwrap();
        v.inspect = Inspect::Prop(v.w.props.list.len() as u32 - 1);
        let m = eyedrop(&mut v);
        assert_eq!(v.tool, Tool::Prop(bench as usize));
        assert_eq!(v.prop_deg, crate::prop_view::deg_of(1, 0), "{m}");
        let gravel = ec_sim::ground_paint::MATERIALS
            .iter()
            .position(|m| m.id == "gravel")
            .unwrap();
        v.w.submit(Command::PaintGround {
            mat: gravel as u32,
            a: PosMm::new(300_000, -30_000, 0),
            b: PosMm::new(310_000, -30_000, 0),
            width_mm: 3_000,
            boxed: false,
        })
        .unwrap();
        v.inspect = Inspect::Village;
        v.cursor = Some(PosMm::new(305_000, -30_000, 0));
        let m = eyedrop(&mut v);
        assert_eq!(v.tool, Tool::Paint(gravel), "{m}");
        v.cursor = Some(PosMm::new(305_000, -60_000, 0));
        v.tool = Tool::None;
        assert!(eyedrop(&mut v).contains("click a building or prop first"));
        assert_eq!(v.tool, Tool::None);
    }
}

#[cfg(test)]
mod photo_tests {
    use super::*;
    use crate::photos::View;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    #[test]
    fn alt_p_asks_for_a_photo_and_alt_shift_p_goes_through_this_villages_places() {
        let w = ec_sim::redevelop_report::street_world();
        let seed = w.seed;
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_photo_keys_none"));
        v.paused = true;
        v.album = Default::default();
        photo_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyP),
            &mut v,
        );
        assert!(v.messages[0].contains("No photos"), "{}", v.messages[0]);
        photo_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyP), &mut v);
        assert_eq!(v.photo_req, Some(None));
        let view = View {
            focus: (1.0, 2.0),
            dist: 50.0,
            yaw: 0.0,
            street: None,
        };
        for (place, s) in [
            (None, seed),
            (None, seed + 1),
            (Some(0), seed),
            (None, seed),
        ] {
            let e = v.album.entry(place, s, 0, "Day 1".into(), view);
            v.album.photos.push(e);
        }
        photo_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyP),
            &mut v,
        );
        assert_eq!(v.compare, Some(0));
        assert!(v.messages[0].contains("2 photos"), "{}", v.messages[0]);
        photo_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::AltLeft], KeyCode::KeyP),
            &mut v,
        );
        assert_eq!(v.photo_req, Some(Some(0)));
        photo_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyP),
            &mut v,
        );
        assert_eq!(v.compare, Some(3));
        photo_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyP),
            &mut v,
        );
        assert_eq!(v.compare, None);
        assert!(v.messages[0].contains("ended"));
    }

    #[test]
    fn going_back_to_a_place_stands_where_it_was_taken() {
        use crate::photos::Street;
        let mut view = Viewer::default();
        let mut c = MainCamera {
            focus: Vec3::ZERO,
            dist: 300.0,
            yaw: 0.0,
        };
        // A panorama's place, from above: down into the street, level,
        // facing its first quarter.
        let pano = View {
            focus: (12.0, -40.0),
            dist: 0.0,
            yaw: 2.0,
            street: Some(Street { y: 0.0, pitch: 0.0 }),
        };
        stand_at(&mut view, &mut c, pano).unwrap();
        assert_eq!(view.mode, ViewMode::Street);
        assert_eq!(view.walker.at, Vec3::new(12.0, 0.0, -40.0));
        assert_eq!(view.walker.yaw, 2.0);
        assert_eq!(view.aerial_dist, 300.0);
        // A photo from above, from the street: back up where it stood.
        let above = View {
            focus: (5.0, 6.0),
            dist: 80.0,
            yaw: 1.0,
            street: None,
        };
        stand_at(&mut view, &mut c, above).unwrap();
        assert_eq!(view.mode, ViewMode::Aerial);
        assert_eq!(
            (c.focus, c.dist, c.yaw),
            (Vec3::new(5.0, 0.0, 6.0), 80.0, 1.0)
        );
        // Not from a seat on a train or bus.
        view.mode = ViewMode::Ride(street_view::Vehicle::Bus(ec_sim_core::ids::BusId(0)));
        assert!(stand_at(&mut view, &mut c, pano).is_err());
    }

    #[test]
    fn plain_p_and_ctrl_p_are_not_taken_by_alt_p() {
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_photo_keys_none"));
        v.paused = true;
        plan_keys(
            &keys(&[KeyCode::ControlLeft, KeyCode::AltLeft], KeyCode::KeyP),
            &mut v,
        );
        assert!(v.planning.is_none());
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    fn last(v: &Village) -> &str {
        v.messages.front().map(String::as_str).unwrap_or("")
    }

    #[test]
    fn alt_v_makes_previews_keeps_and_replays_a_route() {
        let out = std::env::temp_dir().join(format!("ec_route_keys_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, out.clone());
        v.paused = true;
        let alt = [KeyCode::AltLeft];
        let alt_shift = [KeyCode::AltLeft, KeyCode::ShiftLeft];
        let ctrl_alt = [KeyCode::ControlLeft, KeyCode::AltLeft];
        let all = [KeyCode::ControlLeft, KeyCode::AltLeft, KeyCode::ShiftLeft];
        // Nothing to preview, keep or play yet.
        route_keys(&keys(&alt_shift, KeyCode::KeyV), &mut v, 0.0);
        assert!(last(&v).contains("two keys"), "{}", last(&v));
        route_keys(&keys(&all, KeyCode::KeyV), &mut v, 0.0);
        assert!(last(&v).contains("No camera routes"), "{}", last(&v));
        // Alt+V asks the camera for a key (it is added there, timed).
        route_keys(&keys(&alt, KeyCode::KeyV), &mut v, 3.0);
        assert_eq!(v.route_req, Some(3.0));
        v.route_req = None;
        v.route_draft.add((0.0, 0.0), 100.0, 0.0, 0.0);
        v.route_draft.add((50.0, 0.0), 80.0, 0.0, 5.0);
        v.route_draft.add((60.0, 0.0), 80.0, 0.0, 5.0);
        // Alt+Backspace takes the last back.
        route_keys(&keys(&alt, KeyCode::Backspace), &mut v, 9.0);
        assert_eq!(v.route_draft.keys.len(), 2);
        // Preview, and again stops.
        route_keys(&keys(&alt_shift, KeyCode::KeyV), &mut v, 10.0);
        assert!(v.cine.as_ref().is_some_and(|p| p.saved.is_none()));
        route_keys(&keys(&alt_shift, KeyCode::KeyV), &mut v, 11.0);
        assert!(v.cine.is_none());
        // Keep it: written beside the saves, the draft cleared.
        route_keys(&keys(&ctrl_alt, KeyCode::KeyV), &mut v, 12.0);
        assert!(last(&v).contains("kept as Route 1"), "{}", last(&v));
        assert!(v.route_draft.keys.is_empty());
        assert_eq!(crate::routes::Routes::open(&out).0, v.routes);
        // Play the kept ones in turn; Esc stops; past the last says so.
        route_keys(&keys(&all, KeyCode::KeyV), &mut v, 13.0);
        assert_eq!(v.cine.as_ref().and_then(|p| p.saved), Some(0));
        route_keys(&keys(&[], KeyCode::Escape), &mut v, 14.0);
        assert!(v.cine.is_none());
        route_keys(&keys(&all, KeyCode::KeyV), &mut v, 15.0);
        assert!(last(&v).contains("last camera route"), "{}", last(&v));
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn another_world_forgets_the_route_in_hand() {
        // Review: a draft from the old region was kept under the new one's
        // seed, and the last route played stopped the next region's turn.
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_route_keys_world"));
        v.route_draft.add((0.0, 0.0), 10.0, 0.0, 0.0);
        v.route_clock = Some(1.0);
        v.cine_last = Some(4);
        v.cine = Some(Playing {
            route: v.route_draft.clone(),
            t: 0.0,
            saved: None,
        });
        forget_routes_in_hand(&mut v);
        assert!(v.route_draft.keys.is_empty());
        assert!(v.route_clock.is_none() && v.cine.is_none() && v.cine_last.is_none());
    }

    #[test]
    fn alt_shift_backspace_is_not_a_route_key_and_photos_wait_for_a_route() {
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_route_keys_shift"));
        v.route_draft.add((0.0, 0.0), 10.0, 0.0, 0.0);
        route_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::Backspace),
            &mut v,
            1.0,
        );
        assert_eq!(v.route_draft.keys.len(), 1);
        // Review: a photo during a route was taken from a moving camera.
        v.cine = Some(Playing {
            route: v.route_draft.clone(),
            t: 0.0,
            saved: None,
        });
        photo_keys(&keys(&[KeyCode::AltLeft], KeyCode::KeyP), &mut v);
        assert_eq!(v.photo_req, None);
        photo_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::KeyP),
            &mut v,
        );
        assert_eq!(v.compare, None);
        assert!(last(&v).contains("route plays"), "{}", last(&v));
    }

    #[test]
    fn alt_backspace_with_no_route_leaves_the_tools_alone() {
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_route_keys_none"));
        let tool = v.tool.clone();
        route_keys(&keys(&[KeyCode::AltLeft], KeyCode::Backspace), &mut v, 0.0);
        assert!(
            last(&v).contains("No camera route being made"),
            "{}",
            last(&v)
        );
        assert_eq!(format!("{:?}", v.tool), format!("{tool:?}"));
    }
}

#[cfg(test)]
mod stats_tests {
    use super::*;
    use ec_sim::stats_export::{Group, Selection, CSV_HEADER};

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    #[test]
    fn alt_f5_appends_a_dated_series_and_alt_shift_f5_chooses() {
        let out = std::env::temp_dir().join(format!("ec_stats_keys_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let w = ec_sim::redevelop_report::street_world();
        let seed = w.seed;
        let mut v = Village::fresh(w, out.clone());
        v.paused = true;
        v.game = "g".into();
        stats_keys(&keys(&[KeyCode::AltLeft], KeyCode::F5), &mut v);
        assert!(
            v.messages[0].contains("Statistics exported"),
            "{}",
            v.messages[0]
        );
        v.w.run_until(v.w.tick + ec_sim_core::TICKS_PER_DAY);
        stats_keys(
            &keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::F5),
            &mut v,
        );
        assert_eq!(v.stats_sel, Selection::Only(Group::Population));
        stats_keys(&keys(&[KeyCode::AltLeft], KeyCode::F5), &mut v);
        let f = out.join("stats").join(format!("village_{seed}_g.csv"));
        let t = std::fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = t.lines().collect();
        let all = ec_sim::stats_export::METRICS.len();
        let pop = ec_sim::stats_export::METRICS
            .iter()
            .filter(|m| m.group == Group::Population)
            .count();
        // One header; every metric, then the population ones a day later.
        assert_eq!(lines[0], CSV_HEADER);
        assert_eq!(lines.len(), 1 + all + pop);
        assert_eq!(t.matches(CSV_HEADER).count(), 1);
        assert!(
            lines[1].contains(",1,") && lines[all + 1].contains(",2,"),
            "{t}"
        );
        assert!(out.join("stats").join("METRICS.md").exists());
        // A file in another format is left as it is.
        std::fs::write(&f, "something else\n").unwrap();
        stats_keys(&keys(&[KeyCode::AltLeft], KeyCode::F5), &mut v);
        assert!(v.messages[0].contains("left as it is"), "{}", v.messages[0]);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "something else\n");
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn each_game_has_its_own_series_and_going_back_starts_another() {
        // Review: two games of one seed, or a save opened from earlier,
        // shared one file and its totals went back.
        let out = std::env::temp_dir().join(format!("ec_stats_games_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let mut w = ec_sim::redevelop_report::street_world();
        w.run_until(w.tick + 2 * ec_sim_core::TICKS_PER_DAY);
        let early = w.clone();
        w.run_until(w.tick + ec_sim_core::TICKS_PER_DAY);
        let (a, _) = export_stats(&w, Selection::All, &out, "game1").unwrap();
        let (b, _) = export_stats(&w, Selection::All, &out, "game2").unwrap();
        assert_ne!(a, b);
        // The same game again, later: the same series.
        let (a2, _) = export_stats(&w, Selection::All, &out, "game1").unwrap();
        assert_eq!(a, a2);
        // An earlier save of game 1: a series of its own from that day.
        let (a3, _) = export_stats(&early, Selection::All, &out, "game1").unwrap();
        assert_ne!(a3, a);
        assert!(a3.contains("_from_day3"), "{a3}");
        let (a4, _) = export_stats(&early, Selection::All, &out, "game1").unwrap();
        assert_eq!(a3, a4);
        let _ = std::fs::remove_dir_all(&out);
    }
}

#[cfg(test)]
mod unlock_tests {
    use super::*;

    fn keys(held: &[KeyCode], key: KeyCode) -> ButtonInput<KeyCode> {
        let mut k = ButtonInput::<KeyCode>::default();
        for h in held {
            k.press(*h);
        }
        k.press(key);
        k
    }

    #[test]
    fn alt_f1_switches_unlocks_and_leaves_who_pays_alone() {
        use ec_sim::unlocks::UnlockMode;
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_unlock_keys"));
        v.paused = true;
        let works = v.w.works.mode;
        let k = keys(&[KeyCode::AltLeft], KeyCode::F1);
        switch_keys(&k, &mut v);
        unlock_keys(&k, &mut v);
        assert_eq!(v.w.unlocks.mode, UnlockMode::Progression);
        assert_eq!(v.w.works.mode, works);
        assert!(v.inspect != Inspect::Switch);
        assert!(village_text(&v.w).contains("Unlocks: as the village grows"));
        unlock_keys(&k, &mut v);
        assert_eq!(v.w.unlocks.mode, UnlockMode::Immediate);
        assert!(v.messages[0].contains("your choice"), "{}", v.messages[0]);
    }

    #[test]
    fn alt_shift_f1_cycles_building_speed_not_unlocks() {
        use ec_sim::build_speed::BuildSpeed;
        let w = ec_sim::redevelop_report::street_world();
        let mut v = Village::fresh(w, std::env::temp_dir().join("ec_speed_keys"));
        v.paused = true;
        let unlocks = v.w.unlocks.mode;
        let works = v.w.works.mode;
        let k = keys(&[KeyCode::AltLeft, KeyCode::ShiftLeft], KeyCode::F1);
        switch_keys(&k, &mut v);
        unlock_keys(&k, &mut v);
        speed_keys(&k, &mut v);
        assert_eq!(v.w.speeds.speed, BuildSpeed::Accelerated);
        assert_eq!(v.w.unlocks.mode, unlocks);
        assert_eq!(v.w.works.mode, works);
        assert!(village_text(&v.w).contains("Building works:"));
        speed_keys(&k, &mut v);
        assert_eq!(v.w.speeds.speed, BuildSpeed::Instant);
        speed_keys(&k, &mut v);
        assert_eq!(v.w.speeds.speed, BuildSpeed::Realistic);
        // Plain Alt+F1 leaves the speed alone.
        let k = keys(&[KeyCode::AltLeft], KeyCode::F1);
        speed_keys(&k, &mut v);
        assert_eq!(v.w.speeds.speed, BuildSpeed::Realistic);
    }
}
