fn lum(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.2126, 0.7152, 0.0722));
}

// ------------------------------------------------------------------------------------------------

fn encode_srgb(color: vec3<f32>) -> vec3<f32> {
    let linear_segment = color * 12.92;
    let power_segment = 1.055 * pow(color, vec3(1.0 / 2.4)) - 0.055;
    return select(linear_segment, power_segment, color > vec3(0.0031308));
}

// ------------------------------------------------------------------------------------------------

fn aces(color: vec3<f32>) -> vec3<f32> {
    let rrt = RGB_TO_RRT * color;
    let a = rrt * (rrt + 0.0245786) - 0.000090537;
    let b = rrt * (0.983729 * rrt + 0.4329510) + 0.238081;
    return saturate(ODT_TO_RGB * (a / b));
}

const RGB_TO_RRT = mat3x3(
        vec3(0.59719, 0.07600, 0.02840),
        vec3(0.35458, 0.90834, 0.13383),
        vec3(0.04823, 0.01566, 0.83777),
    );

const ODT_TO_RGB = mat3x3(
        vec3(1.60475, -0.10208, -0.00327),
        vec3(-0.53108, 1.10813, -0.07276),
        vec3(-0.07367, -0.00605, 1.07602),
    );

// ------------------------------------------------------------------------------------------------

fn dither(fragment_position: vec2<f32>, bits: u32) -> f32 {
    let noise = interleaved_gradient_noise(floor(fragment_position));
    return (noise - 0.5) / (exp2(f32(bits)) - 1.0);
}

fn interleaved_gradient_noise(coords: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(coords, vec2(0.06711056, 0.00583715))));
}
