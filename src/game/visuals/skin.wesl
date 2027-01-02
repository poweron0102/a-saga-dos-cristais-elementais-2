// Material dos personagens com ossos: a mesma luz do `gloss.wesl`, com textura
// própria. O vértice é o padrão do Bevy, que já resolve ossos e formas do rosto.
import bevy_pbr::{
    render::{
        forward_io::VertexOutput,
        mesh_functions,
        mesh_view_bindings as view_bindings,
        shadows::fetch_directional_shadow,
    },
};
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

struct Mood {
    sky: vec4<f32>,
    earth: vec4<f32>,
    sun: vec4<f32>,
    abyss: vec4<f32>,
    // Altura do chão, de onde a névoa do abismo começa a descer.
    level: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mood: Mood;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var paint: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var paint_sampler: sampler;
// g: aspereza. b: metal.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var finish: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var glow: texture_2d<f32>;

struct Lit {
    // rgb: luz das lâmpadas por perto. a: luz que vem da câmera, para o rosto na conversa.
    lamps: vec4<f32>,
    // As bochechas na textura. xy: meio do rosto. z: quanto cada uma se afasta dele. w: raio,
    // e zero para quem não cora.
    cheeks: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<uniform> lit: Lit;
// rgb: cor lisa, para modelo sem textura. a: metal.
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var<uniform> base: vec4<f32>;
// rgb: luz própria. a: aspereza.
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var<uniform> ember: vec4<f32>;

fn rgb565(v: u32) -> vec3<f32> {
    return vec3<f32>(f32((v >> 27u) & 31u) / 31.0, f32((v >> 21u) & 63u) / 63.0, f32((v >> 16u) & 31u) / 31.0);
}

const TO_SUN: vec3<f32> = vec3<f32>(-0.48666, 0.81111, -0.32444);

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var albedo = base.rgb;
    var surface = vec4<f32>(0.0, ember.a, base.a, 1.0);
    var shine = ember.rgb;
    var state = 0u;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    state = mesh_functions::get_tag(in.instance_index);
@if(VERTEX_UVS_A) {
    albedo *= textureSample(paint, paint_sampler, in.uv).rgb;
    surface *= textureSample(finish, paint_sampler, in.uv);
    shine *= textureSample(glow, paint_sampler, in.uv).rgb;
    // O corado: duas manchas mais largas que altas e um véu por cima do nariz, que é o que a
    // câmera do alto mais vê. Nestes 4 bits o `gloss.wesl` guarda o pontilhado.
    let blush = f32(state & 15u) / 15.0;
    if blush > 0.0 && lit.cheeks.w > 0.0 {
        let wide = lit.cheeks.w;
        let off = in.uv - lit.cheeks.xy;
        let down = off.x / (wide * 0.58);
        let cheek = 1.0 - smoothstep(0.3, 1.3, length(vec2<f32>(down, (abs(off.y) - lit.cheeks.z) / wide)));
        let bridge = 1.0 - smoothstep(0.0, 1.0, length(vec2<f32>(down + 1.0, off.y / lit.cheeks.z)));
        // Só a pele, que puxa para o quente. O branco do olho fica limpo.
        let skin = saturate((albedo.r - albedo.b) * 8.0);
        let red = max(cheek, bridge * 0.75) * skin * blush;
        albedo = mix(albedo, vec3<f32>(1.0, 0.14, 0.25), red * 0.88);
        // Um pouco de luz própria, mais fria: é ela que separa o corado do laranja da Forja.
        shine += vec3<f32>(0.09, 0.011, 0.037) * red;
    }
}
@if(VERTEX_COLORS) {
    // Os figurantes dividem um material: a cor de cada região vem do ponto, e no quarto
    // número vão o metal, na parte inteira, e a aspereza, no resto.
    if base.a < 0.0 {
        albedo *= in.color.rgb;
        surface.b = floor(in.color.a) / 100.0;
        surface.g = fract(in.color.a) * 2.0;
    }
}
    let normal = normalize(select(-in.world_normal, in.world_normal, front));
    let turn = vec2<f32>(cos(mood.sun.a), sin(mood.sun.a));
    let to_sun = vec3<f32>(
        turn.x * TO_SUN.x + turn.y * TO_SUN.z,
        TO_SUN.y,
        turn.x * TO_SUN.z - turn.y * TO_SUN.x,
    );
    let to_eye = normalize(view_bindings::view.world_position.xyz - in.world_position.xyz);
    let up = normal.y * 0.5 + 0.5;
    var light = mix(mood.earth.rgb, mood.sky.rgb, up) + lit.lamps.rgb + rgb565(state) * 1.6;
    // Passagem curta entre luz e sombra: lê como desenho, e o nariz não marca o rosto.
    let facing = smoothstep(-0.12, 0.62, dot(normal, to_sun));
    var shade = 1.0;
@if(SUN_SHADOW) {
    if facing > 0.004 {
        let view_z = dot(vec4<f32>(
            view_bindings::view.view_from_world[0].z,
            view_bindings::view.view_from_world[1].z,
            view_bindings::view.view_from_world[2].z,
            view_bindings::view.view_from_world[3].z
        ), in.world_position);
        shade = fetch_directional_shadow(0u, in.world_position, normal, view_z, in.position.xy);
    }
}
    light += mood.sun.rgb * facing * shade * 0.80;
    let toward = saturate(dot(normal, to_eye));
    light += vec3<f32>(1.0, 0.93, 0.88) * (0.10 + lit.lamps.a) * smoothstep(0.0, 0.8, toward);
    var rgb = albedo * light;
    // Brilho: reflexo do sol no cabelo e no metal, e um fio de céu na silhueta.
    let half_way = normalize(to_sun + to_eye);
    let polish = 1.0 - surface.g;
    let spot = pow(saturate(dot(normal, half_way)), mix(14.0, 90.0, polish)) * mix(0.10, 0.75, polish);
    rgb += mix(vec3<f32>(1.0), albedo * 2.4, surface.b) * mood.sun.rgb * spot * shade * facing;
    let rim = pow(1.0 - saturate(dot(normal, to_eye)), 3.0);
    rgb += mood.sky.rgb * albedo * rim * 0.55;
    // Metal: em vez de cor chapada, espelha um céu claro em cima e o chão escuro embaixo.
    let bounce = reflect(-to_eye, normal);
    let above = smoothstep(-0.30, 0.55, bounce.y);
    let glint = pow(saturate(dot(bounce, to_sun)), 6.0) * shade;
    let mirror = mix(mood.earth.rgb * 0.55, mood.sky.rgb * 1.25 + mood.sun.rgb * 0.35, above)
        + mood.sun.rgb * glint * 0.9;
    rgb = mix(rgb, albedo * (light * 0.40 + mirror), surface.b * 0.85);
    rgb += shine * 1.35;
    // Os mesmos estados do `gloss.wesl`: gelo, calor, vapor, vida e clarão.
    let flash = f32((state >> 4u) & 15u) / 15.0;
    let kind = (state >> 8u) & 15u;
    let force = f32((state >> 12u) & 15u) / 15.0;
    let grey = dot(rgb, vec3<f32>(0.3, 0.5, 0.2));
    if kind == 1u {
        rgb = mix(rgb, vec3<f32>(0.25, 0.72, 1.0) * (0.35 + grey * 1.5), force);
    } else if kind == 2u {
        rgb += vec3<f32>(1.3, 0.32, 0.05) * force;
    } else if kind == 3u {
        rgb = mix(rgb, vec3<f32>(0.9, 0.95, 1.0) * grey, force);
    } else if kind == 4u {
        rgb += vec3<f32>(0.05, 0.6, 0.2) * force;
    }
    rgb = mix(rgb * (1.0 + flash), vec3<f32>(2.4), flash * flash * 0.95);
    var color = vec4<f32>(rgb, 1.0);
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
    return color;
}
