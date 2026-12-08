fn quad_corner(vertex_index: u32) -> vec2<f32> {
    let x = f32(((vertex_index + 2u) / 3u) % 2u);
    let y = f32(((vertex_index + 1u) / 3u) % 2u);
    return vec2(x, y);
}

fn billboard(eye: vec3<f32>, towards: vec3<f32>, up: vec3<f32>) -> mat4x4<f32> {
    let z_axis = normalize(towards - eye);
    let x_axis = normalize(cross(up, z_axis));
    let y_axis = cross(z_axis, x_axis);
    return mat4x4(
            vec4(-x_axis, 0.0),
            vec4(y_axis, 0.0),
            vec4(z_axis, 0.0),
            vec4(eye, 1.0),
        );
}

fn rotation_z(theta: f32) -> mat4x4<f32> {
    let sin_theta = sin(theta);
    let cos_theta = cos(theta);
    return mat4x4(
            vec4(cos_theta, sin_theta, 0.0, 0.0),
            vec4(-sin_theta, cos_theta, 0.0, 0.0),
            vec4(0.0, 0.0, 1.0, 0.0),
            vec4(0.0, 0.0, 0.0, 1.0),
        );
}
