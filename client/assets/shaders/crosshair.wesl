import package::base::geometry::quad_corner;

struct VertexInput {
    @builtin(vertex_index) index: u32,
}

struct CrosshairUniform {
    transform: mat4x4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) input_coords: vec2<f32>,
}

@group(0) @binding(0)
var<uniform> crosshair: CrosshairUniform;

@vertex
fn vs_main(vertex: VertexInput) -> VertexOutput {
    let corner = quad_corner(vertex.index);
    let coords = crosshair.transform * vec4(corner - vec2(0.5), 0.0, 1.0);
    return VertexOutput(
            coords,
            vec2(corner.x, 1.0 - corner.y),
            (1.0 + vec2(coords.x, -coords.y)) * 0.5,
        );
}

@group(1) @binding(0)
var t_crosshair: texture_2d<f32>;

@group(1) @binding(1)
var s_crosshair: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(t_crosshair, s_crosshair, in.tex_coords);
    return vec4(color.a);
}
