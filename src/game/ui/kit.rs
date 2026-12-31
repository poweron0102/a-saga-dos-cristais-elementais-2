//! As peças dos menus: a faixa que acende no item em foco, a placa com moldura, o título
//! e as abas. Os desenhos saem de `tools/menus.py`.
use super::*;
use bevy::ui::BackgroundGradient;

/// O que acende num item quando ele ganha o foco.
#[derive(Component)]
pub struct Glow {
    lit: Entity,
    gem: Option<Entity>,
    /// Quanto está aceso, de 0 a 1.
    k: f32,
    /// Quanto o item anda para o lado ao acender.
    slide: f32,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, kindle.after(super::highlight));
}

/// Acende e apaga aos poucos. No menu não há pressa, mas um quadro só parece defeito.
fn kindle(
    time: Res<Time<Real>>,
    focus: Res<Focus>,
    mut rows: Query<(&Item, &mut Glow, &mut UiTransform)>,
    mut pics: Query<(&mut ImageNode, &mut UiTransform), Without<Glow>>,
) {
    let step = 1. - (-16. * time.delta_secs().min(0.05)).exp();
    for (item, mut glow, mut place) in &mut rows {
        let on = focus.levels.get(item.0 - 1).is_some_and(|l| l.0 == item.1);
        let goal = f32::from(on);
        if glow.k == goal && !glow.is_added() {
            continue;
        }
        let next = glow.k + (goal - glow.k) * step;
        glow.k = if (next - goal).abs() < 0.004 {
            goal
        } else {
            next
        };
        let k = glow.k;
        place.set_if_neq(UiTransform::from_xy(px(glow.slide * k), px(0)));
        if let Ok((mut pic, _)) = pics.get_mut(glow.lit) {
            pic.color = Color::WHITE.with_alpha(k);
        }
        let Some(gem) = glow.gem else { continue };
        if let Ok((mut pic, mut place)) = pics.get_mut(gem) {
            pic.color = color(MINT).mix(&color(0xffffff), k);
            place.scale = Vec2::splat(0.72 + 0.4 * k);
        }
    }
}

/// Do tamanho do pai.
fn whole() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

impl Ui<'_, '_> {
    /// Desenho de `ui/menu`, na posição dada.
    pub fn art(&mut self, parent: Entity, node: Node, name: &str) -> Entity {
        let image = ImageNode {
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(self.assets.load(format!("ui/menu/{name}.png")))
        };
        self.cmd
            .spawn((ChildOf(parent), node, image, Pickable::IGNORE))
            .id()
    }

    /// Placa com moldura e cantos de cristal. Os cantos não esticam.
    pub fn slab(&mut self, parent: Entity, node: Node, name: &str) -> Entity {
        let e = self.art(parent, node, name);
        self.cmd
            .entity(e)
            .entry::<ImageNode>()
            .and_modify(|mut image| {
                image.image_mode = NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(52.),
                    max_corner_scale: 0.5,
                    ..default()
                });
            });
        e
    }

    /// Linha de menu sem caixa: em foco, uma faixa de luz acende atrás dela e a gema do
    /// lado muda de cor. O texto começa em 46.
    pub fn ribbon(&mut self, parent: Entity, node: Node, depth: usize, index: usize) -> Entity {
        let e = self.pickable(parent, node, depth, index);
        let lit = self.art(e, whole(), "faixa");
        let gem = Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: percent(50),
            margin: UiRect::top(px(-13)),
            width: px(19),
            height: px(26),
            ..default()
        };
        let gem = self.art(e, gem, "gema");
        self.dim(lit);
        self.cmd.entity(e).insert(Glow {
            lit,
            gem: Some(gem),
            k: 0.,
            slide: 8.,
        });
        e
    }

    /// Placa que participa do foco. Em foco, a moldura vira ouro.
    pub fn card(&mut self, parent: Entity, node: Node, depth: usize, index: usize) -> Entity {
        let e = self.pickable(parent, node, depth, index);
        self.slab(e, whole(), "placa");
        let lit = self.slab(e, whole(), "placa_viva");
        self.dim(lit);
        self.cmd.entity(e).insert(Glow {
            lit,
            gem: None,
            k: 0.,
            slide: 0.,
        });
        e
    }

    /// Nasce apagado, para não piscar no primeiro quadro.
    fn dim(&mut self, e: Entity) {
        self.cmd
            .entity(e)
            .entry::<ImageNode>()
            .and_modify(|mut image| image.color = Color::WHITE.with_alpha(0.));
    }

    fn pickable(&mut self, parent: Entity, node: Node, depth: usize, index: usize) -> Entity {
        let e = self
            .cmd
            .spawn((ChildOf(parent), node, UiTransform::default()))
            .id();
        self.focusable(e, depth, index);
        e
    }

    /// Título de tela: a linha de cima, espaçada, e o nome grande com relevo.
    pub fn heading(&mut self, parent: Entity, (x, y): (f32, f32), over: &str, name: &str) {
        self.art(parent, rect(x - 4., y, 15., 20.), "gema");
        self.label(parent, x + 20., y, spaced(over), 15., MINT);
        self.carved(parent, (x, y + 24.), name, 42., CREAM);
    }

    /// O mesmo no meio da tela, com o ornamento embaixo.
    pub fn banner(&mut self, parent: Entity, y: f32, over: &str, name: &str, c: u32) {
        self.center(parent, y, spaced(over), 16., MINT);
        let shade = self.center(parent, y + 27., name, 46., 0x5a321e);
        self.cmd.entity(shade).insert(Pickable::IGNORE);
        self.center(parent, y + 24., name, 46., c);
        let node = Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            margin: UiRect::left(px(-160)),
            top: px(y + 86.),
            width: px(320),
            height: px(16),
            ..default()
        };
        self.art(parent, node, "ornamento");
    }

    /// Letra grande com a sombra dura embaixo, como cortada em madeira.
    pub fn carved(
        &mut self,
        parent: Entity,
        (x, y): (f32, f32),
        text: &str,
        size: f32,
        c: u32,
    ) -> Entity {
        self.label(parent, x, y + size * 0.055, text, size, 0x4a2b22);
        let e = self.label(parent, x, y, text, size, c);
        self.cmd.entity(e).insert(TextShadow {
            offset: Vec2::new(0., size * 0.09),
            color: color(INK).with_alpha(0.55),
        });
        e
    }

    /// O fundo dos menus que ficam à esquerda: escuro atrás do texto, some para a direita,
    /// onde o cenário aparece.
    pub fn page(&mut self, parent: Entity) {
        let ink = |alpha: f32, at: f32| ColorStop::new(color(INK).with_alpha(alpha), percent(at));
        // Começa 640 à esquerda da caixa, para telas mais largas.
        let stops = vec![
            ink(0.985, 0.),
            ink(0.975, 45.),
            ink(0.95, 60.),
            ink(0.84, 71.),
            ink(0.52, 82.),
            ink(0.15, 92.),
            ink(0., 100.),
        ];
        self.cmd.spawn((
            ChildOf(parent),
            rect(-640., -720., 1500., 2160.),
            BackgroundGradient::from(LinearGradient::to_right(stops)),
            Pickable::IGNORE,
        ));
    }

    /// Escurece a janela inteira com o azul e o vinho do anoitecer.
    pub fn dusk(&mut self, parent: Entity, alpha: f32) -> Entity {
        let e = self.panel(parent, rect(-1280., -720., 3840., 2160.), INK, alpha);
        self.cmd
            .entity(e)
            .insert(BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(color(0x1a1f4a).with_alpha(alpha * 0.5), percent(0)),
                ColorStop::new(color(INK).with_alpha(0.), percent(60)),
                ColorStop::new(color(0x3a1c3a).with_alpha(alpha * 0.45), percent(100)),
            ])));
        e
    }
}
