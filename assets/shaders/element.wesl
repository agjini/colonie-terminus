import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import bevy_sprite_render::mesh2d::view_bindings::globals;

struct ElementParams {
    tint: vec4<f32>,
    uv_rect: vec4<f32>,
    flash: f32,
    flip_x: u32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: ElementParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var texture_sampler: sampler;

const BODY_TINT: f32 = 0.4;
const GLOW_INTENSITY: f32 = 4.0;
const WAVE_SPEED: f32 = 6.0;
const WAVE_FREQUENCY: f32 = 0.2;

fn alpha_at(uv: vec2<f32>, half_texel: vec2<f32>) -> f32 {
    let clamped = clamp(uv, params.uv_rect.xy + half_texel, params.uv_rect.zw - half_texel);
    return textureSample(texture, texture_sampler, clamped).a;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let u = select(in.uv.x, 1.0 - in.uv.x, params.flip_x != 0u);
    let uv = mix(params.uv_rect.xy, params.uv_rect.zw, vec2(u, in.uv.y));
    let texel = textureSample(texture, texture_sampler, uv);

    let texel_size = 1.0 / vec2<f32>(textureDimensions(texture));
    let half_texel = texel_size * 0.5;
    let neighbors = max(
        max(alpha_at(uv + vec2(texel_size.x, 0.0), half_texel), alpha_at(uv - vec2(texel_size.x, 0.0), half_texel)),
        max(alpha_at(uv + vec2(0.0, texel_size.y), half_texel), alpha_at(uv - vec2(0.0, texel_size.y), half_texel)),
    );
    let outline = neighbors * (1.0 - texel.a);

    let phase = (in.world_position.x + in.world_position.y) * WAVE_FREQUENCY;
    let wave = 0.5 + 0.5 * sin(globals.time * WAVE_SPEED + phase);

    let body = texel.rgb * mix(vec3(1.0), params.tint.rgb, BODY_TINT) * params.flash;
    let glow = params.tint.rgb * GLOW_INTENSITY * wave;
    return vec4(mix(body, glow, outline), max(texel.a, outline));
}
