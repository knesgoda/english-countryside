// Water R&D prototype (Rowan's directive): the water surface's look.
//
// Inputs per vertex (from the CPU, interpolated between hydraulic steps):
//   world position (the water surface), world normal (its large shape),
//   color = (depth m, flow x m/s, flow z m/s, foam 0..1), uv = world xz.
// Everything else is procedural: no textures, so nothing to license.
//
// Optics: Fresnel (Schlick, water n = 1.33) between the reflection and the
// light coming up out of the water. Reflection: a screen-space ray march
// against the depth prepass (banks, trees, bridges, boats), falling back to
// the sky. Refraction: the opaque scene behind the water (Bevy's view
// transmission texture), displaced by the surface normal, absorbed per
// colour band (Beer-Lambert) along the real path length through the water
// (from the depth prepass), plus single-scattered body colour. Surface
// detail: flow-mapped ripples (two phases, Vlachos 2010) driven by the
// simulated current, wind ripples, and Kelvin wakes behind boats.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals, view_transmission_texture, view_transmission_sampler, depth_prepass_texture};

struct Water {
    // Absorption per metre (rgb), a: unused.
    absorb: vec4<f32>,
    // Body (scattering) colour (rgb), a: how much light it scatters back.
    scatter: vec4<f32>,
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    // xyz towards the sun, w: sun strength.
    sun_dir: vec4<f32>,
    sun_col: vec4<f32>,
    // Wind direction x, z; strength 0..1; ripple size (m).
    wind: vec4<f32>,
    // Flow ripple strength, foam strength, detail fade distance (m), boats.
    params: vec4<f32>,
    // Boats: x, z, heading (radians, 0 = +x), speed through the water (m/s).
    boats: array<vec4<f32>, 4>,
    // Boats: length, beam, 0, 0.
    boat_size: array<vec4<f32>, 4>,
};

@group(3) @binding(0) var<uniform> water: Water;

fn hash2(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453) * 2.0 - 1.0;
}

// Gradient noise in -1..1.
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = dot(hash2(i), f);
    let b = dot(hash2(i + vec2<f32>(1.0, 0.0)), f - vec2<f32>(1.0, 0.0));
    let c = dot(hash2(i + vec2<f32>(0.0, 1.0)), f - vec2<f32>(0.0, 1.0));
    let d = dot(hash2(i + vec2<f32>(1.0, 1.0)), f - vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn ripples(p: vec2<f32>) -> f32 {
    // Three octaves, rotated so the pattern never lines up.
    var h = noise(p * 1.7) * 0.5;
    let r = mat2x2<f32>(0.8, -0.6, 0.6, 0.8);
    h += noise(r * p * 3.9) * 0.25;
    h += noise(r * r * p * 8.3) * 0.12;
    return h;
}

// Kelvin wakes: transverse waves inside the 19.47 degree wedge, divergent
// waves on its edges. Returns (height m, foam).
fn wakes(p: vec2<f32>, t: f32) -> vec2<f32> {
    var h = 0.0;
    var foam = 0.0;
    let n = i32(water.params.w);
    for (var i = 0; i < 4; i++) {
        if (i >= n) {
            break;
        }
        let b = water.boats[i];
        let size = water.boat_size[i];
        let speed = max(b.w, 0.3);
        let fwd = vec2<f32>(cos(b.z), sin(b.z));
        let side = vec2<f32>(-fwd.y, fwd.x);
        let rel = p - b.xy;
        let along = dot(rel, fwd);
        let across = dot(rel, side);
        let behind = -along - size.x * 0.5; // distance behind the stern
        // Wavelength of the transverse waves: 2 pi U^2 / g.
        let k = 9.81 / (speed * speed);
        if (behind > 0.0) {
            let edge = behind * 0.3536; // tan(19.47 degrees)
            let inside = 1.0 - smoothstep(edge * 0.8, edge * 1.05, abs(across));
            let fade = exp(-behind / (12.0 * size.x)) * clamp(speed / 2.5, 0.0, 1.5);
            let cusp = exp(-pow((abs(across) - edge) / (0.15 * behind + 0.4), 2.0));
            h += 0.06 * fade * (0.5 * inside * cos(k * behind) + cusp * cos(k * (behind + abs(across) * 1.6)));
            // Propeller or oar wash straight behind.
            let wash = exp(-pow(across / (0.5 * size.y + 0.05 * behind), 2.0)) * exp(-behind / (3.0 * size.x));
            foam += wash * clamp(speed / 2.0, 0.0, 1.0) * (0.6 + 0.4 * noise(p * 2.0 + vec2<f32>(t, 0.0)));
            foam += cusp * fade * 0.25;
        }
        // Bow wave: a ring of foam around the front of the hull.
        let hull = length(vec2<f32>(max(abs(along) - size.x * 0.5, 0.0), max(abs(across) - size.y * 0.5, 0.0)));
        let ahead = smoothstep(-0.2, 0.4, along / size.x);
        foam += exp(-hull * 3.0) * ahead * clamp(speed / 3.0, 0.0, 1.0);
    }
    return vec2<f32>(h, foam);
}

// The small surface detail's height at p (m).
fn detail(p: vec2<f32>, flow: vec2<f32>, t: f32) -> f32 {
    // Two phases of the flow map, each restarting while the other is at
    // full weight, so the pattern moves with the current but never stretches.
    let period = 2.0;
    let ph0 = fract(t / period);
    let ph1 = fract(t / period + 0.5);
    let w = abs(ph0 * 2.0 - 1.0);
    let speed = length(flow);
    let a = ripples(p - flow * ph0 * period);
    let b = ripples(p - flow * ph1 * period + vec2<f32>(17.3, 5.1));
    let current = mix(a, b, w) * (0.004 + 0.02 * min(speed, 1.5)) * water.params.x;
    // Wind ripples, travelling downwind, smaller and quicker.
    let wd = water.wind.xy;
    let q = p / max(water.wind.w, 0.05) - wd * t * 1.3;
    let wind = (noise(q) * 0.6 + noise(q * 2.3 + vec2<f32>(3.1, 7.7)) * 0.3) * 0.012 * water.wind.z;
    return current + wind;
}

fn screen_uv(frag: vec2<f32>) -> vec2<f32> {
    return (frag - view.viewport.xy) / view.viewport.zw;
}

fn scene_depth(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(depth_prepass_texture));
    let px = clamp(vec2<i32>(uv * size), vec2<i32>(0), vec2<i32>(size) - 1);
    return textureLoad(depth_prepass_texture, px, 0);
}

// World position of the opaque surface seen at uv (reversed-Z depth).
fn scene_world(uv: vec2<f32>) -> vec3<f32> {
    let d = scene_depth(uv);
    let ndc = vec3<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, max(d, 1e-7));
    let w = view.world_from_clip * vec4<f32>(ndc, 1.0);
    return w.xyz / w.w;
}

fn to_screen(world: vec3<f32>) -> vec3<f32> {
    let c = view.clip_from_world * vec4<f32>(world, 1.0);
    let ndc = c.xyz / c.w;
    return vec3<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5, ndc.z);
}

fn background(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(view_transmission_texture, view_transmission_sampler, uv, 0.0).rgb;
}

// Screen-space reflection: march the reflected ray, return (colour, hit 0..1).
fn ssr(origin: vec3<f32>, dir: vec3<f32>, dist: f32) -> vec4<f32> {
    var step = 0.3 + dist * 0.01;
    var p = origin + dir * step;
    for (var i = 0; i < 28; i++) {
        let s = to_screen(p);
        if (s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0 || s.z <= 0.0) {
            break;
        }
        let d = scene_depth(s.xy);
        // Reversed Z: the ray is behind the scene surface when its depth is
        // smaller than the stored one.
        if (d > s.z) {
            let hit = scene_world(s.xy);
            let gap = length(hit - view.world_position) - length(p - view.world_position);
            if (gap > -step * 1.5 && gap < 0.0) {
                let edge = min(min(s.x, 1.0 - s.x), min(s.y, 1.0 - s.y));
                let fade = smoothstep(0.0, 0.08, edge) * (1.0 - f32(i) / 28.0);
                return vec4<f32>(background(s.xy), fade);
            }
        }
        p += dir * step;
        step *= 1.18;
    }
    return vec4<f32>(0.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let pos = in.world_position.xyz;
    let p = pos.xz;
    let depth = max(in.color.x, 0.0);
    let flow = in.color.yz;
    let to_eye = view.world_position - pos;
    let dist = length(to_eye);
    let v = to_eye / dist;

    // Surface normal: the hydraulic shape plus the detail (finite
    // differences), the detail fading out with distance to avoid shimmer.
    let e = 0.05;
    let fade = 1.0 - smoothstep(water.params.z * 0.3, water.params.z, dist);
    let w0 = wakes(p, t);
    let h0 = detail(p, flow, t) + w0.x;
    let hx = detail(p + vec2<f32>(e, 0.0), flow, t) + wakes(p + vec2<f32>(e, 0.0), t).x;
    let hz = detail(p + vec2<f32>(0.0, e), flow, t) + wakes(p + vec2<f32>(0.0, e), t).x;
    let grad = vec2<f32>(hx - h0, hz - h0) / e * fade;
    let n = normalize(normalize(in.world_normal) + vec3<f32>(-grad.x, 0.0, -grad.y));

    // Fresnel (Schlick, F0 = 0.02 for water).
    let cosv = clamp(dot(n, v), 0.02, 1.0);
    let fres = 0.02 + 0.98 * pow(1.0 - cosv, 5.0);
    let exposure = view.exposure;

    // Reflection: the scene where the ray finds it, the sky elsewhere.
    let r = reflect(-v, n);
    let up = clamp(r.y, 0.0, 1.0);
    let sky = mix(water.sky_horizon.rgb, water.sky_zenith.rgb, sqrt(up)) * exposure;
    let sd = normalize(water.sun_dir.xyz);
    let glint = pow(max(dot(r, sd), 0.0), 900.0) * 40.0 + pow(max(dot(r, sd), 0.0), 60.0) * 0.6;
    let spec = water.sun_col.rgb * water.sun_dir.w * glint * exposure;
    let hit = ssr(pos, normalize(vec3<f32>(r.x, max(r.y, 0.02), r.z)), dist);
    let refl = mix(sky, hit.rgb, hit.a);

    // Refraction: the bed and whatever stands in the water, seen through it.
    let uv0 = screen_uv(in.position.xy);
    let behind0 = scene_world(uv0);
    let thick0 = max(length(behind0 - view.world_position) - dist, 0.0);
    let bend = n.xz * clamp(thick0, 0.0, 1.5) * 0.06 / max(dist * 0.05, 1.0);
    let uv1 = clamp(uv0 + bend, vec2<f32>(0.001), vec2<f32>(0.999));
    // Never pull in something standing in front of the water.
    let in_front = length(scene_world(uv1) - view.world_position) < dist;
    let uv = select(uv1, uv0, in_front);
    let behind = scene_world(uv);
    let thick = max(length(behind - view.world_position) - dist, 0.0);
    // Light crosses the water once along the view ray, and reached the bed
    // through the depth above it.
    let path = min(thick + depth, 30.0);
    let trans = exp(-water.absorb.rgb * path);
    let ambient = mix(water.sky_horizon.rgb, water.sky_zenith.rgb, 0.5);
    let sunlit = water.sun_col.rgb * water.sun_dir.w * max(sd.y, 0.0) * 0.06;
    let body = water.scatter.rgb * water.scatter.a * (ambient + sunlit) * exposure;
    var under = background(uv) * trans + body * (vec3<f32>(1.0) - trans);
    if (!all(abs(under) < vec3<f32>(1e4))) {
        under = vec3<f32>(1.0, 0.0, 1.0);
    }

    // Foam: from the hydraulics (rapids, piers, weirs) and from boats.
    let foam_n = 0.55 + 0.45 * noise(p * 3.0 - flow * t);
    let foam = clamp((in.color.w + w0.y) * water.params.y * foam_n, 0.0, 1.0);
    let foam_col = (ambient * 0.85 + water.sun_col.rgb * water.sun_dir.w * max(sd.y, 0.0) * 0.15) * exposure;

    var rgb = refl * fres + spec + under * (1.0 - fres);
    // Guard against a bad sample (NaN or negative) anywhere above.
    if (any(rgb != rgb) || any(rgb < vec3<f32>(0.0))) {
        rgb = sky * fres + body * (1.0 - fres);
    }
    rgb = mix(rgb, foam_col, foam);
    // Fade in over the first few centimetres at the shore.
    let shore = smoothstep(0.0, 0.05, min(thick0, depth + 0.02));
    let dbg = water.boat_size[3].w;
    if (dbg > 0.5 && dbg < 1.5) {
        return vec4<f32>(refl, 1.0);
    }
    if (dbg > 1.5 && dbg < 2.5) {
        return vec4<f32>(under, 1.0);
    }
    if (dbg > 2.5 && dbg < 3.5) {
        return vec4<f32>(vec3<f32>(hit.a), 1.0);
    }
    if (dbg > 3.5 && dbg < 4.5) {
        return vec4<f32>(background(uv0), 1.0);
    }
    if (dbg > 5.5 && dbg < 6.5) {
        return vec4<f32>(background(uv), 1.0);
    }
    if (dbg > 6.5 && dbg < 7.5) {
        return vec4<f32>(trans, 1.0);
    }
    if (dbg > 7.5) {
        return vec4<f32>(0.0, 0.5, 0.0, 1.0);
    }
    if (dbg > 4.5 && dbg < 5.5) {
        return vec4<f32>(vec3<f32>(thick0 * 0.3, path * 0.03, select(0.0, 1.0, thick != thick)), 1.0);
    }
    return vec4<f32>(rgb * shore, shore);
}
