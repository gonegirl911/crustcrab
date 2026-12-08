struct PlayerUniform {
    vp: mat4x4<f32>,
    inv_vp: mat4x4<f32>,
    origin: vec3<f32>,
    forward: vec3<f32>,
    znear: f32,
    zfar: f32,
    render_distance: u32,
}

struct SkyUniform {
    sun_dir: vec3<f32>,
    color: vec3<f32>,
    horizon_color: vec3<f32>,
    glow_opacity: f32,
    glow_color: vec3<f32>,
    arc_angle: f32,
    sunlight_intensity: vec3<f32>,
}

struct ShadingUniform {
    side_factors: vec4<f32>,
}
