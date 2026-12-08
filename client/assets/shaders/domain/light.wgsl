fn sample(
    t_light: texture_3d<f32>,
    s_light: sampler,
    ao: f32,
    skylight: f32,
    torchlight: f32,
) -> vec3<f32> {
    const AO_LEVELS = 4.0;
    const LIGHT_LEVELS = 16.0;

    let light_coords = vec3(
            (ao + 0.5) / AO_LEVELS,
            (skylight + 0.5) / LIGHT_LEVELS,
            (torchlight + 0.5) / LIGHT_LEVELS,
        );
    return textureSampleLevel(t_light, s_light, light_coords, 0.0).xyz;
}
