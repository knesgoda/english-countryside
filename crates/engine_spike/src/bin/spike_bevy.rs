//! Engine spike, Bevy side (ADR-0002). Draws the synthetic 30k town three ways:
//!
//! - `naive`: what the game does today: one mesh and one material per
//!   building, one entity per person and vehicle.
//! - `batched`: stock Bevy used well: shared meshes and a small palette of
//!   materials so Bevy batches/instances automatically; still one entity per
//!   person and vehicle.
//! - `plugin`: our own render plug-in inside Bevy: three instance buffers
//!   (buildings, people, vehicles), three draw calls, no per-mover entities.
//!   This is the "grow Bevy into our engine" path.
//!
//! Usage: spike_bevy <naive|batched|plugin>
//! Env: EC_SPIKE_RES=1920x1080 EC_SPIKE_FRAMES=1200 EC_SPIKE_WARMUP=120 EC_SPIKE_OUT=out/engine_spike

use bevy::camera::visibility::NoFrustumCulling;
use bevy::core_pipeline::core_3d::{Transparent3d, TransparentSortingInfo3d};
use bevy::ecs::query::QueryItem;
use bevy::ecs::system::{lifetimeless::*, SystemParamItem};
use bevy::mesh::{MeshVertexBufferLayoutRef, VertexBufferLayout};
use bevy::pbr::{
    MeshPipeline, MeshPipelineKey, MeshPipelineSystems, RenderMeshInstances, SetMeshBindGroup,
    SetMeshViewBindGroup, SetMeshViewBindingArrayBindGroup, ViewKeyCache,
};
use bevy::prelude::*;
use bevy::render::{
    extract_component::{ExtractComponent, ExtractComponentPlugin},
    mesh::{allocator::MeshAllocator, RenderMesh, RenderMeshBufferInfo},
    render_asset::RenderAssets,
    render_phase::{
        AddRenderCommand, DrawFunctions, PhaseItem, PhaseItemExtraIndex, RenderCommand,
        RenderCommandResult, SetItemPipeline, TrackedRenderPass, ViewSortedRenderPhases,
    },
    render_resource::*,
    renderer::{RenderAdapterInfo, RenderDevice, RenderQueue},
    sync_component::SyncComponent,
    sync_world::MainEntity,
    view::{ExtractedView, NoIndirectDrawing},
    Render, RenderApp, RenderStartup, RenderSystems,
};
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode, WindowResolution};
use bytemuck::{Pod, Zeroable};
use ec_engine_spike::report::Bench;
use ec_engine_spike::scene::{self, PALETTE, PEOPLE, VEHICLES};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Naive,
    Batched,
    Plugin,
}

#[derive(Resource)]
struct Spike {
    mode: Mode,
    bench: Bench,
    res: (u32, u32),
    t: f32,
}

#[derive(Component)]
struct PersonVis(usize);
#[derive(Component)]
struct VehicleVis(usize);
#[derive(Component)]
struct People;
#[derive(Component)]
struct Vehicles;

fn main() {
    let mode = match std::env::args().nth(1).as_deref() {
        Some("naive") => Mode::Naive,
        Some("batched") => Mode::Batched,
        Some("plugin") => Mode::Plugin,
        _ => {
            eprintln!("usage: spike_bevy <naive|batched|plugin>");
            std::process::exit(2);
        }
    };
    let res = std::env::var("EC_SPIKE_RES")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1920u32, 1080u32));
    let assets = format!("{}/assets", env!("CARGO_MANIFEST_DIR"));
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: format!("EC engine spike: {mode:?}"),
                    resolution: WindowResolution::new(res.0, res.1).with_scale_factor_override(1.0),
                    present_mode: PresentMode::AutoNoVsync,
                    mode: if Bench::fullscreen() {
                        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                    } else {
                        WindowMode::Windowed
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets,
                ..default()
            }),
    )
    .insert_resource(Spike {
        mode,
        bench: Bench::from_env(),
        res,
        t: 0.0,
    })
    .add_systems(Startup, setup)
    .add_systems(Update, (drive, move_entities, move_instances));
    if mode == Mode::Plugin {
        app.add_plugins(InstancedTownPlugin);
    }
    app.run();
}

fn setup(
    mut commands: Commands,
    spike: Res<Spike>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mut cam = commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            far: 4000.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 600.0, 600.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    if spike.mode == Mode::Plugin {
        // Our draw uses draw_indexed, not Bevy's indirect path.
        cam.insert(NoIndirectDrawing);
    }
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
    let ground_mat = mats.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.55, 0.33),
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1400.0, 0.2, 1400.0))),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));
    let buildings = scene::buildings();
    let (_, lon, lat) = scene::person_detail();
    let person_mesh = meshes.add(
        Capsule3d::new(0.35, 1.1)
            .mesh()
            .longitudes(lon)
            .latitudes(lat),
    );
    let vehicle_size = Vec3::new(1.8, 1.5, 4.2);
    match spike.mode {
        Mode::Naive => {
            for b in &buildings {
                let c = PALETTE[b.palette as usize];
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(Vec3::from_array(b.size)))),
                    MeshMaterial3d(mats.add(StandardMaterial {
                        base_color: Color::srgb(c[0], c[1], c[2]),
                        perceptual_roughness: 0.9,
                        ..default()
                    })),
                    Transform::from_translation(Vec3::from_array(b.centre)),
                ));
            }
        }
        Mode::Batched => {
            let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
            let palette: Vec<_> = PALETTE
                .iter()
                .map(|c| {
                    mats.add(StandardMaterial {
                        base_color: Color::srgb(c[0], c[1], c[2]),
                        perceptual_roughness: 0.9,
                        ..default()
                    })
                })
                .collect();
            for b in &buildings {
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(palette[b.palette as usize].clone()),
                    Transform::from_translation(Vec3::from_array(b.centre))
                        .with_scale(Vec3::from_array(b.size)),
                ));
            }
        }
        Mode::Plugin => {
            let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
            let data: Vec<InstanceData> = buildings
                .iter()
                .map(|b| {
                    let c = PALETTE[b.palette as usize];
                    InstanceData {
                        pos: [b.centre[0], b.centre[1], b.centre[2], 0.0],
                        size: [b.size[0], b.size[1], b.size[2], 0.0],
                        color: [c[0], c[1], c[2], 1.0],
                    }
                })
                .collect();
            commands.spawn((
                Mesh3d(cube.clone()),
                InstanceSet {
                    data: Arc::new(data),
                    version: 1,
                },
                NoFrustumCulling,
            ));
            commands.spawn((
                Mesh3d(person_mesh.clone()),
                InstanceSet {
                    data: Arc::new(Vec::new()),
                    version: 0,
                },
                People,
                NoFrustumCulling,
            ));
            commands.spawn((
                Mesh3d(cube),
                InstanceSet {
                    data: Arc::new(Vec::new()),
                    version: 0,
                },
                Vehicles,
                NoFrustumCulling,
            ));
            return;
        }
    }
    // Entity modes: one entity per mover with shared mesh and material.
    let walker = mats.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.2, 0.75),
        perceptual_roughness: 0.9,
        ..default()
    });
    for i in 0..PEOPLE {
        commands.spawn((
            Mesh3d(person_mesh.clone()),
            MeshMaterial3d(walker.clone()),
            Transform::default(),
            PersonVis(i),
        ));
    }
    let car_mesh = meshes.add(Cuboid::from_size(vehicle_size));
    let car = mats.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.12, 0.10),
        perceptual_roughness: 0.6,
        ..default()
    });
    for i in 0..VEHICLES {
        commands.spawn((
            Mesh3d(car_mesh.clone()),
            MeshMaterial3d(car.clone()),
            Transform::default(),
            VehicleVis(i),
        ));
    }
}

fn drive(
    time: Res<Time>,
    mut spike: ResMut<Spike>,
    mut cams: Query<&mut Transform, With<Camera3d>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs();
    spike.t += 1.0 / 60.0; // movers advance a fixed step per frame
    let (eye, target) = scene::camera(spike.bench.route());
    if let Ok(mut t) = cams.single_mut() {
        *t = Transform::from_translation(Vec3::from_array(eye))
            .looking_at(Vec3::from_array(target), Vec3::Y);
    }
    if spike.bench.tick(dt) {
        let adapter = adapter
            .map(|a| format!("{} ({:?}, {:?})", a.name, a.backend, a.device_type))
            .unwrap_or_else(|| "unknown".into());
        let res = windows
            .single()
            .map(|w| (w.physical_width(), w.physical_height()))
            .unwrap_or(spike.res);
        let mode = format!("{:?}", spike.mode).to_lowercase();
        let notes = match spike.mode {
            Mode::Naive => {
                "StandardMaterial, unique mesh+material per building (current game pattern)"
            }
            Mode::Batched => {
                "StandardMaterial, shared meshes, 8-colour palette, automatic batching"
            }
            Mode::Plugin => "own instanced pipeline in Bevy, lambert sun+sky shading, 3 draw calls",
        };
        spike
            .bench
            .write("bevy-0.20.1", &mode, &adapter, res, notes);
        exit.write(AppExit::Success);
    }
}

fn move_entities(
    spike: Res<Spike>,
    mut people: Query<(&PersonVis, &mut Transform), Without<VehicleVis>>,
    mut cars: Query<(&VehicleVis, &mut Transform), Without<PersonVis>>,
) {
    if spike.mode == Mode::Plugin {
        return;
    }
    let t = spike.t;
    people.par_iter_mut().for_each(|(p, mut tr)| {
        tr.translation = Vec3::from_array(scene::person(p.0, t));
    });
    cars.par_iter_mut().for_each(|(c, mut tr)| {
        tr.translation = Vec3::from_array(scene::vehicle(c.0, t));
    });
}

fn move_instances(
    spike: Res<Spike>,
    mut people: Query<&mut InstanceSet, (With<People>, Without<Vehicles>)>,
    mut cars: Query<&mut InstanceSet, (With<Vehicles>, Without<People>)>,
) {
    if spike.mode != Mode::Plugin {
        return;
    }
    let t = spike.t;
    let frame = spike.bench.frame as u64 + 1;
    if let Ok(mut set) = people.single_mut() {
        let v: Vec<InstanceData> = (0..PEOPLE)
            .map(|i| {
                let p = scene::person(i, t);
                InstanceData {
                    pos: [p[0], p[1], p[2], 0.0],
                    size: [1.0, 1.0, 1.0, 0.0],
                    color: [0.15, 0.2, 0.75, 1.0],
                }
            })
            .collect();
        set.data = Arc::new(v);
        set.version = frame;
    }
    if let Ok(mut set) = cars.single_mut() {
        let v: Vec<InstanceData> = (0..VEHICLES)
            .map(|i| {
                let p = scene::vehicle(i, t);
                InstanceData {
                    pos: [p[0], p[1], p[2], 0.0],
                    size: [1.8, 1.5, 4.2, 0.0],
                    color: [0.55, 0.12, 0.10, 1.0],
                }
            })
            .collect();
        set.data = Arc::new(v);
        set.version = frame;
    }
}

// ---------------------------------------------------------------------------
// Our instanced render plug-in (based on Bevy 0.20.1's
// custom_shader_instancing example; buffers are reused, not recreated).

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct InstanceData {
    pos: [f32; 4],
    size: [f32; 4],
    color: [f32; 4],
}

#[derive(Component, Clone)]
struct InstanceSet {
    data: Arc<Vec<InstanceData>>,
    version: u64,
}

impl SyncComponent<RenderApp> for InstanceSet {
    type Target = Self;
}

impl ExtractComponent<RenderApp> for InstanceSet {
    type QueryData = &'static InstanceSet;
    type QueryFilter = ();
    type Out = Self;

    fn extract_component(item: QueryItem<'_, '_, Self::QueryData>) -> Option<Self> {
        Some(item.clone())
    }
}

struct InstancedTownPlugin;

impl Plugin for InstancedTownPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractComponentPlugin::<InstanceSet>::default());
        app.sub_app_mut(RenderApp)
            .add_render_command::<Transparent3d, DrawInstanced>()
            .init_resource::<SpecializedMeshPipelines<TownPipeline>>()
            .add_systems(RenderStartup, init_pipeline.after(MeshPipelineSystems))
            .add_systems(
                Render,
                (
                    queue_sets.in_set(RenderSystems::QueueMeshes),
                    prepare_buffers.in_set(RenderSystems::PrepareResources),
                ),
            );
    }
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters.
fn queue_sets(
    draw_functions: Res<DrawFunctions<Transparent3d>>,
    pipeline: Res<TownPipeline>,
    mut pipelines: ResMut<SpecializedMeshPipelines<TownPipeline>>,
    cache: Res<PipelineCache>,
    meshes: Res<RenderAssets<RenderMesh>>,
    instances: Res<RenderMeshInstances>,
    sets: Query<(Entity, &MainEntity), With<InstanceSet>>,
    mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>,
    views: Query<&ExtractedView>,
    keys: Res<ViewKeyCache>,
) {
    let draw = draw_functions.read().id::<DrawInstanced>();
    for view in &views {
        let Some(phase) = phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        let Some(&view_key) = keys.get(&view.retained_view_entity) else {
            continue;
        };
        for (entity, main_entity) in &sets {
            let Some(mi) = instances.render_mesh_queue_data(*main_entity) else {
                continue;
            };
            let Some(mesh) = meshes.get(mi.mesh_asset_id()) else {
                continue;
            };
            let key = view_key
                | MeshPipelineKey::from_primitive_topology_and_strip_index(
                    mesh.primitive_topology(),
                    mesh.index_format(),
                );
            let Ok(pipe) = pipelines.specialize(&cache, &pipeline, key, &mesh.layout) else {
                continue;
            };
            phase.add_retained(Transparent3d {
                sorting_info: TransparentSortingInfo3d::Sorted {
                    mesh_center: Vec3::ZERO,
                    depth_bias: 0.0,
                },
                entity: (entity, *main_entity),
                pipeline: pipe,
                draw_function: draw,
                distance: 0.0,
                batch_range: 0..1,
                extra_index: PhaseItemExtraIndex::None,
                indexed: true,
            });
        }
    }
}

#[derive(Component)]
struct InstanceBuffer {
    buffer: Buffer,
    capacity: usize,
    length: usize,
    version: u64,
}

fn prepare_buffers(
    mut commands: Commands,
    mut sets: Query<(Entity, &InstanceSet, Option<&mut InstanceBuffer>)>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    for (entity, set, buf) in &mut sets {
        let bytes: &[u8] = bytemuck::cast_slice(set.data.as_slice());
        match buf {
            Some(mut b) if b.version == set.version => {
                let _ = &mut b;
            }
            Some(mut b) if b.capacity >= set.data.len() && !set.data.is_empty() => {
                queue.write_buffer(&b.buffer, 0, bytes);
                b.length = set.data.len();
                b.version = set.version;
            }
            _ => {
                if set.data.is_empty() {
                    continue;
                }
                let buffer = device.create_buffer_with_data(&BufferInitDescriptor {
                    label: Some("ec spike instance buffer"),
                    contents: bytes,
                    usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                });
                commands.entity(entity).insert(InstanceBuffer {
                    buffer,
                    capacity: set.data.len(),
                    length: set.data.len(),
                    version: set.version,
                });
            }
        }
    }
}

#[derive(Resource)]
struct TownPipeline {
    shader: Handle<Shader>,
    mesh_pipeline: MeshPipeline,
}

fn init_pipeline(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mesh_pipeline: Res<MeshPipeline>,
) {
    commands.insert_resource(TownPipeline {
        shader: assets.load("shaders/spike_instancing.wesl"),
        mesh_pipeline: mesh_pipeline.clone(),
    });
}

impl SpecializedMeshPipeline for TownPipeline {
    type Key = MeshPipelineKey;

    fn specialize(
        &self,
        key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,
    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut d = self.mesh_pipeline.specialize(key, layout)?;
        d.vertex.shader = self.shader.clone();
        let f4 = VertexFormat::Float32x4.size();
        d.vertex.buffers.push(VertexBufferLayout {
            array_stride: size_of::<InstanceData>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: vec![
                VertexAttribute {
                    format: VertexFormat::Float32x4,
                    offset: 0,
                    shader_location: 3,
                },
                VertexAttribute {
                    format: VertexFormat::Float32x4,
                    offset: f4,
                    shader_location: 4,
                },
                VertexAttribute {
                    format: VertexFormat::Float32x4,
                    offset: 2 * f4,
                    shader_location: 5,
                },
            ],
        });
        d.fragment.as_mut().unwrap().shader = self.shader.clone();
        Ok(d)
    }
}

type DrawInstanced = (
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetMeshViewBindingArrayBindGroup<1>,
    SetMeshBindGroup<2>,
    DrawMeshInstanced,
);

struct DrawMeshInstanced;

impl<P: PhaseItem> RenderCommand<P> for DrawMeshInstanced {
    type Param = (
        SRes<RenderAssets<RenderMesh>>,
        SRes<RenderMeshInstances>,
        SRes<MeshAllocator>,
    );
    type ViewQuery = ();
    type ItemQuery = Read<InstanceBuffer>;

    fn render<'w>(
        item: &P,
        _view: (),
        buf: Option<&'w InstanceBuffer>,
        (meshes, instances, allocator): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let allocator = allocator.into_inner();
        let Some(mi) = instances.render_mesh_queue_data(item.main_entity()) else {
            return RenderCommandResult::Skip;
        };
        let Some(gpu_mesh) = meshes.into_inner().get(mi.mesh_asset_id()) else {
            return RenderCommandResult::Skip;
        };
        let Some(buf) = buf else {
            return RenderCommandResult::Skip;
        };
        let Some(vslice) = allocator.mesh_vertex_slice(&mi.mesh_asset_id()) else {
            return RenderCommandResult::Skip;
        };
        pass.set_vertex_buffer(0, vslice.buffer.slice(..));
        pass.set_vertex_buffer(1, buf.buffer.slice(..));
        match &gpu_mesh.buffer_info {
            RenderMeshBufferInfo::Indexed {
                index_format,
                count,
            } => {
                let Some(islice) = allocator.mesh_index_slice(&mi.mesh_asset_id()) else {
                    return RenderCommandResult::Skip;
                };
                pass.set_index_buffer(islice.buffer.slice(..), *index_format);
                pass.draw_indexed(
                    islice.range.start..(islice.range.start + count),
                    vslice.range.start as i32,
                    0..buf.length as u32,
                );
            }
            RenderMeshBufferInfo::NonIndexed => {
                pass.draw(vslice.range, 0..buf.length as u32);
            }
        }
        RenderCommandResult::Success
    }
}
