import package::{
    base::geometry::{billboard, quad_corner, rotation_z},
    domain::uniforms::PlayerUniform
};

struct VertexInput {
    @builtin(vertex_index) index: u32,
}

struct InstanceInput {
    @location(0) coords: vec3<f32>,
    @location(1) rotation: f32,
}

struct Immediates {
    sky_rotation: mat4x4<f32>,
    size: f32,
    opacity: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> player: PlayerUniform;

var<immediate> imm: Immediates;

@vertex
fn vs_main(vertex: VertexInput, instance: InstanceInput) -> VertexOutput {
    let corner = quad_corner(vertex.index);
    let eye = imm.sky_rotation * vec4(instance.coords, 1.0);
    let m = rotation_z(instance.rotation) * billboard(eye.xyz, vec3(0.0), vec3(0.0, 1.0, 0.0));
    let scaling = vec3(imm.size, imm.size, 1.0);
    return VertexOutput(player.vp * m * (vec4(corner - vec2(0.5), 0.0, 1.0) * vec4(scaling, 1.0)));
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(vec3(1.0), imm.opacity);
}
