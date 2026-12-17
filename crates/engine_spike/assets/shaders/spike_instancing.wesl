// Engine spike (ADR-0002): our own instanced draw inside Bevy's render graph.
// One draw call per instance set; per-instance position, size and colour.
import bevy_pbr::render::mesh_view_bindings::view;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,

    @location(3) i_pos: vec4<f32>,
    @location(4) i_size: vec4<f32>,
    @location(5) i_color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    let world = v.position * v.i_size.xyz + v.i_pos.xyz;
    var out: VertexOutput;
    out.clip_position = view.clip_from_world * vec4<f32>(world, 1.0);
    // Simple sun + sky term, close to the placeholder look (no shadows).
    let sun = normalize(vec3<f32>(0.45, 0.8, 0.3));
    let n = normalize(v.normal);
    let lambert = max(dot(n, sun), 0.0);
    let light = 0.35 + 0.65 * lambert;
    out.color = vec4<f32>(v.i_color.rgb * light, 1.0);
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
