//! Teclado, mouse e controle viram [`Orders`]. O direcional segue a câmera. Cada
//! aparelho manda só no herói de quem o segura: a dois, um não mexe no do outro, e
//! sozinho o que o parceiro faz se pede pelo direcional.
use super::{
    Stage, aim,
    hands::{Grip, Hands},
};
use crate::game::{
    camera::MainCamera,
    prologue::game::{Game, Orders},
    rules::{MINE, RUDEUS, Who},
};
use bevy::prelude::*;

/// Segurar um botão por este tempo já não é um toque.
const LONG: f32 = 0.35;
/// Até onde o fantasma da máquina vai, em passos.
const ARM: f32 = 9.;

/// Botão com duas funções: um toque ou segurar.
#[derive(Clone, Copy, Debug, Default)]
struct Press(Option<f32>);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Beat {
    tap: bool,
    long: bool,
}

impl Press {
    /// `may` diz se o aperto que começa agora vale.
    fn read(&mut self, just: bool, down: bool, may: bool, dt: f32) -> Beat {
        let mut beat = Beat::default();
        if just && may {
            self.0 = Some(0.);
        }
        if let Some(t) = self.0 {
            let t = if just { 0. } else { t + dt };
            self.0 = Some(t);
            if !down {
                beat.tap = t < LONG;
                self.0 = None;
            } else if t >= LONG {
                beat.long = true;
                self.0 = None;
            }
        }
        beat
    }
}

/// Os quatro botões de golpe e magia. O que se segura só vale se foi apertado na
/// situação de agora: quem sobe no carro com o botão do martelo apertado não lança.
#[derive(Clone, Copy, Debug, Default)]
struct Latch {
    mode: [bool; 3],
    held: [bool; 4],
}

impl Latch {
    /// `may` diz se o aperto que começa agora vale. O que já estava seguro continua.
    fn read(&mut self, now: [(bool, bool); 4], mode: [bool; 3], may: bool) -> [bool; 4] {
        if self.mode != mode {
            *self = Self {
                mode,
                held: [false; 4],
            };
        }
        for (held, (just, down)) in self.held.iter_mut().zip(now) {
            *held = down && (*held || just && may);
        }
        self.held
    }
}

/// O que se lembra de uma mão entre dois quadros.
#[derive(Clone, Copy, Debug, Default)]
pub struct Palm {
    fight: Latch,
    heal: Press,
    seat: Press,
    /// Número apertado, que segura o fantasma.
    number: Option<usize>,
    /// O botão de chamar máquina está seguro.
    builds: bool,
    /// Onde o fantasma ficou, a partir do herói.
    reach: Option<Vec2>,
    /// Quanto a alavanca da mira estava inclinada.
    tilt: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn read(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    hands: Res<Hands>,
    window: Option<Single<&Window>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut stage: ResMut<Stage>,
    mut palms: Local<[Palm; 2]>,
    time: Res<Time<Real>>,
) {
    let (coop, who) = {
        let g = stage.game();
        (g.coop, g.who)
    };
    let mine = |i: usize| coop || i == who;
    let see = [RUDEUS, MINE].map(|i| {
        !stage.halted
            && mine(i)
            && match hands.grip(i) {
                Grip::Keys => keys.pressed(KeyCode::KeyQ),
                Grip::Pad(e) => pads.get(e).is_ok_and(|p| p.pressed(GamepadButton::DPadUp)),
            }
    });
    if stage.see != see {
        stage.see = see;
    }
    if stage.halted || stage.driven() {
        *palms = default();
        return;
    }
    let turn = Vec2::from_angle(-stage.turn);
    let ground = |axis: Vec2| turn.rotate(Vec2::new(axis.x, -axis.y));
    let dt = time.delta_secs();
    let mut g = stage.game();
    // O que é de um toque só espera o próximo passo das regras.
    let mut o = Orders {
        walk: [Vec2::ZERO; 2],
        cast: [false; 4],
        hammer: false,
        guard: false,
        own: false,
        face: [None; 2],
        spot: [None; 2],
        ..g.orders
    };
    for i in [RUDEUS, MINE] {
        if !mine(i) {
            palms[i] = default();
            continue;
        }
        let palm = &mut palms[i];
        match hands.grip(i) {
            Grip::Keys => {
                let ray = window
                    .as_ref()
                    .and_then(|w| w.cursor_position())
                    .and_then(|c| camera.0.viewport_to_world(camera.1, c).ok());
                keyboard(&keys, &mouse, ray, i, &mut g, palm, &mut o, &ground, dt);
            }
            Grip::Pad(e) => match pads.get(e) {
                Ok(pad) => gamepad(pad, i, &mut g, palm, &mut o, &ground, dt),
                Err(_) => *palm = default(),
            },
        }
    }
    #[cfg(feature = "lab")]
    {
        o.hammer |= stage.pound;
    }
    g.orders = o;
}

/// Em que pé está quem joga com o herói `i`.
struct Post {
    solo: bool,
    rides: bool,
    /// Os dois no mesmo carro, e um jogador só: ele dirige e lança.
    crew: bool,
    /// O fantasma da máquina está na mão dele.
    ghost: bool,
}

impl Post {
    fn of(g: &Game, i: usize) -> Self {
        let solo = !g.coop;
        Self {
            solo,
            rides: g.world.heroes[i].ride.is_some(),
            crew: solo && g.rider_casts(),
            ghost: g.ghost.is_some() && (solo || i == RUDEUS),
        }
    }
    fn mode(&self, pad: bool) -> [bool; 3] {
        [self.rides, self.crew, pad]
    }

    /// Os quatro botões viram golpe, magia ou pedido, conforme o herói e o lugar.
    fn fight(&self, i: usize, held: [bool; 4], just: [bool; 4], o: &mut Orders) {
        if self.ghost {
            return;
        }
        if i == MINE || self.crew {
            o.cast = held;
        } else if !self.rides {
            o.hammer |= held[0];
            o.guard |= held[1];
        } else if self.solo {
            // Ele dirige e ela ficou a pé: os mesmos botões pedem as magias.
            for k in 0..4 {
                o.ask[k] |= just[k];
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn keyboard(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    ray: Option<Ray3d>,
    i: usize,
    g: &mut Game,
    palm: &mut Palm,
    o: &mut Orders,
    ground: &impl Fn(Vec2) -> Vec2,
    dt: f32,
) {
    use KeyCode::*;
    let post = Post::of(g, i);
    let tap = |k: KeyCode| keys.just_pressed(k);
    let held = |a: KeyCode, b: KeyCode| f32::from(keys.pressed(a)) - f32::from(keys.pressed(b));
    let axis = Vec2::new(held(KeyD, KeyA), held(KeyW, KeyS)).clamp_length_max(1.);
    o.walk[i] = ground(axis);
    if let Some(ray) = ray {
        let on = aim::body_at(g, ray, i);
        o.on[i] = on.map(|b| b.0);
        o.aim[i] = on.map(|b| b.1).or_else(|| aim::ground_at(g, ray, i));
    }

    // ---------- comum ----------
    // No carro as teclas são as mesmas para os dois: E desce e C é a terceira magia.
    let (seat, third) = if i == RUDEUS || post.rides {
        (KeyE, KeyC)
    } else {
        (KeyC, KeyE)
    };
    o.dodge[i] |= tap(Space);
    o.swap |= tap(KeyF);
    o.mount[i] |= tap(seat);
    if tap(Enter) {
        g.skip();
    }
    // Um toque cura quem aperta. Segurar cura o outro.
    let heal = palm.heal.read(tap(KeyH), keys.pressed(KeyH), true, dt);
    o.heal[i] |= heal.tap;
    o.heal_ally[i] |= heal.long;

    // ---------- máquinas ----------
    if i == RUDEUS || post.solo {
        o.own = keys.pressed(ShiftLeft);
        o.recall |= tap(KeyG);
        let numbers = [Digit1, Digit2, Digit3, Digit4];
        if let Some(k) = numbers.iter().position(|k| tap(*k)) {
            o.hold = Some(k);
            palm.number = Some(k);
        }
        if let Some(k) = palm.number
            && keys.just_released(numbers[k])
        {
            o.release = true;
            palm.number = None;
        }
        o.spin |= tap(KeyR) && post.ghost;
        o.cancel |= post.ghost && (mouse.just_pressed(MouseButton::Right) || tap(Escape));
    }

    // ---------- golpes e magias ----------
    let click = |b| (mouse.just_pressed(b), mouse.pressed(b));
    let key = |k| (tap(k), keys.pressed(k));
    let casts = i == MINE || post.crew;
    let either = |a: (bool, bool), b: (bool, bool)| (a.0 || b.0, a.1 || b.1);
    // A pé, o Rudeus pede com as letras. Quem lança tem nelas outro jeito de lançar.
    let all = [
        either(
            click(MouseButton::Left),
            (casts && tap(KeyZ), casts && keys.pressed(KeyZ)),
        ),
        either(
            click(MouseButton::Right),
            (casts && tap(KeyX), casts && keys.pressed(KeyX)),
        ),
        key(third),
        either(key(KeyR), key(KeyV)),
    ];
    let fresh = palm.fight.read(all, post.mode(false), !post.ghost);
    if i == RUDEUS && !casts && post.solo {
        for (k, key) in [KeyZ, KeyX, KeyC, KeyV].into_iter().enumerate() {
            if tap(key) {
                o.ask[k] = true;
                g.pick[MINE] = k;
            }
        }
        // Sem mira de sobra: no banco do piloto os cliques também pedem.
        let clicks = [all[0].0, all[1].0, false, tap(KeyR)];
        post.fight(i, fresh, clicks, o);
    } else {
        post.fight(i, fresh, all.map(|b| b.0), o);
    }
}

/// O mapa do controle. Os gatilhos e os botões de cima são do herói de quem segura, os
/// da direita são da dupla toda, e o direcional fala com o parceiro.
fn gamepad(
    pad: &Gamepad,
    i: usize,
    g: &mut Game,
    palm: &mut Palm,
    o: &mut Orders,
    ground: &impl Fn(Vec2) -> Vec2,
    dt: f32,
) {
    use GamepadButton as B;
    let post = Post::of(g, i);
    let tap = |b: B| pad.just_pressed(b);
    let walk = pad.left_stick();
    if walk.length() > 0.18 {
        o.walk[i] = ground(walk.clamp_length_max(1.));
    }

    // ---------- comum ----------
    o.dodge[i] |= tap(B::South);
    o.swap |= tap(B::North);
    let free = !post.ghost;
    let seat = palm.seat.read(tap(B::West), pad.pressed(B::West), free, dt);
    // Segurar recolhe a máquina. Quem não recolhe, ou está numa que vai explodir, sobe
    // ou desce do mesmo jeito.
    let ride = g.world.heroes[i].ride.and_then(|id| g.world.machine(id));
    let recalls = i == RUDEUS && ride.is_none_or(|m| m.panic <= 0.);
    o.mount[i] |= seat.tap || seat.long && !recalls;
    o.recall |= seat.long && recalls;
    let heal = palm.heal.read(tap(B::East), pad.pressed(B::East), free, dt);
    o.heal[i] |= heal.tap;
    o.heal_ally[i] |= heal.long;

    // ---------- direcional ----------
    // Com conversa no ar, para baixo passa a fala. Sem conversa, faz o pedido.
    let talk = !g.quiet();
    let down = tap(B::DPadDown);
    if down && talk {
        g.skip();
    }
    let side = i32::from(tap(B::DPadRight)) - i32::from(tap(B::DPadLeft));
    let orders = post.solo && !post.rides;
    if orders && i == RUDEUS {
        if side != 0 {
            g.choose(MINE, side);
        }
        if down && !talk && free && g.fits(MINE, g.pick[MINE]) {
            o.ask[g.pick[MINE]] = true;
        }
    }

    // ---------- máquinas ----------
    let builds = !post.rides && (i == RUDEUS || post.solo);
    let (call, next) = if i == RUDEUS {
        (B::RightTrigger, i32::from(tap(B::LeftTrigger)))
    } else {
        (B::DPadDown, if orders { side } else { 0 })
    };
    if builds {
        let starts = tap(call) && (i == RUDEUS || !talk);
        if starts {
            (palm.builds, palm.reach) = (true, None);
        }
        let mut slot = g.choose(RUDEUS, next);
        // Com o botão seguro, pula a que ainda está voltando.
        if palm.builds && next != 0 {
            for _ in 0..3 {
                if g.waits[slot] > 0. {
                    slot = g.choose(RUDEUS, next);
                }
            }
        }
        if starts || palm.builds && next != 0 {
            o.hold = Some(slot);
        }
        if palm.builds && !pad.pressed(call) {
            o.release = true;
            palm.builds = false;
        }
        o.spin |= post.ghost && tap(B::West);
        if post.ghost && tap(B::East) {
            o.cancel = true;
            palm.builds = false;
        }
    } else {
        palm.builds = false;
    }

    // ---------- golpes e magias ----------
    let all = [
        B::RightTrigger2,
        B::LeftTrigger2,
        B::RightTrigger,
        B::LeftTrigger,
    ];
    let just = all.map(tap);
    let now = all.map(|b| (tap(b), pad.pressed(b)));
    let held = palm.fight.read(now, post.mode(true), free);
    let waiting = o.ask;
    post.fight(i, held, just, o);

    // ---------- mira ----------
    let stick = pad.right_stick();
    let tilt = ((stick.length() - 0.3) / 0.6).clamp(0., 1.);
    let look = (tilt > 0.).then(|| ground(stick).normalize_or_zero());
    let still = o.walk[i] == Vec2::ZERO;
    let front = if still || post.rides {
        aim::front(g, i)
    } else {
        o.walk[i].normalize_or_zero()
    };
    if post.ghost || palm.builds {
        // Inclinar afasta o fantasma. Ele fica onde estava quando a alavanca volta
        // sozinha para o meio, e assim o polegar pode girar a peça.
        if let Some(dir) = look
            && palm.tilt - tilt < 3. * dt.max(0.001)
        {
            palm.reach = Some(dir * (1.4 + tilt * (ARM - 1.4)));
        }
        palm.tilt = tilt;
        let me = &g.world.heroes[i];
        let at = palm.reach.map(|r| me.at + r);
        o.aim[i] = at.map(|p| Vec3::new(p.x, me.feet(), p.y));
        o.on[i] = None;
        o.face[i] = at.is_none().then_some(front);
        return;
    }
    palm.tilt = tilt;
    // O pedido que ainda não foi atendido guarda a mira de quando saiu.
    if waiting != [false; 4] && waiting == o.ask && g.orders.ask == waiting {
        (o.aim[i], o.on[i]) = (g.orders.aim[i], g.orders.on[i]);
        o.spot[i] = g.orders.spot[i];
        o.face[i] = Some(front);
        return;
    }
    let used = (0..4).find(|&k| o.cast[k] || o.ask[k]);
    if let Some(k) = used {
        let shot = aim::cast(g, i, look, front, &g.spells[k]);
        (o.aim[i], o.on[i]) = (Some(shot.at), shot.on);
        o.spot[i] = shot.scenery.then_some(shot.at);
        // Quem lança olha para o alvo. Quem pede segue o próprio caminho.
        o.face[i] = o.ask[k].then_some(front);
        return;
    }
    let busy = i == RUDEUS && !post.rides;
    let hits = busy && (o.hammer || g.world.heroes[i].swing > 0.);
    let swing = (hits || busy && o.guard)
        .then(|| aim::swing(g, o.guard))
        .flatten();
    let foe = aim::foe(g, i, look, front);
    o.on[i] = foe.map(|f| Who::Foe(f.id));
    let me = &g.world.heroes[i];
    let far = look.map(|dir| {
        let p = me.at + dir * 5.;
        Vec3::new(p.x, me.feet(), p.y)
    });
    o.aim[i] = foe.map(|f| f.at).or(far);
    o.face[i] = if look.is_some() {
        None
    } else {
        Some(swing.unwrap_or(front))
    };
    // Antes de pedir já se vê em quem, ou em que bloco, a magia escolhida vai pegar. Só
    // o pedido para si mesmo não aparece: seria um contorno aceso o tempo todo.
    if orders && i == RUDEUS && g.fits(MINE, g.pick[MINE]) {
        let shot = aim::cast(g, i, look, front, &g.spells[g.pick[MINE]]);
        o.spot[i] = shot.scenery.then_some(shot.at);
        if shot.on != Some(Who::Hero(RUDEUS)) && (shot.on.is_some() || shot.scenery) {
            (o.aim[i], o.on[i]) = (Some(shot.at), shot.on);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            kit::{Kit, Level},
            rooms,
        },
        rules::{Kind, Phase, World, machine::Command, parts::duo_cart},
    };
    use GamepadButton as B;

    const DT: f32 = 1. / 60.;

    /// Uma partida com máquina e magia prontas, em chão liso e sem ninguém por perto.
    fn game(coop: bool) -> Game {
        let mut g = Game::new(Kit::arriving(rooms::GARAGE, Level::Normal), coop);
        g.kit.plans[0] = duo_cart();
        g.kit.plans[2] = crate::game::rules::parts::cart();
        let rigor = Level::Normal.rigor();
        g.world = World::new(crate::game::rules::Land::empty(60, 60), rigor);
        for (i, h) in g.world.heroes.iter_mut().enumerate() {
            h.place(Vec2::new(18. + i as f32 * 1.4, 18.), 0.);
        }
        g.world.immortal = true;
        g.hush();
        g
    }

    struct Hand {
        pad: Gamepad,
        palm: Palm,
        who: usize,
    }

    impl Hand {
        fn new(who: usize) -> Self {
            Self {
                pad: Gamepad::default(),
                palm: Palm::default(),
                who,
            }
        }
        fn stick(&mut self, axis: [GamepadAxis; 2], v: Vec2) {
            self.pad.analog_mut().set(axis[0], v.x);
            self.pad.analog_mut().set(axis[1], v.y);
        }
        fn walk(&mut self, v: Vec2) {
            self.stick([GamepadAxis::LeftStickX, GamepadAxis::LeftStickY], v);
        }
        fn look(&mut self, v: Vec2) {
            self.stick([GamepadAxis::RightStickX, GamepadAxis::RightStickY], v);
        }
        fn press(&mut self, b: B) {
            self.pad.digital_mut().press(b);
        }
        fn release(&mut self, b: B) {
            self.pad.digital_mut().release(b);
        }
        /// Um quadro: lê o controle como `read` faz e devolve as ordens.
        fn read(&mut self, g: &mut Game) -> Orders {
            let who = if g.coop { self.who } else { g.who };
            let mut o = if g.coop {
                g.orders
            } else {
                Orders {
                    walk: [Vec2::ZERO; 2],
                    cast: [false; 4],
                    hammer: false,
                    guard: false,
                    face: [None; 2],
                    spot: [None; 2],
                    ..g.orders
                }
            };
            let flat = |v: Vec2| Vec2::new(v.x, -v.y);
            gamepad(&self.pad, who, g, &mut self.palm, &mut o, &flat, DT);
            self.pad.digital_mut().clear();
            g.orders = o;
            o
        }
        fn step(&mut self, g: &mut Game) -> Orders {
            let o = self.read(g);
            g.handle_ghost();
            g.tick();
            o
        }
        fn tap(&mut self, g: &mut Game, b: B) -> Orders {
            self.press(b);
            let o = self.step(g);
            self.release(b);
            self.step(g);
            o
        }
    }

    const ALL: [B; 14] = [
        B::South,
        B::East,
        B::West,
        B::North,
        B::LeftTrigger,
        B::RightTrigger,
        B::LeftTrigger2,
        B::RightTrigger2,
        B::DPadUp,
        B::DPadLeft,
        B::DPadRight,
        B::LeftThumb,
        B::RightThumb,
        B::Select,
    ];

    fn board(g: &mut Game, both: bool) -> u32 {
        let at = g.world.heroes[RUDEUS].at + Vec2::new(0., 3.);
        let plan = duo_cart();
        let id = g.world.summon(&plan, at, 0., Some(0), 0.).unwrap();
        g.world.machine_mut(id).unwrap().phase = Phase::Live;
        assert!(g.world.mount(RUDEUS, id));
        assert!(!both || g.world.mount(MINE, id));
        id
    }

    #[test]
    fn a_pad_only_commands_its_own_hero() {
        // A pé, nenhum botão do Rudeus lança ou pede magia, fora o direcional.
        for b in ALL {
            let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
            let o = h.tap(&mut g, b);
            assert_eq!((o.cast, o.ask), ([false; 4], [false; 4]), "{b:?}");
        }
        // E nenhum da Mine bate, protege, recolhe ou chama máquina.
        for b in ALL {
            let (mut g, mut h) = (game(false), Hand::new(MINE));
            g.who = MINE;
            let o = h.tap(&mut g, b);
            assert!(!o.hammer && !o.guard && !o.recall, "{b:?}");
            assert_eq!(o.hold, None, "{b:?}");
        }
    }

    #[test]
    fn the_cross_picks_and_asks_for_a_spell() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        assert_eq!(g.pick[MINE], 0);
        h.tap(&mut g, B::DPadRight);
        assert_eq!(g.pick[MINE], 1);
        h.tap(&mut g, B::DPadRight);
        assert_eq!(g.pick[MINE], 2);
        // A quarta casa está vazia: a volta pula ela.
        h.tap(&mut g, B::DPadRight);
        assert_eq!(g.pick[MINE], 0);
        h.tap(&mut g, B::DPadLeft);
        assert_eq!(g.pick[MINE], 2);
        let before = g.world.spells;
        let o = h.tap(&mut g, B::DPadDown);
        assert_eq!(o.ask, [false, false, true, false]);
        for _ in 0..240 {
            h.step(&mut g);
        }
        assert!(g.world.spells > before, "a Mine não atendeu");
    }

    #[test]
    fn with_a_talk_on_the_cross_skips_it() {
        for who in [RUDEUS, MINE] {
            let (mut g, mut h) = (game(false), Hand::new(who));
            g.who = who;
            g.say("teste", &["R neutra: Uma frase comprida de propósito."]);
            g.tick();
            let o = h.tap(&mut g, B::DPadDown);
            assert_eq!((o.ask, o.hold), ([false; 4], None));
            assert!(g.mind.request.is_none() && g.ghost.is_none());
            h.tap(&mut g, B::DPadDown);
            h.tap(&mut g, B::DPadDown);
            assert!(g.quiet());
        }
        // A dois, qualquer um dos dois passa a fala, e ninguém pede nada.
        let (mut g, mut h) = (game(true), Hand::new(MINE));
        g.say("teste", &["R neutra: Oi."]);
        g.tick();
        h.tap(&mut g, B::DPadDown);
        h.tap(&mut g, B::DPadDown);
        assert!(g.quiet());
        let o = h.tap(&mut g, B::DPadDown);
        assert_eq!((o.ask, o.hold), ([false; 4], None));
    }

    #[test]
    fn mine_asks_for_a_machine_with_the_cross() {
        let (mut g, mut h) = (game(false), Hand::new(MINE));
        g.who = MINE;
        h.tap(&mut g, B::DPadRight);
        assert_eq!(g.pick[RUDEUS], 2);
        h.press(B::DPadDown);
        h.step(&mut g);
        assert_eq!(g.ghost.map(|x| x.slot), Some(2));
        // Longe da mira solta, o fantasma acompanha a alavanca e fica onde estava.
        h.look(Vec2::X);
        for _ in 0..4 {
            h.step(&mut g);
        }
        let far = g.ghost.unwrap().at.x - g.world.heroes[MINE].at.x;
        assert!(far > 7., "{far}");
        h.look(Vec2::X * 0.6);
        h.step(&mut g);
        h.look(Vec2::ZERO);
        h.step(&mut g);
        let still = g.ghost.unwrap().at.x - g.world.heroes[MINE].at.x;
        assert!((far - still).abs() < 0.8, "{far} {still}");
        let turned = g.ghost.unwrap().angle;
        h.press(B::West);
        h.step(&mut g);
        h.release(B::West);
        h.step(&mut g);
        assert!((g.ghost.unwrap().angle - turned).abs() > 0.5);
        assert_eq!(g.world.machines.len(), 0);
        h.release(B::DPadDown);
        h.step(&mut g);
        assert_eq!(g.world.machines.len(), 1);
        assert!(g.ghost.is_none());
        // Girar a peça não fez ninguém subir em nada.
        assert!(g.world.heroes[MINE].ride.is_none());
    }

    #[test]
    fn rudeus_holds_aims_and_lets_go() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        h.press(B::RightTrigger);
        h.step(&mut g);
        assert_eq!(g.ghost.map(|x| x.slot), Some(0));
        h.press(B::LeftTrigger);
        h.step(&mut g);
        h.release(B::LeftTrigger);
        assert_eq!(g.ghost.map(|x| x.slot), Some(2));
        // O gatilho não bate nem protege com o fantasma na mão.
        h.press(B::RightTrigger2);
        let o = h.step(&mut g);
        assert!(!o.hammer);
        h.release(B::RightTrigger2);
        // Cancelar não cura nem deixa o soltar chamar a máquina.
        g.world.heroes[RUDEUS].hp = 40.;
        h.tap(&mut g, B::East);
        assert!(g.ghost.is_none());
        h.release(B::RightTrigger);
        h.step(&mut g);
        assert!(g.world.machines.is_empty());
        assert_eq!(g.world.heroes[RUDEUS].hp, 40.);
        // Um toque rápido já chama.
        h.tap(&mut g, B::RightTrigger);
        assert_eq!(g.world.machines.len(), 1);
    }

    #[test]
    fn the_car_obeys_the_player_with_either_hero() {
        for who in [RUDEUS, MINE] {
            let (mut g, mut h) = (game(false), Hand::new(who));
            let id = board(&mut g, true);
            if who == MINE {
                g.swap();
            }
            assert_eq!(g.who, who);
            assert!(g.world.machine(id).unwrap().command.is_some());
            let from = g.world.machine(id).unwrap().at;
            h.walk(Vec2::new(1., 0.));
            for _ in 0..90 {
                h.step(&mut g);
            }
            let gone = g.world.machine(id).unwrap().at - from;
            assert!(gone.x > 3., "{who}: o carro não andou, {gone}");
            h.walk(Vec2::ZERO);
            for (k, b) in [
                B::RightTrigger2,
                B::LeftTrigger2,
                B::RightTrigger,
                B::LeftTrigger,
            ]
            .into_iter()
            .enumerate()
            {
                h.press(b);
                let o = h.step(&mut g);
                assert_eq!(o.cast, std::array::from_fn(|i| i == k), "{who} {b:?}");
                assert_eq!((o.ask, o.hold), ([false; 4], None));
                h.release(b);
                h.step(&mut g);
            }
            assert!(g.world.spells > 0);
            // Descer leva os dois.
            h.tap(&mut g, B::West);
            assert!(g.world.heroes.iter().all(|h| h.ride.is_none()), "{who}");
            assert!(g.world.machine(id).unwrap().command.is_none());
        }
    }

    #[test]
    fn alone_at_the_wheel_the_same_buttons_ask() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        board(&mut g, false);
        let o = h.tap(&mut g, B::LeftTrigger2);
        assert_eq!(o.ask, [false, true, false, false]);
        assert!(!o.guard);
        // Trocar para a Mine a pé solta o volante, e voltar o pega de novo.
        let id = g.world.heroes[RUDEUS].ride.unwrap();
        g.swap();
        g.tick();
        assert!(g.world.machine(id).unwrap().command.is_none());
        g.swap();
        assert!(g.world.machine(id).unwrap().command.is_some());
    }

    #[test]
    fn together_one_drives_and_the_other_casts() {
        let mut g = game(true);
        let id = board(&mut g, true);
        let (mut him, mut her) = (Hand::new(RUDEUS), Hand::new(MINE));
        for b in ALL {
            if b == B::West {
                continue;
            }
            him.press(b);
            let o = him.read(&mut g);
            assert_eq!((o.cast, o.ask), ([false; 4], [false; 4]), "{b:?}");
            him.release(b);
            him.read(&mut g);
        }
        g.orders = Orders::default();
        her.walk(Vec2::X);
        her.press(B::RightTrigger2);
        let o = her.read(&mut g);
        assert_eq!(o.cast, [true, false, false, false]);
        g.tick();
        let c: Command = g.world.machine(id).unwrap().command.unwrap();
        assert_eq!(c.dir, Vec2::ZERO, "a alavanca da Mine não dirige");
        her.release(B::RightTrigger2);
        her.read(&mut g);
        // Só ela desce.
        her.press(B::West);
        her.read(&mut g);
        her.release(B::West);
        her.read(&mut g);
        g.tick();
        assert!(g.world.heroes[MINE].ride.is_none());
        assert_eq!(g.world.heroes[RUDEUS].ride, Some(id));
    }

    #[test]
    fn a_button_held_from_before_does_not_change_its_meaning() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        h.press(B::RightTrigger2);
        assert!(h.step(&mut g).hammer);
        board(&mut g, true);
        assert_eq!(h.step(&mut g).cast, [false; 4]);
        h.release(B::RightTrigger2);
        h.step(&mut g);
        h.press(B::RightTrigger2);
        assert!(h.step(&mut g).cast[0]);
    }

    #[test]
    fn a_tap_heals_and_holding_heals_the_other() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        for hero in &mut g.world.heroes {
            hero.hp = 30.;
        }
        h.tap(&mut g, B::East);
        assert!(g.world.heroes[RUDEUS].hp > 30. && g.world.heroes[MINE].hp == 30.);
        g.world.heroes[RUDEUS].heal_wait = 0.;
        let hp = g.world.heroes[RUDEUS].hp;
        h.press(B::East);
        for _ in 0..40 {
            h.step(&mut g);
        }
        h.release(B::East);
        h.step(&mut g);
        assert!(g.world.heroes[MINE].hp > 30.);
        assert_eq!(g.world.heroes[RUDEUS].hp, hp);
    }

    #[test]
    fn holding_the_seat_button_calls_the_machine_back() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        board(&mut g, true);
        h.press(B::West);
        for _ in 0..40 {
            h.step(&mut g);
        }
        h.release(B::West);
        h.step(&mut g);
        assert!(g.world.machines.is_empty());
        assert!(g.world.heroes.iter().all(|h| h.ride.is_none()));
    }

    #[test]
    fn without_aiming_a_hero_looks_where_he_walks() {
        for who in [RUDEUS, MINE] {
            let (mut g, mut h) = (game(false), Hand::new(who));
            g.who = who;
            h.look(Vec2::Y);
            h.step(&mut g);
            let dir = g.world.heroes[who].dir;
            assert!(dir.y < -0.9, "a alavanca aponta, {dir}");
            h.look(Vec2::ZERO);
            h.walk(Vec2::X);
            h.step(&mut g);
            assert!(g.world.heroes[who].dir.x > 0.9, "olha para onde anda");
            assert_eq!(g.orders.aim[who], None, "a mira velha não fica");
            // Parado, continua olhando para lá.
            h.walk(Vec2::ZERO);
            h.step(&mut g);
            assert!(g.world.heroes[who].dir.x > 0.9);
        }
    }

    #[test]
    fn the_loose_aim_finds_who_is_near() {
        let (mut g, mut h) = (game(false), Hand::new(MINE));
        g.who = MINE;
        let at = g.world.heroes[MINE].at;
        let id = g.world.spawn(Kind::Automaton, at + Vec2::new(-5., 0.));
        g.world.foe_mut(id).unwrap().born = 0.;
        let o = h.step(&mut g);
        assert_eq!(o.on[MINE], Some(Who::Foe(id)));
        // Andar para o outro lado não vira o corpo, mas a magia vai nele.
        h.walk(Vec2::X);
        h.step(&mut g);
        assert!(g.world.heroes[MINE].dir.x > 0.9);
        h.press(B::RightTrigger2);
        let o = h.step(&mut g);
        assert_eq!(o.on[MINE], Some(Who::Foe(id)));
        assert!(g.world.heroes[MINE].dir.x < -0.9);
        // Quem dorme só entra na mira de quem aponta para ele.
        g.world.foe_mut(id).unwrap().asleep = true;
        h.release(B::RightTrigger2);
        h.walk(Vec2::ZERO);
        g.world.heroes[MINE].dir = Vec2::X;
        assert_eq!(h.step(&mut g).on[MINE], None);
        h.look(Vec2::NEG_X);
        assert_eq!(h.step(&mut g).on[MINE], Some(Who::Foe(id)));
    }

    #[test]
    fn a_request_with_nothing_around_goes_to_the_hammer() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        let o = h.tap(&mut g, B::DPadDown);
        assert_eq!(o.on[RUDEUS], Some(Who::Hero(RUDEUS)));
        for _ in 0..240 {
            h.step(&mut g);
        }
        assert!(g.world.heroes[RUDEUS].infused.is_some());
    }

    /// Põe um muro deste tipo a três passos, para a direita.
    fn wall(g: &mut Game, tile: crate::game::rules::land::Tile) -> usize {
        let at = g.world.heroes[RUDEUS].at + Vec2::new(3., 0.);
        let land = &mut g.world.land;
        for y in -3..=3 {
            let k = land.find(at + Vec2::Y * y as f32 * 0.6).unwrap();
            land.cells[k].tile = tile;
        }
        land.find(at).unwrap()
    }

    #[test]
    fn the_aim_sticks_to_what_the_spell_changes() {
        use crate::game::rules::land::Tile;
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        let k = wall(&mut g, Tile::Root);
        g.world.heroes[RUDEUS].dir = Vec2::X;
        // Fogo queima raiz: a marca aparece antes do pedido.
        let o = h.step(&mut g);
        let spot = o.spot[RUDEUS].expect("a raiz não entrou na mira");
        assert!((spot.x - g.world.land.spot(k).x).abs() < 0.7);
        // Terra não faz nada com ela.
        h.tap(&mut g, B::DPadRight);
        assert_eq!(h.step(&mut g).spot[RUDEUS], None);
        h.tap(&mut g, B::DPadLeft);
        // Quem dorme lá atrás não tira a raiz da mira. Quem luta por perto, sim.
        let at = g.world.heroes[RUDEUS].at;
        let id = g.world.spawn(Kind::Automaton, at + Vec2::new(6., 0.));
        let f = g.world.foe_mut(id).unwrap();
        (f.born, f.asleep) = (0., true);
        h.look(Vec2::X);
        assert!(h.read(&mut g).spot[RUDEUS].is_some());
        let f = g.world.foe_mut(id).unwrap();
        (f.at, f.asleep) = (at + Vec2::new(1.8, 0.), false);
        let o = h.read(&mut g);
        assert_eq!((o.spot[RUDEUS], o.on[RUDEUS]), (None, Some(Who::Foe(id))));
        g.world.foes.clear();
        h.look(Vec2::ZERO);
        h.tap(&mut g, B::DPadDown);
        for _ in 0..200 {
            h.step(&mut g);
        }
        assert!(g.world.land.cells[k].tile != Tile::Root || g.world.land.burning());
    }

    #[test]
    fn both_get_off_side_by_side() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        board(&mut g, true);
        h.tap(&mut g, B::West);
        let [a, b] = [RUDEUS, MINE].map(|i| g.world.heroes[i].at);
        assert!(a.distance(b) > 0.6, "{a} {b}");
    }

    #[test]
    fn in_the_chase_the_loose_aim_looks_back() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        board(&mut g, true);
        g.world.fleeing = true;
        let car = g.world.heroes[RUDEUS].at;
        let front = aim::front(&g, RUDEUS);
        let barrel = g.world.spawn(Kind::Barrel, car + front * 4.);
        let hunter = g.world.spawn(Kind::Automaton, car - front * 9.);
        for id in [barrel, hunter] {
            g.world.foe_mut(id).unwrap().born = 0.;
        }
        assert_eq!(h.read(&mut g).on[RUDEUS], Some(Who::Foe(hunter)));
        // Quem aponta para o barril acerta o barril.
        h.look(Vec2::new(front.x, -front.y));
        assert_eq!(h.read(&mut g).on[RUDEUS], Some(Who::Foe(barrel)));
    }

    #[test]
    fn a_held_shield_comes_back_after_the_ghost() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        h.press(B::LeftTrigger2);
        assert!(h.step(&mut g).guard);
        h.press(B::RightTrigger);
        h.step(&mut g);
        assert!(!h.step(&mut g).guard);
        h.release(B::RightTrigger);
        h.step(&mut g);
        assert_eq!(g.world.machines.len(), 1);
        assert!(h.step(&mut g).guard);

        // No teclado e no mouse é igual. E o clique que larga o fantasma não vira escudo.
        let mut g = game(false);
        let (mut keys, mut mouse) = (ButtonInput::default(), ButtonInput::default());
        let mut palm = Palm::default();
        let mut read = |g: &mut Game, keys: &mut ButtonInput<_>, mouse: &mut ButtonInput<_>| {
            let mut o = Orders {
                hammer: false,
                guard: false,
                ..g.orders
            };
            let flat = |v: Vec2| v;
            keyboard(keys, mouse, None, RUDEUS, g, &mut palm, &mut o, &flat, DT);
            keys.clear();
            mouse.clear();
            g.orders = o;
            g.handle_ghost();
            g.tick();
            o
        };
        mouse.press(MouseButton::Right);
        assert!(read(&mut g, &mut keys, &mut mouse).guard);
        keys.press(KeyCode::Digit1);
        read(&mut g, &mut keys, &mut mouse);
        assert!(g.ghost.is_some());
        assert!(!read(&mut g, &mut keys, &mut mouse).guard);
        keys.release(KeyCode::Digit1);
        read(&mut g, &mut keys, &mut mouse);
        assert!(read(&mut g, &mut keys, &mut mouse).guard);
        mouse.release(MouseButton::Right);
        read(&mut g, &mut keys, &mut mouse);
        keys.press(KeyCode::Digit3);
        read(&mut g, &mut keys, &mut mouse);
        mouse.press(MouseButton::Right);
        read(&mut g, &mut keys, &mut mouse);
        assert!(g.ghost.is_none());
        assert!(!read(&mut g, &mut keys, &mut mouse).guard);
    }

    #[test]
    fn a_barrel_does_not_turn_the_shield_nor_the_hammer() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        let at = g.world.heroes[RUDEUS].at;
        let id = g.world.spawn(Kind::Barrel, at - Vec2::X * 1.8);
        g.world.foe_mut(id).unwrap().born = 0.;
        g.world.heroes[RUDEUS].dir = Vec2::X;
        for b in [B::LeftTrigger2, B::RightTrigger2] {
            h.press(b);
            h.step(&mut g);
            assert!(g.world.heroes[RUDEUS].dir.x > 0.9, "{b:?}");
            h.release(b);
            h.step(&mut g);
        }
    }

    #[test]
    fn coming_back_to_a_hero_forgets_where_he_aimed() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        h.look(Vec2::X);
        h.step(&mut g);
        assert!(g.orders.aim[RUDEUS].is_some());
        // Troca com a alavanca ainda inclinada. Enquanto isso o parceiro se vira.
        h.tap(&mut g, B::North);
        h.look(Vec2::ZERO);
        g.world.heroes[RUDEUS].dir = Vec2::NEG_X;
        h.tap(&mut g, B::North);
        assert_eq!(g.who, RUDEUS);
        assert!(g.world.heroes[RUDEUS].dir.x < -0.9);
    }

    #[test]
    fn holding_the_seat_button_still_gets_on_and_off() {
        // A Mine não recolhe nada: segurar vale por um toque.
        let (mut g, mut h) = (game(false), Hand::new(MINE));
        board(&mut g, true);
        g.swap();
        let hold = |g: &mut Game, h: &mut Hand| {
            h.press(B::West);
            for _ in 0..40 {
                h.step(g);
            }
            h.release(B::West);
            h.step(g);
        };
        hold(&mut g, &mut h);
        assert!(g.world.heroes[MINE].ride.is_none() && !g.world.machines.is_empty());
        // E ninguém fica preso numa máquina que vai explodir.
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        let id = board(&mut g, true);
        g.world.machine_mut(id).unwrap().panic = 2.4;
        hold(&mut g, &mut h);
        assert!(g.world.heroes.iter().all(|h| h.ride.is_none()));
    }

    #[test]
    fn changing_the_ghost_skips_who_is_resting() {
        let (mut g, mut h) = (game(false), Hand::new(RUDEUS));
        g.kit.plans[1] = crate::game::rules::parts::cart();
        g.waits[0] = 4.;
        g.pick[RUDEUS] = 1;
        h.press(B::RightTrigger);
        h.step(&mut g);
        for want in [2, 1, 2] {
            h.press(B::LeftTrigger);
            h.step(&mut g);
            h.release(B::LeftTrigger);
            h.step(&mut g);
            assert_eq!(g.ghost.map(|x| x.slot), Some(want));
            assert_eq!(g.pick[RUDEUS], want);
        }
    }

    /// Uma área de verdade, sem inimigos, com a dupla em `at` (em blocos) virada para
    /// `to`. A Mine tem Dardo de Fogo na primeira magia e Dardo de Terra na segunda. Os
    /// primeiros `risen` trechos da estrada já subiram.
    fn place(area: usize, who: usize, at: Vec2, to: Vec2, risen: usize) -> (Game, Hand) {
        use crate::game::rules::spell::circle;
        let mut kit = Kit::arriving(area, Level::Normal);
        kit.circles[1] = circle(&[((1, 0), "dardo"), ((0, 1), "terra")]);
        let mut g = Game::new(kit, false);
        g.who = who;
        g.reread();
        g.hush();
        (g.scene, g.cast_wait, g.world.immortal) = (false, 0., true);
        g.world.foes.clear();
        for k in 0..risen {
            for i in g.world.land.within(rooms::stretch(k)).collect::<Vec<_>>() {
                g.world.land.risen(i);
            }
        }
        let spot = |p: Vec2| rooms::spot(area, p.x, p.y);
        let way = (spot(to) - spot(at)).normalize();
        // O parceiro vem atrás, onde houver chão.
        let back = [-way, Vec2::Y, Vec2::X, Vec2::NEG_X].map(|d| spot(at) + d * 1.4);
        let firm = |p: &Vec2| {
            g.world
                .land
                .find(*p)
                .is_some_and(|i| g.world.land.walkable(i))
        };
        assert!(firm(&spot(at)), "não há chão em {at}");
        let back = back.into_iter().find(firm).unwrap();
        for (i, p) in [(who, spot(at)), (1 - who, back)] {
            let y = g.world.land.floor(p, 99.);
            g.world.heroes[i].place(p, y);
            g.world.heroes[i].dir = way;
        }
        (g, Hand::new(who))
    }

    /// Lança com a Mine, ou pede com o Rudeus, e espera a magia chegar.
    fn fire(g: &mut Game, h: &mut Hand, slot: usize) {
        h.step(g);
        if h.who == MINE {
            h.tap(g, [B::RightTrigger2, B::LeftTrigger2][slot]);
        } else {
            // Com uma fala na tela, o mesmo botão só passaria a fala.
            g.hush();
            g.pick[MINE] = slot;
            h.tap(g, B::DPadDown);
        }
        for _ in 0..260 {
            h.step(g);
        }
    }

    #[test]
    fn loose_soil_rises_wherever_the_aim_marks_it() {
        let v = Vec2::new;
        // A estrada afundada: de frente, de lado, na ponta e longe da beirada. O fundo
        // nem sempre está à vista.
        for (k, at, to) in [
            (0, v(36., 13.6), v(36., 11.)),
            (0, v(36., 17.), v(36., 11.)),
            (0, v(33.6, 16.5), v(39., 12.)),
            (0, v(38.4, 16.5), v(33., 12.)),
            (1, v(33.6, 13.), v(39., 9.)),
            (1, v(36., 11.), v(36., 8.)),
            (2, v(38.4, 10.), v(33., 6.)),
        ] {
            for who in [RUDEUS, MINE] {
                let (mut g, mut h) = place(rooms::QUARRY, who, at, to, k);
                let up = |g: &Game, k| {
                    let land = &g.world.land;
                    let mut all = land.within(rooms::stretch(k));
                    all.any(|i| land.cells[i].soil.is_some_and(|s| s.since.is_some()))
                };
                assert!(!up(&g, k));
                fire(&mut g, &mut h, 1);
                assert!(up(&g, k), "herói {who}, trecho {k}, de {at} para {to}");
            }
        }
        // A escada da cava está na altura dos pés, e o Dardo não passa por cima dela.
        for (at, to) in [
            (v(28.9, 33.9), v(28., 36.)),
            (v(31.5, 36.), v(28., 37.)),
            (v(28.6, 34.8), v(27., 38.)),
        ] {
            for who in [RUDEUS, MINE] {
                let (mut g, mut h) = place(rooms::QUARRY, who, at, to, 0);
                fire(&mut g, &mut h, 1);
                let land = &g.world.land;
                let mut steps = land.within(rooms::steps());
                let up = steps.any(|i| land.cells[i].soil.is_some_and(|s| s.since.is_some()));
                assert!(up, "herói {who}, escada, de {at} para {to}");
            }
        }
    }

    #[test]
    fn the_marked_root_burns_past_the_low_stones() {
        for at in [Vec2::new(25.5, 41.5), Vec2::new(27.5, 39.5)] {
            for who in [RUDEUS, MINE] {
                let (mut g, mut h) = place(rooms::GATE, who, at, Vec2::new(19., 33.), 0);
                h.step(&mut g);
                assert!(who == MINE || g.orders.spot[RUDEUS].is_some());
                fire(&mut g, &mut h, 0);
                let burns = g.world.land.burning() || g.world.burned;
                assert!(burns, "herói {who} de {at}");
            }
        }
    }

    #[test]
    fn the_aim_does_not_hide_the_machine_beside() {
        // Uma máquina ao lado, e a mira solta num inimigo colado em outra, longe.
        for who in [RUDEUS, MINE] {
            let (mut g, mut h) = (game(false), Hand::new(who));
            g.who = who;
            let me = g.world.heroes[who].at;
            let car = |g: &mut Game, by: Vec2, slot| {
                let id = g.world.summon(&duo_cart(), me + by, 0., Some(slot), 0.);
                g.world.machine_mut(id.unwrap()).unwrap().phase = Phase::Live;
                id.unwrap()
            };
            let near = car(&mut g, Vec2::new(0., 2.2), 0);
            car(&mut g, Vec2::new(6., 0.), 1);
            let foe = g.world.spawn(Kind::Automaton, me + Vec2::new(6., 1.8));
            g.world.foe_mut(foe).unwrap().born = 0.;
            let o = h.step(&mut g);
            assert_eq!(o.on[who], Some(Who::Foe(foe)));
            assert_eq!(g.car_beside(who), Some(near));
            h.tap(&mut g, B::West);
            assert_eq!(g.world.heroes[who].ride, Some(near));
        }
    }

    #[test]
    fn ice_goes_to_the_hand_that_drinks() {
        use crate::game::rules::{Limb, boiler::Act, spell::circle};
        let mut g = game(false);
        g.who = MINE;
        g.kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
        g.reread();
        let me = g.world.heroes[MINE].at;
        let mut b = crate::game::rules::Boiler::new(&mut g.world, me + Vec2::X * 6., 0.);
        (b.act, b.t) = (Act::Drink, 1.5);
        assert!(b.sipping());
        let straw = b.hands[b.arm].part;
        g.world.boiler = Some(b);
        // O corpo está mais perto e mais de frente do que a mão na água.
        for f in g.world.foes.iter_mut().filter(|f| f.limb.is_some()) {
            f.born = 0.;
            let by = match f.limb {
                _ if f.id == straw => Vec2::new(3.4, 2.4),
                Some(Limb::Hand(_)) => Vec2::new(3., -1.),
                _ => Vec2::new(3.2, 0.),
            };
            f.at = me + by;
        }
        g.world.heroes[MINE].dir = Vec2::X;
        let on = |g: &Game, slot: usize| aim::cast(g, MINE, None, Vec2::X, &g.spells[slot]).on;
        assert_eq!(on(&g, 2), Some(Who::Foe(straw)));
        // Fogo ali não prende nada, e continua indo em quem está na frente.
        assert_ne!(on(&g, 0), Some(Who::Foe(straw)));
        // Sem beber, o gelo também.
        g.world.boiler.as_mut().unwrap().act = Act::Fire;
        assert_ne!(on(&g, 2), Some(Who::Foe(straw)));
    }

    #[test]
    fn a_held_arm_is_the_prize() {
        use crate::game::rules::{Limb, boiler::Act};
        let (mut g, mut h) = (game(false), Hand::new(MINE));
        g.who = MINE;
        let at = g.world.heroes[MINE].at;
        let mut boss = crate::game::rules::Boiler::new(&mut g.world, at + Vec2::Y * 9., 0.);
        (boss.act, boss.arm) = (Act::Held, 0);
        let arm = boss.hands[0].part;
        g.world.boiler = Some(boss);
        for f in &mut g.world.foes {
            f.born = 0.;
            f.at = at
                + match f.limb {
                    Some(Limb::Furnace) => Vec2::new(0., 5.),
                    _ if f.id == arm => Vec2::new(3., 5.),
                    _ => Vec2::new(0., 8.),
                };
        }
        assert_eq!(h.read(&mut g).on[MINE], Some(Who::Foe(arm)));
        // Tonta, a chance é a Fornalha.
        g.world.boiler.as_mut().unwrap().act = Act::Dizzy;
        g.orders.on[MINE] = None;
        let on = h.read(&mut g).on[MINE];
        let furnace = g.world.foes.iter().find(|f| f.limb == Some(Limb::Furnace));
        assert_eq!(on, furnace.map(|f| Who::Foe(f.id)));
    }
}
