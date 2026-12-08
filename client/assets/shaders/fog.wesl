import package::{
    base::{
        depth,
        fullscreen,
        fullscreen::{VertexInput, VertexOutput},
        math::{pow2, smooth_falloff}
    },
    domain::uniforms::{PlayerUniform, SkyUniform}
};

@group(0) @binding(0)
var<uniform> player: PlayerUniform;

@group(1) @binding(0)
var<uniform> sky: SkyUniform;

@group(2) @binding(0)
var t_input: texture_2d<f32>;

@group(2) @binding(1)
var s_input: sampler;

@group(3) @binding(0)
var t_depth: texture_2d<f32>;

@group(3) @binding(1)
var s_depth: sampler;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    return fullscreen::vs_main(vertex);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize((player.inv_vp * vec4(in.screen_coords, 1.0, 1.0)).xyz);
    let cos_theta = dot(dir, player.forward);
    let sampled_depth = textureSample(t_depth, s_depth, in.input_coords).x;
    let depth = player.zfar * depth::linearize(sampled_depth, player.znear, player.zfar);
    let ray_distance = depth / cos_theta;
    let distance = cylinder_distance(dir, ray_distance);
    let fog_start = max(f32(player.render_distance) * CHUNK_DIM - FOG_PADDING, 0.0);
    let bg_factor = smooth_falloff(distance - fog_start, FALLOFF_BANDWIDTH);
    let sun_alignment = max(dot(player.forward, sky.sun_dir), 0.0);
    let glow_factor = sun_alignment * sky.glow_opacity;
    let fog_color = mix(sky.horizon_color, sky.glow_color, glow_factor);
    let bg_color = textureSample(t_input, s_input, in.input_coords);
    let color = mix(vec4(fog_color, 1.0), bg_color, bg_factor);
    return color * f32(bg_color.a != 0.0);
}

fn cylinder_distance(dir: vec3<f32>, ray_distance: f32) -> f32 {
    let r = sqrt(1.0 - pow2(dir.y)) * ray_distance;
    let h = abs(dir.y) * ray_distance;
    return (r + h + sqrt(pow2(r - h) + pow2(FALLOFF_BANDWIDTH))) * 0.5;
}

const CHUNK_DIM = 16.0;
const FOG_PADDING = 3.0 * CHUNK_DIM;
const FALLOFF_BANDWIDTH = 16.0;
