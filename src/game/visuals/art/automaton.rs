//! Malhas rígidas de tools/exportar_automato.py. O GLB já está em metros,
//! com a frente em +Z e a origem de cada malha no eixo da articulação.
use super::*;
use bevy::gltf::gltf;
use std::sync::LazyLock;

static MODEL: LazyLock<gltf::Gltf> = LazyLock::new(|| {
    gltf::Gltf::from_slice(include_bytes!(
        "../../../../assets/modelos/pecas/automato.glb"
    ))
    .expect("GLB do autômato")
});

// Só o corpo e a cabeça mudam de cor conforme a afinidade.
type Palette = Option<(u32, u32)>;
pub(super) type Cache = HashMap<(usize, Palette), (Handle<Mesh>, Aabb)>;

fn joint(node: &gltf::Node) -> Option<Joint> {
    match node.name().unwrap() {
        "Corpo" => None,
        "Cabeca" => Some(Joint::Head),
        "Braco.E" => Some(Joint::Arm(-1.)),
        "Braco.D" => Some(Joint::Arm(1.)),
        "Perna.E" => Some(Joint::Leg(-1.)),
        "Perna.D" => Some(Joint::Leg(1.)),
        name => panic!("articulação desconhecida do autômato: {name}"),
    }
}

fn build(mesh: gltf::Mesh, palette: Palette) -> Builder {
    let mut b = Builder::default();
    for part in mesh.primitives() {
        let material = part.material();
        let name = material.name().unwrap();
        let [r, g, blue, _] = material.pbr_metallic_roughness().base_color_factor();
        let base = Vec3::new(r, g, blue);
        let (rgb, glow) = match (name, palette) {
            ("Olhos", None) => (base, 2.2),
            ("Olhos" | "Âmbar", Some((_, accent))) => (color(accent).to_linear().to_vec3(), 1.7),
            ("Porcelana", Some((plate, _))) => (color(plate).to_linear().to_vec3(), 0.),
            _ => (base, 0.),
        };
        let reader = part.reader(|_| MODEL.blob.as_deref());
        let start = b.pos.len() as u32;
        b.pos.extend(reader.read_positions().unwrap());
        b.nor.extend(reader.read_normals().unwrap());
        b.idx
            .extend(reader.read_indices().unwrap().into_u32().map(|i| start + i));
        for ao in reader.read_colors(0).unwrap().into_rgb_f32() {
            let shade = if glow > 0. { 1. } else { ao[0] };
            b.tint.push((rgb * shade).extend(glow).to_array());
        }
    }
    b.uv.resize(b.pos.len(), [0.; 2]);
    b.kind.resize(b.pos.len(), [0.; 2]);
    b.lamp.resize(b.pos.len(), [0.; 4]);
    b
}

impl Painter<'_, '_> {
    /// Compartilha as malhas entre inimigos e devolve a cabeça para a coroa.
    pub fn automaton(&mut self, root: At, palette: Palette) -> At {
        let mut head = None;
        for node in MODEL.nodes() {
            let pivot = node.transform().decomposed().0.into();
            let joint = joint(&node);
            let at = match joint {
                Some(j) => self.pivot(root, pivot, j),
                None => self.node(root, pivot, Quat::IDENTITY),
            };
            if joint == Some(Joint::Head) {
                head = Some(at);
            }
            let colors = match joint {
                None | Some(Joint::Head) => palette,
                _ => None,
            };
            let (mesh, bounds) = self
                .art
                .automaton
                .entry((node.index(), colors))
                .or_insert_with(|| {
                    let (mesh, bounds) = build(node.mesh().unwrap(), colors).mesh();
                    (self.meshes.add(mesh), bounds)
                })
                .clone();
            self.commands.entity(at.entity).insert((
                Mesh3d(mesh),
                MeshMaterial3d(self.art.opaque.clone()),
                bounds,
                RenderLayers::layer(usize::from(*self.preview)),
                Skin(root.rig),
                MeshTag::default(),
            ));
        }
        head.expect("cabeça do autômato")
    }
}

#[test]
fn malhas_do_automato_seguem_os_pivos_do_jogo() {
    let mut expected = vec![
        None,
        Some(Joint::Head),
        Some(Joint::Arm(-1.)),
        Some(Joint::Arm(1.)),
        Some(Joint::Leg(-1.)),
        Some(Joint::Leg(1.)),
    ];
    for node in MODEL.nodes() {
        let j = joint(&node);
        expected.remove(expected.iter().position(|&k| k == j).unwrap());
        let (pos, rot, scale) = node.transform().decomposed();
        assert_eq!(rot, Quat::IDENTITY.to_array());
        assert_eq!(scale, [1.; 3]);
        assert_eq!(node.children().count(), 0);
        let b = build(node.mesh().unwrap(), None);
        assert_eq!(b.nor.len(), b.pos.len());
        assert_eq!(b.tint.len(), b.pos.len());
        assert!(!b.idx.is_empty() && b.idx.iter().all(|&i| (i as usize) < b.pos.len()));
        match j {
            Some(Joint::Leg(_)) => {
                let sole = b
                    .pos
                    .iter()
                    .map(|p| p[1] + pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(sole.abs() < 0.01);
            }
            Some(Joint::Head) => assert!(b.tint.iter().any(|c| c[3] > 0.)),
            _ => {}
        }
    }
    assert!(expected.is_empty());
}
