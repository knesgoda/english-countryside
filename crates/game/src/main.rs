//! English Countryside: first playable village (PLACEHOLDER VIEW).
//!
//! Bevy only reads the simulation and submits validated commands. All state,
//! routing and correctness live in `ec_sim`; boxes and capsules here are a
//! clearly labelled placeholder, and motion is the deterministic stand-in.
//!
//! Run:   cargo run --release -p ec_game
//! Bench: cargo run --release -p ec_game -- --bench-frames
//! Village from scratch: cargo run --release -p ec_game -- --blank
//!   (Management: the parish pays for public works; add --creative to build
//!   free, paid by an explicit subsidy)
//! First-session playtest (T-11): cargo run --release -p ec_game -- --playtest management
//!   (or creative); the session record is written to out/playtest_*.md

#![allow(clippy::type_complexity)] // Bevy query filters are idiomatic here.

mod builder;
mod calendar_view;
mod captions;
mod castle_view;
mod damage_view;
mod favourites;
mod field_view;
mod folk_ui;
mod looks_view;
mod paint_view;
mod photos;
mod placing;
mod plan_view;
mod prop_view;
mod region_view;
mod review_run;
mod road_view;
mod routes;
mod saves;
mod scene_view;
mod settings;
mod sheep_view;
mod site_view;
mod sky;
mod street_view;
mod water_view;
mod wet_view;
mod wildlife_view;
mod winter_view;
mod works_view;
mod zoning_view;

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};
use ec_placeholder_view::{frame, scenery, EdgeLook, P3, PLACEHOLDER_BANNER};
use ec_sim::fixture::{build, FixtureRefs, ACCEPTANCE_SEED, FIXTURE_NAME, FIXTURE_VERSION};
use ec_sim::model::{AccessKind, Phase, ResState, Support};
use ec_sim::{Command, World as SimWorld};
use ec_sim_core::ids::{NodeId, ShipmentId};
use ec_sim_core::time::{at, fmt_hm, fmt_tick};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Simulated seconds per real second for each speed key.
const SPEEDS: [f64; 4] = [1.0, 30.0, 60.0, 300.0];
const SPEED_NAMES: [&str; 4] = ["1x (real time)", "30x", "60x", "300x"];
const START_AT: (u64, u64, u64) = (1, 7, 50);
const SNAP_M: f32 = 8.0;
const BENCH_WARMUP: u32 = 120;
const BENCH_FRAMES_DEFAULT: u32 = 1800;

fn bench_frames() -> u32 {
    std::env::var("EC_BENCH_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(BENCH_FRAMES_DEFAULT)
}
const BENCH_RES: (u32, u32) = (1920, 1080);

fn to_bevy(p: P3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Inspect {
    Shop,
    Delivery,
    Resident(u32),
}

#[derive(Default)]
struct Playtest {
    started: Option<Instant>,
    first_inspect_delivery: Option<f64>,
    first_attempt: Option<f64>,
    first_success: Option<f64>,
    recovered: Option<(f64, u64)>,
    attempts: u32,
    rejected: Vec<String>,
    log: Vec<String>,
}

#[derive(Resource)]
struct Game {
    w: SimWorld,
    refs: FixtureRefs,
    acc: f64,
    speed: usize,
    paused: bool,
    tool: bool,
    tool_start: Option<NodeId>,
    hover: Option<NodeId>,
    cursor_ground: Option<Vec2>,
    preview: Option<Result<String, String>>,
    shipment: usize,
    inspect: Inspect,
    follow: Option<u32>,
    messages: VecDeque<String>,
    playtest: Playtest,
    out_dir: PathBuf,
    /// This game's id, kept in its saves (Section 55).
    game_id: String,
    bench: Option<Bench>,
    /// QA-only: drives the same commands a player would, for screenshots.
    autoplay: bool,
}

struct Bench {
    frame: u32,
    dts: Vec<f32>,
}

impl Game {
    fn msg(&mut self, m: impl Into<String>) {
        let m = format!("{}  {}", fmt_hm(self.w.tick), m.into());
        self.playtest.log.push(m.clone());
        self.messages.push_front(m);
        self.messages.truncate(6);
    }
    fn wall(&self) -> f64 {
        self.playtest
            .started
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }
    fn sid(&self) -> ShipmentId {
        self.refs.shipments[self.shipment]
    }
}

#[derive(Component)]
struct ResidentVis(usize);
#[derive(Component)]
struct CartVis(usize);
#[derive(Component)]
struct PayloadVis(usize);
#[derive(Component)]
struct PanelText;
#[derive(Component)]
struct HelpText;
#[derive(Component)]
struct ClockText;
#[derive(Component)]
struct MainCamera {
    focus: Vec3,
    dist: f32,
    yaw: f32,
}

/// Placeholder UI font. Bevy's built-in font is an ASCII subset with no
/// pound sign, and the village's money is in pounds and pence.
const UI_FONT: &[u8] = include_bytes!("../fonts/JetBrainsMono-Regular.ttf");

/// Replaces the default font for all text, in both views.
pub fn use_ui_font(mut fonts: ResMut<Assets<Font>>) {
    let _ = fonts.insert(AssetId::default(), Font::from_bytes(UI_FONT.to_vec()));
}

fn main() {
    let bench = std::env::args().any(|a| a == "--bench-frames");
    let out_dir = PathBuf::from(std::env::var("EC_OUT").unwrap_or_else(|_| "out".into()));
    let _ = std::fs::create_dir_all(&out_dir);
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--blank") {
        builder::run(out_dir, builder::Start::Blank);
        return;
    }
    if args.iter().any(|a| a == "--families") {
        builder::run(out_dir, builder::Start::Families);
        return;
    }
    if args.iter().any(|a| a == "--review") {
        // T-12 (Section 62): every review shot in turn, saved to out/review.
        builder::run(out_dir, builder::Start::Review);
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--region") {
        // T-01: a whole region from a seed (Section 52): --region [SEED]
        let seed = region_seed(&args, i).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2);
        });
        builder::run(out_dir, builder::Start::Region(seed));
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--playtest") {
        // T-11 first-session playtest: --playtest creative | management
        let preset = args
            .get(i + 1)
            .and_then(|p| ec_sim::playtest::Preset::parse(p))
            .unwrap_or_else(|| {
                eprintln!("usage: --playtest creative | management");
                std::process::exit(2);
            });
        builder::run(out_dir, builder::Start::Playtest(preset));
        return;
    }
    let (mut w, refs) = build(ACCEPTANCE_SEED);
    w.trace_enabled = true;
    w.run_until(at(START_AT.0, START_AT.1, START_AT.2));
    let window = Window {
        title: "English Countryside - first playable village (PLACEHOLDER VIEW)".into(),
        resolution: if bench {
            WindowResolution::new(BENCH_RES.0, BENCH_RES.1)
        } else {
            WindowResolution::new(1600, 900)
        },
        present_mode: if bench {
            PresentMode::AutoNoVsync
        } else {
            PresentMode::AutoVsync
        },
        ..default()
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.80)))
        .insert_resource(Game {
            w,
            refs,
            acc: 0.0,
            speed: 2,
            paused: false,
            tool: false,
            tool_start: None,
            hover: None,
            cursor_ground: None,
            preview: None,
            shipment: 1,
            inspect: Inspect::Shop,
            follow: None,
            messages: VecDeque::new(),
            playtest: Playtest::default(),
            out_dir,
            game_id: saves::new_game_id(),
            bench: if bench {
                Some(Bench {
                    frame: 0,
                    dts: Vec::new(),
                })
            } else {
                None
            },
            autoplay: std::env::var("EC_AUTOPLAY").is_ok(),
        })
        .add_systems(Startup, (use_ui_font, setup))
        .add_systems(
            Update,
            (
                input,
                advance_sim,
                sync_visuals,
                draw_network,
                camera_control,
                update_ui,
            )
                .chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut game: ResMut<Game>,
) {
    game.playtest.started = Some(Instant::now());
    let mat = |m: &mut Assets<StandardMaterial>, c: Color| {
        m.add(StandardMaterial {
            base_color: c,
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 160.0, 160.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCamera {
            focus: Vec3::new(-38.0, 0.0, -14.0),
            dist: 115.0,
            yaw: 0.0,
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
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(520.0, 0.2, 320.0))),
        MeshMaterial3d(mat(&mut mats, Color::srgb(0.42, 0.55, 0.33))),
        Transform::from_xyz(0.0, -0.15, 50.0),
    ));
    let (_, buildings, accesses) = scenery(&game.w);
    for b in buildings {
        let (min, max) = (to_bevy(b.min), to_bevy(b.max));
        let h = 3.2 * b.storeys as f32 + 1.5;
        let size = Vec3::new((max.x - min.x).abs(), h, (max.z - min.z).abs());
        let centre = Vec3::new((min.x + max.x) / 2.0, h / 2.0, (min.z + max.z) / 2.0);
        let colour = if b.is_shop {
            Color::srgb(0.86, 0.72, 0.45)
        } else {
            Color::srgb(0.80, 0.74, 0.62)
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(mat(&mut mats, colour)),
            Transform::from_translation(centre),
        ));
    }
    for a in accesses {
        let c = match a.kind {
            AccessKind::Public => Color::srgb(0.2, 0.4, 0.95),
            AccessKind::Residential => Color::srgb(0.2, 0.8, 0.3),
            AccessKind::Service => Color::srgb(1.0, 0.55, 0.1),
        };
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.5, 2.5))),
            MeshMaterial3d(mat(&mut mats, c)),
            Transform::from_translation(to_bevy(a.pos) + Vec3::Y * 1.25),
        ));
    }
    let person = meshes.add(Capsule3d::new(0.8, 1.4));
    let walker = mat(&mut mats, Color::srgb(0.15, 0.2, 0.75));
    for i in 0..game.w.residents.len() {
        commands.spawn((
            Mesh3d(person.clone()),
            MeshMaterial3d(walker.clone()),
            Transform::default(),
            Visibility::Hidden,
            ResidentVis(i),
        ));
    }
    for i in 0..game.w.carts.len() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.0, 0.8, 1.8))),
            MeshMaterial3d(mat(&mut mats, Color::srgb(0.45, 0.28, 0.12))),
            Transform::default(),
            CartVis(i),
        ));
    }
    for i in 0..game.w.payloads.len() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.2, 0.9, 1.2))),
            MeshMaterial3d(mat(&mut mats, Color::srgb(0.95, 0.6, 0.15))),
            Transform::default(),
            PayloadVis(i),
        ));
    }
    let panel = |top: f32, left: Option<f32>, right: Option<f32>, width: f32| Node {
        position_type: PositionType::Absolute,
        top: Val::Px(top),
        left: left.map(Val::Px).unwrap_or(Val::Auto),
        right: right.map(Val::Px).unwrap_or(Val::Auto),
        width: Val::Px(width),
        padding: UiRect::all(Val::Px(8.0)),
        ..default()
    };
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.82)),
        panel(8.0, Some(8.0), None, 500.0),
        ClockText,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 13.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.78)),
        panel(110.0, Some(8.0), None, 500.0),
        PanelText,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 13.0.into(),
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.9, 0.85)),
        BackgroundColor(Color::srgba(0.05, 0.07, 0.10, 0.75)),
        panel(8.0, None, Some(8.0), 330.0),
        HelpText,
    ));
}

fn cursor_ground(window: &Window, cam: (&Camera, &GlobalTransform)) -> Option<Vec2> {
    let c = window.cursor_position()?;
    let ray = cam.0.viewport_to_world(cam.1, c).ok()?;
    let d = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
    let p = ray.get_point(d);
    Some(Vec2::new(p.x, -p.z)) // back to sim metres (x east, y north)
}

fn nearest_node(w: &SimWorld, p: Vec2) -> Option<NodeId> {
    w.graph
        .nodes
        .iter()
        .map(|n| {
            (
                n.id,
                Vec2::new(n.pos.x as f32 / 1000.0, n.pos.y as f32 / 1000.0).distance(p),
            )
        })
        .filter(|(_, d)| *d <= SNAP_M)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

#[allow(clippy::too_many_arguments)]
fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut game: ResMut<Game>,
) {
    if game.bench.is_some() {
        return;
    }
    let (Ok(window), Ok(cam)) = (windows.single(), cams.single()) else {
        return;
    };
    game.cursor_ground = cursor_ground(window, cam);
    if keys.just_pressed(KeyCode::Space) {
        game.paused = !game.paused;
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
            game.speed = i;
            game.paused = false;
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        game.shipment = (game.shipment + 1) % game.refs.shipments.len();
        game.inspect = Inspect::Delivery;
    }
    if keys.just_pressed(KeyCode::KeyI) {
        game.inspect = match game.inspect {
            Inspect::Shop => Inspect::Delivery,
            _ => Inspect::Shop,
        };
        if game.inspect == Inspect::Delivery && game.playtest.first_inspect_delivery.is_none() {
            game.playtest.first_inspect_delivery = Some(game.wall());
        }
    }
    if keys.just_pressed(KeyCode::KeyF) {
        // Follow the carter of the inspected delivery, else the shopkeeper.
        let who = game.w.shipment(game.sid()).carter.map(|r| r.0).unwrap_or(0);
        game.follow = if game.follow == Some(who) {
            None
        } else {
            Some(who)
        };
        if let Some(r) = game.follow {
            game.inspect = Inspect::Resident(r);
        }
    }
    if keys.just_pressed(KeyCode::KeyT) {
        game.tool = !game.tool;
        game.tool_start = None;
        let m = if game.tool {
            "Temporary service access tool: click a street point, then a yard point. Esc to cancel."
        } else {
            "Tool off"
        };
        game.msg(m);
    }
    if keys.just_pressed(KeyCode::Escape) {
        game.tool = false;
        game.tool_start = None;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        let sid = game.sid();
        let r = game
            .w
            .submit(Command::CancelDeliveryAttempt { shipment: sid });
        game.msg(format!("Cancel {sid}: {}", r.unwrap_or_else(|e| e)));
    }
    if keys.just_pressed(KeyCode::KeyY) {
        let sid = game.sid();
        let r = game.w.submit(Command::RetryDelivery { shipment: sid });
        game.msg(format!("Retry {sid}: {}", r.unwrap_or_else(|e| e)));
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let last = game
            .w
            .graph
            .edges
            .iter()
            .rev()
            .find(|e| e.kind == ec_sim::geo::EdgeKind::TemporaryServiceAccess && !e.removed)
            .map(|e| e.id);
        if let Some(e) = last {
            let r = game.w.submit(Command::RemoveTemporaryAccess { edge: e });
            game.msg(r.unwrap_or_else(|e| e));
        }
    }
    if keys.just_pressed(KeyCode::F5) {
        let path = game.out_dir.join("quicksave.ecsave");
        let m = saves::save(&game.w, &path, &game.game_id);
        game.msg(m);
    }
    if keys.just_pressed(KeyCode::F9) {
        let path = game.out_dir.join("quicksave.ecsave");
        match saves::open(&path) {
            (Some((mut w, id)), said) => {
                w.trace_enabled = true;
                game.w = w;
                game.game_id = id;
                game.msg(said);
            }
            (None, said) => game.msg(said),
        }
    }
    // Tool hover and preview.
    game.hover = if game.tool {
        game.cursor_ground.and_then(|p| nearest_node(&game.w, p))
    } else {
        None
    };
    game.preview = match (game.tool_start, game.hover) {
        (Some(a), Some(b)) if a != b => Some(game.w.preview_temp_access(a, b).map(|p| {
            format!(
                "Valid: {:.1} m. Click to place.",
                p.length_mm as f64 / 1000.0
            )
        })),
        _ => None,
    };
    if mouse.just_pressed(MouseButton::Left) {
        if game.tool {
            match (game.tool_start, game.hover) {
                (None, Some(n)) => game.tool_start = Some(n),
                (Some(a), Some(b)) if a != b => {
                    game.playtest.attempts += 1;
                    if game.playtest.first_attempt.is_none() {
                        game.playtest.first_attempt = Some(game.wall());
                    }
                    let r = game.w.submit(Command::PlaceTemporaryAccess { a, b });
                    match r {
                        Ok(m) => {
                            if game.playtest.first_success.is_none() {
                                game.playtest.first_success = Some(game.wall());
                            }
                            game.tool = false;
                            game.tool_start = None;
                            game.msg(m);
                        }
                        Err(e) => {
                            game.playtest.rejected.push(e.clone());
                            game.msg(format!("Not placed: {e}"));
                        }
                    }
                }
                _ => game.tool_start = None,
            }
        } else if let Some(p) = game.cursor_ground {
            pick(&mut game, p);
        }
    }
}

fn pick(game: &mut Game, p: Vec2) {
    let w = &game.w;
    // Residents and the cart first, then buildings.
    let cart = w.cart_pos(game.refs.cart);
    if Vec2::new(cart.x as f32 / 1000.0, cart.y as f32 / 1000.0).distance(p) < 4.0 {
        if let Some(sid) = w.cart(game.refs.cart).shipment {
            game.shipment = sid.index();
        }
        game.inspect = Inspect::Delivery;
        return;
    }
    let hit = w
        .residents
        .iter()
        .filter(|r| !matches!(r.state, ResState::At(_)))
        .map(|r| {
            let q = w.resident_pos(r.id);
            (
                r.id.0,
                Vec2::new(q.x as f32 / 1000.0, q.y as f32 / 1000.0).distance(p),
            )
        })
        .filter(|(_, d)| *d < 2.5)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((rid, _)) = hit {
        game.inspect = Inspect::Resident(rid);
        return;
    }
    for f in &w.graph.footprints {
        let (x0, y0, x1, y1) = (
            f.min.x as f32 / 1000.0,
            f.min.y as f32 / 1000.0,
            f.max.x as f32 / 1000.0,
            f.max.y as f32 / 1000.0,
        );
        if p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 {
            if f.building == game.refs.shop_building {
                game.inspect = Inspect::Shop;
            } else if let Some(r) = w
                .residents
                .iter()
                .find(|r| w.place(r.home).building == f.building)
            {
                game.inspect = Inspect::Resident(r.id.0);
            }
            return;
        }
    }
}

fn advance_sim(time: Res<Time>, mut game: ResMut<Game>) {
    if let Some(b) = game.bench.as_mut() {
        // Fixed content per frame: exactly one tick per frame.
        b.frame += 1;
        game.w.step();
        game.acc = 0.0;
        return;
    }
    if game.autoplay {
        autoplay(&mut game);
    }
    if game.paused {
        return;
    }
    game.acc += time.delta_secs_f64().min(0.25) * SPEEDS[game.speed];
    let n = game.acc.floor() as u64;
    game.acc -= n as f64;
    let sid1 = game.refs.shipments[1];
    for _ in 0..n {
        let unmet0 = game.w.shop(game.refs.shop).unmet_visits;
        let blocked0: Vec<bool> = game
            .w
            .shipments
            .iter()
            .map(|s| s.blocked.is_some())
            .collect();
        game.w.step();
        let shop = game.w.shop(game.refs.shop).clone();
        if shop.unmet_visits > unmet0
            && (shop.unmet_visits == 1 || shop.unmet_visits.is_multiple_of(5))
        {
            let why = shop.last_unmet.map(|u| u.1).unwrap_or_default();
            game.msg(format!(
                "A customer left {} empty-handed ({why}). {} so far.",
                shop.name, shop.unmet_visits
            ));
        }
        let changed: Vec<(ShipmentId, bool)> = game
            .w
            .shipments
            .iter()
            .zip(blocked0)
            .filter(|(s, b)| s.blocked.is_some() != *b)
            .map(|(s, _)| (s.id, s.blocked.is_some()))
            .collect();
        for (sid, now_blocked) in changed {
            if now_blocked {
                game.msg(format!(
                    "Delivery {sid} has stopped. Press I or click the cart to see why."
                ));
            } else {
                game.msg(format!("Delivery {sid} is moving again."));
            }
        }
        if game.playtest.recovered.is_none() && game.w.shipment(sid1).committed_at.is_some() {
            let wall = game.wall();
            game.playtest.recovered = Some((wall, game.w.tick));
            game.msg("Delivery SHP-0001 committed: shelf restocked".to_string());
            write_playtest(&game);
        }
    }
}

fn autoplay(game: &mut Game) {
    let t = game.w.tick;
    if t < at(1, 8, 55) {
        game.speed = 3;
    } else if t < at(1, 9, 3) {
        game.speed = 1;
        game.inspect = Inspect::Delivery;
        game.follow = game.w.shipment(game.refs.shipments[1]).carter.map(|r| r.0);
    } else if t < at(1, 12, 30) {
        game.speed = 3;
        game.follow = None;
    } else if game.w.journal.is_empty() {
        let (a, b) = (game.refs.side_passage_street, game.refs.yard_side_gate);
        let r = game.w.submit(Command::PlaceTemporaryAccess { a, b });
        game.msg(r.unwrap_or_else(|e| e));
        game.speed = 1;
    }
}

fn sync_visuals(
    game: Res<Game>,
    mut people: Query<
        (&ResidentVis, &mut Transform, &mut Visibility),
        (Without<CartVis>, Without<PayloadVis>),
    >,
    mut carts: Query<(&CartVis, &mut Transform), (Without<ResidentVis>, Without<PayloadVis>)>,
    mut crates: Query<(&PayloadVis, &mut Transform), (Without<ResidentVis>, Without<CartVis>)>,
) {
    let f = frame(&game.w, game.acc as f32);
    for (v, mut t, mut vis) in &mut people {
        let r = &f.residents[v.0];
        t.translation = to_bevy(r.pos) + Vec3::Y * 1.5;
        *vis = if r.look.shown() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (v, mut t) in &mut carts {
        t.translation = to_bevy(f.carts[v.0].1) + Vec3::Y * 0.4 + Vec3::new(1.5, 0.0, 0.0);
    }
    for (v, mut t) in &mut crates {
        let p = &f.payloads[v.0];
        let off = match p.owner {
            Support::Cart(_) => Vec3::new(1.5, 0.0, 0.0),
            Support::Hands(_) => Vec3::new(0.6, 0.0, 0.0),
            _ => Vec3::ZERO,
        };
        t.translation = to_bevy(p.pos) + Vec3::Y * 0.35 + off;
    }
}

fn draw_network(game: Res<Game>, mut gizmos: Gizmos) {
    let (edges, _, _) = scenery(&game.w);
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
        let (a, b) = (to_bevy(e.a) + Vec3::Y * 0.15, to_bevy(e.b) + Vec3::Y * 0.15);
        gizmos.line(a, b, c);
        if matches!(
            e.look,
            EdgeLook::Street | EdgeLook::Closed | EdgeLook::Temporary | EdgeLook::ServiceLane
        ) {
            let side = (b - a).cross(Vec3::Y).normalize_or_zero() * 0.6;
            gizmos.line(a + side, b + side, c);
            gizmos.line(a - side, b - side, c);
        }
        if e.look == EdgeLook::Closed {
            // Repair barriers.
            let mid = (a + b) / 2.0;
            gizmos.line(
                mid + Vec3::new(-2.0, 1.0, -2.0),
                mid + Vec3::new(2.0, 1.0, 2.0),
                Color::srgb(1.0, 0.9, 0.9),
            );
            gizmos.line(
                mid + Vec3::new(-2.0, 1.0, 2.0),
                mid + Vec3::new(2.0, 1.0, -2.0),
                Color::srgb(1.0, 0.9, 0.9),
            );
        }
    }
    if game.tool {
        for n in &game.w.graph.nodes {
            let p = Vec3::new(n.pos.x as f32 / 1000.0, 0.2, -(n.pos.y as f32) / 1000.0);
            gizmos.sphere(
                Isometry3d::from_translation(p),
                0.6,
                Color::srgba(1.0, 1.0, 1.0, 0.5),
            );
        }
        let pos = |id: NodeId| {
            let n = game.w.graph.node(id);
            Vec3::new(n.pos.x as f32 / 1000.0, 0.4, -(n.pos.y as f32) / 1000.0)
        };
        if let Some(h) = game.hover {
            gizmos.sphere(
                Isometry3d::from_translation(pos(h)),
                1.6,
                Color::srgb(1.0, 1.0, 0.2),
            );
        }
        if let Some(s) = game.tool_start {
            gizmos.sphere(
                Isometry3d::from_translation(pos(s)),
                1.8,
                Color::srgb(0.2, 1.0, 1.0),
            );
            let end = game
                .hover
                .map(pos)
                .or(game.cursor_ground.map(|g| Vec3::new(g.x, 0.4, -g.y)));
            if let Some(e) = end {
                let ok = matches!(game.preview, Some(Ok(_)));
                gizmos.line(
                    pos(s),
                    e,
                    if ok {
                        Color::srgb(0.2, 1.0, 0.2)
                    } else {
                        Color::srgb(1.0, 0.2, 0.2)
                    },
                );
            }
        }
    }
}

fn camera_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut game: ResMut<Game>,
    mut cams: Query<(&mut MainCamera, &mut Transform)>,
    mut exit: MessageWriter<AppExit>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let Ok((mut cam, mut t)) = cams.single_mut() else {
        return;
    };
    if let Some(b) = game.bench.as_mut() {
        // Fixed camera route: one slow orbit with a fixed zoom pulse.
        let f = b.frame.saturating_sub(1) as f32;
        cam.yaw = f / bench_frames() as f32 * std::f32::consts::TAU;
        cam.dist = 140.0 + 60.0 * (f / bench_frames() as f32 * std::f32::consts::TAU * 2.0).cos();
        cam.focus = Vec3::new(0.0, 0.0, -10.0);
        if b.frame > BENCH_WARMUP {
            b.dts.push(time.delta_secs());
        }
        if b.frame >= BENCH_WARMUP + bench_frames() {
            let actual = windows
                .single()
                .map(|w| {
                    format!(
                        "{}x{} physical, scale factor {}",
                        w.physical_width(),
                        w.physical_height(),
                        w.scale_factor()
                    )
                })
                .unwrap_or_else(|_| "unknown".into());
            write_frame_bench(&game, &actual);
            exit.write(AppExit::Success);
        }
    } else {
        let dt = time.delta_secs();
        let pan = cam.dist * 0.8 * dt;
        let (s, c) = cam.yaw.sin_cos();
        let fwd = Vec3::new(-s, 0.0, -c);
        let right = Vec3::new(c, 0.0, -s);
        let mut mv = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            mv += fwd;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            mv -= fwd;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            mv += right;
        }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            mv -= right;
        }
        if mv != Vec3::ZERO {
            game.follow = None;
        }
        cam.focus += mv * pan;
        if keys.pressed(KeyCode::KeyQ) {
            cam.yaw += dt * 1.2;
        }
        if keys.pressed(KeyCode::KeyE) {
            cam.yaw -= dt * 1.2;
        }
        let zoom = scroll.delta.y;
        if keys.pressed(KeyCode::Equal) || zoom > 0.0 {
            cam.dist *= 0.97;
        }
        if keys.pressed(KeyCode::Minus) || zoom < 0.0 {
            cam.dist *= 1.03;
        }
        cam.dist = cam.dist.clamp(12.0, 450.0);
        if let Some(r) = game.follow {
            let p = game.w.resident_pos(ec_sim_core::ids::ResidentId(r));
            let target = Vec3::new(p.x as f32 / 1000.0, 0.0, -(p.y as f32) / 1000.0);
            cam.focus = cam.focus.lerp(target, (dt * 4.0).min(1.0));
        }
    }
    let (s, c) = cam.yaw.sin_cos();
    let eye = cam.focus + Vec3::new(s, 0.0, c) * cam.dist * 0.75 + Vec3::Y * cam.dist * 0.75;
    *t = Transform::from_translation(eye).looking_at(cam.focus, Vec3::Y);
}

fn delivery_text(game: &Game) -> String {
    let w = &game.w;
    let sid = game.sid();
    let sh = w.shipment(sid);
    let d = w.diagnose(sid);
    let mut s = format!(
        "DELIVERY {sid}  ({} of {}, Tab for next)\nStatus: {}\nStep: {} (attempt {})\nCrate {}: {}\n",
        game.shipment + 1,
        game.refs.shipments.len(),
        d.state.label().to_uppercase(),
        sh.phase.label(),
        sh.attempt,
        w.payload(sh.payload).label,
        d.payload_owner
    );
    if !d.causes.is_empty() {
        s.push_str("\nWhy:\n");
        for (st, line) in &d.causes {
            s.push_str(&format!(" - {}: {}\n", st.label(), line));
        }
    }
    s.push_str("\nShop access:\n");
    for c in &d.context {
        s.push_str(&format!(" - {c}\n"));
    }
    s.push_str("\nHistory:\n");
    for (t, h) in sh.history.iter().rev().take(5) {
        s.push_str(&format!(" {} {}\n", fmt_hm(*t), h));
    }
    s
}

fn resident_text(game: &Game, r: u32) -> String {
    folk_ui::person_text(&game.w, ec_sim_core::ids::ResidentId(r))
}

fn update_ui(
    game: Res<Game>,
    mut clock: Query<&mut Text, (With<ClockText>, Without<PanelText>, Without<HelpText>)>,
    mut panel: Query<&mut Text, (With<PanelText>, Without<ClockText>, Without<HelpText>)>,
    mut help: Query<&mut Text, (With<HelpText>, Without<ClockText>, Without<PanelText>)>,
) {
    let w = &game.w;
    if let Ok(mut t) = clock.single_mut() {
        let speed = if game.paused {
            "PAUSED".to_string()
        } else {
            SPEED_NAMES[game.speed].to_string()
        };
        let shop = w.shop(game.refs.shop);
        let mut s = format!(
            "{}   speed {}   shelf {} units\n{}\n",
            fmt_tick(w.tick),
            speed,
            shop.shelf_units,
            PLACEHOLDER_BANNER
        );
        if game.tool {
            s.push_str("TOOL: temporary service access. ");
            match &game.preview {
                Some(Ok(m)) => s.push_str(m),
                Some(Err(e)) => s.push_str(&format!("Invalid: {e}")),
                None => s.push_str(if game.tool_start.is_some() {
                    "Pick the second point."
                } else {
                    "Pick the first point."
                }),
            }
        }
        t.0 = s;
    }
    if let Ok(mut t) = panel.single_mut() {
        let mut s = match game.inspect {
            Inspect::Shop => {
                let mut s = String::from("SHOP INSPECTOR (I toggles shop/delivery)\n");
                for l in w.shop_report(game.refs.shop) {
                    s.push_str(&l);
                    s.push('\n');
                }
                let hh = &w.households[game.refs.shop_household.index()];
                s.push_str(&format!(
                    "Home above: {} ({}), {} members\n",
                    hh.name,
                    hh.id,
                    hh.members.len()
                ));
                s
            }
            Inspect::Delivery => delivery_text(&game),
            Inspect::Resident(r) => resident_text(&game, r),
        };
        s.push_str("\nMessages:\n");
        for m in &game.messages {
            s.push_str(&format!(" {m}\n"));
        }
        t.0 = s;
    }
    if let Ok(mut t) = help.single_mut() {
        let phase = w.shipment(game.sid()).phase;
        t.0 = format!(
            "CONTROLS\nSpace pause   1-4 speed\nWASD/arrows pan   Q/E rotate\nWheel or +/- zoom\nClick shop, house, person or cart\nI shop/delivery   Tab next delivery\nF follow carter   T service-access tool\nR remove last temporary access\nC cancel attempt   Y retry\nF5 save   F9 load\n\nLegend: blue post shop front,\ngreen post home door, orange post\ngoods-in. Red road = closed.\nYellow = temporary access.\n\nFixture {FIXTURE_NAME} v{FIXTURE_VERSION}\nseed 0x{ACCEPTANCE_SEED:X}\ninspected step: {}",
            if phase == Phase::Done { "done" } else { phase.label() }
        );
    }
}

pub fn stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn build_id() -> String {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    format!(
        "ec_game {} ({profile}, {} {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn write_playtest(game: &Game) {
    let p = &game.playtest;
    let f = |v: Option<f64>| {
        v.map(|s| format!("{s:.0} s"))
            .unwrap_or_else(|| "not reached".into())
    };
    let mut s = format!(
        "# Playtest record\nfixture: {FIXTURE_NAME} v{FIXTURE_VERSION}\nseed: 0x{ACCEPTANCE_SEED:X}\nbuild: {}\nstart: {}\n\
first opened delivery inspector (I): {}\nfirst placement attempt: {}\nfirst valid placement: {}\nplacement attempts: {}\n\
recovery (SHP-0001 committed): {}\nrejected reasons:\n",
        build_id(),
        fmt_hm(at(START_AT.0, START_AT.1, START_AT.2)),
        f(p.first_inspect_delivery),
        f(p.first_attempt),
        f(p.first_success),
        p.attempts,
        p.recovered.map(|(s, t)| format!("{s:.0} s wall, sim {}", fmt_tick(t))).unwrap_or_else(|| "not reached".into()),
    );
    for r in &p.rejected {
        s.push_str(&format!(" - {r}\n"));
    }
    s.push_str("log:\n");
    for l in &p.log {
        s.push_str(&format!(" {l}\n"));
    }
    s.push_str(&format!(
        "state hash at write: {:016x}\n",
        game.w.state_hash()
    ));
    let _ = std::fs::write(game.out_dir.join(format!("playtest_{}.txt", stamp())), s);
}

fn write_frame_bench(game: &Game, actual_res: &str) {
    let Some(b) = &game.bench else { return };
    let mut ms: Vec<f32> = b.dts.iter().map(|d| d * 1000.0).collect();
    ms.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f32| {
        ms.get(((ms.len() as f32 - 1.0) * p).round() as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let s = format!(
        "# Frame benchmark (placeholder view)\nfixture: {FIXTURE_NAME} v{FIXTURE_VERSION}\nseed: 0x{ACCEPTANCE_SEED:X}\nbuild: {}\n\
resolution: {}x{} requested physical; actual {actual_res}\npresent_mode: AutoNoVsync\ngraphics: placeholder meshes, no shadows, gizmo network\n\
camera_route: fixed orbit, {} frames after {BENCH_WARMUP} warmup, 1 sim tick per frame from {}\n\
frames: {}\nframe_ms: p50={:.3} p95={:.3} p99={:.3} max={:.3}\nfinal_state_hash: {:016x}\n",
        build_id(),
        BENCH_RES.0,
        BENCH_RES.1,
        bench_frames(),
        fmt_hm(at(START_AT.0, START_AT.1, START_AT.2)),
        ms.len(),
        pct(0.5),
        pct(0.95),
        pct(0.99),
        ms.last().copied().unwrap_or(0.0),
        game.w.state_hash()
    );
    let mut path = game.out_dir.join(format!("bench_frames_{}.txt", stamp()));
    let mut n = 2;
    while path.exists() {
        path = game
            .out_dir
            .join(format!("bench_frames_{}_{n}.txt", stamp()));
        n += 1;
    }
    let _ = std::fs::write(&path, &s);
    println!("{s}Wrote {}", path.display());
}

/// The seed after `--region` (at `args[i]`): seed 52 when none follows
/// (or another flag does); anything else that is not a whole number is
/// refused rather than read as 52.
fn region_seed(args: &[String], i: usize) -> Result<u64, String> {
    match args.get(i + 1) {
        None => Ok(ec_sim::regiongen_report::SEED),
        Some(a) if a.starts_with("--") => Ok(ec_sim::regiongen_report::SEED),
        Some(a) => a.parse().map_err(|_| {
            format!(
                "--region {a}: a seed is a whole number from 0 to {} (usage: --region [SEED])",
                u64::MAX
            )
        }),
    }
}

#[cfg(test)]
mod region_seed_tests {
    use super::region_seed;

    fn args(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn the_seed_after_region_is_read_and_a_bad_one_refused() {
        assert_eq!(region_seed(&args(&["ec_game", "--region", "7"]), 1), Ok(7));
        assert_eq!(region_seed(&args(&["ec_game", "--region"]), 1), Ok(52));
        assert_eq!(
            region_seed(&args(&["ec_game", "--region", "--creative"]), 1),
            Ok(52)
        );
        for bad in ["5x", "-3", "seven"] {
            let e = region_seed(&args(&["ec_game", "--region", bad]), 1).unwrap_err();
            assert!(e.contains(bad) && e.contains("--region"), "{e}");
        }
    }
}
