//! A tela de toque: onde fica cada botão e o que cada dedo está fazendo. A HUD desenha e
//! os dedos acertam pela mesma tabela de lugares. Quais botões existem a cada momento
//! quem diz é a tabela de comandos, em [`super::widgets::keys`].
use super::{
    Stage,
    hands::{Grip, Hands},
    hud::spots,
    widgets::Seat,
};
use crate::game::{
    prologue::game::Game,
    rules::{Phase, RUDEUS},
    ui::Screen,
};
use bevy::{input::InputSystems, prelude::*};

/// Um botão da tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    /// O direcional, que nasce onde o polegar encosta.
    Stick,
    /// O botão grande: o martelo ou a primeira magia.
    Main,
    Shield,
    Dodge,
    Heal,
    Spell(usize),
    Machine(usize),
    /// O retrato de quem se controla, e o do parceiro.
    Face,
    Mate,
    Book,
    Pause,
    /// A caixa da conversa.
    Talk,
    /// O aviso em cima da máquina em que dá para subir.
    Board,
    Spin,
    Cancel,
}

/// Raio do direcional e quanto do caminho até a borda já é andar a toda.
pub const STICK: f32 = 108.;
const FULL: f32 = 0.62;
/// Quanto o dedo anda num botão antes de estar mirando, e a que distância ele aponta o
/// mais longe que dá.
const SLACK: f32 = 22.;
const PULL: f32 = 104.;
/// Folga em volta de cada botão, para o dedo que passa raspando.
const EDGE: f32 = 9.;

/// O canto da tela a que um botão se prende.
#[derive(Clone, Copy)]
enum Corner {
    Thumb,
    Top,
    Left,
    LeftTop,
}

/// Onde os botões estão nesta janela. Medido com 720 de altura, o tamanho de um celular
/// deitado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spots {
    pub size: Vec2,
    /// Tamanho dos botões. Na tela grande eles não crescem com ela: o polegar é o mesmo.
    pub k: f32,
    /// Quais máquinas têm casa, da esquerda para a direita.
    cars: [bool; 4],
}

impl Default for Spots {
    fn default() -> Self {
        Self {
            size: Screen::BOX,
            k: 1.,
            cars: [true; 4],
        }
    }
}

impl Spots {
    /// `zoom` é quantos pontos da tela tem uma unidade.
    pub fn new(size: Vec2, zoom: f32, g: &Game) -> Self {
        Self {
            size,
            k: (0.62 / zoom.max(0.1)).clamp(0.55, 1.),
            cars: std::array::from_fn(|i| g.fits(RUDEUS, i)),
        }
    }

    /// Meio e raio de um botão. Os que não têm lugar fixo ficam fora da tela.
    pub fn at(&self, spot: Spot) -> (Vec2, f32) {
        use Corner::*;
        let (corner, x, y, r) = match spot {
            Spot::Main => (Thumb, 138., 130., 80.),
            Spot::Dodge => (Thumb, 265., 84., 46.),
            Spot::Shield => (Thumb, 72., 254., 46.),
            Spot::Heal => (Thumb, 372., 58., 38.),
            Spot::Spell(i) => {
                let (x, y) = [(361., 161.), (318., 265.), (230., 336.), (118., 354.)][i];
                (Thumb, x, y, 50.)
            }
            Spot::Machine(i) => {
                // As que existem ficam juntas, do lado do polegar.
                let after = self.cars[i + 1..].iter().filter(|c| **c).count();
                (Thumb, 62. + 92. * after as f32, 470., 43.)
            }
            Spot::Pause => (Top, 66., 60., 38.),
            Spot::Book => (Top, 164., 60., 38.),
            // Longe das máquinas: nem puxada ao máximo uma delas chega aqui sem querer.
            Spot::Cancel => (Top, 116., 62., 50.),
            Spot::Face => (LeftTop, 118., 88., 66.),
            Spot::Mate => (LeftTop, 240., 70., 47.),
            Spot::Stick => (Left, 236., 196., STICK),
            Spot::Spin => (Left, 236., 366., 50.),
            Spot::Talk | Spot::Board => return (Vec2::splat(-9999.), 0.),
        };
        let (at, Vec2 { x: w, y: h }) = (Vec2::new(x, y) * self.k, self.size);
        let at = match corner {
            Thumb => Vec2::new(w - at.x, h - at.y),
            Top => Vec2::new(w - at.x, at.y),
            Left => Vec2::new(at.x, h - at.y),
            LeftTop => at,
        };
        (at, r * self.k)
    }

    fn hit(&self, all: &[Spot], p: Vec2) -> Option<Spot> {
        all.iter()
            // No X só se solta, e o direcional nasce onde o polegar encostar.
            .filter(|s| !matches!(s, Spot::Stick | Spot::Cancel))
            .map(|s| {
                let (at, r) = self.at(*s);
                (at.distance(p) - r, *s)
            })
            .filter(|s| s.0 < EDGE * self.k)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|s| s.1)
    }
    /// O pedaço da tela em que o polegar esquerdo pode começar a andar.
    fn walkable(&self, p: Vec2) -> bool {
        p.x < self.size.x * 0.42 && p.y > self.size.y * 0.32
    }
    /// O direcional nasce no dedo, sem sair da tela.
    fn born(&self, p: Vec2) -> Vec2 {
        let r = Vec2::splat(STICK * self.k * 0.8);
        p.clamp(r, self.size - r)
    }
}

/// Um dedo na tela, em unidades da interface.
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    id: u64,
    pub spot: Spot,
    from: Vec2,
    pub at: Vec2,
    /// Já saiu do lugar: está mirando.
    moved: bool,
}

#[derive(Resource, Default)]
pub struct Fingers {
    pub spots: Spots,
    /// Os botões que valem neste quadro.
    pub live: Vec<Spot>,
    down: Vec<Finger>,
    up: Vec<Finger>,
    /// Botões apertados neste quadro.
    taps: Vec<Spot>,
    /// Onde o direcional nasceu.
    base: Vec2,
    /// Os números e nomes estão à mostra.
    pub see: bool,
    /// O toque já mandava no quadro passado. Sozinho, o dedo que só chama os botões de
    /// volta não aperta nada.
    awake: bool,
    /// A caixa da conversa e o aviso de subir, onde a HUD os pôs.
    pub talk: Option<Rect>,
    pub board: Option<Rect>,
    /// Quem toca está numa máquina.
    rides: bool,
}

impl Fingers {
    pub fn tap(&self, spot: Spot) -> bool {
        self.taps.contains(&spot)
    }
    pub fn held(&self, spot: Spot) -> bool {
        self.down.iter().any(|f| f.spot == spot)
    }
    pub fn on(&self, spot: Spot) -> Option<&Finger> {
        self.down.iter().find(|f| f.spot == spot)
    }
    pub fn gone(&self) -> impl Iterator<Item = &Finger> {
        self.up.iter()
    }
    /// O dedo que está mirando com uma magia, e para onde.
    pub fn aiming(&self) -> Option<(&Finger, Vec2)> {
        let spell = |f: &&Finger| matches!(f.spot, Spot::Main | Spot::Spell(_));
        let mut all = self.down.iter().filter(spell);
        all.find_map(|f| Some((f, self.pull(f)?)))
    }
    /// Quanto e para que lado um dedo puxou o botão, de 0 a 1, com para cima positivo.
    pub fn pull(&self, f: &Finger) -> Option<Vec2> {
        let v = (f.at - f.from) / (PULL * self.spots.k);
        f.moved
            .then(|| Vec2::new(v.x, -v.y).clamp_length_max(1.))
            .filter(|v| v.length() > 0.1)
    }
    /// O dedo está em cima do X?
    pub fn dropped(&self, f: &Finger) -> bool {
        let (at, r) = self.spots.at(Spot::Cancel);
        f.moved && at.distance(f.at) < r + EDGE * 2. * self.spots.k
    }
    /// Algum dedo que mira está em cima do X?
    pub fn gone_over(&self) -> bool {
        self.down.iter().any(|f| self.dropped(f))
    }
    /// O direcional: onde está, e quanto o polegar o inclina, com para cima positivo.
    pub fn stick(&self) -> Option<(Vec2, Vec2)> {
        let f = self.on(Spot::Stick)?;
        let v = (f.at - self.base) / (STICK * self.spots.k * FULL);
        let v = Vec2::new(v.x, -v.y).clamp_length_max(1.);
        Some((self.base, if v.length() < 0.16 { Vec2::ZERO } else { v }))
    }

    fn drop_all(&mut self) {
        self.down.clear();
        self.up.clear();
        self.taps.clear();
    }

    fn press(&mut self, id: u64, at: Vec2) {
        let inside = |r: Option<Rect>| r.is_some_and(|r| r.inflate(EDGE).contains(at));
        let has = |s| self.live.contains(&s);
        let spot = match self.spots.hit(&self.live, at) {
            Some(s) => s,
            None if has(Spot::Board) && inside(self.board) => Spot::Board,
            None if has(Spot::Talk) && inside(self.talk) => Spot::Talk,
            None if has(Spot::Stick) && !self.held(Spot::Stick) && self.spots.walkable(at) => {
                self.base = self.spots.born(at);
                Spot::Stick
            }
            None => return,
        };
        self.taps.push(spot);
        self.down.push(Finger {
            id,
            spot,
            from: at,
            at,
            moved: false,
        });
    }

    fn slide(&mut self, id: u64, at: Vec2) {
        let k = self.spots.k;
        let Some(f) = self.down.iter_mut().find(|f| f.id == id) else {
            return;
        };
        f.at = at;
        f.moved |= f.from.distance(at) > SLACK * k;
        if f.spot == Spot::Stick {
            // Passou da borda: o direcional vai atrás do polegar.
            let out = (at - self.base).length() - STICK * k * 1.1;
            if out > 0. {
                self.base += (at - self.base).normalize() * out;
            }
        }
    }

    fn lift(&mut self, id: u64, lost: bool) {
        if let Some(i) = self.down.iter().position(|f| f.id == id) {
            let f = self.down.remove(i);
            // O sistema tomou o dedo: ninguém soltou nada.
            if !lost {
                self.up.push(f);
            }
        }
    }
}

/// Entrega cada dedo ao botão em que ele encostou.
#[allow(clippy::too_many_arguments)]
fn feel(
    touches: Res<Touches>,
    screen: Res<Screen>,
    zoom: Res<UiScale>,
    hands: Res<Hands>,
    stage: Option<Res<Stage>>,
    mut fingers: ResMut<Fingers>,
) {
    let f = &mut *fingers;
    f.up.clear();
    f.taps.clear();
    let play = stage.filter(|s| !s.halted).and_then(|s| {
        let g = s.game();
        let who = if g.coop {
            hands.owner(Grip::Touch)?
        } else {
            g.who
        };
        (hands.grip(who) == Grip::Touch).then(|| {
            let seat = Seat::of(&g, &hands, who);
            let places = Spots::new(screen.0, zoom.0, &g);
            (places, spots(&g, &seat), seat.rides)
        })
    });
    let Some((places, live, rides)) = play else {
        f.drop_all();
        (f.awake, f.see) = (false, false);
        f.live.clear();
        return;
    };
    // O botão que sumiu, ou virou outro, larga o dedo que estava nele.
    // O grande é martelo a pé e magia no carro.
    let changed = std::mem::replace(&mut f.rides, rides) != rides;
    f.down
        .retain(|d| live.contains(&d.spot) && !(changed && d.spot == Spot::Main));
    (f.spots, f.live) = (places, live);
    let awake = std::mem::replace(&mut f.awake, true) || hands.pair.is_some();
    let at = |p: Vec2| p / zoom.0;
    for t in touches.iter_just_pressed().filter(|_| awake) {
        f.press(t.id(), at(t.start_position()));
    }
    for t in touches.iter() {
        f.slide(t.id(), at(t.position()));
    }
    for t in touches.iter_just_released() {
        f.slide(t.id(), at(t.position()));
        f.lift(t.id(), false);
    }
    for t in touches.iter_just_canceled() {
        f.lift(t.id(), true);
    }
    if f.tap(Spot::Face) {
        f.see = !f.see;
    }
}

/// A máquina desta casa que está em campo.
pub fn parked(g: &Game, slot: usize) -> bool {
    let out = |m: &crate::game::rules::Machine| m.slot == Some(slot) && m.phase != Phase::Dormant;
    g.world.machines.iter().any(out)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Fingers>().add_systems(
        PreUpdate,
        feel.after(InputSystems).after(super::hands::track),
    );
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            kit::{Kit, Level},
            rooms,
            view::hands::Gear,
        },
        rules::MINE,
    };

    fn game(coop: bool) -> Game {
        let mut g = Game::new(Kit::arriving(rooms::GARAGE, Level::Normal), coop);
        let cart = crate::game::rules::parts::cart();
        (1..4).for_each(|i| g.kit.plans[i] = cart.clone());
        g.kit.circles[3] = g.kit.circles[0].clone();
        g.spells = g.kit.spells();
        g.hush();
        g
    }
    fn live(g: &Game, who: usize) -> Vec<Spot> {
        let hands = Hands::default();
        let gear = Gear::Touch;
        spots(
            g,
            &Seat {
                gear,
                ..Seat::of(g, &hands, who)
            },
        )
    }

    /// Dedos de mentira, para os testes de quem lê os botões.
    pub fn fake(g: &Game, who: usize) -> Fingers {
        Fingers {
            live: live(g, who),
            ..default()
        }
    }
    impl Fingers {
        pub fn fake_press(&mut self, id: u64, spot: Spot) {
            self.press(id, self.spots.at(spot).0);
        }
        pub fn fake_drag(&mut self, id: u64, by: Vec2) {
            let from = self.down.iter().find(|f| f.id == id).unwrap().from;
            self.slide(id, from + by);
        }
        pub fn fake_lift(&mut self, id: u64) {
            self.lift(id, false);
        }
        pub fn fake_lose(&mut self, id: u64) {
            self.lift(id, true);
        }
        pub fn fake_next(&mut self) {
            self.up.clear();
            self.taps.clear();
        }
    }

    /// Celular comprido, celular antigo, tablet e monitor.
    const SCREENS: [(Vec2, f32); 5] = [
        (Vec2::new(1680., 720.), 0.5),
        (Vec2::new(1600., 720.), 0.55),
        (Vec2::new(1280., 720.), 0.5),
        (Vec2::new(1280., 960.), 0.8),
        (Vec2::new(1280., 720.), 1.5),
    ];

    #[test]
    fn aiming_far_never_reaches_the_x_by_accident() {
        for (size, zoom) in SCREENS {
            let places = Spots::new(size, zoom, &game(false));
            let (x, r) = places.at(Spot::Cancel);
            for spot in (0..4).flat_map(|i| [Spot::Machine(i), Spot::Spell(i)]) {
                let far = places.at(spot).0.distance(x) - r - EDGE * 2. * places.k;
                assert!(far > PULL * places.k, "{spot:?} em {size}: {far}");
            }
        }
    }

    #[test]
    fn no_two_buttons_touch_each_other() {
        for (size, zoom) in SCREENS {
            for coop in [false, true] {
                let g = game(coop);
                let places = Spots::new(size, zoom, &g);
                for who in [RUDEUS, MINE] {
                    let all = live(&g, who);
                    assert!(all.len() >= 8, "{all:?}");
                    let solid = |s: &&Spot| !matches!(s, Spot::Talk | Spot::Board | Spot::Cancel);
                    let all: Vec<Spot> = all.iter().filter(solid).copied().collect();
                    for (i, a) in all.iter().enumerate() {
                        let (p, r) = places.at(*a);
                        assert!(
                            p.min_element() >= r && (size - p).min_element() >= r,
                            "{a:?} sai da tela em {size}"
                        );
                        for b in &all[i + 1..] {
                            let (q, s) = places.at(*b);
                            assert!(p.distance(q) > r + s, "{a:?} encosta em {b:?} em {size}");
                        }
                    }
                }
            }
        }
    }

    /// Num celular nenhum botão pode ser menor que a ponta do dedo.
    #[test]
    fn every_button_fits_a_fingertip() {
        let g = game(false);
        // 0,5 é um celular de 360 pontos de altura, dos menores que há.
        let places = Spots::new(Vec2::new(1600., 720.), 0.5, &g);
        for s in live(&g, RUDEUS).iter().chain(&live(&g, MINE)) {
            let (_, r) = places.at(*s);
            assert!(r == 0. || r * 2. * 0.5 >= 38., "{s:?}");
        }
    }

    #[test]
    fn each_one_has_the_own_buttons() {
        let g = game(false);
        let him = live(&g, RUDEUS);
        for s in [Spot::Main, Spot::Shield, Spot::Spell(0), Spot::Machine(0)] {
            assert!(him.contains(&s), "{s:?}");
        }
        let her = live(&g, MINE);
        assert!(her.contains(&Spot::Main) && her.contains(&Spot::Spell(1)));
        assert!(!her.contains(&Spot::Spell(0)) && !her.contains(&Spot::Shield));
        assert!(her.contains(&Spot::Machine(0)));
        // A dois ninguém pede nada nem troca de herói.
        let g = game(true);
        let (him, her) = (live(&g, RUDEUS), live(&g, MINE));
        for s in [Spot::Spell(1), Spot::Mate] {
            assert!(!him.contains(&s), "{s:?}");
        }
        assert!(him.contains(&Spot::Machine(0)) && !her.contains(&Spot::Machine(0)));
        assert!(her.contains(&Spot::Spell(1)) && !her.contains(&Spot::Mate));
    }

    #[test]
    fn a_scene_only_leaves_the_talk_and_the_pause() {
        let mut g = game(false);
        g.say("teste", &["R neutra: Oi."]);
        g.tick();
        g.scene = true;
        let all = live(&g, RUDEUS);
        assert!(all.contains(&Spot::Talk) && all.contains(&Spot::Pause));
        assert_eq!(all.len(), 2, "{all:?}");
    }

    #[test]
    fn the_stick_is_born_under_the_thumb_and_follows_it() {
        let g = game(false);
        let mut f = fake(&g, RUDEUS);
        let from = Vec2::new(300., 480.);
        f.press(1, from);
        assert!(f.held(Spot::Stick));
        assert_eq!(f.stick().unwrap(), (from, Vec2::ZERO));
        f.slide(1, from + Vec2::new(0., -90.));
        assert_eq!(f.stick().unwrap().1, Vec2::Y);
        f.slide(1, from + Vec2::new(400., 0.));
        let (base, v) = f.stick().unwrap();
        assert!(base.x > from.x + 200. && v.x > 0.99);
        // Um segundo dedo bate sem largar o direcional.
        f.fake_press(2, Spot::Main);
        assert!(f.held(Spot::Main) && f.held(Spot::Stick));
        f.lift(1, false);
        assert!(f.stick().is_none() && f.held(Spot::Main));
    }

    #[test]
    fn a_shaky_finger_does_not_aim() {
        let g = game(false);
        let mut f = fake(&g, MINE);
        f.fake_press(1, Spot::Spell(1));
        f.fake_drag(1, Vec2::new(9., -6.));
        assert!(f.aiming().is_none());
        f.fake_drag(1, Vec2::new(80., 0.));
        let (finger, v) = f.aiming().unwrap();
        assert_eq!(finger.spot, Spot::Spell(1));
        assert!(v.x > 0.7 && v.y.abs() < 0.01);
        assert!(!f.dropped(finger));
        let x = f.spots.at(Spot::Cancel).0 - f.spots.at(Spot::Spell(1)).0;
        f.fake_drag(1, x);
        assert!(f.dropped(f.aiming().unwrap().0));
    }
}
