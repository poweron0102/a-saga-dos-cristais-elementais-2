// Material único do jogo: Lambert com sombra, luz assada por vértice, névoa de
// abismo e poucas luzes dinâmicas. Bem mais barato que o PBR completo.
import bevy_pbr::{
    render::{
        forward_io::{Vertex, decompress_vertex},
        mesh_functions,
        mesh_view_bindings as view_bindings,
        view_transformations::position_world_to_clip,
        clustered_forward as clustering,
        shadows::fetch_directional_shadow,
    },
};
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

struct Mood {
    // rgb: luz ambiente vinda de cima. a: brilho das superfícies luminosas.
    sky: vec4<f32>,
    // rgb: luz ambiente vinda de baixo. a: força do vento nas plantas.
    earth: vec4<f32>,
    // rgb: sol. a: giro do sol em torno do eixo vertical, em radianos.
    sun: vec4<f32>,
    // rgb: cor do abismo. a: densidade por unidade abaixo do chão.
    abyss: vec4<f32>,
    // Altura do chão, de onde a névoa do abismo começa a descer.
    level: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mood: Mood;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sheet_sampler: sampler;

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // xy: textura. z: camada. w: névoa.
    @location(2) uv: vec4<f32>,
    // rgb: tinta. a: emissão.
    @location(3) tint: vec4<f32>,
    // rgb: ambiente + luz assada. a: opacidade.
    @location(4) glow: vec4<f32>,
    @location(5) sun: vec3<f32>,
    @location(6) @interpolate(flat) state: u32,
}

// O uniforme de luzes só é visível no fragmento, e o sol do jogo é fixo:
// normalize(-6, 10, -4), igual à luz criada em `art::setup`. Quem muda
// `mood.sun.a` precisa girar a luz junto.
const TO_SUN: vec3<f32> = vec3<f32>(-0.48666, 0.81111, -0.32444);
// Da esquerda para a direita da tela, no ângulo fixo da câmera.
const WIND: vec2<f32> = vec2<f32>(0.802, -0.597);

fn rgb565(v: u32) -> vec3<f32> {
    return vec3<f32>(f32((v >> 27u) & 31u) / 31.0, f32((v >> 21u) & 63u) / 63.0, f32((v >> 16u) & 31u) / 31.0);
}

@vertex
fn vertex(raw: Vertex) -> Varying {
    var out: Varying;
    let v = decompress_vertex(raw, raw.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(raw.instance_index);
    var world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    let normal = mesh_functions::mesh_normal_local_to_world(v.normal, raw.instance_index);
    let time = view_bindings::globals.time;
    let layer = floor(v.uv_b.x + 0.01);
    var uv = v.uv;
    // Líquidos: a camada diz qual, e a parte fracionária marca queda-d'água.
    var kind = layer;
    var bend = vec3<f32>(0.0);
    if v.uv_b.y < 0.0 && (layer < 8.5 || layer > 10.5) {
        // O valor negativo é o quanto o vértice cede. A partir de 2 é pano.
        let give = -v.uv_b.y;
        // Plantas: uma onda longa atravessa o mapa, com um tremor por cima.
        let wave = sin(time * 1.25 - dot(world.xz, WIND) * 0.34);
        let shiver = sin(time * 4.6 + world.x * 2.1 + world.z * 1.6 + world.y * 1.3);
        let push = (0.06 + 0.115 * wave + 0.034 * shiver) * give;
        bend = vec3<f32>(WIND.x * push, 0.025 * shiver * give, WIND.y * push) * mood.earth.a;
        if give >= 2.0 {
            // Pano: a onda corre do mastro para a ponta, sem esticar o tecido.
            let along = give - 2.0;
            let ripple = time * 7.5 + world.z * 0.7 - along * 5.0;
            bend = vec3<f32>(-0.05 * along, 0.15 * sin(ripple), 0.2 * cos(ripple)) * along;
        }
    } else if v.uv_b.y < -1.5 {
        // Queda em folha curva: a textura vem em unidades, esticada em filetes, e
        // gomos de água descem por ela. A parte fracionária leva a espuma.
        let foam = saturate(-2.0 - v.uv_b.y);
        uv = vec2<f32>(v.uv.x * 0.42 + sin(v.uv.y * 0.9 - time * 2.6) * 0.012, v.uv.y * 0.05 - 0.34 * time);
        kind += 0.12 + 0.3 * foam;
        let lump = sin(v.uv.y * 2.3 - time * 9.0 + v.uv.x * 3.1) + sin(v.uv.y * 1.1 - time * 6.2 - v.uv.x * 4.7);
        bend = normal * lump * 0.035 * smoothstep(0.0, 1.5, v.uv.y);
    } else if v.uv_b.y < 0.0 {
        let swell = sin(time * 1.3 + world.x * 0.9 + world.z * 0.5) + sin(time * 0.9 - world.x * 0.4 + world.z * 0.8);
        if layer < 9.5 {
            // Magma: crosta pesada, que quase só se acomoda.
            uv += vec2<f32>(sin(time * 0.31 + world.z * 0.7), cos(time * 0.27 + world.x * 0.6)) * 0.035
                - vec2<f32>(0.004, 0.009) * time;
            world.y += 0.02 * (2.0 + swell);
        } else if abs(normal.y) < 0.5 {
            // Queda: textura esticada em filetes, descendo rápido.
            uv = uv * vec2<f32>(3.4, 0.42) + vec2<f32>(sin(time * 2.3 + world.y * 1.4) * 0.02, -0.36 * time);
            kind += 0.25;
        } else {
            uv += vec2<f32>(sin(time * 0.7 + world.z * 0.8), cos(time * 0.6 + world.x * 0.8)) * 0.035
                - vec2<f32>(0.014, 0.024) * time;
            world.y += 0.025 * (2.0 + swell);
        }
    }
    if layer > 8.5 && layer < 10.5 && textureDimensions(sheet).x < 200u {
        // Na tira de blocos a textura cobre 1 unidade, e não 6: o que o líquido
        // anda por segundo precisa crescer junto, e a queda estica menos.
        if fract(kind) > 0.1 {
            uv = v.uv * vec2<f32>(1.0, 0.14) + vec2<f32>(0.0, -0.42 * time);
        } else {
            uv += (uv - v.uv) * 3.0;
        }
    }
    let state = mesh_functions::get_tag(raw.instance_index);
    let flicker = 1.0 + v.tangent.w * (sin(time * 9.0 + world.x) * 0.09 + sin(time * 15.7 + world.z) * 0.06);
    let up = normal.y * 0.5 + 0.5;

    out.world = world;
    // Só a posição na tela balança. A sombra usa o ponto parado, igual ao do
    // mapa de sombras, senão a copa se sombrearia sozinha.
    out.clip = position_world_to_clip(world + bend);
    out.normal = normal;
    out.uv = vec4<f32>(uv, kind, saturate((mood.level - world.y - 0.35) * mood.abyss.a));
    out.tint = vec4<f32>(v.color.rgb, v.color.a * mood.sky.a);
    out.glow = vec4<f32>(
        mix(mood.earth.rgb, mood.sky.rgb, up) + v.tangent.rgb * flicker + rgb565(state) * 1.6,
        select(1.0, v.uv_b.y, v.uv_b.y > 0.0),
    );
    let turn = vec2<f32>(cos(mood.sun.a), sin(mood.sun.a));
    let to_sun = vec3<f32>(
        turn.x * TO_SUN.x + turn.y * TO_SUN.z,
        TO_SUN.y,
        turn.x * TO_SUN.z - turn.y * TO_SUN.x,
    );
    out.sun = mood.sun.rgb * saturate(dot(normal, to_sun));
    out.state = state;
    return out;
}

// Segunda leitura da textura, só para líquidos. O nível de detalhe vem de fora
// porque dentro de um desvio não há derivadas.
fn liquid(first: vec3<f32>, uv: vec2<f32>, kind: f32, detail: f32) -> vec3<f32> {
    let time = view_bindings::globals.time;
    if kind < 9.5 {
        // Uma cópia borrada da textura serve de ruído: o calor corre por baixo
        // da crosta e acende trechos diferentes das rachaduras.
        let heat = textureSampleLevel(sheet, sheet_sampler, uv.yx * 0.42 + vec2<f32>(0.062, -0.09) * time, 9, 4.4).r;
        let surge = smoothstep(0.03, 0.22, heat);
        let crack = smoothstep(0.16, 0.7, first.r);
        let beat = 0.88 + 0.16 * sin(time * 2.1 + uv.x * 9.0 + uv.y * 7.0);
        return first * mix(0.8, (0.3 + 1.3 * surge) * beat, crack)
            + vec3<f32>(0.42, 0.08, 0.008) * surge * surge * smoothstep(0.02, 0.3, first.r);
    }
    if fract(kind) > 0.1 {
        // Queda: dois jogos de filetes em ritmos diferentes, com fundo azul, corpo claro
        // e crista branca. A espuma do vértice baixa o ponto em que o branco começa.
        let foam = saturate((fract(kind) - 0.12) / 0.3);
        let quick = textureSampleLevel(sheet, sheet_sampler, uv * vec2<f32>(1.9, 0.8) + vec2<f32>(0.37, -0.21 * time), 10, detail + 0.6).r;
        let streak = max(first.r, quick * 0.92);
        let body = mix(vec3<f32>(0.2, 0.36, 0.46), vec3<f32>(0.6, 0.78, 0.84), smoothstep(0.2, 0.46, (first.r + quick) * 0.5));
        let white = smoothstep(0.52 - 0.42 * foam, 0.72 - 0.4 * foam, streak);
        return mix(body, vec3<f32>(1.15, 1.2, 1.2), white);
    }
    // Água: a primeira camada empurra a segunda, que corre em outra direção.
    let drift = uv.yx * 0.78 + vec2<f32>(0.036, 0.021) * time + (first.rg - 0.3) * 0.09;
    let second = textureSampleLevel(sheet, sheet_sampler, drift, 10, detail).rgb;
    // Onde as duas cristas se cruzam nasce um brilho curto.
    let glint = smoothstep(0.2, 0.62, first.r * second.r * 2.2);
    return (first + second) * 0.48 + vec3<f32>(0.6, 0.66, 0.66) * glint;
}

const BAYER: array<f32, 16> = array<f32, 16>(
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
);

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
@if(DITHER) {
    let cell = vec2<u32>(in.clip.xy) & vec2<u32>(3u);
    var pattern = BAYER;
    if pattern[cell.y * 4u + cell.x] < f32(in.state & 15u) {
        discard;
    }
}
    let sampled = textureSample(sheet, sheet_sampler, in.uv.xy, i32(in.uv.z + 0.5));
    var texel = sampled.rgb;
@if(CUTOUT) {
    if sampled.a < 0.5 {
        discard;
    }
}
    let span = fwidth(in.uv.xy);
    if in.uv.z > 8.9 && in.uv.z < 10.5 {
        texel = liquid(texel, in.uv.xy, in.uv.z, log2(max(max(span.x, span.y) * 256.0, 1.0)));
    }
    let albedo = texel * in.tint.rgb;
    var light = in.glow.rgb;
@if(SUN_SHADOW) {
    // Faces de costas para o sol já estão escuras e dispensam a amostra.
    if max(in.sun.r, in.sun.b) > 0.004 {
        let view_z = dot(vec4<f32>(
            view_bindings::view.view_from_world[0].z,
            view_bindings::view.view_from_world[1].z,
            view_bindings::view.view_from_world[2].z,
            view_bindings::view.view_from_world[3].z
        ), vec4<f32>(in.world, 1.0));
        light += in.sun * fetch_directional_shadow(0u, vec4<f32>(in.world, 1.0), in.normal, view_z, in.clip.xy);
    }
} @else {
    light += in.sun;
}
@if(LIVE_LIGHTS) {
    let depth = dot(vec4<f32>(
        view_bindings::view.view_from_world[0].z,
        view_bindings::view.view_from_world[1].z,
        view_bindings::view.view_from_world[2].z,
        view_bindings::view.view_from_world[3].z
    ), vec4<f32>(in.world, 1.0));
    let cluster = clustering::view_fragment_cluster_index(in.clip.xy, depth, true);
    let ranges = clustering::unpack_clusterable_object_index_ranges(cluster);
    for (var i = ranges.first_point_light_index_offset; i < ranges.first_spot_light_index_offset; i = i + 1u) {
        let id = clustering::get_clusterable_object_id(i);
        let lamp = &view_bindings::clustered_lights.data[id];
        let to_lamp = (*lamp).position_radius.xyz - in.world;
        let d2 = dot(to_lamp, to_lamp);
        let edge = saturate(1.0 - d2 * (*lamp).color_inverse_square_range.w);
        let facing = saturate(dot(in.normal, to_lamp) * inverseSqrt(max(d2, 0.001)) * 0.8 + 0.2);
        // 0.0008 converte lúmens do Bevy para a escala deste material.
        light += (*lamp).color_inverse_square_range.rgb * 0.0008 * edge * edge * facing / (1.0 + d2);
    }
}
    var rgb = albedo * light;
    rgb = mix(rgb, mood.abyss.rgb, in.uv.w * (1.0 - saturate(in.tint.a)));
    // A emissão acompanha a inclinação da face, senão cristais viram manchas.
    let facet = 0.62 + 0.38 * dot(in.normal, vec3<f32>(-0.34, 0.8, 0.49));
    rgb += albedo * in.tint.a * facet;
    // Estado por instância: 4 bits de clarão, 4 de tipo e 4 de força.
    let flash = f32((in.state >> 4u) & 15u) / 15.0;
    let kind = (in.state >> 8u) & 15u;
    let force = f32((in.state >> 12u) & 15u) / 15.0;
    if kind == 1u {
        let grey = dot(rgb, vec3<f32>(0.3, 0.5, 0.2));
        rgb = mix(rgb, vec3<f32>(0.25, 0.72, 1.0) * (0.35 + grey * 1.5), force);
    } else if kind == 2u {
        rgb += vec3<f32>(1.3, 0.32, 0.05) * force;
    } else if kind == 3u {
        rgb = mix(rgb, vec3<f32>(0.9, 0.95, 1.0) * dot(rgb, vec3<f32>(0.33)), force);
    } else if kind == 4u {
        rgb += vec3<f32>(0.05, 0.6, 0.2) * force;
    }
    // Clarão fraco só clareia as cores. O forte leva ao branco.
    rgb = mix(rgb * (1.0 + flash), vec3<f32>(2.4), flash * flash * 0.95);
    var color = vec4<f32>(rgb, in.glow.a);
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
@if(GLASS)
    color = vec4<f32>(color.rgb * color.a, color.a * (1.0 - saturate(in.tint.a * 0.4)));
    return color;
}
