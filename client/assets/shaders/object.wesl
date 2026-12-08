import package::{base::geometry::{billboard, quad_corner}, domain::uniforms::PlayerUniform};

enable wgpu_binding_array;

struct VertexInput {
    @builtin(vertex_index) index: u32,
}

struct Immediates {
    dir: vec3<f32>,
    up: vec3<f32>,
    size: f32,
    tex_index: u32,
    brightness: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
}

@group(0) @binding(0)
var<uniform> player: PlayerUniform;

var<immediate> imm: Immediates;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    let corner = quad_corner(vertex.index);
    let m = billboard(imm.dir, vec3(0.0), imm.up);
    let scaling = vec3(imm.size, imm.size, 1.0);
    let coords = player.vp * m * (vec4(corner - vec2(0.5), 0.0, 1.0) * vec4(scaling, 1.0));
    return VertexOutput(coords, vec2(corner.x, 1.0 - corner.y));
}

@group(2) @binding(0)
var t_object: binding_array<texture_2d<f32>>;

@group(2) @binding(1)
var s_object: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_object[imm.tex_index], s_object, in.tex_coords);
    return color * vec4(vec3(imm.brightness), 1.0);
}
