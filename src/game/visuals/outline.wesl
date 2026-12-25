// Contorno do alvo na mira: oito cópias da silhueta, cada uma empurrada para um
// lado da tela e um pouco para trás. A espessura não muda com a distância.
import bevy_pbr::{
    render::{
        forward_io::{Vertex, decompress_vertex},
        mesh_functions,
        skinning,
        mesh_view_bindings as view_bindings,
        view_transformations::position_world_to_clip,
    },
};

struct Ink {
    // rgb: cor. a: espessura em fração da altura da tela.
    line: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ink: Ink;

@vertex
fn vertex(raw: Vertex) -> @builtin(position) vec4<f32> {
    let v = decompress_vertex(raw, raw.instance_index);
@if(SKINNED)
    let world_from_local = skinning::skin_model(v.joint_indices, v.joint_weights, raw.instance_index);
@else
    let world_from_local = mesh_functions::get_world_from_local(raw.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    let ahead = -view_bindings::view.world_from_view[2].xyz;
    let here = position_world_to_clip(world);
    let back = position_world_to_clip(world + ahead * 0.14);
    let angle = f32(mesh_functions::get_tag(raw.instance_index)) * 0.785398;
    let size = view_bindings::view.viewport.zw;
    let push = vec2<f32>(cos(angle) * size.y / size.x, sin(angle)) * ink.line.a * 2.0;
    return vec4<f32>((here.xy / here.w + push) * back.w, back.z, back.w);
}

@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(ink.line.rgb, 1.0);
}
