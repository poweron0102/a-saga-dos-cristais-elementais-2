// O vale visto do mirante. A cor já vem pronta no vértice; aqui só as nuvens se movem.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings as view_bindings,
};
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

// xy: para onde as nuvens andam, por segundo.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> wind: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1137));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn noise(p: vec2<f32>) -> f32 {
    let base = floor(p);
    let f = p - base;
    let k = f * f * (3.0 - 2.0 * f);
    let top = mix(hash(base), hash(base + vec2<f32>(1.0, 0.0)), k.x);
    let low = mix(hash(base + vec2<f32>(0.0, 1.0)), hash(base + vec2<f32>(1.0, 1.0)), k.x);
    return mix(top, low, k.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var color = in.color;
@if(VERTEX_UVS_A) {
    let drift = wind.xy * view_bindings::globals.time;
    let puff = noise(in.uv + drift) * 0.62 + noise(in.uv * 2.3 - drift * 0.7) * 0.38;
    // Onde a nuvem é cheia ou não existe nada muda: só a beirada se desfia.
    let edge = 4.0 * color.a * (1.0 - color.a);
    color.a = saturate(color.a + (puff - 0.5) * 1.7 * edge);
    // Perto da montanha a nuvem é lisa, da mesma cor da névoa do terreno.
    let away = distance(in.world_position.xyz, view_bindings::view.world_position);
    let relief = smoothstep(70.0, 240.0, away);
    color = vec4<f32>(color.rgb * (1.0 + (puff - 0.5) * 0.5 * relief), color.a);
}
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
    return color;
}
