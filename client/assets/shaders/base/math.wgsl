fn pow2(n: f32) -> f32 {
    return n * n;
}

fn rem_euclid(a: vec2<f32>, b: f32) -> vec2<f32> {
    let r = a % b;
    return select(r, r + abs(b), r < vec2(0.0));
}

// ------------------------------------------------------------------------------------------------

fn smooth_falloff(x: f32, bandwidth: f32) -> f32 {
    return exp2(-pow2(max(x / bandwidth, 0.0)));
}
