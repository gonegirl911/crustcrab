import package::base::{
    fullscreen,
    color::{aces, dither, encode_srgb},
    fullscreen::{VertexInput, VertexOutput}
};

@group(0) @binding(0)
var t_input: texture_2d<f32>;

@group(0) @binding(1)
var s_input: sampler;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    return fullscreen::vs_main(vertex);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_input, s_input, in.input_coords).rgb;
    let tonemapped = aces(color);
    let encoded = encode_srgb(tonemapped);
    let dithered = encoded + vec3(dither(in.clip_position.xy, 8u));
    return vec4(saturate(dithered), 1.0);
}
