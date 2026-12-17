//! Water R&D prototype (Rowan's directive): five benchmark places drawn with
//! our own water material inside Bevy, over the deterministic hydraulic zone
//! in `ec_water_core`. Isolated: nothing here touches the game or the sim.
//!
//! Usage: water_lab <a|b|c|d|e> [near|mid|far]
//! Env:
//!   EC_WATER_RES=1280x720   EC_WATER_FRAMES=600   EC_WATER_WARMUP=60
//!   EC_WATER_SCALE=1|2 (hydraulic resolution: 2 = half-size cells)
//!   EC_WATER_OUT=out/water  (result files, never overwritten)
//!   EC_WATER_SHOT=path.png  (screenshot at the end)
//!   EC_WATER_FRAMES_DIR=dir EC_WATER_EVERY=2 (save frames for a video)
//!   EC_WATER_GPU=1 (Bevy's render diagnostics: GPU time per pass, where the
//!                   adapter supports timestamp queries)
//!   EC_WATER_FULL=1 (borderless fullscreen on the primary monitor)

use bevy::asset::RenderAssetUsages;
use bevy::camera::Hdr;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::diagnostic::DiagnosticsStore;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::ScreenSpaceTransmission;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::shader::ShaderRef;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode, WindowResolution};
use ec_water_core::scenes::{self, Look, Scene};
use std::time::Instant;

const SHADER: &str = "shaders/water.wesl";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Near,
    Mid,
    Far,
}

#[derive(ShaderType, Clone, Debug, Default)]
struct WaterUniform {
    absorb: Vec4,
    scatter: Vec4,
    sky_zenith: Vec4,
    sky_horizon: Vec4,
    sun_dir: Vec4,
    sun_col: Vec4,
    wind: Vec4,
    params: Vec4,
    boats: [Vec4; 4],
    boat_size: [Vec4; 4],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct WaterMaterial {
    #[uniform(0)]
    w: WaterUniform,
}

impl Material for WaterMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn reads_view_transmission_texture(&self) -> bool {
        true
    }
}

/// A boat: floats on the hydraulic surface (never pushes it).
#[derive(Clone, Debug)]
struct Boat {
    len: f32,
    beam: f32,
    draft: f32,
    /// Speed through the water, m/s; negative goes upstream.
    speed: f32,
    lane: f32,
    z: f32,
    y: f32,
    vy: f32,
    pitch: f32,
    roll: f32,
    heading: f32,
}

#[derive(Component)]
struct BoatVis(usize);
#[derive(Component)]
struct MillWheel;
#[derive(Component)]
struct WaterSurface;
#[derive(Component)]
struct Hud;
#[derive(Component)]
struct Terrain;
#[derive(Component)]
struct Walls;

#[derive(Resource)]
struct Lab {
    scene: Scene,
    view: View,
    res: (u32, u32),
    frames: u32,
    warmup: u32,
    frame: u32,
    /// Model time not yet stepped (s).
    owed: f32,
    prev_surface: Vec<f32>,
    surface: Vec<f32>,
    foam: Vec<f32>,
    /// Water vertex x positions of the river centre per row (for boats).
    centre_x: Vec<f32>,
    water_mesh: Handle<Mesh>,
    water_mat: Handle<WaterMaterial>,
    boats: Vec<Boat>,
    frame_ms: Vec<f64>,
    sim_ms: Vec<f64>,
    mesh_ms: Vec<f64>,
    gpu_ms: Vec<f64>,
    gpu_water_ms: Vec<f64>,
    gpu_spans: std::collections::BTreeMap<String, Vec<f64>>,
    steps_measured: u64,
    last_label: String,
    max_rss_kb: u64,
    shot: Option<String>,
    frames_dir: Option<String>,
    every: u32,
    done_at: Option<u32>,
    t_model: f32,
    /// The ground or the walls changed (a scripted edit): redraw them.
    dirty: bool,
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|s| !s.is_empty())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let key = args.get(1).cloned().unwrap_or_else(|| "a".into());
    let view = match args.get(2).map(|s| s.as_str()) {
        Some("near") => View::Near,
        Some("far") => View::Far,
        _ => View::Mid,
    };
    let scale: u32 = env("EC_WATER_SCALE")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let Some(scene) = scenes::build(&key, scale) else {
        eprintln!("usage: water_lab <a|b|c|d|e> [near|mid|far]");
        std::process::exit(2);
    };
    let res = env("EC_WATER_RES")
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280u32, 720u32));
    let full = env("EC_WATER_FULL").is_some();
    let mut window = Window {
        title: format!("Water lab: {}", scene.name),
        resolution: WindowResolution::new(res.0, res.1).with_scale_factor_override(1.0),
        present_mode: PresentMode::AutoNoVsync,
        ..default()
    };
    if full {
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
    }
    let n = scene.zone.len();
    let lab = Lab {
        scene,
        view,
        res,
        frames: env("EC_WATER_FRAMES")
            .and_then(|s| s.parse().ok())
            .unwrap_or(600),
        warmup: env("EC_WATER_WARMUP")
            .and_then(|s| s.parse().ok())
            .unwrap_or(60),
        frame: 0,
        owed: 0.0,
        prev_surface: vec![0.0; n],
        surface: vec![0.0; n],
        foam: vec![0.0; n],
        centre_x: Vec::new(),
        water_mesh: Handle::default(),
        water_mat: Handle::default(),
        boats: Vec::new(),
        frame_ms: Vec::new(),
        sim_ms: Vec::new(),
        mesh_ms: Vec::new(),
        gpu_ms: Vec::new(),
        gpu_water_ms: Vec::new(),
        gpu_spans: Default::default(),
        steps_measured: 0,
        last_label: String::new(),
        max_rss_kb: 0,
        shot: env("EC_WATER_SHOT"),
        frames_dir: env("EC_WATER_FRAMES_DIR"),
        every: env("EC_WATER_EVERY")
            .and_then(|s| s.parse().ok())
            .unwrap_or(2),
        done_at: None,
        t_model: 0.0,
        dirty: false,
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                ..default()
            })
            .set(AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
                ..default()
            }),
    )
    .add_plugins(MaterialPlugin::<WaterMaterial>::default());
    if env("EC_WATER_GPU").is_some() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    app.insert_resource(lab)
        .insert_resource(ClearColor(Color::srgb(0.70, 0.75, 0.80)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.85, 0.89, 0.95),
            brightness: 1600.0,
            affects_lightmapped_meshes: true,
        })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                step_water,
                (float_boats, turn_wheel, update_mesh, redraw_ground),
                camera,
                measure,
            )
                .chain(),
        )
        .run();
}

fn m(um: i64) -> f32 {
    um as f32 / 1_000_000.0
}

/// Colour of the ground: bed under water by the place's character, banks,
/// meadow grass. Deterministic variation from the cell hash.
fn ground_colour(look: Look, wet: bool, above_water: f32, h: u32) -> [f32; 4] {
    let jit = (scenes::hash(h) % 1000) as f32 / 1000.0 - 0.5;
    let c: [f32; 3] = if wet {
        match look {
            // Flint gravel and pale chalk, with water-crowfoot beds.
            Look::Chalk => {
                if scenes::hash(h ^ 0xbeef).is_multiple_of(13) {
                    [0.24, 0.36, 0.14]
                } else {
                    [0.74 + jit * 0.12, 0.70 + jit * 0.12, 0.60 + jit * 0.1]
                }
            }
            Look::River => [0.36 + jit * 0.06, 0.31 + jit * 0.05, 0.22],
            Look::Peaty => [0.17 + jit * 0.04, 0.13 + jit * 0.03, 0.08],
            Look::Navigable => [0.28 + jit * 0.04, 0.26 + jit * 0.04, 0.20],
            Look::Flood => [0.30, 0.25, 0.16],
        }
    } else if above_water < 0.35 {
        // Muddy margin.
        [0.33 + jit * 0.04, 0.29 + jit * 0.04, 0.20]
    } else {
        // Meadow grass, a little varied.
        [0.27 + jit * 0.05, 0.37 + jit * 0.06, 0.14 + jit * 0.03]
    };
    let lin = Color::srgb(
        c[0].clamp(0.0, 1.0),
        c[1].clamp(0.0, 1.0),
        c[2].clamp(0.0, 1.0),
    )
    .to_linear();
    [lin.red, lin.green, lin.blue, 1.0]
}

/// The look of each place's water: absorption per metre and body colour.
/// Grounded English colours, never swimming-pool blue.
fn optics(look: Look) -> (Vec4, Vec4, Vec4) {
    // (absorb rgb /m, scatter rgb + amount, wind x,z,strength,size)
    match look {
        Look::Chalk => (
            Vec4::new(0.45, 0.12, 0.16, 0.0),
            Vec4::new(0.20, 0.34, 0.24, 0.35),
            Vec4::new(0.8, 0.6, 0.35, 0.6),
        ),
        Look::River => (
            Vec4::new(1.4, 0.9, 0.95, 0.0),
            Vec4::new(0.30, 0.32, 0.20, 0.55),
            Vec4::new(0.8, 0.6, 0.5, 0.8),
        ),
        Look::Peaty => (
            Vec4::new(2.6, 2.0, 1.6, 0.0),
            Vec4::new(0.20, 0.14, 0.07, 0.35),
            Vec4::new(0.6, 0.8, 0.25, 0.5),
        ),
        Look::Navigable => (
            Vec4::new(1.1, 0.7, 0.75, 0.0),
            Vec4::new(0.22, 0.30, 0.22, 0.6),
            Vec4::new(0.7, 0.7, 0.8, 1.2),
        ),
        Look::Flood => (
            Vec4::new(4.5, 5.0, 5.5, 0.0),
            Vec4::new(0.40, 0.31, 0.18, 0.9),
            Vec4::new(0.8, 0.6, 0.7, 0.9),
        ),
    }
}

fn grid_mesh(nx: u32, nz: u32) -> Mesh {
    let mut idx = Vec::with_capacity(((nx - 1) * (nz - 1) * 6) as usize);
    for z in 0..nz - 1 {
        for x in 0..nx - 1 {
            let i = z * nx + x;
            idx.extend_from_slice(&[i, i + nx, i + 1, i + 1, i + nx, i + nx + 1]);
        }
    }
    let n = (nx * nz) as usize;
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; n])
    .with_inserted_indices(Indices::U32(idx))
}

/// Thin stone walls on every walled cell face, standing 0.6 m above the
/// higher bank on either side.
fn walls_mesh(z: &ec_water_core::Zone) -> Mesh {
    let dx = z.dx_mm as f32 / 1000.0;
    let nx = z.nx as usize;
    let mut out = Mesh::from(Cuboid::new(0.0, 0.0, 0.0));
    let mut first = true;
    for i in 0..z.len() {
        let (x, zz) = ((i % nx) as f32, (i / nx) as f32);
        let mut add = |c: Vec3, size: Vec3| {
            let m = Mesh::from(Cuboid::new(size.x, size.y, size.z)).translated_by(c);
            if first {
                out = m;
                first = false;
            } else {
                out.merge(&m).ok();
            }
        };
        if z.wall_east(i) && i + 1 < z.len() {
            let top = m(z.bed_um[i].max(z.bed_um[i + 1])) + 0.6;
            let bot = m(z.bed_um[i].min(z.bed_um[i + 1])) - 0.2;
            add(
                Vec3::new((x + 1.0) * dx, (top + bot) / 2.0, (zz + 0.5) * dx),
                Vec3::new(0.35, top - bot, dx),
            );
        }
        if z.wall_south(i) && i + nx < z.len() {
            let top = m(z.bed_um[i].max(z.bed_um[i + nx]).max(400_000)) + 0.6;
            let bot = m(z.bed_um[i].min(z.bed_um[i + nx])) - 0.2;
            add(
                Vec3::new((x + 0.5) * dx, (top + bot) / 2.0, (zz + 1.0) * dx),
                Vec3::new(dx, top - bot, 0.35),
            );
        }
    }
    out
}

fn redraw_ground(
    mut lab: ResMut<Lab>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Query<&Mesh3d, With<Terrain>>,
    walls: Query<&Mesh3d, (With<Walls>, Without<Terrain>)>,
) {
    if !lab.dirty {
        return;
    }
    lab.dirty = false;
    let z = &lab.scene.zone;
    let (nx, nz) = (z.nx as usize, z.nz as usize);
    let dx = z.dx_mm as f32 / 1000.0;
    let bed: Vec<f32> = z.bed_um.iter().map(|&b| m(b)).collect();
    if let Ok(h) = terrain.single() {
        if let Some(mut mesh) = meshes.get_mut(&h.0) {
            let pos: Vec<[f32; 3]> = (0..bed.len())
                .map(|i| {
                    [
                        ((i % nx) as f32 + 0.5) * dx,
                        bed[i],
                        ((i / nx) as f32 + 0.5) * dx,
                    ]
                })
                .collect();
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals(&bed, nx, nz, dx));
        }
    }
    let wm = walls_mesh(z);
    if let Ok(h) = walls.single() {
        if let Some(mut mesh) = meshes.get_mut(&h.0) {
            *mesh = wm;
        }
    }
}

fn normals(h: &[f32], nx: usize, nz: usize, dx: f32) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0, 1.0, 0.0]; h.len()];
    for z in 0..nz {
        for x in 0..nx {
            let i = z * nx + x;
            let l = h[if x > 0 { i - 1 } else { i }];
            let r = h[if x + 1 < nx { i + 1 } else { i }];
            let u = h[if z > 0 { i - nx } else { i }];
            let d = h[if z + 1 < nz { i + nx } else { i }];
            let n = Vec3::new(l - r, 2.0 * dx, u - d).normalize();
            out[i] = n.to_array();
        }
    }
    out
}

fn setup(
    mut commands: Commands,
    mut lab: ResMut<Lab>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut water_mats: ResMut<Assets<WaterMaterial>>,
) {
    let z = &lab.scene.zone.clone();
    let (nx, nz) = (z.nx as usize, z.nz as usize);
    let dx = z.dx_mm as f32 / 1000.0;
    let look = lab.scene.look;

    // Terrain from the bed.
    let bed: Vec<f32> = z.bed_um.iter().map(|&b| m(b)).collect();
    let mut terrain = grid_mesh(z.nx, z.nz);
    let mut pos = Vec::with_capacity(bed.len());
    let mut col = Vec::with_capacity(bed.len());
    for zz in 0..nz {
        for x in 0..nx {
            let i = zz * nx + x;
            pos.push([(x as f32 + 0.5) * dx, bed[i], (zz as f32 + 0.5) * dx]);
            let wet = z.depth_um[i] > 0;
            let surf = m(z.surface_um(i));
            col.push(ground_colour(
                look,
                wet,
                bed[i] - surf.min(bed[i] + 0.0) + if wet { 0.0 } else { 1.0 },
                i as u32,
            ));
        }
    }
    // Margins: dry cells next to wet ones are mud.
    for zz in 0..nz {
        for x in 0..nx {
            let i = zz * nx + x;
            if z.depth_um[i] > 0 {
                continue;
            }
            let near_wet = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-2, 0), (2, 0)]
                .iter()
                .any(|(ox, oz)| {
                    let (xx, zz2) = (x as i32 + ox, zz as i32 + oz);
                    xx >= 0
                        && zz2 >= 0
                        && (xx as usize) < nx
                        && (zz2 as usize) < nz
                        && z.depth_um[zz2 as usize * nx + xx as usize] > 0
                });
            if near_wet {
                col[i] = ground_colour(look, false, 0.1, i as u32);
            }
        }
    }
    terrain.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals(&bed, nx, nz, dx));
    terrain.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    terrain.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    commands.spawn((
        Mesh3d(meshes.add(terrain)),
        MeshMaterial3d(std_mats.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            ..default()
        })),
        Terrain,
    ));
    // Walls (dams, weirs, flood walls), redrawn when they change.
    commands.spawn((
        Mesh3d(meshes.add(walls_mesh(z))),
        MeshMaterial3d(std_mats.add(StandardMaterial {
            base_color: Color::srgb(0.60, 0.57, 0.50),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Walls,
    ));

    // Stones, piers and other solids.
    let stone = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.53, 0.48),
        perceptual_roughness: 0.9,
        ..default()
    });
    let flint = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.42, 0.40),
        perceptual_roughness: 0.6,
        ..default()
    });
    for &(x0, z0, x1, z1, top) in &lab.scene.solids {
        let w = (x1 - x0 + 1) as f32 * dx;
        let d = (z1 - z0 + 1) as f32 * dx;
        let top = m(top);
        let h = 2.5;
        let c = Vec3::new(
            (x0 as f32 + w / dx / 2.0) * dx,
            top - h / 2.0,
            (z0 as f32 + d / dx / 2.0) * dx,
        );
        let mat = if look == Look::Chalk {
            flint.clone()
        } else {
            stone.clone()
        };
        let mesh = if look == Look::Chalk {
            meshes.add(Sphere::new(w.max(d) * 0.7).mesh().ico(2).unwrap())
        } else {
            meshes.add(Cuboid::new(w, h, d))
        };
        let tr = if look == Look::Chalk {
            Transform::from_xyz(c.x, top - w.max(d) * 0.45, c.z)
                .with_scale(Vec3::new(1.0, 0.6, 1.3))
        } else {
            Transform::from_translation(c)
        };
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat), tr));
    }

    // Per-place set dressing (placeholders until Wren's assets).
    let s = (lab.scene.zone.nx / 96).max(1) as f32; // cells per metre multiplier for B..E
    match lab.scene.key {
        "b" => {
            let cell = dx;
            // Bridge deck over the piers (z = 69..71 cells at scale 1).
            let zc = 70.5 * s * cell;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(24.0, 0.7, 3.2))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(40.5, 1.8, zc),
            ));
            for side in [-1.0f32, 1.0] {
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(24.0, 0.8, 0.35))),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(40.5, 2.55, zc + side * 1.45),
                ));
            }
            // Watermill on the millrace: house and wheel.
            let wood = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.30, 0.22, 0.14),
                perceptual_roughness: 0.85,
                ..default()
            });
            let lime = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.82, 0.78, 0.68),
                perceptual_roughness: 0.9,
                ..default()
            });
            let roof = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.42, 0.24, 0.18),
                perceptual_roughness: 0.8,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.0, 6.0, 10.0))),
                MeshMaterial3d(lime),
                Transform::from_xyz(60.0, 3.2, 80.0 * s * cell / s),
            ));
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(9.0, 0.5, 11.0))),
                MeshMaterial3d(roof),
                Transform::from_xyz(60.0, 6.4, 80.0 * s * cell / s),
            ));
            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.2, 1.0).mesh().resolution(24))),
                MeshMaterial3d(wood),
                Transform::from_xyz(53.5, 0.9, 80.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                MillWheel,
            ));
        }
        "c" => {
            let bark = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.25, 0.20, 0.15),
                perceptual_roughness: 0.95,
                ..default()
            });
            let leaf = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.16, 0.26, 0.10),
                perceptual_roughness: 0.9,
                ..default()
            });
            let trunk = meshes.add(Cylinder::new(0.35, 7.0));
            let crown = meshes.add(Sphere::new(3.2).mesh().ico(2).unwrap());
            let c = lab.scene.zone.nx as f32 * dx / 2.0;
            for k in 0..44u32 {
                let a = k as f32 / 44.0 * std::f32::consts::TAU
                    + (scenes::hash(k) % 100) as f32 / 300.0;
                let r = 25.0 + (scenes::hash(k ^ 77) % 1000) as f32 / 1000.0 * 12.0;
                let (x, zz) = (c + r * a.cos(), c + r * a.sin() / 1.14);
                let ground = 0.2 + (r * r - 400.0) / 2000.0;
                commands.spawn((
                    Mesh3d(trunk.clone()),
                    MeshMaterial3d(bark.clone()),
                    Transform::from_xyz(x, ground + 3.5, zz),
                ));
                let sc = 0.8 + (scenes::hash(k ^ 5) % 100) as f32 / 160.0;
                commands.spawn((
                    Mesh3d(crown.clone()),
                    MeshMaterial3d(leaf.clone()),
                    Transform::from_xyz(x, ground + 8.0 * sc, zz).with_scale(Vec3::new(
                        sc,
                        sc * 1.2,
                        sc,
                    )),
                ));
            }
        }
        _ => {}
    }

    // River centre per row (deepest-weighted), for boats.
    lab.centre_x = (0..nz)
        .map(|zz| {
            let (mut sw, mut sx) = (0f64, 0f64);
            for x in 0..nx {
                let d = z.depth_um[zz * nx + x] as f64;
                sw += d * d;
                sx += d * d * (x as f64 + 0.5) * dx as f64;
            }
            if sw > 0.0 {
                (sx / sw) as f32
            } else {
                nx as f32 * dx / 2.0
            }
        })
        .collect();

    // Boats for D: rowing boat, narrowboat, Thames sailing barge-sized hull.
    if lab.scene.key == "d" {
        let len_m = nz as f32 * dx;
        lab.boats = vec![
            Boat {
                len: 4.5,
                beam: 1.4,
                draft: 0.15,
                speed: -1.6,
                lane: -5.0,
                z: len_m * 0.55,
                y: 0.0,
                vy: 0.0,
                pitch: 0.0,
                roll: 0.0,
                heading: 0.0,
            },
            Boat {
                len: 18.0,
                beam: 2.1,
                draft: 0.6,
                speed: 2.0,
                lane: 4.0,
                z: len_m * 0.35,
                y: 0.0,
                vy: 0.0,
                pitch: 0.0,
                roll: 0.0,
                heading: 0.0,
            },
            Boat {
                len: 26.0,
                beam: 5.5,
                draft: 1.2,
                speed: 2.6,
                lane: -2.0,
                z: len_m * 0.15,
                y: 0.0,
                vy: 0.0,
                pitch: 0.0,
                roll: 0.0,
                heading: 0.0,
            },
        ];
        let hullc = [
            Color::srgb(0.45, 0.30, 0.18),
            Color::srgb(0.12, 0.25, 0.16),
            Color::srgb(0.20, 0.16, 0.13),
        ];
        for (i, b) in lab.boats.iter().enumerate() {
            let hull = std_mats.add(StandardMaterial {
                base_color: hullc[i],
                perceptual_roughness: 0.7,
                ..default()
            });
            let id = commands
                .spawn((Transform::default(), Visibility::default(), BoatVis(i)))
                .id();
            let hull_e = commands
                .spawn((
                    Mesh3d(meshes.add(Cuboid::new(b.len, b.draft + 0.6, b.beam))),
                    MeshMaterial3d(hull),
                    Transform::from_xyz(0.0, 0.3 - b.draft / 2.0 + 0.05, 0.0),
                ))
                .id();
            commands.entity(id).add_child(hull_e);
            if b.len > 10.0 {
                let cabin = commands
                    .spawn((
                        Mesh3d(meshes.add(Cuboid::new(b.len * 0.6, 1.2, b.beam * 0.85))),
                        MeshMaterial3d(std_mats.add(StandardMaterial {
                            base_color: Color::srgb(0.55, 0.15, 0.12),
                            ..default()
                        })),
                        Transform::from_xyz(-b.len * 0.1, 1.2, 0.0),
                    ))
                    .id();
                commands.entity(id).add_child(cabin);
            }
        }
    }

    // The water.
    let (absorb, scatter, wind) = optics(look);
    let sun = Vec3::new(-0.45, 0.55, 0.35).normalize();
    let mat = WaterMaterial {
        w: WaterUniform {
            absorb,
            scatter,
            sky_zenith: Vec4::new(0.42, 0.52, 0.68, 0.0) * 650.0,
            sky_horizon: Vec4::new(0.78, 0.81, 0.84, 0.0) * 750.0,
            sun_dir: sun.extend(14_000.0),
            sun_col: Vec4::new(1.0, 0.95, 0.86, 0.0),
            wind: Vec4::new(wind.x, wind.y, wind.z, wind.w),
            params: Vec4::new(1.0, 1.0, 120.0, lab.boats.len() as f32),
            boats: [Vec4::ZERO; 4],
            boat_size: [
                Vec4::ZERO,
                Vec4::ZERO,
                Vec4::ZERO,
                Vec4::new(
                    0.0,
                    0.0,
                    0.0,
                    env("EC_WATER_DEBUG")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0.0),
                ),
            ],
        },
    };
    lab.water_mat = water_mats.add(mat.clone());
    lab.water_mesh = meshes.add(grid_mesh(z.nx, z.nz));
    commands.spawn((
        Mesh3d(lab.water_mesh.clone()),
        MeshMaterial3d(lab.water_mat.clone()),
        WaterSurface,
        NotShadowCaster,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            color: Color::srgb(1.0, 0.95, 0.86),
            shadow_maps_enabled: env("EC_WATER_NOSHADOW").is_none(),
            ..default()
        },
        Transform::from_translation(sun * 100.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        DepthPrepass,
        ScreenSpaceTransmission::default(),
        Transform::default(),
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.05, 0.05, 0.05)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            top: Val::Px(6.0),
            ..default()
        },
        Hud,
    ));
    // Optionally run the hydraulics ahead before drawing (EC_WATER_SKIP s).
    let skip: f32 = env("EC_WATER_SKIP")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let steps = (skip / lab.scene.step_s()) as u32;
    for _ in 0..steps {
        for l in lab.scene.run_script() {
            lab.last_label = l.to_string();
        }
        lab.scene.zone.step();
    }
    lab.t_model = skip;
    // First surface.
    let n = lab.scene.zone.len();
    let surf: Vec<f32> = (0..n).map(|i| m(lab.scene.zone.surface_um(i))).collect();
    lab.prev_surface = surf.clone();
    lab.surface = surf;
}

/// Advance the hydraulics by a fixed 1/60 s of model time per frame (so
/// every run steps identically), timing the steps.
fn step_water(mut lab: ResMut<Lab>) {
    lab.owed += 1.0 / 60.0;
    let dt = lab.scene.step_s();
    let a = Instant::now();
    let mut stepped = false;
    while lab.owed >= dt {
        lab.owed -= dt;
        for l in lab.scene.run_script() {
            lab.last_label = l.to_string();
            lab.dirty = true;
        }
        lab.scene.zone.step();
        stepped = true;
        if lab.frame >= lab.warmup {
            lab.steps_measured += 1;
        }
    }
    if stepped {
        let n = lab.scene.zone.len();
        let z = &lab.scene.zone;
        let next: Vec<f32> = (0..n).map(|i| m(z.surface_um(i))).collect();
        lab.prev_surface = std::mem::replace(&mut lab.surface, next);
    }
    let ms = a.elapsed().as_secs_f64() * 1000.0;
    lab.t_model += 1.0 / 60.0;
    if lab.frame >= lab.warmup {
        lab.sim_ms.push(ms);
    }
}

fn sample(lab: &Lab, x: f32, z: f32) -> f32 {
    let zn = &lab.scene.zone;
    let dx = zn.dx_mm as f32 / 1000.0;
    let fx = (x / dx - 0.5).clamp(0.0, zn.nx as f32 - 1.001);
    let fz = (z / dx - 0.5).clamp(0.0, zn.nz as f32 - 1.001);
    let (x0, z0) = (fx as usize, fz as usize);
    let (tx, tz) = (fx - x0 as f32, fz - z0 as f32);
    let nx = zn.nx as usize;
    let a = lab.owed / lab.scene.step_s();
    let h = |i: usize| lab.prev_surface[i] + (lab.surface[i] - lab.prev_surface[i]) * a;
    let i = z0 * nx + x0;
    let top = h(i) * (1.0 - tx) + h(i + 1) * tx;
    let bot = h(i + nx) * (1.0 - tx) + h(i + nx + 1) * tx;
    top * (1.0 - tz) + bot * tz
}

fn current_at(lab: &Lab, x: f32, z: f32) -> Vec2 {
    let zn = &lab.scene.zone;
    let dx = zn.dx_mm as f32 / 1000.0;
    let xi = ((x / dx) as u32).min(zn.nx - 1);
    let zi = ((z / dx) as u32).min(zn.nz - 1);
    let (u, v) = zn.velocity(zn.idx(xi, zi));
    Vec2::new(u, v)
}

fn float_boats(
    mut lab: ResMut<Lab>,
    mut q: Query<(&BoatVis, &mut Transform)>,
    mut mats: ResMut<Assets<WaterMaterial>>,
) {
    if lab.boats.is_empty() {
        return;
    }
    let dt = 1.0 / 60.0;
    let dx = lab.scene.zone.dx_mm as f32 / 1000.0;
    let len_m = lab.scene.zone.nz as f32 * dx;
    let mut boats = std::mem::take(&mut lab.boats);
    for b in &mut boats {
        let row = ((b.z / dx) as usize).min(lab.centre_x.len() - 1);
        let x = lab.centre_x[row] + b.lane;
        let cur = current_at(&lab, x, b.z);
        b.z += (b.speed + cur.y) * dt;
        if b.z > len_m - 15.0 {
            b.z = 15.0;
        }
        if b.z < 15.0 {
            b.z = len_m - 15.0;
        }
        // Heading follows the channel.
        let ahead = ((b.z + 6.0) / dx).clamp(0.0, lab.centre_x.len() as f32 - 1.0) as usize;
        let behind = ((b.z - 6.0).max(0.0) / dx) as usize;
        let dxc = lab.centre_x[ahead] - lab.centre_x[behind.min(lab.centre_x.len() - 1)];
        let dir: f32 = if b.speed >= 0.0 { 1.0 } else { -1.0 };
        b.heading = (dir * 12.0).atan2(dir * dxc); // angle in x-z plane, 0 = +x
                                                   // Buoyancy: sample bow, stern, port, starboard; damped spring.
        let f = Vec2::new(b.heading.cos(), b.heading.sin());
        let sd = Vec2::new(-f.y, f.x);
        let c = Vec2::new(x, b.z);
        let bow = sample(&lab, c.x + f.x * b.len * 0.45, c.y + f.y * b.len * 0.45);
        let stern = sample(&lab, c.x - f.x * b.len * 0.45, c.y - f.y * b.len * 0.45);
        let port = sample(&lab, c.x + sd.x * b.beam * 0.5, c.y + sd.y * b.beam * 0.5);
        let star = sample(&lab, c.x - sd.x * b.beam * 0.5, c.y - sd.y * b.beam * 0.5);
        let target = (bow + stern + port + star) / 4.0 - b.draft;
        let k = 40.0 / b.len.max(2.0);
        b.vy += (k * (target - b.y) - 2.0 * k.sqrt() * b.vy) * dt;
        b.y += b.vy * dt;
        // A little wave rock on the small boat from wind ripples.
        let rock = if b.len < 6.0 {
            (lab.t_model * 1.7).sin() * 0.03
        } else {
            0.0
        };
        b.pitch += (((bow - stern) / b.len).atan() - b.pitch) * (dt * 4.0);
        b.roll += (((port - star) / b.beam).atan() + rock - b.roll) * (dt * 4.0);
        let _ = x;
    }
    for (vis, mut tr) in &mut q {
        let b = &boats[vis.0];
        let row = ((b.z / dx) as usize).min(lab.centre_x.len() - 1);
        let x = lab.centre_x[row] + b.lane;
        tr.translation = Vec3::new(x, b.y + b.draft, b.z);
        // Cuboid's length is along +x: rotate about y to the heading (x-z
        // angle measured towards +z means a negative rotation about y).
        tr.rotation = Quat::from_rotation_y(-b.heading)
            * Quat::from_rotation_z(b.pitch)
            * Quat::from_rotation_x(-b.roll);
    }
    if let Some(mut mat) = mats.get_mut(&lab.water_mat) {
        for (i, b) in boats.iter().enumerate() {
            let row = ((b.z / dx) as usize).min(lab.centre_x.len() - 1);
            let x = lab.centre_x[row] + b.lane;
            mat.w.boats[i] = Vec4::new(x, b.z, b.heading, b.speed.abs());
            mat.w.boat_size[i] = Vec4::new(b.len, b.beam, 0.0, 0.0);
        }
    }
    lab.boats = boats;
}

fn turn_wheel(lab: Res<Lab>, mut q: Query<&mut Transform, With<MillWheel>>) {
    for mut tr in &mut q {
        // Undershot wheel: rim speed about the race's current.
        let s = (lab.scene.zone.nx / 96).max(1);
        let cur = current_at(&lab, 53.5, 80.0).y.abs().max(0.2);
        let _ = s;
        tr.rotate_local_y(-cur / 2.2 / 60.0);
    }
}

fn update_mesh(
    mut lab: ResMut<Lab>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut hud: Query<&mut Text, With<Hud>>,
) {
    let a0 = Instant::now();
    let z = &lab.scene.zone;
    let (nx, nz) = (z.nx as usize, z.nz as usize);
    let dx = z.dx_mm as f32 / 1000.0;
    let a = (lab.owed / lab.scene.step_s()).clamp(0.0, 1.0);
    let n = z.len();
    let mut h = vec![0f32; n];
    let mut depth = vec![0f32; n];
    for i in 0..n {
        h[i] = lab.prev_surface[i] + (lab.surface[i] - lab.prev_surface[i]) * a;
        depth[i] = m(z.depth_um[i]);
    }
    // Dry vertices take the highest wet neighbour's level so the shoreline
    // is where the ground rises through a flat water plane.
    let mut y = h.clone();
    for zz in 0..nz {
        for x in 0..nx {
            let i = zz * nx + x;
            if depth[i] > 0.0005 {
                continue;
            }
            let mut best = f32::MIN;
            for (ox, oz) in [
                (-1i32, 0i32),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
            ] {
                let (xx, z2) = (x as i32 + ox, zz as i32 + oz);
                if xx >= 0 && z2 >= 0 && (xx as usize) < nx && (z2 as usize) < nz {
                    let j = z2 as usize * nx + xx as usize;
                    if depth[j] > 0.0005 {
                        best = best.max(h[j]);
                    }
                }
            }
            y[i] = if best > f32::MIN {
                best.min(h[i] + 0.0).max(h[i] - 5.0).max(best - 0.0)
            } else {
                h[i] - 0.3
            };
        }
    }
    // Foam from the current: fast water, sudden change in speed (piers,
    // rocks, weirs), smoothed over time so it does not flicker.
    let mut speed = vec![0f32; n];
    let mut vel = vec![[0f32; 2]; n];
    for i in 0..n {
        let (u, v) = z.velocity(i);
        let (u, v) = (u.clamp(-4.0, 4.0), v.clamp(-4.0, 4.0));
        vel[i] = [u, v];
        speed[i] = (u * u + v * v).sqrt();
    }
    let mut foam = std::mem::take(&mut lab.foam);
    for zz in 1..nz.saturating_sub(1) {
        for x in 1..nx.saturating_sub(1) {
            let i = zz * nx + x;
            let gx = (speed[i + 1] - speed[i - 1]).abs();
            let gz = (speed[i + nx] - speed[i - nx]).abs();
            let shear = (gx + gz) * 0.5 / dx.max(0.25);
            let want =
                ((shear - 0.35) * 0.8).clamp(0.0, 1.0) + ((speed[i] - 1.6) * 0.5).clamp(0.0, 0.6);
            let want = if depth[i] < 0.02 { 0.0 } else { want };
            foam[i] += (want - foam[i]) * 0.05;
        }
    }
    let mut pos = Vec::with_capacity(n);
    let mut col = Vec::with_capacity(n);
    let mut uv = Vec::with_capacity(n);
    for zz in 0..nz {
        for x in 0..nx {
            let i = zz * nx + x;
            let (px, pz) = ((x as f32 + 0.5) * dx, (zz as f32 + 0.5) * dx);
            pos.push([px, y[i], pz]);
            col.push([depth[i], vel[i][0], vel[i][1], foam[i]]);
            uv.push([px, pz]);
        }
    }
    let nrm = normals(&y, nx, nz, dx);
    let handle = lab.water_mesh.clone();
    if let Some(mut mesh) = meshes.get_mut(&handle) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    }
    lab.foam = foam;
    let ms = a0.elapsed().as_secs_f64() * 1000.0;
    if lab.frame >= lab.warmup {
        lab.mesh_ms.push(ms);
    }
    if let Ok(mut t) = hud.single_mut() {
        let b = lab.scene.zone.budget();
        t.0 = format!(
            "{}  |  {:.0} s  |  {} cells at {} mm  |  water {:.0} m3  |  {}",
            lab.scene.name,
            lab.t_model,
            lab.scene.zone.len(),
            lab.scene.zone.dx_mm,
            lab.scene.zone.litres(b.stored) as f64 / 1000.0,
            lab.last_label
        );
    }
}

fn camera(lab: Res<Lab>, mut cams: Query<&mut Transform, With<Camera3d>>) {
    let z = &lab.scene.zone;
    let dx = z.dx_mm as f32 / 1000.0;
    let (fx, fz) = lab.scene.focus;
    let mut target = Vec3::new((fx as f32 + 0.5) * dx, 0.0, (fz as f32 + 0.5) * dx);
    // Near view in D follows the narrowboat.
    if lab.scene.key == "d" && lab.view == View::Near && lab.boats.len() > 1 {
        let b = &lab.boats[1];
        let row = ((b.z / dx) as usize).min(lab.centre_x.len() - 1);
        target = Vec3::new(lab.centre_x[row] + b.lane, b.y, b.z);
    }
    let t = lab.frame as f32 / 60.0;
    let k: f32 = match lab.scene.key {
        "a" => 0.4,
        "c" => 0.45,
        "e" => 1.5,
        _ => 1.0,
    };
    let (dist, height) = match lab.view {
        View::Near => (14.0 * k, 2.2 * k.max(0.7)),
        View::Mid => (45.0 * k, 16.0 * k),
        View::Far => (170.0 * k, 110.0 * k),
    };
    let ang = 2.3 + 0.25 * (t * 0.15).sin();
    let eye = target + Vec3::new(ang.cos() * dist, height, ang.sin() * dist);
    if let Ok(mut tr) = cams.single_mut() {
        *tr = Transform::from_translation(eye).looking_at(target + Vec3::Y * 0.5, Vec3::Y);
    }
}

fn rss_kb() -> u64 {
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        for l in s.lines() {
            if let Some(v) = l.strip_prefix("VmRSS:") {
                return v.trim().trim_end_matches("kB").trim().parse().unwrap_or(0);
            }
        }
    }
    std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn pct(v: &[f64], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[((s.len() as f64 - 1.0) * p).round() as usize]
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

#[allow(clippy::too_many_arguments)]
fn measure(
    mut commands: Commands,
    mut lab: ResMut<Lab>,
    time: Res<Time<Real>>,
    store: Option<Res<DiagnosticsStore>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let f = lab.frame;
    lab.frame += 1;
    if f >= lab.warmup && lab.done_at.is_none() {
        lab.frame_ms.push(time.delta_secs_f64() * 1000.0);
        if let Some(store) = &store {
            let mut total = 0.0;
            let mut water = 0.0;
            let mut any = false;
            for d in store.iter() {
                let p = d.path().as_str();
                if !p.ends_with("elapsed_gpu") {
                    continue;
                }
                if let Some(v) = d.measurement() {
                    let parts: Vec<&str> = p.split('/').collect();
                    if parts.len() == 3 {
                        total += v.value;
                        any = true;
                    }
                    if p.contains("transmissive") {
                        water += v.value;
                    }
                    lab.gpu_spans
                        .entry(p.to_string())
                        .or_default()
                        .push(v.value);
                }
            }
            if any {
                lab.gpu_ms.push(total);
                lab.gpu_water_ms.push(water);
            }
        }
        if f.is_multiple_of(30) {
            lab.max_rss_kb = lab.max_rss_kb.max(rss_kb());
        }
        if let Some(dir) = lab.frames_dir.clone() {
            if (f - lab.warmup).is_multiple_of(lab.every) {
                let _ = std::fs::create_dir_all(&dir);
                let path = format!("{dir}/frame_{:05}.png", (f - lab.warmup) / lab.every);
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path));
            }
        }
    }
    if f == lab.warmup + lab.frames && lab.done_at.is_none() {
        lab.done_at = Some(f);
        if let Some(path) = lab.shot.clone() {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
    }
    if let Some(d) = lab.done_at {
        // Wait for the screenshot to reach disk before exiting (on Metal the
        // save can take longer than a few frames); give up after 600 frames.
        let saved = lab
            .shot
            .as_ref()
            .is_none_or(|p| std::path::Path::new(p).exists());
        if f >= d + 4 && (saved || f >= d + 600) {
            write_result(&lab, adapter.as_deref(), windows.single().ok());
            exit.write(AppExit::Success);
        }
    }
}

fn write_result(lab: &Lab, adapter: Option<&RenderAdapterInfo>, window: Option<&Window>) {
    use std::fmt::Write as _;
    let adapter = adapter
        .map(|a| format!("{} ({:?}, {:?})", a.name, a.backend, a.device_type))
        .unwrap_or_else(|| "unknown".into());
    let res = window
        .map(|w| (w.physical_width(), w.physical_height()))
        .unwrap_or(lab.res);
    let z = &lab.scene.zone;
    let mut r = String::new();
    let _ = writeln!(r, "# Water lab frame benchmark");
    let _ = writeln!(r, "renderer: bevy-0.20.1 + ec_water_lab material");
    let _ = writeln!(r, "scene: {} (key {})", lab.scene.name, lab.scene.key);
    let _ = writeln!(r, "view: {:?}", lab.view);
    let _ = writeln!(r, "adapter: {adapter}");
    let _ = writeln!(r, "os: {} {}", std::env::consts::OS, std::env::consts::ARCH);
    let _ = writeln!(r, "resolution: {}x{} physical", res.0, res.1);
    let _ = writeln!(r, "present_mode: no vsync requested (AutoNoVsync)");
    let _ = writeln!(r, "settings: HDR camera, default tonemapping, directional sun with shadows, MSAA off, depth prepass, screen-space transmission (refraction) + screen-space reflection march (28 steps)");
    let _ = writeln!(
        r,
        "hydraulics: {}x{} cells at {} mm, {} ms step, {} steps in the measured frames",
        z.nx, z.nz, z.dx_mm, z.dt_ms, lab.steps_measured
    );
    let _ = writeln!(
        r,
        "frames: {} measured after {} warm-up",
        lab.frame_ms.len(),
        lab.warmup
    );
    let fm = mean(&lab.frame_ms);
    let _ = writeln!(
        r,
        "frame_ms: mean={:.3} p50={:.3} p95={:.3} p99={:.3} max={:.3}",
        fm,
        pct(&lab.frame_ms, 0.5),
        pct(&lab.frame_ms, 0.95),
        pct(&lab.frame_ms, 0.99),
        pct(&lab.frame_ms, 1.0)
    );
    let _ = writeln!(
        r,
        "fps_mean: {:.1}",
        if fm > 0.0 { 1000.0 / fm } else { 0.0 }
    );
    let _ = writeln!(r, "fps_1pct_low: {:.1}", {
        let p = pct(&lab.frame_ms, 0.99);
        if p > 0.0 {
            1000.0 / p
        } else {
            0.0
        }
    });
    let _ = writeln!(
        r,
        "sim_ms_per_frame: mean={:.3} p99={:.3} (hydraulic steps, CPU, single thread)",
        mean(&lab.sim_ms),
        pct(&lab.sim_ms, 0.99)
    );
    let _ = writeln!(r, "water_mesh_ms_per_frame: mean={:.3} p99={:.3} (CPU: interpolate, foam, normals, attribute upload prep)", mean(&lab.mesh_ms), pct(&lab.mesh_ms, 0.99));
    if lab.gpu_ms.is_empty() {
        let _ = writeln!(
            r,
            "gpu_ms: not available (EC_WATER_GPU unset, or the adapter lacks TIMESTAMP_QUERY_INSIDE_ENCODERS, as Apple Silicon does: use Xcode Metal System Trace there)"
        );
    } else {
        let _ = writeln!(
            r,
            "gpu_ms: mean={:.3} p99={:.3} (sum of top-level render passes, timestamp queries)",
            mean(&lab.gpu_ms),
            pct(&lab.gpu_ms, 0.99)
        );
        let _ = writeln!(
            r,
            "gpu_water_pass_ms (main_transmissive_pass_3d, water is drawn here): mean={:.3}",
            mean(&lab.gpu_water_ms)
        );
        for (k, v) in &lab.gpu_spans {
            let _ = writeln!(r, "  {k}: mean={:.3}", mean(v));
        }
    }
    let verts = z.len();
    let _ = writeln!(
        r,
        "water_vertex_data_per_frame: {} KB (positions, normals, colour, uv)",
        verts * (12 + 12 + 16 + 8) / 1024
    );
    let _ = writeln!(r, "process_rss_max: {} MB", lab.max_rss_kb / 1024);
    let b = z.budget();
    let _ = writeln!(
        r,
        "water_budget_residual: {} (0 = no water made or lost)",
        b.residual()
    );
    let _ = writeln!(r, "state_hash: {:016x}", z.hash());
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let out = env("EC_WATER_OUT").unwrap_or_else(|| "out/water".into());
    let _ = std::fs::create_dir_all(&out);
    let path = format!(
        "{out}/water_{}_{:?}_{}x{}_{}.txt",
        lab.scene.key, lab.view, z.nx, z.nz, stamp
    )
    .to_lowercase();
    let _ = std::fs::write(&path, &r);
    println!("{r}");
    eprintln!("wrote {path}");
}
