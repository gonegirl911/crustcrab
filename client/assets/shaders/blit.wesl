import package::base::{fullscreen, fullscreen::{VertexInput, VertexOutput}};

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
    return textureSample(t_input, s_input, in.input_coords);
}
