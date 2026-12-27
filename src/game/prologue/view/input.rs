//! Teclado, mouse e controle viram [`Orders`]. O direcional segue a câmera, e a mira
//! é um raio: primeiro procura um corpo, depois o terreno.
use super::Stage;
use crate::game::{
    camera::MainCamera,
    prologue::game::{Game, Orders},
    rules::{
        MINE, RUDEUS, Who,
        land::{SCALE, Tile},
    },
};
use bevy::prelude::*;

/// Quem a mira pode pegar, e a que distância do raio, em passos.
fn body_at(g: &Game, ray: Ray3d, me: usize) -> Option<(Who, Vec3)> {
    let w = &g.world;
    let near = |p: Vec3, r: f32| {
        let to = p * SCALE - ray.origin;
        let along = to.dot(*ray.direction);
        let off = (to - *ray.direction * along).length() / SCALE;
        (off < r).then_some((off / r, along))
    };
    let mut best: Option<(f32, Who, Vec3)> = None;
    let mut offer = |score: Option<(f32, f32)>, who, p| {
        if let Some((s, _)) = score
            && best.as_ref().is_none_or(|b| s < b.0)
        {
            best = Some((s, who, p));
        }
    };
    for f in w.foes.iter().filter(|f| f.ready()) {
        // A Fornalha só entra na mira quando está à mostra.
        if let (Some(crate::game::rules::Limb::Furnace), Some(b)) = (f.limb, &w.boiler)
            && !b.exposed(w)
        {
            continue;
        }
        let p = f.chest();
        offer(near(p, f.r + 0.28), Who::Foe(f.id), p);
    }
    let i = 1 - me;
    let h = &w.heroes[i];
    if h.ride.is_none() && h.down <= 0. {
        let p = h.pos() + Vec3::Y * 0.75;
        offer(near(p, 0.42), Who::Hero(i), p);
    }
    for m in w.machines.iter().filter(|m| !w.fleeing || m.panic > 0.) {
        let p = m.pos() + Vec3::Y * 0.5;
        offer(near(p, m.radius * 0.8), Who::Machine(m.id), p);
    }
    best.map(|b| (b.1, b.2))
}

/// Primeiro ponto do terreno que o raio toca, em passos.
fn ground_at(g: &Game, ray: Ray3d) -> Option<Vec3> {
    let land = &g.world.land;
    let mut t = 6.;
    while t < 110. {
        let p = ray.get_point(t);
        let q = p / SCALE;
        if let Some(c) = land.cell(q.xz()) {
            let deck = c.deck.map(|d| d * SCALE);
            // A pedra em pé se mira pelo corpo inteiro.
            let top = match c.tile {
                Tile::Leaning => c.barrier(),
                _ => c.top,
            };
            if p.y <= top * SCALE || deck.is_some_and(|d| p.y <= d && p.y > d - 0.5) {
                return Some(q);
            }
        }
        if p.y < -14. {
            break;
        }
        t += 0.08;
    }
    // No abismo, vale a altura de quem mira.
    let feet = g.world.heroes[g.who].feet() * SCALE;
    let k = (feet - ray.origin.y) / ray.direction.y;
    (k > 0.).then(|| ray.get_point(k) / SCALE)
}

pub fn read(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    window: Option<Single<&Window>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut stage: ResMut<Stage>,
    mut healing: Local<f32>,
    mut slot: Local<Option<usize>>,
    time: Res<Time<Real>>,
) {
    use KeyCode::*;
    let wants = keys.pressed(KeyQ)
        || pads.iter().enumerate().any(|(i, p)| {
            // O Rudeus olha com Y. A Mine, que lança com Y, olha com RB.
            let mine = if stage.game().coop {
                i == 0
            } else {
                stage.game().who == MINE
            };
            p.pressed(if mine {
                GamepadButton::RightTrigger
            } else {
                GamepadButton::North
            })
        });
    let wants = wants && !stage.halted;
    if stage.see != wants {
        stage.see = wants;
    }
    if stage.halted || stage.driven() {
        return;
    }
    let mut g = stage.game();
    let (coop, who) = (g.coop, g.who);
    let turn = Vec2::from_angle(-stage.turn);
    let ground = |axis: Vec2| turn.rotate(Vec2::new(axis.x, -axis.y));
    let held = |a: KeyCode, b: KeyCode| f32::from(keys.pressed(a)) - f32::from(keys.pressed(b));
    let axis = Vec2::new(held(KeyD, KeyA), held(KeyW, KeyS)).clamp_length_max(1.);

    // Com um jogador, o teclado é de quem ele controla. A dois, é do Rudeus.
    let me = if coop { RUDEUS } else { who };
    let mut o: Orders = g.orders;
    o.walk = [Vec2::ZERO; 2];
    o.cast = [false; 4];
    o.hammer = false;
    o.guard = false;
    o.own = keys.pressed(ShiftLeft);
    o.walk[me] = ground(axis);

    // ---------- mira ----------
    let ray = window
        .as_ref()
        .and_then(|w| w.cursor_position())
        .and_then(|c| camera.0.viewport_to_world(camera.1, c).ok());
    if let Some(ray) = ray {
        let on = body_at(&g, ray, me);
        o.on[me] = on.map(|b| b.0);
        o.aim[me] = on.map(|b| b.1).or_else(|| ground_at(&g, ray));
    }

    // ---------- comum ----------
    let tap = |k: KeyCode| keys.just_pressed(k);
    o.dodge[me] |= tap(Space);
    o.swap |= tap(KeyF);
    o.mount[me] |= tap(KeyE) && me == RUDEUS || tap(KeyC) && me == MINE;
    o.recall |= tap(KeyG);
    if tap(Enter) || pads.iter().any(|p| p.just_pressed(GamepadButton::West)) {
        g.skip();
    }
    // Um toque cura quem aperta. Segurar cura o outro.
    if keys.pressed(KeyH) {
        let before = *healing;
        *healing += time.delta_secs();
        if before < 0.35 && *healing >= 0.35 {
            o.heal_ally[me] = true;
        }
    } else {
        o.heal[me] |= *healing > 0. && *healing < 0.35;
        *healing = 0.;
    }

    // ---------- máquinas ----------
    let numbers = [Digit1, Digit2, Digit3, Digit4];
    let builds = me == RUDEUS || !coop;
    if let Some(i) = numbers.iter().position(|k| tap(*k)).filter(|_| builds) {
        o.hold = Some(i);
        *slot = Some(i);
    }
    if let Some(i) = *slot
        && keys.just_released(numbers[i])
    {
        o.release = true;
        *slot = None;
    }
    let ghost = g.ghost.is_some();
    o.spin |= tap(KeyR) && ghost;
    o.cancel |= ghost && (mouse.just_pressed(MouseButton::Right) || tap(Escape));

    // ---------- golpes e magias ----------
    let (left, right) = (
        mouse.pressed(MouseButton::Left),
        mouse.pressed(MouseButton::Right),
    );
    let riding = g.rider_casts();
    if me == RUDEUS && !riding {
        o.hammer = left && !ghost;
        o.guard = right && !ghost;
        for (i, k) in [KeyZ, KeyX, KeyC, KeyV].into_iter().enumerate() {
            o.ask[i] |= tap(k) && !coop;
        }
    } else if !ghost {
        // A Mine, ou os dois no carro: os cliques são magia.
        o.cast = [
            left || keys.pressed(KeyZ),
            right || keys.pressed(KeyX),
            me == MINE && keys.pressed(KeyE) || me == RUDEUS && keys.pressed(KeyC),
            keys.pressed(KeyR) || keys.pressed(KeyV),
        ];
    }

    // ---------- controle ----------
    let pad_who = if coop { MINE } else { me };
    if let Some(pad) = pads.iter().next() {
        gamepad(pad, pad_who, riding, &mut o, &g, &ground);
    }
    if coop && let Some(pad) = pads.iter().nth(1) {
        gamepad(pad, RUDEUS, riding, &mut o, &g, &ground);
    }
    #[cfg(feature = "lab")]
    {
        o.hammer |= stage.pound;
    }
    g.orders = o;
}

/// O mesmo mapa da proposta da HUD: RT bate, LT protege, A esquiva, os quatro
/// lados chamam máquina ou lançam magia.
fn gamepad(
    pad: &Gamepad,
    i: usize,
    riding: bool,
    o: &mut Orders,
    g: &Game,
    ground: &impl Fn(Vec2) -> Vec2,
) {
    use GamepadButton as B;
    let walk = pad.left_stick();
    if walk.length() > 0.18 {
        o.walk[i] = ground(walk.clamp_length_max(1.));
    }
    let me = &g.world.heroes[i];
    let look = pad.right_stick();
    if look.length() > 0.3 {
        // Mira ajudada: o inimigo mais perto da direção apontada.
        let dir = ground(look).normalize();
        let found = g
            .world
            .foes
            .iter()
            .filter(|f| f.ready())
            .filter_map(|f| {
                let to = f.at - me.at;
                let d = to.length();
                let off = dir.dot(to / d.max(0.01));
                (d < 13. && off > 0.9).then_some((d * (1.6 - off), f))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        o.on[i] = found.map(|f| Who::Foe(f.1.id));
        let far = me.at + dir * 5.;
        o.aim[i] = Some(found.map_or(Vec3::new(far.x, me.feet(), far.y), |f| f.1.chest()));
    }
    let tap = |b: B| pad.just_pressed(b);
    o.dodge[i] |= tap(B::South);
    o.mount[i] |= tap(B::RightThumb);
    o.heal[i] |= tap(B::LeftThumb);
    o.swap |= tap(B::LeftTrigger);
    if i == RUDEUS && !riding {
        o.hammer |= pad.pressed(B::RightTrigger2);
        o.guard |= pad.pressed(B::LeftTrigger2);
        o.recall |= tap(B::East);
        let ghost = g.ghost.is_some();
        o.spin |= ghost && tap(B::RightTrigger);
        o.cancel |= ghost && tap(B::LeftTrigger2);
        let ask = pad.pressed(B::RightTrigger) && !ghost;
        let sides = [B::DPadLeft, B::DPadUp, B::DPadRight, B::DPadDown];
        for (k, b) in sides.into_iter().enumerate() {
            if ask {
                o.ask[k] |= tap(b);
            } else if tap(b) {
                o.hold = Some(k);
            } else if pad.just_released(b) {
                o.release = true;
            }
        }
    } else {
        let all = [B::RightTrigger2, B::LeftTrigger2, B::East, B::North];
        for (k, b) in all.into_iter().enumerate() {
            o.cast[k] |= pad.pressed(b);
        }
    }
}
