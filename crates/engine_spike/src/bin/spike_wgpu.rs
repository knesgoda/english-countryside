//! Engine spike, own-renderer side (ADR-0002): the same synthetic 30k town
//! drawn by a minimal renderer written directly on wgpu + winit, with no
//! Bevy at run time (Bevy is used only to build the same capsule mesh so the
//! triangle counts match). This is the "write our own engine" baseline: what
//! a few hundred lines buy, and what they do not (no materials, shadows, UI,
//! text, assets, input mapping, audio, culling or LOD).
//!
//! Env: EC_SPIKE_RES=1920x1080 EC_SPIKE_FRAMES=1200 EC_SPIKE_WARMUP=120 EC_SPIKE_OUT=out/engine_spike

#![allow(deprecated)] // glam 0.33 camera helpers; fine for a spike.

use bevy::mesh::MeshBuilder;
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::prelude::{Capsule3d, Cuboid, Meshable};
use bytemuck::{Pod, Zeroable};
use ec_engine_spike::report::Bench;
use ec_engine_spike::scene::{self, PALETTE, PEOPLE, VEHICLES};
use glam::{Mat4, Vec3};
use std::sync::Arc;
use std::time::Instant;
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    pos: [f32; 4],
    size: [f32; 4],
    color: [f32; 4],
}

const SHADER: &str = r#"
struct View { clip_from_world: mat4x4<f32> };
@group(0) @binding(0) var<uniform> view: View;
struct VOut { @builtin(position) clip: vec4<f32>, @location(0) color: vec3<f32> };
@vertex
fn vs(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>,
      @location(2) ipos: vec4<f32>, @location(3) isize: vec4<f32>, @location(4) icol: vec4<f32>) -> VOut {
    var o: VOut;
    o.clip = view.clip_from_world * vec4<f32>(p * isize.xyz + ipos.xyz, 1.0);
    let sun = normalize(vec3<f32>(0.45, 0.8, 0.3));
    o.color = icol.rgb * (0.35 + 0.65 * max(dot(normalize(n), sun), 0.0));
    return o;
}
@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> { return vec4<f32>(i.color, 1.0); }
"#;

struct GpuMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    count: u32,
}

fn mesh_from(device: &wgpu::Device, m: Mesh) -> GpuMesh {
    let Some(VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("positions")
    };
    let Some(VertexAttributeValues::Float32x3(n)) = m.attribute(Mesh::ATTRIBUTE_NORMAL) else {
        panic!("normals")
    };
    let verts: Vec<Vertex> = p
        .iter()
        .zip(n)
        .map(|(p, n)| Vertex {
            pos: *p,
            normal: *n,
        })
        .collect();
    let idx: Vec<u32> = match m.indices().expect("indices") {
        Indices::U16(v) => v.iter().map(|&i| i as u32).collect(),
        Indices::U32(v) => v.clone(),
    };
    GpuMesh {
        vb: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vb"),
            contents: bytemuck::cast_slice(&verts),
            usage: wgpu::BufferUsages::VERTEX,
        }),
        ib: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ib"),
            contents: bytemuck::cast_slice(&idx),
            usage: wgpu::BufferUsages::INDEX,
        }),
        count: idx.len() as u32,
    }
}

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    view_buf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    cube: GpuMesh,
    capsule: GpuMesh,
    buildings: (wgpu::Buffer, u32),
    people: wgpu::Buffer,
    vehicles: wgpu::Buffer,
    adapter_name: String,
}

struct App {
    gpu: Option<Gpu>,
    bench: Bench,
    res: (u32, u32),
    last: Option<Instant>,
    t: f32,
    people: Vec<Instance>,
    vehicles: Vec<Instance>,
}

fn depth_view(device: &wgpu::Device, w: u32, h: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Gpu {
    fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())),
        );
        let surface = instance.create_surface(window.clone()).expect("surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            ..Default::default()
        }))
        .expect("adapter");
        let info = adapter.get_info();
        let adapter_name = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("device");
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("config");
        config.present_mode = wgpu::PresentMode::AutoNoVsync;
        surface.configure(&device, &config);
        let depth = depth_view(&device, config.width, config.height);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("spike"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let view_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("view"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: view_buf.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("town"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 24,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 48,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let cube = mesh_from(&device, Cuboid::new(1.0, 1.0, 1.0).mesh().build());
        let (_, lon, lat) = scene::person_detail();
        let capsule = mesh_from(
            &device,
            Capsule3d::new(0.35, 1.1)
                .mesh()
                .longitudes(lon)
                .latitudes(lat)
                .build(),
        );
        let mut b: Vec<Instance> = scene::buildings()
            .iter()
            .map(|b| {
                let c = PALETTE[b.palette as usize];
                Instance {
                    pos: [b.centre[0], b.centre[1], b.centre[2], 0.0],
                    size: [b.size[0], b.size[1], b.size[2], 0.0],
                    color: [c[0], c[1], c[2], 1.0],
                }
            })
            .collect();
        // Ground as one more box.
        b.push(Instance {
            pos: [0.0, -0.1, 0.0, 0.0],
            size: [1400.0, 0.2, 1400.0, 0.0],
            color: [0.42, 0.55, 0.33, 1.0],
        });
        let buildings = (
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("buildings"),
                contents: bytemuck::cast_slice(&b),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            b.len() as u32,
        );
        let dynbuf = |n: usize, l: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(l),
                size: (n * size_of::<Instance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let people = dynbuf(PEOPLE, "people");
        let vehicles = dynbuf(VEHICLES, "vehicles");
        Gpu {
            window,
            surface,
            device,
            queue,
            config,
            depth,
            pipeline,
            view_buf,
            bind,
            cube,
            capsule,
            buildings,
            people,
            vehicles,
            adapter_name,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("EC engine spike: raw wgpu")
            .with_inner_size(winit::dpi::PhysicalSize::new(self.res.0, self.res.1))
            .with_fullscreen(
                Bench::fullscreen().then_some(winit::window::Fullscreen::Borderless(None)),
            );
        let window = Arc::new(el.create_window(attrs).expect("window"));
        self.gpu = Some(Gpu::new(window));
    }

    fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
        if let Some(g) = &self.gpu {
            g.window.request_redraw();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.gpu {
                    g.config.width = s.width.max(1);
                    g.config.height = s.height.max(1);
                    g.surface.configure(&g.device, &g.config);
                    g.depth = depth_view(&g.device, g.config.width, g.config.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = self.last.map(|l| (now - l).as_secs_f32()).unwrap_or(0.0);
                self.last = Some(now);
                self.t += 1.0 / 60.0;
                let t = self.t;
                // Same per-frame "mirror the sim" work as the Bevy modes.
                for (i, p) in self.people.iter_mut().enumerate() {
                    let q = scene::person(i, t);
                    p.pos = [q[0], q[1], q[2], 0.0];
                }
                for (i, v) in self.vehicles.iter_mut().enumerate() {
                    let q = scene::vehicle(i, t);
                    v.pos = [q[0], q[1], q[2], 0.0];
                }
                let route = self.bench.route();
                let Some(g) = &mut self.gpu else { return };
                let (eye, target) = scene::camera(route);
                let aspect = g.config.width as f32 / g.config.height as f32;
                let proj = Mat4::perspective_rh(std::f32::consts::FRAC_PI_4, aspect, 0.5, 4000.0);
                let viewm =
                    Mat4::look_at_rh(Vec3::from_array(eye), Vec3::from_array(target), Vec3::Y);
                let frame = match g.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                    wgpu::CurrentSurfaceTexture::Timeout
                    | wgpu::CurrentSurfaceTexture::Occluded => return,
                    _ => {
                        g.surface.configure(&g.device, &g.config);
                        return;
                    }
                };
                // Upload only once a frame is acquired, so a hidden window
                // (locked screen) cannot pile up staged writes.
                g.queue.write_buffer(
                    &g.view_buf,
                    0,
                    bytemuck::cast_slice(&(proj * viewm).to_cols_array()),
                );
                g.queue
                    .write_buffer(&g.people, 0, bytemuck::cast_slice(&self.people));
                g.queue
                    .write_buffer(&g.vehicles, 0, bytemuck::cast_slice(&self.vehicles));
                let view = frame.texture.create_view(&Default::default());
                let mut enc = g.device.create_command_encoder(&Default::default());
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("town"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {
                                    r: 0.55,
                                    g: 0.68,
                                    b: 0.85,
                                    a: 1.0,
                                }),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &g.depth,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(1.0),
                                store: wgpu::StoreOp::Discard,
                            }),
                            stencil_ops: None,
                        }),
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_pipeline(&g.pipeline);
                    pass.set_bind_group(0, &g.bind, &[]);
                    for (mesh, buf, n) in [
                        (&g.cube, &g.buildings.0, g.buildings.1),
                        (&g.capsule, &g.people, PEOPLE as u32),
                        (&g.cube, &g.vehicles, VEHICLES as u32),
                    ] {
                        pass.set_vertex_buffer(0, mesh.vb.slice(..));
                        pass.set_vertex_buffer(1, buf.slice(..));
                        pass.set_index_buffer(mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..mesh.count, 0, 0..n);
                    }
                }
                g.queue.submit([enc.finish()]);
                g.queue.present(frame);
                if self.bench.tick(dt) {
                    let res = (g.config.width, g.config.height);
                    self.bench.write(
                        "raw-wgpu-30.0.2",
                        "instanced",
                        &g.adapter_name,
                        res,
                        "own minimal renderer: lambert sun+sky, 3 instanced draws, no culling/LOD/shadows/UI",
                    );
                    el.exit();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let res = std::env::var("EC_SPIKE_RES")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1920u32, 1080u32));
    let mut people = vec![
        Instance {
            pos: [0.0; 4],
            size: [1.0, 1.0, 1.0, 0.0],
            color: [0.15, 0.2, 0.75, 1.0]
        };
        PEOPLE
    ];
    people.shrink_to_fit();
    let vehicles = vec![
        Instance {
            pos: [0.0; 4],
            size: [1.8, 1.5, 4.2, 0.0],
            color: [0.55, 0.12, 0.10, 1.0]
        };
        VEHICLES
    ];
    let el = EventLoop::new().expect("event loop");
    el.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        gpu: None,
        bench: Bench::from_env(),
        res,
        last: None,
        t: 0.0,
        people,
        vehicles,
    };
    el.run_app(&mut app).expect("run");
}
