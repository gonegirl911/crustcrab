fn linearize(depth: f32, znear: f32, zfar: f32) -> f32 {
    return znear / (zfar - depth * (zfar - znear));
}
