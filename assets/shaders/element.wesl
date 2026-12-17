import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import bevy_sprite_render::mesh2d::view_bindings::globals;

struct ElementParams {
    tint: vec4<f32>,
    uv_rect: vec4<f32>,
    flash: f32,
    flip_x: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> params: ElementParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1)
var texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2)
var texture_sampler: sampler;

const SPRITE_HUE: f32 = 0.5;
const BODY_SATURATION: f32 = 1.5;
const BODY_GAIN: f32 = 5.4;
const GLOW_INTENSITY: f32 = 1.1;
const IRIDESCENCE: f32 = 0.02;
const FLICKER: f32 = 0.3;
const IRIDESCENCE_SPEED: f32 = 2.0;
const IRIDESCENCE_FREQUENCY: f32 = 0.3;

fn alpha_at(uv: vec2<f32>, half_texel: vec2<f32>) -> f32 {
    let clamped = clamp(uv, params.uv_rect.xy + half_texel, params.uv_rect.zw - half_texel);
    return textureSample(texture, texture_sampler, clamped).a;
}

fn rgb_to_hsv(c: vec3<f32>) -> vec3<f32> {
    let k = vec4(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
    let p = mix(vec4(c.bg, k.wz), vec4(c.gb, k.xy), step(c.b, c.g));
    let q = mix(vec4(p.xyw, c.r), vec4(c.r, p.yzx), step(p.x, c.r));
    let d = q.x - min(q.w, q.y);
    let e = 1.0e-10;
    return vec3(abs(q.z + (q.w - q.y) / (6.0 * d + e)), d / (q.x + e), q.x);
}

fn hsv_to_rgb(c: vec3<f32>) -> vec3<f32> {
    let p = abs(fract(c.xxx + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0);
    return c.z * mix(vec3(1.0), clamp(p - 1.0, vec3(0.0), vec3(1.0)), c.y);
}

fn intensify(color: vec3<f32>) -> vec3<f32> {
    let hsv = rgb_to_hsv(color);
    let rotation = rgb_to_hsv(params.tint.rgb).x - SPRITE_HUE;
    let hue = fract(hsv.x + rotation);
    return hsv_to_rgb(vec3(hue, saturate(hsv.y * BODY_SATURATION), hsv.z * BODY_GAIN));
}

fn iridescent(tint: vec3<f32>, position: vec2<f32>) -> vec3<f32> {
    let hsv = rgb_to_hsv(tint);
    let phase = (position.x + position.y) * IRIDESCENCE_FREQUENCY + globals.time * IRIDESCENCE_SPEED;
    let wave = sin(phase);
    return hsv_to_rgb(vec3(fract(hsv.x + IRIDESCENCE * wave), hsv.y, 1.0 + FLICKER * wave));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let u = select(in.uv.x, 1.0 - in.uv.x, params.flip_x != 0u);
    let uv = mix(params.uv_rect.xy, params.uv_rect.zw, vec2(u, in.uv.y));
    let texel = textureSample(texture, texture_sampler, uv);

    let texel_size = 1.0 / vec2<f32>(textureDimensions(texture));
    let half_texel = texel_size * 0.5;
    let neighbors = max(
            max(
                alpha_at(uv + vec2(texel_size.x, 0.0), half_texel),
                alpha_at(uv - vec2(texel_size.x, 0.0), half_texel),
            ),
            max(
                alpha_at(uv + vec2(0.0, texel_size.y), half_texel),
                alpha_at(uv - vec2(0.0, texel_size.y), half_texel),
            ),
        );
    let outline = neighbors * (1.0 - texel.a) * params.tint.a;

    let body = mix(texel.rgb, intensify(texel.rgb), params.tint.a) * params.flash;
    let glow = iridescent(params.tint.rgb, in.world_position.xy) * GLOW_INTENSITY;
    return vec4(mix(body, glow, outline), max(texel.a, outline));
}
