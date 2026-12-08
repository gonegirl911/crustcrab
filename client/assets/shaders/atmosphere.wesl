import package::{
    base::{fullscreen, fullscreen::{VertexInput, VertexOutput}, math::smooth_falloff},
    domain::uniforms::{PlayerUniform, SkyUniform}
};

@group(0) @binding(0)
var<uniform> player: PlayerUniform;

@group(1) @binding(0)
var<uniform> sky: SkyUniform;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    return fullscreen::vs_main(vertex);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize((player.inv_vp * vec4(in.screen_coords, 1.0, 1.0)).xyz);
    let horizon_factor = smooth_falloff(dir.y + HORIZON_OFFSET, FALLOFF_BANDWIDTH);
    let theta = -sign(sky.sun_dir.x) * sky.arc_angle;
    let rotated_y = dir.x * sin(theta) + dir.y * cos(theta);
    let arc_factor = smooth_falloff(rotated_y + ARC_OFFSET, FALLOFF_BANDWIDTH);
    let sun_alignment = max(dot(player.forward, sky.sun_dir), 0.0);
    let horizon_glow_factor = sun_alignment * horizon_factor;
    let glow_factor = max(arc_factor, horizon_glow_factor) * sky.glow_opacity;
    let sky_gradient = mix(sky.color, sky.horizon_color, horizon_factor);
    let color = mix(sky_gradient, sky.glow_color, glow_factor);
    return vec4(color, 1.0);
}

const HORIZON_OFFSET = sin(radians(-2.0));
const ARC_OFFSET = sin(radians(8.0));
const FALLOFF_BANDWIDTH = sin(radians(6.0));
