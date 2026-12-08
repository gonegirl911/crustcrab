import package::domain::{light, uniforms::{PlayerUniform, ShadingUniform}};

enable wgpu_binding_array;

struct VertexInput {
    @location(0) data: vec2<u32>,
}

struct Immediates {
    chunk_coords: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @interpolate(flat)
    @location(0) tex_index: u32,
    @location(1) tex_coords: vec2<f32>,
    @location(2) light_factor: vec3<f32>,
}

@group(0) @binding(0)
var<uniform> player: PlayerUniform;

@group(1) @binding(0)
var<uniform> shading: ShadingUniform;

@group(2) @binding(0)
var t_light: texture_3d<f32>;

@group(2) @binding(1)
var s_light: sampler;

var<immediate> imm: Immediates;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    let coords = vec3(
            f32(extractBits(vertex.data[0], 0u, 5u)),
            f32(extractBits(vertex.data[0], 5u, 5u)),
            f32(extractBits(vertex.data[0], 10u, 5u)),
        );
    let tex_idx = extractBits(vertex.data[0], 15u, 8u);
    let tex_coords = vec2(
            f32(extractBits(vertex.data[0], 27u, 5u)),
            f32(extractBits(vertex.data[1], 27u, 5u)),
        );
    let side_shade = extractBits(vertex.data[0], 23u, 2u);
    let ao = f32(extractBits(vertex.data[0], 25u, 2u));
    let skylight = vec3(
            f32(extractBits(vertex.data[1], 0u, 4u)),
            f32(extractBits(vertex.data[1], 4u, 4u)),
            f32(extractBits(vertex.data[1], 8u, 4u)),
        );
    let torchlight = vec3(
            f32(extractBits(vertex.data[1], 12u, 4u)),
            f32(extractBits(vertex.data[1], 16u, 4u)),
            f32(extractBits(vertex.data[1], 20u, 4u)),
        );
    let side_factor = shading.side_factors[side_shade];
    let light = vec3(
            light::sample(t_light, s_light, ao, skylight.r, torchlight.r).r,
            light::sample(t_light, s_light, ao, skylight.g, torchlight.g).g,
            light::sample(t_light, s_light, ao, skylight.b, torchlight.b).b,
        );
    return VertexOutput(
            player.vp * vec4(-player.origin + imm.chunk_coords * CHUNK_DIM + coords, 1.0),
            tex_idx,
            tex_coords,
            light * side_factor,
        );
}

@group(3) @binding(0)
var t_blocks: binding_array<texture_2d<f32>>;

@group(3) @binding(1)
var s_block: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_blocks[in.tex_index], s_block, in.tex_coords);
    return color * vec4(in.light_factor, 1.0);
}

@fragment
fn fs_cutout(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_blocks[in.tex_index], s_block, in.tex_coords);
    if color.a == 0.0 {
        discard;
    }
    return color * vec4(in.light_factor, 1.0);
}

const CHUNK_DIM = 16.0;
