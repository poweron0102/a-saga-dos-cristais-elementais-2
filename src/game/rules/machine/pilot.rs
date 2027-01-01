//! Como pensa a máquina sem piloto: escolhe um inimigo e fica nele, procura um caminho
//! em que ela cabe, para e vira no lugar quando o alvo está ao lado, e em paz anda atrás
//! da dupla. Dá ré só quando travou.
use super::*;
use std::f32::consts::PI;

/// Até que distância da dupla ela persegue alguém.
const LEASH: f32 = 15.;
/// Em paz, de longe assim ela vem, e de perto assim ela para.
const COME: f32 = 5.2;
const STAY: f32 = 3.2;
/// De quanto em quanto tempo ela repensa o alvo e o caminho.
const THINK: f32 = 0.25;

/// O que ela guarda de um passo para o outro.
#[derive(Clone, Debug, Default)]
pub(super) struct Mind {
    prey: Option<u32>,
    /// Caminho até o destino, a partir dela.
    trail: Vec<Vec2>,
    think: f32,
    /// Em paz: está indo até a dupla.
    coming: bool,
    /// Há quanto tempo quer andar e não anda.
    stuck: f32,
    /// Ré que falta.
    back: f32,
    /// O mais perto que chegou do alvo, e há quanto tempo não melhora.
    best: f32,
    idle: f32,
    /// Para que lado desviou por último.
    lean: f32,
}

/// O tamanho dela para quem dirige, com a arma para a frente.
struct Body {
    half: f32,
    nose: f32,
    tail: f32,
    /// A única arma é a de trás: ela ataca de ré.
    astern: bool,
    /// Quanto a arma fica para o lado.
    offset: f32,
}

impl Body {
    fn of(m: &Machine) -> Self {
        let most = |f: fn(&Block) -> f32| m.blocks.iter().map(f).fold(0., f32::max);
        let tips: Vec<Vec2> = m
            .blocks
            .iter()
            .filter(|b| b.part.melee())
            .map(|b| {
                let s = SIDES[b.face as usize];
                b.local + Vec2::new(s[0] as f32, s[2] as f32) * 0.42
            })
            .collect();
        let astern = !tips.is_empty() && tips.iter().all(|t| t.y > 0.3 && t.x.abs() < t.y);
        // Uma arma que sai pela ponta serve sem desviar nada.
        let ahead = tips.iter().any(|t| t.x.abs() < t.y.abs());
        let side = tips
            .iter()
            .map(|t| t.x)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let (front, rear) = (most(|b| -b.local.y), most(|b| b.local.y));
        Self {
            half: most(|b| b.local.x.abs()) + 0.16,
            nose: if astern { rear } else { front } + 0.33,
            tail: if astern { front } else { rear } + 0.33,
            astern,
            offset: side.filter(|_| !ahead).unwrap_or(0.),
        }
    }
}

impl World {
    /// Motor e direção de quem anda sozinha.
    pub(super) fn hunt_foes(&mut self, k: usize, dt: f32) -> (f32, f32) {
        let mind = &self.machines[k].mind;
        if mind.think <= dt || mind.prey.is_some() && self.quarry(k).is_none() {
            self.ponder(k);
        } else {
            self.machines[k].mind.think -= dt;
        }
        let m = &self.machines[k];
        let (at, feet, speed) = (m.at, m.ground, m.vel.length());
        let body = Body::of(m);
        let (goal, r) = match self.quarry(k) {
            Some(f) => {
                // Mira onde ele vai estar.
                let lead = (f.at.distance(at) / 7.).min(0.35);
                (f.at + f.vel.clamp_length_max(4.) * lead, Some(f.r))
            }
            None if m.mind.coming => (self.home().0, None),
            None => {
                let mind = &mut self.machines[k].mind;
                (mind.stuck, mind.back) = (0., 0.);
                return (0., 0.);
            }
        };
        let far = goal.distance(at);
        let direct = self.land.lane(at, feet, goal, body.half).0 >= far - r.unwrap_or(0.) - 0.5;
        let aim = if direct {
            goal
        } else {
            let clear = |p: &&Vec2| {
                let d = p.distance(at);
                self.land.lane(at, feet, **p, body.half).0 >= d - 0.05
            };
            let trail = &m.mind.trail;
            trail
                .iter()
                .rev()
                .step_by(2)
                .find(clear)
                .or_else(|| trail.iter().find(|p| p.distance(at) > 1.))
                .copied()
                .unwrap_or(goal)
        };
        let reach = aim.distance(at);
        let mut want = angle_of(aim - at);
        if direct && body.offset != 0. {
            // A arma é do lado: passa raspando, em vez de bater de frente.
            let x = body.offset.clamp(-0.9 * reach, 0.9 * reach);
            want -= angle_of(Vec2::new(x, -(reach * reach - x * x).sqrt()));
        }
        let need = reach.min(body.nose + 0.9 + speed * 0.5);
        let (want, lean) = self.swerve(k, want, need, &body, r.map(|r| far - r));

        let nose = if body.astern { m.angle + PI } else { m.angle };
        let front = facing(nose);
        let off = gap(want, nose);
        let helm = (off * 2.8 - m.spin * 0.14).clamp(-1., 1.);
        // Alvo dentro da curva dela: para e vira no lugar, em vez de ficar rodeando.
        let tight = reach < body.nose + 1.7;
        let mut gas = match off.abs() {
            a if a > 1.5 || tight && a > 0.55 => 0.,
            a => (1.15 - a * 0.8).min(1.),
        };
        if r.is_none() {
            gas *= (far / 9.).clamp(0.45, 1.);
        }
        // Freia antes do buraco. Parede ela encosta devagar.
        let along = m.vel.dot(front);
        let look = body.nose + 0.3 + along.max(0.) * 0.45;
        let (free, wall) = self.land.lane(at, feet, at + front * look, body.half * 0.9);
        if free < look - 0.01 {
            let room = free - body.nose;
            let cap = if wall {
                1. + room.max(0.) * 4.
            } else {
                room.max(0.) * 3.
            };
            gas = gas.min(cap / m.speed.max(0.1));
            if along > cap + 0.6 {
                gas = -0.6;
            }
        }
        let rear = self
            .land
            .lane(at, feet, at - front * (body.tail + 0.5), body.half * 0.9);
        let cutting = m.blocks.iter().any(|b| b.cutting);
        let wants = gas > 0.2;

        let mind = &mut self.machines[k].mind;
        mind.lean = lean;
        mind.stuck = if wants && speed < 0.3 && !cutting {
            mind.stuck + dt
        } else {
            (mind.stuck - dt * 2.).max(0.)
        };
        // De longe ele ainda está indo; só conta como parado quem já chegou e não acerta.
        if cutting || far > body.nose + 2.5 || far < mind.best - 0.3 {
            mind.best = far;
            mind.idle = 0.;
        } else {
            mind.idle += dt;
        }
        // Travou, ou está há um tempo no alvo sem acertar: recua e vem de novo.
        if mind.back <= 0. && (mind.stuck > 0.7 || r.is_some() && mind.idle > 2.6) {
            mind.back = 0.55;
            mind.stuck = 0.;
            mind.idle = 0.;
            mind.best = f32::MAX;
            mind.think = 0.;
        }
        if mind.back > 0. {
            mind.back -= dt;
            gas = if rear.0 >= body.tail + 0.45 { -0.7 } else { 0. };
        }
        (if body.astern { -gas } else { gas }, helm)
    }

    /// O inimigo que ela escolheu, se ainda estiver de pé.
    fn quarry(&self, k: usize) -> Option<&Foe> {
        let id = self.machines[k].mind.prey?;
        self.foe(id).filter(|f| f.fights())
    }

    /// Com quem ela anda: o Rudeus, ou a Mine se ele caiu.
    fn home(&self) -> (Vec2, f32) {
        let h = self.heroes.iter().find(|h| h.down <= 0.);
        let h = h.unwrap_or(&self.heroes[RUDEUS]);
        (h.at, h.feet())
    }

    /// O rumo livre mais perto do que ela quer, sem passar por cima da dupla, de outra
    /// máquina nem de barril. `prey` é a distância do alvo: o que está atrás dele não conta.
    fn swerve(&self, k: usize, want: f32, need: f32, body: &Body, prey: Option<f32>) -> (f32, f32) {
        let m = &self.machines[k];
        let heroes = self.heroes.iter().filter(|h| h.ride.is_none());
        let people = heroes.map(|h| (h.at, 0.35));
        let barrels = self
            .foes
            .iter()
            .filter(|f| f.kind == Kind::Barrel && f.ready())
            .map(|f| (f.at, f.r + 0.5));
        let others = self
            .machines
            .iter()
            .filter(|o| o.id != m.id)
            .map(|o| (o.at, o.radius * 0.8));
        let end = prey.unwrap_or(f32::MAX).min(need + 0.6);
        let bodies: Vec<(Vec2, f32)> = people
            .chain(barrels)
            .chain(others)
            .map(|(p, r)| (p - m.at, r + body.half))
            .filter(|(to, r)| to.length() - r < end)
            .collect();
        let free = |a: f32| {
            let dir = facing(a);
            let land = self
                .land
                .lane(m.at, m.ground, m.at + dir * need, body.half)
                .0;
            bodies
                .iter()
                .filter(|(to, r)| {
                    let along = to.dot(dir);
                    along > 0. && along - r < end && to.perp_dot(dir).abs() < *r
                })
                .map(|(to, _)| (to.dot(dir) - 0.4).max(0.))
                .fold(land, f32::min)
        };
        let here = free(want);
        // Encostada no alvo, o resto do caminho não importa.
        if here >= need - 0.05 || prey.is_some_and(|d| d < body.nose + 0.5) {
            return (want, 0.);
        }
        let lean = if m.mind.lean == 0. { 1. } else { m.mind.lean };
        let mut best = (here, want, 0.);
        for n in 1..=5 {
            for side in [lean, -lean] {
                let a = want + side * n as f32 * 0.3;
                let d = free(a);
                if d >= need - 0.05 {
                    return (a, side);
                }
                if d > best.0 + 0.3 {
                    best = (d, a, side);
                }
            }
        }
        (best.1, best.2)
    }

    /// Escolhe o alvo e o caminho. Só vale quem ela alcança sem cair nem entalar.
    fn ponder(&mut self, k: usize) {
        let m = &self.machines[k];
        let (at, feet, front) = (m.at, m.ground, facing(m.angle));
        let (home, home_feet) = self.home();
        let away = at.distance(home);
        let coming = away > if m.mind.coming { STAY } else { COME };
        let old = m.mind.prey;
        // Cansou deste: se houver outro, vai nele.
        let tired = m.mind.best == f32::MAX && m.mind.back > 0.;
        let seen: Vec<&Foe> = self
            .foes
            .iter()
            .filter(|f| {
                let d = f.at.distance(at);
                f.fights() && f.ready() && d < SIGHT && (f.at.distance(home) < LEASH || d < 4.)
            })
            .collect();
        let mut next = (None, vec![]);
        if !seen.is_empty() || coming && away < REACH {
            let span = Rect::from_center_half_size(at, Vec2::splat(SIGHT + 2.));
            let span = if seen.is_empty() {
                span.union(Rect::from_corners(at, home).inflate(8.))
            } else {
                span
            };
            let land = &self.land;
            let half = Body::of(m).half;
            let ring = ((half / CELL - 0.35).ceil() as i32).clamp(1, 2);
            // Uma máquina precisa de chão firme e no mesmo nível para cada lado.
            let wide = |i: usize| {
                let (a, b) = land.column(i);
                let top = land.cells[i].top;
                let holds = |i: usize| {
                    land.steady(i) && !land.solid(i) && (land.cells[i].top - top).abs() <= CURB
                };
                (-ring..=ring)
                    .all(|x| (-ring..=ring).all(|y| land.index(a + x, b + y).is_some_and(holds)))
            };
            let round = (-2..=2).flat_map(|x| (-2..=2).map(move |y| Vec2::new(x as f32, y as f32)));
            let from = round
                .map(|q| at + q * CELL)
                .filter(|q| land.smooth(at, feet, *q))
                .map(|q| (q, feet))
                .collect::<Vec<_>>();
            let field = land.field(
                land.area(span),
                std::iter::once((at, feet)).chain(from),
                wide,
                CURB,
                false,
            );
            let best = seen
                .iter()
                .filter_map(|f| {
                    let (d, i) = land.doorstep(&field, f.at, f.feet())?;
                    let to = f.at - at;
                    let spin = front.angle_to(to).abs();
                    let mut cost = d * CELL + spin * 0.9 + f.at.distance(home) * 0.25;
                    if old == Some(f.id) {
                        cost += if tired { 6. } else { -3.5 };
                    }
                    Some((cost, f.id, i))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let goal = match best {
                Some((_, id, i)) => Some((Some(id), i)),
                None if coming => land
                    .doorstep(&field, home, home_feet)
                    .map(|(_, i)| (None, i)),
                None => None,
            };
            if let Some((prey, i)) = goal {
                let mut trail = vec![land.spot(i)];
                let mut y = land.cells[i].top;
                while let Some(p) = land.descend(&field, trail[trail.len() - 1], y) {
                    y = land.floor(p, y + CURB);
                    trail.push(p);
                    if trail.len() > 150 {
                        break;
                    }
                }
                trail.reverse();
                next = (prey, trail);
            }
        }
        let mind = &mut self.machines[k].mind;
        mind.think = THINK;
        // Sem caminho até a dupla, espera onde está.
        mind.coming = coming && next.0.is_none() && !next.1.is_empty();
        if next.0 != old {
            (mind.best, mind.idle) = (f32::MAX, 0.);
        }
        (mind.prey, mind.trail) = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parts::{BACK, RIGHT};

    /// O rastro de uma máquina sozinha, para medir se ela anda com propósito.
    #[derive(Default, Debug)]
    struct Track {
        secs: f32,
        /// Voltas completas que deu, somando os dois lados.
        turns: f32,
        /// Vezes em que trocou de marcha.
        shifts: u32,
        gear: f32,
    }
    impl Track {
        fn note(&mut self, m: &Machine) {
            self.secs += TICK;
            self.turns += m.spin.abs() * TICK / std::f32::consts::TAU;
            let along = m.vel.dot(facing(m.angle));
            if along.abs() > 0.5 {
                self.shifts += u32::from(self.gear * along < 0.);
                self.gear = along.signum();
            }
        }
    }

    /// Um pátio com pilares e um buraco, com a dupla parada no sul.
    fn yard(luck: u32) -> World {
        let mut rows = vec![format!("#{}#", ".".repeat(28)); 22];
        (rows[0], rows[21]) = ("#".repeat(30), "#".repeat(30));
        for (x, y, what) in [
            (6, 4, "##"),
            (21, 4, "##"),
            (14, 8, "##"),
            (6, 13, "##"),
            (21, 13, "   "),
        ] {
            for row in &mut rows[y..y + 2] {
                row.replace_range(x..x + what.len(), what);
            }
        }
        rows[18].replace_range(14..17, "r.m");
        let flat = vec!["-".repeat(30); rows.len()];
        let mut w = World::new(Land::new(&rows, &flat), Rigor::EASY);
        w.rng = Rng::new(luck);
        w.immortal = true;
        w
    }
    fn call(w: &mut World, plan: &Plan) -> u32 {
        let at = w.heroes[RUDEUS].at - Vec2::Y * 2.;
        w.summon(plan, at, 0., Some(0), 0.).unwrap()
    }
    /// Solta seis inimigos e deixa só a máquina lutar.
    fn clean(plan: &Plan, luck: u32) -> Track {
        let mut w = yard(luck * 7919);
        let id = call(&mut w, plan);
        use Kind::*;
        for (n, kind) in [Rat, Rat, Automaton, Rat, Automaton, Thrower]
            .into_iter()
            .enumerate()
        {
            w.spawn(kind, Vec2::new(4. + 4.4 * n as f32, 2.5) * CELL);
        }
        let mut track = Track::default();
        while w.living() > 0 {
            w.step(TICK);
            w.cues.clear();
            track.note(w.machine(id).expect("caiu no buraco"));
            assert!(track.secs < 45., "{luck}: sobraram {}", w.living());
        }
        track
    }

    #[test]
    fn sozinha_ela_limpa_o_patio_sem_rodopiar() {
        for luck in 1..=8 {
            let t = clean(&parts::saw_cart(), luck);
            assert!(
                t.secs < 20. && t.turns < 6. && t.shifts < 5,
                "{luck}: {t:?}"
            );
        }
    }

    #[test]
    fn a_arma_de_lado_e_a_de_tras_tambem_acertam() {
        let base = [
            (CORE, FRONT, Part::Block, None),
            (CORE, RIGHT, Part::Wheel, None),
            ([0, 0, -1], RIGHT, Part::Wheel, None),
        ];
        let long = [
            (CORE, FRONT, Part::Block, None),
            (CORE, BACK, Part::Block, None),
            ([0, 0, -1], RIGHT, Part::Wheel, None),
            ([0, 0, 1], RIGHT, Part::Wheel, None),
            (CORE, RIGHT, Part::Saw, None),
        ];
        let rear = [&base[..], &[(CORE, BACK, Part::Saw, None)]].concat();
        for plan in [Plan::build(&rear), Plan::build(&long)] {
            for luck in 1..=3 {
                let t = clean(&plan, luck);
                assert!(
                    t.secs < 35. && t.turns < 8. && t.shifts < 12,
                    "{luck}: {t:?}"
                );
            }
        }
    }

    /// Anda com a dupla e devolve a distância no fim.
    fn stroll(w: &mut World, id: u32, legs: &[(Vec2, f32)], track: &mut Track) -> f32 {
        for &(dir, secs) in legs {
            for _ in 0..(secs / TICK) as u32 {
                for h in &mut w.heroes {
                    h.walk = dir;
                }
                w.step(TICK);
                w.cues.clear();
                track.note(w.machine(id).expect("caiu"));
            }
        }
        w.machine(id).unwrap().at.distance(w.heroes[RUDEUS].at)
    }

    #[test]
    fn em_paz_ela_acompanha_a_dupla_e_sossega() {
        let mut w = yard(5);
        let id = call(&mut w, &parts::saw_cart());
        let mut t = Track::default();
        let legs = [
            (Vec2::NEG_X, 3.),
            (Vec2::NEG_Y, 3.),
            (Vec2::ZERO, 2.),
            (Vec2::X, 3.),
            (Vec2::Y, 1.5),
            (Vec2::ZERO, 3.),
        ];
        let end = stroll(&mut w, id, &legs, &mut t);
        assert!(
            end < COME + 0.1 && t.turns < 3. && t.shifts == 0,
            "{end} {t:?}"
        );
        let still = w.machine(id).unwrap().clone();
        stroll(&mut w, id, &[(Vec2::ZERO, 2.)], &mut t);
        let m = w.machine(id).unwrap();
        assert!(m.at.distance(still.at) < 0.05 && gap(m.angle, still.angle).abs() < 0.05);
    }

    #[test]
    fn ela_sobe_a_escada_e_nao_se_joga_do_barranco() {
        let mut plan = vec![format!("#{}#", ".".repeat(32)); 12];
        (plan[0], plan[11]) = ("#".repeat(34), "#".repeat(34));
        plan[5].replace_range(4..7, "r.m");
        // Um degrau de meia laje a cada três casas, e no fim um barranco alto.
        let row: String = (0..34)
            .map(|x| match x {
                0..10 => '0',
                10..13 => '1',
                13..16 => '2',
                16..26 => '3',
                _ => '0',
            })
            .collect();
        let mut w = World::new(Land::new(&plan, &vec![row; 12]), Rigor::EASY);
        w.immortal = true;
        let at = w.heroes[RUDEUS].at + Vec2::new(1., 1.5);
        let id = w.summon(&parts::saw_cart(), at, 0., Some(0), 0.).unwrap();
        let mut t = Track::default();
        while w.heroes[RUDEUS].at.x < 24. * CELL {
            stroll(&mut w, id, &[(Vec2::X, 0.1)], &mut t);
            assert!(t.secs < 9.);
        }
        let end = stroll(&mut w, id, &[(Vec2::ZERO, 3.)], &mut t);
        let high = w.machine(id).unwrap().ground;
        assert!(end < COME + 0.1 && high > 0.9, "{end} {high} {t:?}");
        // A dupla pula lá embaixo. Ela não tem como voltar, e espera.
        stroll(&mut w, id, &[(Vec2::X, 2.), (Vec2::ZERO, 2.)], &mut t);
        assert!(w.heroes[RUDEUS].ground < 0.1);
        assert!(w.machine(id).unwrap().ground > 0.9 && t.shifts < 3, "{t:?}");
    }
}
