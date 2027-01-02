// O vale visto do mirante. A malha traz o relevo e a cor de cada lugar; aqui entram o
// detalhe, a luz, a névoa da distância, o céu e o andar das nuvens.
import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    mesh_functions,
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_clip,
};
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

// O mesmo `Hour` de vista.rs.
struct Hour {
    eye: vec4<f32>,
    right: vec4<f32>,
    ahead: vec4<f32>,
    source: vec4<f32>,
    sun: vec4<f32>,
    shade: vec4<f32>,
    low: vec4<f32>,
    middle: vec4<f32>,
    high: vec4<f32>,
    blush: vec4<f32>,
    abyss: vec4<f32>,
    // x: quanto o vale está abaixo, y: até onde vai, z: tamanho, w: noite.
    shape: vec4<f32>,
    part: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> hour: Hour;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sheet_sampler: sampler;

// ---------- ruído ----------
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

// Girar entre uma camada e outra esconde a grade do ruído.
fn spin(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(p.x * 1.62 - p.y * 1.22, p.x * 1.22 + p.y * 1.62);
}

fn puffs(p: vec2<f32>) -> f32 {
    let b = spin(p) + 17.3;
    let c = spin(b) + 5.1;
    let d = spin(c) + 9.7;
    return noise(p) * 0.5 + noise(b) * 0.27 + noise(c) * 0.15 + noise(d) * 0.08;
}

// Ondulação larga, para o que se calcula em cada canto da malha.
fn swell(p: vec2<f32>) -> f32 {
    return noise(p) * 0.66 + noise(spin(p) + 17.3) * 0.34;
}

// ---------- céu ----------
// Para onde se olha, no quadro do vale: de lado e para cima.
fn aim(way: vec3<f32>) -> vec2<f32> {
    let side = atan2(dot(way, hour.right.xyz), dot(way, hour.ahead.xyz));
    return vec2<f32>(side, asin(clamp(way.y, -1.0, 1.0)));
}

fn heaven(at: vec2<f32>) -> vec3<f32> {
    let up = max(at.y, 0.0);
    var c = mix(hour.low.rgb, hour.middle.rgb, smoothstep(0.0, 0.15, up));
    c = mix(c, hour.high.rgb, smoothstep(0.1, 0.7, up));
    // O sol se põe à direita, para lá do quadro.
    let off = at.x - 0.75;
    let glow = exp(-off * off * 2.2) * exp(-up * 7.0);
    return mix(c, hour.blush.rgb, glow * 0.75);
}

fn stars(at: vec2<f32>) -> f32 {
    let q = at * 95.0;
    let cell = floor(q);
    let luck = hash(cell + 41.0);
    let spot = cell + 0.25 + 0.5 * vec2<f32>(hash(cell + 7.0), hash(cell + 19.0));
    let blink = 0.75 + 0.25 * sin(view_bindings::globals.time * (0.6 + luck * 2.0) + luck * 90.0);
    let size = 0.05 + 0.09 * fract(luck * 37.0);
    return step(0.72, luck) * blink * (1.0 - smoothstep(size * 0.4, size, distance(q, spot)));
}

fn sky(way: vec3<f32>) -> vec3<f32> {
    let at = aim(way);
    var c = heaven(at);
    // Embaixo do horizonte há o vale ou, para trás, só a névoa da montanha.
    if at.y < 0.0 {
        return mix(c, hour.abyss.rgb, smoothstep(0.0, 0.1, -at.y));
    }
    let up = at.y;
    if hour.shape.w > 0.5 {
        c += vec3<f32>(0.75, 0.82, 1.0) * stars(at) * smoothstep(0.02, 0.12, up);
    }
    // Nuvens deitadas, mais juntas perto do horizonte.
    let t = view_bindings::globals.time * 0.006;
    let p = vec2<f32>(at.x * 4.2 + t, up * 21.0 / (1.0 + up * 2.0));
    let warp = noise(p * 1.7 + 3.0) * 0.5;
    let full = puffs(p + warp);
    let lit = puffs(p + warp + vec2<f32>(0.16, 0.2));
    let body = smoothstep(0.42, 0.62, full) * smoothstep(0.0, 0.03, up)
        * (1.0 - 0.7 * smoothstep(0.25, 0.8, up));
    // A beirada voltada para o sol acende, e a barriga fica na sombra.
    let edge = clamp((full - lit) * 3.4 + 0.45, 0.0, 1.0);
    let bright = mix(hour.low.rgb, hour.blush.rgb, 0.35) * 1.16;
    let dark = mix(hour.middle.rgb, hour.low.rgb, 0.35) * 0.84;
    return mix(c, mix(dark, bright, edge), body * 0.8);
}

// ---------- distância ----------
// Mais um véu por cima do que já havia.
fn veil(under: vec4<f32>, c: vec3<f32>, k: f32) -> vec4<f32> {
    let all = 1.0 - (1.0 - under.w) * (1.0 - k);
    return vec4<f32>(mix(under.rgb * under.w, c, k) / max(all, 0.0001), all);
}

// O que está longe vai tomando a cor do céu atrás dele. Em `w`, quanto já tomou.
fn haze(p: vec3<f32>) -> vec4<f32> {
    let away = length(p);
    let at = aim(p / away);
    let big = hour.shape.z;
    let far = away / (hour.shape.y * 2.1);
    let air = mix(heaven(vec2<f32>(at.x, 0.05)), hour.middle.rgb, 0.7);
    var out = vec4<f32>(air, 1.0 - exp(-pow(far, 1.5)));
    // Uma névoa rasteira no fundo do vale, em bancos.
    let high = p.y + hour.shape.x;
    let q = vec2<f32>(dot(p, hour.right.xyz), dot(p, hour.ahead.xyz));
    let bank = swell(q / vec2<f32>(210.0, 120.0) / big + view_bindings::globals.time * 0.008);
    let low = exp(-max(high, 0.0) / (15.0 * big)) * smoothstep(0.42, 0.75, bank)
        * smoothstep(150.0 * big, 480.0 * big, away);
    out = veil(out, mix(hour.low.rgb, hour.middle.rgb, 0.45), low * 0.42);
    // O mar de nuvens engole o que toca nele, sem deixar linha. A conta é a de `clouds`.
    let sink = smoothstep(70.0, 70.0 + 500.0 * big, away);
    let sea = mix(hour.eye.w, -hour.shape.x * 0.62, sink);
    let sides = smoothstep(0.45, 0.57, abs(at.x)) * (1.0 - smoothstep(500.0, 1400.0, away / big));
    let near = 1.0 - smoothstep(58.0, 128.0, away);
    let cover = max(near, sides) * (1.0 - smoothstep(-3.0, 24.0 * big, p.y - sea));
    let white = mix(hour.low.rgb, hour.middle.rgb, 0.5);
    let foam = mix(hour.abyss.rgb, white, smoothstep(58.0, 58.0 + 420.0 * big, away));
    return veil(out, foam, cover);
}

// Sombra das nuvens que passam pelo vale.
fn overcast(q: vec2<f32>) -> f32 {
    let t = view_bindings::globals.time * vec2<f32>(0.012, 0.005);
    return mix(0.5, 1.0, smoothstep(0.36, 0.58, swell(q / (330.0 * hour.shape.z) + t)));
}

fn light(c: vec3<f32>, n: vec3<f32>, clear: f32) -> vec3<f32> {
    let sun = clamp(dot(n, hour.source.xyz) * 0.88 + 0.12, 0.0, 1.0);
    return c * (hour.shade.rgb * (0.72 + 0.28 * n.y) + hour.sun.rgb * sun * clear);
}

// ---------- blocos ----------
// A água do vale e a da maquete são o mesmo rio.
fn wet(layer: f32) -> bool {
    return layer > 9.5 && layer < 10.5;
}

// A pintura do jogo por cima da cor do bloco. A água anda e reflete o céu.
fn blocks(texel: vec3<f32>, in: Varying) -> vec3<f32> {
    // A pintura das folhas é a mais escura da tira.
    let leaf = in.color.a > 5.5 && in.color.a < 6.5;
    let c = in.color.rgb * texel * in.lit * select(1.4, 1.75, leaf);
    if !wet(in.color.a) {
        return c;
    }
    let side = aim(normalize(in.world - hour.eye.xyz)).x;
    let crest = smoothstep(0.3, 0.75, texel.g);
    return mix(c, heaven(vec2<f32>(side, 0.16)) * (0.55 + 0.6 * crest), 0.6);
}

// ---------- cidade ----------
// As construções do jogo, com a mesma pintura. Com a cidade viva, o que tem luz própria
// vem com 32 a mais na camada.
fn city(p: vec3<f32>, n: vec3<f32>, texel: vec3<f32>, tint: vec4<f32>, clear: f32) -> vec3<f32> {
    let code = u32(tint.a + 0.5);
    let layer = code & 31u;
    let c = tint.rgb * texel * 1.4;
    var out = light(c, n, mix(1.0, clear, 0.5));
    // Cristal e metal pegam o céu.
    let shine = select(0.0, 0.34, layer == 11u) + select(0.0, 0.14, layer == 13u);
    let back = reflect(normalize(p), n);
    let rim = pow(clamp(dot(back, hour.source.xyz), 0.0, 1.0), 10.0);
    out += (heaven(vec2<f32>(0.3, 0.3)) * 0.22 + hour.sun.rgb * rim) * shine;
    if code < 32u {
        return out;
    }
    let beat = 0.9 + 0.1 * sin(view_bindings::globals.time * 0.9 + tint.r * 31.0 + tint.b * 17.0);
    return out * 0.4 + tint.rgb * texel * select(1.25, 2.3 * beat, layer == 11u);
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Nos blocos, `a` é a camada da tira pintada.
    @location(3) color: vec4<f32>,
    // A névoa da distância, e em `a` quanto ela tapa.
    @location(4) haze: vec4<f32>,
    @location(5) lit: vec3<f32>,
    @location(6) clear: f32,
}

// Luz e névoa mudam devagar de um lugar para outro: bastam em cada canto da malha.
@vertex
fn vertex(raw: Vertex) -> Varying {
    var out: Varying;
    let v = decompress_vertex(raw, raw.instance_index);
    let place = mesh_functions::get_world_from_local(raw.instance_index);
    out.world = mesh_functions::mesh_position_local_to_world(place, vec4<f32>(v.position, 1.0)).xyz;
    out.clip = position_world_to_clip(out.world);
    out.normal = mesh_functions::mesh_normal_local_to_world(v.normal, raw.instance_index);
    out.uv = v.uv;
    out.color = v.color;
    let part = u32(hour.part.x);
    if part <= 1u {
        let p = out.world - hour.eye.xyz;
        let q = vec2<f32>(dot(p, hour.right.xyz), dot(p, hour.ahead.xyz));
        out.clear = overcast(q);
        out.lit = light(vec3<f32>(1.0), out.normal, out.clear);
        out.haze = haze(p);
        if wet(v.color.a) {
            out.uv += vec2<f32>(0.01, 0.05) * view_bindings::globals.time;
        }
    }
    return out;
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    let p = in.world - hour.eye.xyz;
    let part = u32(hour.part.x);
    let texel = textureSample(sheet, sheet_sampler, in.uv, i32(in.color.a + 0.5) & 31).rgb;
    var color = vec4<f32>(1.0);
    if part == 0u || (part == 1u && wet(in.color.a)) {
        color = vec4<f32>(mix(blocks(texel, in), in.haze.rgb, in.haze.a), 1.0);
    } else if part == 1u {
        let c = city(p, normalize(in.normal), texel, in.color, in.clear);
        color = vec4<f32>(mix(c, in.haze.rgb, in.haze.a), 1.0);
    } else if part == 2u {
        color = vec4<f32>(sky(normalize(p)), 1.0);
    } else if part == 4u {
        // O clarão é redondo. A luz que sobe é um risco que se desfaz no alto.
        let beat = 0.88 + 0.12 * sin(view_bindings::globals.time * 0.9 + in.color.r * 31.0 + in.color.b * 17.0);
        let r = length(in.uv);
        let up = in.uv.y - 2.0;
        let ball = pow(max(1.0 - r, 0.0), 2.2);
        let ray = exp(-in.uv.x * in.uv.x * 7.0) * (1.0 - abs(in.uv.x)) * pow(max(1.0 - up, 0.0), 1.5)
            * smoothstep(0.0, 0.08, up);
        color = vec4<f32>(in.color.rgb * 1.5, select(ball, ray, in.uv.y >= 2.0) * in.color.a * beat);
    } else {
        let drift = vec2<f32>(0.022, 0.009) * view_bindings::globals.time;
        let puff = puffs(in.uv + drift + noise(in.uv * 0.8 - drift) * 0.7);
        // Onde a nuvem é cheia ou não existe nada muda: só a beirada se desfia.
        let edge = 4.0 * in.color.a * (1.0 - in.color.a);
        let a = clamp(in.color.a + (puff - 0.5) * 2.1 * edge, 0.0, 1.0);
        // Perto da montanha a nuvem é lisa, da mesma cor da névoa do terreno.
        let relief = smoothstep(70.0, 240.0, length(p));
        color = vec4<f32>(in.color.rgb * (1.0 + (puff - 0.5) * 0.7 * relief), a);
    }
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
    return color;
}
