//! Magia em campo: as formas voam, tocam corpos e blocos e soltam o que vem
//! depois. O prólogo entrega Dardo, Sopro e Onda; as outras formas chegam com os
//! setores e até lá não saem do círculo.
use super::*;
use spell::{Form, Glyph, Trigger};
use std::collections::HashSet;

/// De onde uma forma sai.
#[derive(Clone)]
pub struct Origin {
    pub(super) at: Vec2,
    /// Altura absoluta da saída.
    pub(super) y: f32,
    pub(super) dir: Vec2,
    /// Ponto mirado. Com `sure`, a forma sobe ou desce até ele.
    pub(super) aim: Vec3,
    pub(super) sure: bool,
    /// O ponto mirado está embaixo de uma beirada: o Dardo passa por cima dela e
    /// mergulha.
    pub(super) dive: bool,
    pub(super) owner: Who,
    /// Quantos gatilhos já passaram.
    pub(super) depth: u8,
    pub(super) force: f32,
    /// A mira está em cima do Rudeus.
    pub(super) ally: bool,
    pub(super) skip: Option<Who>,
    pub(super) host: Option<Who>,
    pub(super) spell: Arc<Spell>,
    /// Número do lançamento, para um Relicário não engolir duas vezes.
    pub(super) lance: u32,
    /// A Mine lançou por conta própria.
    pub(super) loose: bool,
    pub(super) from_machine: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Dart {
        speed: f32,
        left: f32,
        r: f32,
        area: f32,
        bounces: i32,
        pierce: bool,
        gone: f32,
        /// Quanto sobe por passo andado. Sem isso, acompanha o chão.
        rise: Option<f32>,
        cell: Option<usize>,
    },
    Breath {
        lasts: f32,
        reach: f32,
        half: f32,
        pierce: bool,
        push: f32,
        follows: bool,
    },
    Wave {
        lasts: f32,
        reach: f32,
    },
}

#[derive(Clone)]
pub struct Cast {
    pub id: u32,
    pub node: Arc<Node>,
    pub(super) origin: Origin,
    pub shape: Shape,
    pub force: f32,
    pub t: f32,
    pub at: Vec2,
    pub y: f32,
    pub dir: Vec2,
    pulse: f32,
    touched: Vec<Who>,
    cells: HashSet<usize>,
}

impl Cast {
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.y, self.at.y)
    }
    fn effect(&self) -> Effect {
        self.node.effect
    }
    /// Saiu direto da mão da Mine, e não de outra forma nem de uma máquina?
    pub fn by_hand(&self) -> bool {
        self.origin.owner == Who::Hero(MINE) && self.origin.depth == 0
    }
    /// A que distância da saída fica o ponto mirado.
    pub fn aimed(&self) -> f32 {
        self.origin.aim.xz().distance(self.origin.at)
    }
    /// A forma encosta em quem a lançou?
    fn spares(&self, who: Who) -> bool {
        who == self.origin.owner && self.origin.depth == 0
    }
}

/// Quanto o Dardo desce por passo quando mergulha por cima de uma beirada.
pub const DIVE: f32 = 3.;

/// Diferença de altura que Sopro e Onda ainda alcançam.
fn within(rise: f32) -> bool {
    (-1.7..1.7).contains(&rise)
}

pub(super) fn conjure(w: &mut World, spell: &Arc<Spell>, aim: Vec3, on: Option<Who>, loose: bool) {
    let Some(first) = spell.first().cloned() else {
        return;
    };
    let h = &w.heroes[MINE];
    let (at, feet, ride) = (h.at, h.feet(), h.ride);
    let to = aim.xz() - at;
    let dir = if to.length() > 0.05 { unit(to) } else { h.dir };
    let hand = Vec3::new(at.x, feet + EYE, at.y);
    w.heroes[MINE].dir = dir;
    w.spells += 1;
    if !loose {
        w.asked = w.time;
    }
    w.cue(Cue::Conjure(hand, first.effect));
    let machine = match on {
        Some(Who::Machine(id) | Who::Piece(id, _)) => Some(id),
        _ => None,
    };
    if let Some(id) = machine {
        let filled = w.machine(id).is_some_and(|m| m.holds(Part::Reliquary));
        // Da carona, mirar na própria máquina tempera as armas dela.
        if filled || ride == Some(id) {
            w.temper(id, first.effect, dir);
            if filled {
                w.swallow(id, spell, w.spells, true);
            }
            return;
        }
    }
    // Sem alvo, um ponto do chão bem mais alto ou mais baixo também vale.
    let rise = aim.y - feet;
    // O bloco mirado não tapa a si mesmo.
    let goal = w.land.find(aim.xz()).filter(|&i| w.land.solid(i));
    let seen =
        w.land.clear(hand, aim + Vec3::Y * 0.4) || goal.is_some_and(|i| w.land.reaches(hand, i));
    let sure = on.is_some() || rise.abs() > STEP * 0.6 && seen;
    let dive = !sure && rise < -STEP * 0.6;
    let aim = if on.is_none() {
        aim + Vec3::Y * 0.4
    } else {
        aim
    };
    let origin = Origin {
        at,
        y: hand.y,
        dir,
        aim,
        sure,
        dive,
        owner: Who::Hero(MINE),
        depth: 0,
        force: 1.,
        ally: on == Some(Who::Hero(RUDEUS)) || w.heroes[RUDEUS].at.distance(aim.xz()) < 0.75,
        skip: None,
        host: None,
        spell: spell.clone(),
        lance: w.spells,
        loose,
        from_machine: false,
    };
    for root in &spell.roots {
        w.release(root, &origin, false);
    }
}

impl World {
    pub(super) fn release(&mut self, node: &Arc<Node>, o: &Origin, repeated: bool) {
        if self.casts.len() > 150 {
            return;
        }
        let has = |g| node.glyphs.has(g);
        let wide = has(Glyph::Enlarge);
        let fan = |n: bool, a: f32| if n { vec![-a, 0., a] } else { vec![0.] };
        let split = has(Glyph::Split);
        let mut out: Vec<(Shape, Vec2, Vec2)> = vec![];
        match node.form {
            Form::Dart => {
                for a in fan(split, if o.depth > 0 { 2.09 } else { 0.28 }) {
                    let dir = turn(o.dir, a);
                    let ahead = if o.depth > 0 { 0. } else { 0.35 };
                    let far = o.aim.xz().distance(o.at).max(0.6);
                    out.push((
                        Shape::Dart {
                            speed: if has(Glyph::Swift) { 17. } else { 10.5 },
                            left: 10.,
                            r: if wide { 0.34 } else { 0.17 },
                            area: if wide { 1.5 } else { 0.75 },
                            bounces: if has(Glyph::Ricochet) { 2 } else { 0 },
                            pierce: has(Glyph::Pierce) || node.effect == Effect::Shards,
                            gone: 0.,
                            rise: o.sure.then(|| (o.aim.y - o.y) / far),
                            cell: None,
                        },
                        dir,
                        o.at + dir * ahead,
                    ));
                }
            }
            Form::Breath => {
                for a in fan(split, 2.09) {
                    out.push((
                        Shape::Breath {
                            lasts: 0.55,
                            reach: if wide { 6.4 } else { 4.6 },
                            half: if wide { 0.6 } else { 0.42 },
                            pierce: has(Glyph::Pierce),
                            push: if has(Glyph::Swift) { 1.35 } else { 1. },
                            follows: o.depth == 0,
                        },
                        turn(o.dir, a),
                        o.at,
                    ));
                }
            }
            Form::Wave => {
                let reach = if wide { 3.7 } else { 2.3 } * if o.depth > 0 { 0.85 } else { 1. };
                for a in fan(split, 0.95) {
                    let dir = turn(o.dir, a);
                    let (reach, ahead) = if split {
                        (reach * 0.62, 2.4)
                    } else {
                        (reach, 0.)
                    };
                    out.push((Shape::Wave { lasts: 0.3, reach }, dir, o.at + dir * ahead));
                }
            }
            Form::Wall | Form::Seal | Form::Orbit | Form::Link => return,
        }
        let force = o.force * (1. + (node.level - 1) as f32 * 0.35);
        for (shape, dir, at) in out {
            let id = self.id();
            self.casts.push(Cast {
                id,
                node: node.clone(),
                origin: o.clone(),
                shape,
                force,
                t: 0.,
                at,
                y: o.y,
                dir,
                pulse: 0.,
                touched: o.skip.into_iter().collect(),
                cells: HashSet::new(),
            });
        }
        if has(Glyph::Echo) && !repeated {
            let mut o = o.clone();
            o.force *= 0.6;
            self.echoes.push((0.5, node.clone(), o));
        }
    }

    fn trigger(&mut self, f: &Cast, kind: Trigger, at: Vec3, body: Option<Who>, dir: Vec2) {
        for link in f.node.links.iter().filter(|l| l.trigger == kind) {
            let o = Origin {
                at: at.xz(),
                y: at.y,
                dir,
                sure: false,
                dive: false,
                depth: f.origin.depth + 1,
                host: body,
                skip: body.filter(|_| kind != Trigger::Pulse),
                force: f.origin.force * if kind == Trigger::Pulse { 0.7 } else { 1. },
                ..f.origin.clone()
            };
            self.release(&link.child, &o, false);
        }
    }

    fn pulse(&mut self, f: &mut Cast, dt: f32, each: f32, at: Vec3) {
        if !f.node.fires(Trigger::Pulse) {
            return;
        }
        f.pulse += dt;
        let each = if f.node.glyphs.has(Glyph::Swift) {
            each / 2.
        } else {
            each
        };
        if f.pulse >= each {
            f.pulse -= each;
            let (host, dir) = (f.origin.host, f.dir);
            self.trigger(f, Trigger::Pulse, at, host, dir);
        }
    }

    // ---------- elemento em blocos e corpos ----------
    pub(super) fn on_cell(&mut self, i: usize, e: Effect, dose: Dose, dir: Vec2) {
        let c = self.land.cells[i];
        if c.tile == Tile::Wall || e == Effect::Arcane {
            return;
        }
        let at = self.cell_at(i, 0.);
        if e.hot() && self.land.catches(i) {
            self.light(i);
        }
        if e.cold() && c.fire > 0. {
            self.land.cells[i].fire = 0.;
            self.land.changed();
            self.cue(Cue::Douse(at));
        }
        let thaws = e.hot() || e == Effect::Steam;
        if thaws {
            self.land.cells[i].frost = 0.;
            if c.over.is_some_and(|o| o.kind.icy()) {
                self.land.cells[i].over = None;
                self.land.changed();
                self.cue(Cue::Melt(at));
            }
        }
        if c.tile == Tile::River {
            self.span(i, e, dose);
        }
        if matches!(c.tile, Tile::Floor | Tile::Plate) && e == Effect::Ice {
            self.land.chill(i, 6.);
        }
        if c.tile == Tile::Floor && e == Effect::Magma {
            self.land.pour(i, e, 2.6);
        }
        // Só estouro quebra rocha. Terra ergue.
        match (e, c.tile) {
            (Effect::Blast, Tile::Cracked) => self.crumble(i),
            (Effect::Blast, Tile::Leaning) => self.topple(i),
            (Effect::Earth, Tile::Loose) => self.heave(i),
            _ => {}
        }
        if matches!(e, Effect::Air | Effect::Blast) && c.tile == Tile::Vane {
            if self.land.spun.is_none() {
                self.land.spun = Some(self.time);
            }
            self.cue(Cue::Mill(at));
        }
        if e == Effect::Shards {
            if c.tile == Tile::Root {
                self.clear_root(i);
            } else if c.over.is_some_and(|o| o.kind == Crossing::Roots) {
                self.land.cells[i].over = None;
                self.land.changed();
                self.cue(Cue::Cut(at));
            }
        }
        if e == Effect::Air && c.fire > 0.2 {
            for k in [1., 2.] {
                let p = self.land.spot(i) + dir * k * CELL;
                if let Some(n) = self.land.find(p)
                    && self.land.cells[n].tile == Tile::Root
                    && self.land.catches(n)
                {
                    self.light(n);
                }
            }
        }
    }

    /// O que atravessa o rio, pela receita. Receita menor não muda a água.
    fn span(&mut self, i: usize, e: Effect, dose: Dose) {
        use spell::Gem::*;
        let two = |a, b| dose.of(a) >= 2 && dose.of(b) >= 2;
        let kind = match e {
            Effect::Ice if two(Water, Air) => Crossing::HardIce,
            Effect::Ice => Crossing::Ice,
            Effect::Roots => Crossing::Roots,
            Effect::Magma if two(Fire, Earth) => Crossing::Stone,
            Effect::Earth if dose.of(Earth) >= 2 => Crossing::Sand,
            _ => return,
        };
        let old = self.land.cells[i].over;
        let gives = match old {
            None => true,
            Some(o) if o.kind == kind => true,
            // Areia vira raiz ou pedra. Gelo frágil vira duro.
            Some(o) => {
                o.kind == Crossing::Sand && !kind.icy()
                    || o.kind == Crossing::Ice && kind == Crossing::HardIce
            }
        };
        if !gives {
            return;
        }
        let same = old.filter(|o| o.kind == kind);
        let over = Over {
            kind,
            left: kind.lasts(),
            born: same.map_or(self.time, |o| o.born),
            strain: 0.,
        };
        self.land.lay(i, over);
        if same.is_none() {
            self.land.changed();
            let at = self.cell_at(i, 0.);
            self.cue(Cue::Bridge(at, e));
        }
    }

    fn touch(&mut self, f: &Cast, who: Who, e: Effect, force: f32, dir: Vec2) {
        match who {
            Who::Foe(id) => self.touch_foe(id, e, force, dir),
            Who::Hero(i) => self.touch_hero(i, e, force, dir, f),
            Who::Machine(id) | Who::Piece(id, _) => self.bathe(id, e, dir, f),
        }
    }

    fn touch_hero(&mut self, i: usize, e: Effect, force: f32, dir: Vec2, f: &Cast) {
        let h = &mut self.heroes[i];
        if h.ride.is_some() || !h.able() || i == MINE && f.origin.depth == 0 {
            return;
        }
        let push = match (f.shape, e) {
            (_, Effect::Blast) => 10.5,
            (_, Effect::Air) => 9.6,
            _ => 0.,
        };
        if push > 0. {
            let more = match f.shape {
                Shape::Breath { push, .. } => push,
                _ => 1.,
            };
            h.shove(unit(dir), push * (0.6 + force * 0.4).min(1.35) * more);
        }
        if e == Effect::Steam {
            h.afloat = 1.6;
        }
        if i == RUDEUS && !matches!(e, Effect::Arcane | Effect::Air) {
            let fresh = h.infused != Some(e);
            h.infused = Some(e);
            h.infusion = 9.;
            if fresh {
                self.cue(Cue::Infuse(i, e));
            }
        }
    }

    /// Magia da Mine que encosta numa máquina.
    fn bathe(&mut self, id: u32, e: Effect, dir: Vec2, f: &Cast) {
        let o = &f.origin;
        if o.from_machine || o.loose || self.heroes[MINE].ride == Some(id) {
            return;
        }
        if self.machine(id).is_none_or(|m| m.phase != Phase::Live) {
            return;
        }
        self.temper(id, e, dir);
        self.swallow(id, &o.spell, o.lance, false);
        if !matches!(f.shape, Shape::Wave { .. }) {
            return;
        }
        // A Onda que pega a máquina ecoa em volta dela.
        let now = self.time;
        let m = self.machine_mut(id).unwrap();
        if m.echo > now {
            return;
        }
        m.echo = now + 1.2;
        let (at, y, reach, dir) = (m.at, m.ground + m.y + EYE, m.radius + 1.6, facing(m.angle));
        let mut node = (*f.node).clone();
        node.links.clear();
        node.glyphs = default();
        let o = Origin {
            at,
            y,
            dir,
            owner: Who::Machine(id),
            depth: 1,
            force: f.force * 0.7,
            from_machine: true,
            ..o.clone()
        };
        self.release(&Arc::new(node), &o, false);
        if let Some(Shape::Wave { reach: r, .. }) = self.casts.last_mut().map(|c| &mut c.shape) {
            *r = reach;
        }
    }

    /// Todo mundo que uma forma pode tocar: quem, onde, altura dos pés, corpo.
    fn bodies(&self) -> Vec<(Who, Vec2, f32, f32, f32)> {
        let heroes = self
            .heroes
            .iter()
            .filter(|h| h.able() && h.ride.is_none())
            .map(|h| (Who::Hero(h.who), h.at, h.feet(), 1.1, 0.3));
        let foes = self
            .foes
            .iter()
            .filter(|f| f.ready())
            .map(|f| (Who::Foe(f.id), f.at, f.feet(), f.tall, f.r));
        let machines = self
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live)
            .map(|m| {
                (
                    Who::Machine(m.id),
                    m.at,
                    m.ground + m.y,
                    1.2,
                    m.radius * 0.7,
                )
            });
        heroes.chain(foes).chain(machines).collect()
    }

    fn splash(&mut self, f: &mut Cast, at: Vec3, r: f32, e: Effect, only_cells: bool) {
        let dose = f.node.dose;
        for i in self.around(at.xz(), r + 0.3) {
            if within(self.land.cells[i].top + EYE - at.y) {
                let dir = self.land.spot(i) - at.xz();
                self.on_cell(i, e, dose, dir);
            }
        }
        if only_cells {
            return;
        }
        for (who, p, feet, tall, br) in self.bodies() {
            let d = p - at.xz();
            if matches!(who, Who::Machine(_))
                || f.touched.contains(&who)
                || d.length() >= r + br * 0.6
                || !(feet - r..feet + tall + r).contains(&at.y)
            {
                continue;
            }
            f.touched.push(who);
            let dir = if d.length() < 0.25 { f.dir } else { d };
            self.touch(f, who, e, f.force, dir);
        }
    }

    // ---------- passo ----------
    pub(super) fn step_casts(&mut self, dt: f32) {
        for e in &mut self.echoes {
            e.0 -= dt;
        }
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.echoes)
            .into_iter()
            .partition(|e| e.0 <= 0.);
        self.echoes = wait;
        for (_, node, mut o) in due {
            // O eco sai de onde a dona está agora.
            if o.depth == 0
                && let Some((at, feet, _)) = self.place(o.owner)
            {
                (o.at, o.y) = (at, feet + EYE);
            }
            self.release(&node, &o, true);
        }
        // Quem nasce neste passo só anda no próximo.
        let mut live = std::mem::take(&mut self.casts);
        live.retain_mut(|f| !self.step_cast(f, dt));
        live.append(&mut self.casts);
        self.casts = live;
        self.step_puddles(dt);
    }

    fn step_puddles(&mut self, dt: f32) {
        for i in self.land.live().to_vec() {
            let Some((e, left)) = self.land.cells[i].puddle else {
                continue;
            };
            let next = left - dt;
            self.land.cells[i].puddle = (next > 0.).then_some((e, next));
            if (next * 2.).ceil() == (left * 2.).ceil() {
                continue;
            }
            for id in self.foes_near(self.land.spot(i), CELL * 0.7, None) {
                if self.foe(id).is_some_and(|f| f.y < 0.2) {
                    self.touch_foe(id, e, 0.4, Vec2::ZERO);
                }
            }
        }
    }

    /// Devolve `true` quando a forma acaba.
    fn step_cast(&mut self, f: &mut Cast, dt: f32) -> bool {
        f.t += dt;
        match f.shape {
            Shape::Dart { .. } => self.step_dart(f, dt),
            Shape::Breath { .. } => self.step_breath(f, dt),
            Shape::Wave { .. } => self.step_wave(f, dt),
        }
    }

    fn step_dart(&mut self, f: &mut Cast, dt: f32) -> bool {
        let Shape::Dart {
            speed,
            mut left,
            r,
            area,
            bounces,
            pierce,
            mut gone,
            mut rise,
            mut cell,
        } = f.shape
        else {
            return true;
        };
        let e = f.effect();
        let o = &f.origin;
        if o.dive && rise.is_none() && f.at.distance(o.at) >= o.aim.xz().distance(o.at) - 0.1 {
            rise = Some(-DIVE);
        }
        if f.node.glyphs.has(Glyph::Guide) {
            let goal = self
                .foes
                .iter()
                .filter(|q| q.fights() && q.ready() && !f.touched.contains(&Who::Foe(q.id)))
                .map(|q| (q.at.distance(f.at), q.chest()))
                .filter(|q| q.0 < 7.)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, to)) = goal {
                let by = gap(angle_of(to.xz() - f.at), angle_of(f.dir)).clamp(-6. * dt, 6. * dt);
                f.dir = turn(f.dir, by);
                rise = Some((to.y - f.y) / d.max(0.6));
            }
        }
        let d = speed * dt;
        left -= d;
        gone += d;
        let next = f.at + f.dir * d;
        let here = self.land.find(next);
        let wall = match here {
            None => true,
            Some(i) => {
                let c = &self.land.cells[i];
                match rise {
                    // Onde ele vai estar: na borda, um passo a mais já cai para fora.
                    Some(k) => c.barrier() > f.y + k.min(0.) * d,
                    None => self.land.bars(i, f.y - EYE, STEP),
                }
            }
        };
        let save = |f: &mut Cast, left, bounces, gone, cell| {
            f.shape = Shape::Dart {
                speed,
                left,
                r,
                area,
                bounces,
                pierce,
                gone,
                rise,
                cell,
            };
        };
        if wall {
            let at = f.pos();
            self.splash(f, Vec3::new(next.x, f.y, next.y), area * 0.5, e, true);
            if let Some(i) = here {
                self.on_cell(i, e, f.node.dose, f.dir);
            }
            self.cue(Cue::Burst(at, e));
            let side = here != self.land.find(Vec2::new(f.at.x, next.y));
            let back = if side {
                Vec2::new(-f.dir.x, f.dir.y)
            } else {
                Vec2::new(f.dir.x, -f.dir.y)
            };
            let out = if bounces > 0 { back } else { f.dir };
            self.trigger(f, Trigger::Touch, at, None, out);
            if bounces > 0 {
                f.dir = back;
                f.touched.clear();
                save(f, left, bounces - 1, gone, cell);
                return false;
            }
            self.trigger(f, Trigger::End, at, None, out);
            return true;
        }
        f.at = next;
        match rise {
            Some(k) => f.y += k * d,
            None => {
                // Acompanha degraus de até um bloco, para cima e para baixo.
                let want = self.land.floor(next, f.y) + EYE;
                let gap = want - f.y;
                let level = here.is_some_and(|i| self.land.stands(i, f.y - EYE));
                if gap > 0. || level && gap >= -STEP {
                    f.y += gap.clamp(-d * 1.2, d * 3.);
                }
            }
        }
        if f.node.glyphs.has(Glyph::Trail) && here != cell {
            cell = here;
            self.on_cell(here.unwrap(), e, f.node.dose, f.dir);
        }
        if gone > 2. {
            gone -= 2.;
            let (at, dir) = (f.pos(), f.dir);
            self.trigger(f, Trigger::Pulse, at, None, dir);
        }
        if self.dart_meets_machine(f, pierce) {
            return true;
        }
        for (who, p, feet, tall, br) in self.bodies() {
            let ally = f.origin.ally || f.origin.depth > 0;
            let skip = match who {
                Who::Hero(MINE) | Who::Machine(_) | Who::Piece(..) => true,
                Who::Hero(_) => !ally,
                Who::Foe(_) => false,
            };
            if skip
                || f.touched.contains(&who)
                || p.distance(f.at) > br + r
                || !(feet - 0.35..feet + tall + 0.35).contains(&f.y)
            {
                continue;
            }
            f.touched.push(who);
            self.touch(f, who, e, f.force, f.dir);
            let at = Vec3::new(p.x, f.y, p.y);
            self.splash(f, at, area, e, false);
            self.cue(Cue::Burst(f.pos(), e));
            self.trigger(f, Trigger::Touch, at, Some(who), f.dir);
            if pierce {
                continue;
            }
            if bounces > 0 {
                f.dir = turn(f.dir, 2.4);
                save(f, left, bounces - 1, gone, cell);
                return false;
            }
            self.trigger(f, Trigger::End, at, None, f.dir);
            return true;
        }
        if left <= 0. {
            let at = f.pos();
            self.splash(f, at, area, e, false);
            self.cue(Cue::Burst(at, e));
            self.trigger(f, Trigger::End, at, None, f.dir);
            return true;
        }
        save(f, left, bounces, gone, cell);
        false
    }

    /// O Dardo carrega a arma mais perto, ou entra inteiro no Relicário.
    fn dart_meets_machine(&mut self, f: &mut Cast, pierce: bool) -> bool {
        if f.origin.from_machine || f.origin.loose {
            return false;
        }
        let own = self.heroes[MINE].ride;
        let hit = self.machines.iter().find(|m| {
            m.phase == Phase::Live
                && own != Some(m.id)
                && !f.touched.contains(&Who::Machine(m.id))
                && m.blocks
                    .iter()
                    .any(|b| b.at.distance(f.at) < 0.5 && (b.h - f.y).abs() < 0.8)
        });
        let Some(id) = hit.map(|m| m.id) else {
            return false;
        };
        f.touched.push(Who::Machine(id));
        let e = f.effect();
        self.temper(id, e, f.dir);
        let at = f.pos();
        self.cue(Cue::Burst(at, e));
        if self.swallow(id, &f.origin.spell.clone(), f.origin.lance, false) {
            return true;
        }
        self.load(id, e, f.force, f.at);
        self.trigger(f, Trigger::Touch, at, None, f.dir);
        if !pierce {
            self.trigger(f, Trigger::End, at, None, f.dir);
        }
        !pierce
    }

    fn step_breath(&mut self, f: &mut Cast, dt: f32) -> bool {
        let Shape::Breath {
            lasts,
            reach,
            half,
            pierce,
            push,
            follows,
        } = f.shape
        else {
            return true;
        };
        if follows && let Some((at, feet, dir)) = self.place(f.origin.owner) {
            (f.at, f.y) = (at, feet + EYE);
            if !matches!(f.origin.owner, Who::Hero(_)) {
                f.dir = dir;
            }
        }
        let e = f.effect();
        let r = reach * (f.t / 0.18).min(1.);
        let from = f.pos();
        let cone = |p: Vec2, slack: f32| {
            let to = p - from.xz();
            let d = to.length();
            d < r + slack && (d < 0.7 || to.dot(f.dir) / d > (half + slack / d.max(0.8)).cos())
        };
        let mut hit = vec![];
        for i in self.around(f.at, r + 0.3) {
            let top = self.land.cells[i].top;
            if !f.cells.contains(&i)
                && within(top + EYE - from.y)
                && cone(self.land.spot(i), 0.25)
                && (pierce || self.land.reaches(from, i))
            {
                hit.push(i);
            }
        }
        for i in hit {
            f.cells.insert(i);
            self.on_cell(i, e, f.node.dose, f.dir);
        }
        for (who, p, feet, _, br) in self.bodies() {
            let chest = Vec3::new(p.x, feet + EYE, p.y);
            if f.spares(who)
                || !cone(p, br)
                || !within(chest.y - from.y)
                || !(pierce || self.land.clear(from, chest))
            {
                continue;
            }
            if !f.touched.contains(&who) {
                f.touched.push(who);
                self.touch(f, who, e, f.force, f.dir);
                self.trigger(f, Trigger::Touch, chest, Some(who), f.dir);
            } else if e == Effect::Air {
                self.blow(who, f.dir, 7.5 * push * (0.6 + f.force * 0.4));
            }
        }
        let mouth = from + Vec3::new(f.dir.x, 0., f.dir.y) * r * 0.7;
        self.pulse(f, dt, 0.27, mouth);
        if f.t < lasts {
            return false;
        }
        let end = from + Vec3::new(f.dir.x, 0., f.dir.y) * reach;
        self.trigger(f, Trigger::End, end, None, f.dir);
        true
    }

    /// Vento contínuo, que segue empurrando quem já pegou.
    fn blow(&mut self, who: Who, dir: Vec2, v: f32) {
        match who {
            Who::Hero(i) if i != MINE => self.heroes[i].shove(dir, v),
            Who::Foe(id) => {
                let Some(f) = self
                    .foe_mut(id)
                    .filter(|f| f.rooted <= 0. && f.limb.is_none())
                else {
                    return;
                };
                let k = f.mass.powf(-0.6) * if f.afloat > 0. { 1.6 } else { 1. };
                let v = v * k.min(1.5);
                if f.vel.dot(dir) < v {
                    f.vel = dir * v;
                }
                if v > 6. {
                    self.fling(id, dir, 0., 2.4);
                }
            }
            Who::Machine(id) => {
                if let Some(m) = self.machine_mut(id) {
                    m.vel += dir * v * 0.035;
                }
            }
            _ => {}
        }
    }

    fn step_wave(&mut self, f: &mut Cast, dt: f32) -> bool {
        let Shape::Wave { lasts, reach } = f.shape else {
            return true;
        };
        let e = f.effect();
        let r = reach * (f.t / (lasts * 0.8)).min(1.);
        let trail = f.node.glyphs.has(Glyph::Trail) && e != Effect::Arcane;
        for i in self.around(f.at, r + 0.25) {
            if !within(self.land.cells[i].top + EYE - f.y) || !f.cells.insert(i) {
                continue;
            }
            let dir = unit(self.land.spot(i) - f.at);
            self.on_cell(i, e, f.node.dose, dir);
            if trail && self.land.cells[i].tile == Tile::Floor {
                self.land.pour(i, e, 4.);
            }
        }
        for (who, p, feet, _, br) in self.bodies() {
            let to = p - f.at;
            if f.touched.contains(&who) || to.length() >= r + br || !within(feet + EYE - f.y) {
                continue;
            }
            f.touched.push(who);
            let host = f.origin.host == Some(who) && matches!(who, Who::Hero(_));
            if f.spares(who) || host && !matches!(e, Effect::Air | Effect::Blast) {
                continue;
            }
            let dir = if to.length() < 0.3 { f.dir } else { unit(to) };
            self.touch(f, who, e, f.force, dir);
            let at = Vec3::new(p.x, feet + EYE, p.y);
            self.trigger(f, Trigger::Touch, at, Some(who), dir);
        }
        let at = f.pos();
        self.pulse(f, dt, 0.14, at);
        if f.t < lasts {
            return false;
        }
        self.trigger(f, Trigger::End, at, None, f.dir);
        true
    }
}
