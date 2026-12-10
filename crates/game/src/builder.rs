//! Village builder mode (PLACEHOLDER VIEW): start from a blank map with one
//! road to the region, lay roads, place buildings and watch households move in.
//! Every action is a validated, journaled simulation command.
//!
//! Run: cargo run --release -p ec_game -- --blank

use crate::{cursor_ground, to_bevy, MainCamera, SPEEDS, SPEED_NAMES};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use ec_placeholder_view::{frame, scenery, EdgeLook, ResidentLook, PLACEHOLDER_BANNER};
use ec_sim::construction::footprint_of;
use ec_sim::content;
use ec_sim::geo::EdgeKind;
use ec_sim::model::{AccessKind, PlaceKind, ResState};
use ec_sim::{Command, World as SimWorld};
use ec_sim_core::time::{at, fmt_hm, fmt_tick};
use ec_sim_core::PosMm;
use std::collections::VecDeque;
use std::path::PathBuf;

const ROAD_KINDS: [EdgeKind; 3] = [EdgeKind::Street, EdgeKind::Footpath, EdgeKind::ServiceLane];
const SEED: u64 = 0x00EC_B1A2;
const MAX_HOUSEHOLDS: u32 = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    None,
    Road(usize),
    Building(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Inspect {
    Village,
    Building(u32),
    Resident(u32),
}

#[derive(Resource)]
struct Village {
    w: SimWorld,
    acc: f64,
    speed: usize,
    paused: bool,
    tool: Tool,
    rot: u32,
    road_start: Option<PosMm>,
    cursor: Option<PosMm>,
    preview: Option<Result<String, String>>,
    preview_key: Option<(PosMm, Option<PosMm>, Tool, u32, usize)>,
    inspect: Inspect,
    messages: VecDeque<String>,
    out_dir: PathBuf,
    spawned_buildings: usize,
    spawned_accesses: usize,
    spawned_residents: usize,
    /// Set after loading a save: scenery and people are rebuilt from scratch.
    reload: bool,
    defs: Vec<content::BuildingDef>,
}

impl Village {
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
#[derive(Component)]
struct ClockText;
#[derive(Component)]
struct PanelText;
#[derive(Component)]
struct HelpText;

pub fn run(out_dir: PathBuf) {
    let mut w = SimWorld::blank(SEED);
    w.trace_enabled = false;
    w.run_until(at(1, 7, 0));
    if std::env::var("EC_AUTOPLAY").is_ok() {
        qa_village(&mut w);
    }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "English Countryside - village from scratch (PLACEHOLDER VIEW)".into(),
                resolution: WindowResolution::new(1600, 900),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.80)))
        .insert_resource(Village {
            w,
            acc: 0.0,
            speed: 1,
            paused: false,
            tool: Tool::Road(0),
            rot: 0,
            road_start: None,
            cursor: None,
            preview: None,
            preview_key: None,
            inspect: Inspect::Village,
            messages: VecDeque::new(),
            out_dir,
            spawned_buildings: 0,
            spawned_accesses: 0,
            spawned_residents: 0,
            reload: false,
            defs: content::catalogue(),
        })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (input, advance, spawn_new, sync, draw, camera, ui).chain(),
        )
        .run();
}

/// QA only: the same commands a player would issue, for screenshots.
fn qa_village(w: &mut SimWorld) {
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
    let _ = w.submit(Command::SetSettlement {
        enabled: true,
        max_households: MAX_HOUSEHOLDS,
    });
    w.run_until(at(1, 16, 30));
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut v: ResMut<Village>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::default(),
        MainCamera {
            focus: Vec3::new(210.0, 0.0, 0.0),
            dist: 140.0,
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
    let (hx, hy) = (
        ec_sim::blank::MAP_HALF_X as f32 / 1000.0,
        ec_sim::blank::MAP_HALF_Y as f32 / 1000.0,
    );
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(hx * 2.0, 0.2, hy * 2.0))),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.55, 0.33),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.15, 0.0),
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
    commands.spawn((text(15.0, 8.0, Some(8.0), None, 560.0), ClockText));
    commands.spawn((text(13.0, 130.0, Some(8.0), None, 460.0), PanelText));
    commands.spawn((text(13.0, 8.0, None, Some(8.0), 340.0), HelpText));
    v.msg(
        "A blank map. The regional road comes in from the east. Build a street off it, then homes.",
    );
}

fn to_mm(p: Vec2, grid_m: f32) -> PosMm {
    let s = |x: f32| ((x / grid_m).round() * grid_m * 1000.0) as i64;
    PosMm::new(s(p.x), s(p.y), 0)
}

#[allow(clippy::too_many_arguments)]
fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut v: ResMut<Village>,
) {
    let (Ok(window), Ok(cam)) = (windows.single(), cams.single()) else {
        return;
    };
    let ground = cursor_ground(window, cam);
    v.cursor = ground.map(|g| to_mm(g, 1.0));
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
        v.tool = match v.tool {
            Tool::Road(i) => Tool::Road((i + 1) % ROAD_KINDS.len()),
            _ => Tool::Road(0),
        };
        v.road_start = None;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        let n = v.defs.len();
        v.tool = match v.tool {
            Tool::Building(i) => Tool::Building((i + 1) % n),
            _ => Tool::Building(0),
        };
        v.road_start = None;
    }
    if keys.just_pressed(KeyCode::KeyX) {
        v.rot = (v.rot + 1) % 4;
    }
    if keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right) {
        if v.road_start.is_some() {
            v.road_start = None;
        } else {
            v.tool = Tool::None;
        }
    }
    if keys.just_pressed(KeyCode::KeyN) {
        let on = !v.w.settlement.enabled;
        let r = v.w.submit(Command::SetSettlement {
            enabled: on,
            max_households: MAX_HOUSEHOLDS,
        });
        let m = r.unwrap_or_else(|e| e);
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F5) {
        let path = v.out_dir.join("village.ecsave");
        let m = match v.w.save_to_path(&path) {
            Ok(_) => format!("Saved {} (hash {:016x})", path.display(), v.w.state_hash()),
            Err(e) => format!("Save failed: {e}"),
        };
        v.msg(m);
    }
    if keys.just_pressed(KeyCode::F9) {
        let path = v.out_dir.join("village.ecsave");
        match SimWorld::load_from_path(&path) {
            Ok(w) => {
                let h = w.state_hash();
                v.w = w;
                // Everything drawn from the old world goes; spawn_new rebuilds it.
                v.reload = true;
                v.inspect = Inspect::Village;
                v.road_start = None;
                v.preview_key = None;
                v.msg(format!("Loaded {} (hash {h:016x})", path.display()));
            }
            Err(e) => v.msg(format!("Load failed: {e}")),
        }
    }
    // Preview, recomputed only when something relevant changes.
    let key = v
        .cursor
        .map(|c| (c, v.road_start, v.tool, v.rot, v.w.journal.len()));
    if key != v.preview_key {
        v.preview_key = key;
        v.preview = match (v.tool, v.cursor) {
            (Tool::Road(k), Some(c)) => v
                .road_start
                .map(|s| v.w.preview_road(s, c, ROAD_KINDS[k], None, false)),
            (Tool::Building(i), Some(c)) => {
                let p = v.w.preview_building(v.defs[i].id, c, v.rot);
                Some(if p.ok {
                    Ok(if p.warnings.is_empty() {
                        "fits here".to_string()
                    } else {
                        format!("fits, but {}", p.warnings.join("; "))
                    })
                } else {
                    Err(p.reason.unwrap_or_default())
                })
            }
            _ => None,
        };
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(c) = v.cursor else { return };
    match v.tool {
        Tool::Road(k) => match v.road_start {
            None => {
                let s = v.w.road_snap(c);
                v.road_start = Some(s);
            }
            Some(s) => {
                let r = v.w.submit(Command::BuildRoad {
                    a: s,
                    b: c,
                    kind: ROAD_KINDS[k],
                    bend: None,
                    raised: false,
                });
                match r {
                    Ok(m) => {
                        v.msg(m);
                        // Keep drawing from where this section ended.
                        let e = v.w.road_snap(c);
                        v.road_start = Some(e);
                    }
                    Err(e) => v.msg(format!("Not built: {e}")),
                }
            }
        },
        Tool::Building(i) => {
            let def = v.defs[i].id.to_string();
            let rot = v.rot;
            let r = v.w.submit(Command::PlaceBuilding { def, front: c, rot });
            let m = r.unwrap_or_else(|e| format!("Not built: {e}"));
            v.msg(m);
        }
        Tool::None => pick(&mut v, c),
    }
}

fn pick(v: &mut Village, c: PosMm) {
    let w = &v.w;
    let hit = w
        .residents
        .iter()
        .filter(|r| !matches!(r.state, ResState::At(_)))
        .map(|r| (r.id.0, w.resident_pos(r.id).dist_mm(c)))
        .filter(|(_, d)| *d < 2_500)
        .min_by_key(|(_, d)| *d);
    if let Some((r, _)) = hit {
        v.inspect = Inspect::Resident(r);
        return;
    }
    for f in &w.graph.footprints {
        if c.x >= f.min.x && c.x <= f.max.x && c.y >= f.min.y && c.y <= f.max.y {
            v.inspect = Inspect::Building(f.building.0);
            return;
        }
    }
    v.inspect = Inspect::Village;
}

fn advance(time: Res<Time>, mut v: ResMut<Village>) {
    if v.paused {
        return;
    }
    v.acc += time.delta_secs_f64().min(0.25) * SPEEDS[v.speed];
    let n = v.acc.floor() as u64;
    v.acc -= n as f64;
    let (h0, block0) = (v.w.households.len(), v.w.settlement.last_block.clone());
    let target = v.w.tick + n;
    v.w.run_until(target);
    if v.w.households.len() > h0 {
        let hh = v.w.households.last().unwrap().clone();
        let home = v.w.place(hh.home).name.clone();
        v.msg(format!(
            "{} ({} people) arrived from the region and are walking to {home}",
            hh.name,
            hh.members.len()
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
            MeshMaterial3d(mat(colour)),
            Transform::from_translation(centre),
            SceneryVis,
        ));
    }
    v.spawned_buildings = buildings.len();
    for a in accesses.iter().skip(v.spawned_accesses) {
        let c = match a.kind {
            AccessKind::Public => Color::srgb(0.2, 0.4, 0.95),
            AccessKind::Residential => Color::srgb(0.2, 0.8, 0.3),
            AccessKind::Service => Color::srgb(1.0, 0.55, 0.1),
        };
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.4, 2.0))),
            MeshMaterial3d(mat(c)),
            Transform::from_translation(to_bevy(a.pos) + Vec3::Y * 1.0),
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

fn sync(v: Res<Village>, mut people: Query<(&ResidentVis, &mut Transform, &mut Visibility)>) {
    let f = frame(&v.w, v.acc as f32);
    for (rv, mut t, mut vis) in &mut people {
        let Some(r) = f.residents.get(rv.0) else {
            continue;
        };
        t.translation = to_bevy(r.pos) + Vec3::Y * 1.5;
        *vis = if r.look == ResidentLook::Indoors {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
}

fn mm3(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

fn draw(v: Res<Village>, mut gizmos: Gizmos) {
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
        let (a, b) = (to_bevy(e.a) + Vec3::Y * 0.15, to_bevy(e.b) + Vec3::Y * 0.15);
        gizmos.line(a, b, c);
        if matches!(e.look, EdgeLook::Street | EdgeLook::ServiceLane) {
            let side = (b - a).cross(Vec3::Y).normalize_or_zero() * 0.6;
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
    let ok = matches!(v.preview, Some(Ok(_)));
    let colour = if ok {
        Color::srgb(0.2, 1.0, 0.2)
    } else {
        Color::srgb(1.0, 0.25, 0.2)
    };
    let Some(c) = v.cursor else { return };
    match v.tool {
        Tool::Road(_) => {
            let snapped = v.w.road_snap(c);
            gizmos.sphere(
                Isometry3d::from_translation(mm3(snapped, 0.4)),
                1.2,
                Color::srgb(1.0, 1.0, 0.3),
            );
            if let Some(s) = v.road_start {
                gizmos.line(mm3(s, 0.4), mm3(snapped, 0.4), colour);
            }
        }
        Tool::Building(i) => {
            let (min, max) = footprint_of(&v.defs[i], c, v.rot);
            let (a, b) = (mm3(min, 0.3), mm3(max, 0.3));
            let corners = [
                Vec3::new(a.x, 0.3, a.z),
                Vec3::new(b.x, 0.3, a.z),
                Vec3::new(b.x, 0.3, b.z),
                Vec3::new(a.x, 0.3, b.z),
            ];
            for k in 0..4 {
                gizmos.line(corners[k], corners[(k + 1) % 4], colour);
                gizmos.line(corners[k], corners[k] + Vec3::Y * 4.0, colour);
            }
            // Front marker: where the doors face.
            gizmos.sphere(Isometry3d::from_translation(mm3(c, 0.5)), 0.8, colour);
            for a in &v.defs[i].accesses {
                let p = ec_sim::construction::access_pos(a, c, v.rot);
                let ac = match a.kind {
                    AccessKind::Service => Color::srgb(1.0, 0.55, 0.1),
                    _ => Color::srgb(0.2, 0.8, 0.3),
                };
                gizmos.sphere(Isometry3d::from_translation(mm3(p, 0.6)), 0.6, ac);
            }
        }
        Tool::None => {}
    }
}

fn camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut cams: Query<(&mut MainCamera, &mut Transform)>,
) {
    let Ok((mut cam, mut t)) = cams.single_mut() else {
        return;
    };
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
    cam.dist = cam.dist.clamp(12.0, 700.0);
    let (s, c) = cam.yaw.sin_cos();
    let eye = cam.focus + Vec3::new(s, 0.0, c) * cam.dist * 0.75 + Vec3::Y * cam.dist * 0.75;
    *t = Transform::from_translation(eye).looking_at(cam.focus, Vec3::Y);
}

fn village_text(w: &SimWorld) -> String {
    let homes = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count();
    let vacant = w.vacant_homes().len();
    let jobs = w.jobs.len();
    let filled = w.jobs.iter().filter(|j| j.holder.is_some()).count();
    let mut s = format!(
        "VILLAGE\nHouseholds {}   residents {}\nHomes {homes} ({vacant} empty)   jobs {filled}/{jobs} filled\nBuildings {}   road sections {}\n",
        w.households.len(),
        w.residents.len(),
        w.buildings.len().saturating_sub(1),
        w.graph.edges.iter().filter(|e| !e.removed).count(),
    );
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
    for p in w.places.iter().filter(|p| p.building == b.id) {
        let hh = w.households.iter().find(|h| h.home == p.id);
        s.push_str(&format!(
            " {}: {}\n",
            p.name,
            match (p.kind, hh) {
                (PlaceKind::Home, Some(h)) => format!("{} ({} people)", h.name, h.members.len()),
                (PlaceKind::Home, None) => "empty".into(),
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
                    jobs.join(", ")
                }
            }
        ));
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

fn resident_text(w: &SimWorld, r: u32) -> String {
    let Some(r) = w.residents.get(r as usize) else {
        return village_text(w);
    };
    let now = match &r.state {
        ResState::At(p) => format!("at {}", w.place(*p).name),
        ResState::Walking(t) => format!(
            "{} to {} (arrives {})",
            t.purpose.label(),
            w.place(t.to).name,
            fmt_hm(t.arrive)
        ),
        ResState::WithCart { .. } => "working with a cart".into(),
    };
    let job = r
        .job
        .map(|j| {
            let j = &w.jobs[j.index()];
            format!("{} at {}", j.title, w.place(j.place).name)
        })
        .unwrap_or_else(|| "none".into());
    format!(
        "RESIDENT {}  {} (age {})\n{}\nHome: {}\nJob: {job}\nNow: {now}\nLast: {}\n",
        r.id,
        r.name,
        r.age,
        w.households[r.household.index()].name,
        w.place(r.home).name,
        r.last_note
    )
}

fn ui(
    v: Res<Village>,
    mut clock: Query<&mut Text, (With<ClockText>, Without<PanelText>, Without<HelpText>)>,
    mut panel: Query<&mut Text, (With<PanelText>, Without<ClockText>, Without<HelpText>)>,
    mut help: Query<&mut Text, (With<HelpText>, Without<ClockText>, Without<PanelText>)>,
) {
    let w = &v.w;
    if let Ok(mut t) = clock.single_mut() {
        let speed = if v.paused {
            "PAUSED"
        } else {
            SPEED_NAMES[v.speed]
        };
        let tool = match v.tool {
            Tool::None => "TOOL: none (click to inspect)".to_string(),
            Tool::Road(k) => format!(
                "TOOL: {} ({})",
                ROAD_KINDS[k].label(),
                if v.road_start.is_some() {
                    "click to finish this section, right-click to stop"
                } else {
                    "click to start"
                }
            ),
            Tool::Building(i) => format!(
                "TOOL: {} ({}x{} m, turned {})",
                v.defs[i].name,
                v.defs[i].width_mm / 1000,
                v.defs[i].depth_mm / 1000,
                ["front south", "front east", "front north", "front west"][v.rot as usize]
            ),
        };
        let pv = match &v.preview {
            Some(Ok(m)) => format!("\nOK: {m}"),
            Some(Err(e)) => format!("\nCannot build: {e}"),
            None => String::new(),
        };
        t.0 = format!(
            "{}   speed {speed}\n{PLACEHOLDER_BANNER}\n{tool}{pv}",
            fmt_tick(w.tick)
        );
    }
    if let Ok(mut t) = panel.single_mut() {
        let mut s = match v.inspect {
            Inspect::Village => village_text(w),
            Inspect::Building(b) => building_text(w, b),
            Inspect::Resident(r) => resident_text(w, r),
        };
        s.push_str("\nMessages:\n");
        for m in &v.messages {
            s.push_str(&format!(" {m}\n"));
        }
        t.0 = s;
    }
    if let Ok(mut t) = help.single_mut() {
        t.0 = "BUILD A VILLAGE\nR road tool (again: street,\n  footpath, service lane)\nB building tool (again: next type)\nX turn building   Esc/right-click stop\nN welcome newcomers on/off\nClick (no tool) inspect\nSpace pause   1-4 speed\nWASD pan  Q/E rotate  wheel zoom\nF5 save   F9 load\n\nHow it works: the white ball in the\neast is the road to the region. New\nhouseholds arrive there and walk to\nan empty home they can reach.\nFront doors need a street within\n25 m. A shop's goods-in (orange)\nneeds a cart way behind it.".into();
    }
}
