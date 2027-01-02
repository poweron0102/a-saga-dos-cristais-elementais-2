//! Peças das máquinas do Rudeus: encaixe por face, espelho e leitura do projeto.
//! Porte de `prototipos/arsenal/src/maquina.js`, com os bancos do prólogo.
use crate::game::lang::t;
use serde::{Deserialize, Serialize};

/// Casa da peça: x para a direita, y para cima, z = -1 é a frente.
pub type Key = [i8; 3];
pub const CORE: Key = [0, 0, 0];
/// Frente, direita, trás, esquerda, cima, baixo.
pub const SIDES: [Key; 6] = [
    [0, 0, -1],
    [1, 0, 0],
    [0, 0, 1],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
];
pub const FRONT: u8 = 0;
pub const RIGHT: u8 = 1;
pub const BACK: u8 = 2;
pub const LEFT: u8 = 3;
pub const UP: u8 = 4;
pub const DOWN: u8 = 5;

pub fn opposite(d: u8) -> u8 {
    [2, 3, 0, 1, 5, 4][d as usize]
}
pub fn beside(k: Key, d: u8) -> Key {
    let s = SIDES[d as usize];
    [k[0] + s[0], k[1] + s[1], k[2] + s[2]]
}
pub fn mirror(k: Key) -> Key {
    [-k[0], k[1], k[2]]
}
pub fn mirror_dir(d: u8) -> u8 {
    match d {
        RIGHT => LEFT,
        LEFT => RIGHT,
        d => d,
    }
}
pub fn inside(k: Key) -> bool {
    k[0].abs() <= 2 && k[2].abs() <= 2 && (0..=3).contains(&k[1])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Part {
    Furnace,
    Block,
    Plate,
    Head,
    Rotor,
    Wheel,
    Rocket,
    Fan,
    Saw,
    Spikes,
    Fist,
    Spring,
    Repeater,
    Cannon,
    Emitter,
    Coil,
    Magnet,
    Reliquary,
    Barrel,
    /// Banco do piloto: o Rudeus dirige.
    Driver,
    /// Banco de carona: a Mine lança magia dali.
    Rider,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Core,
    Body,
    Motion,
    Near,
    Far,
    Trick,
}

impl Family {
    /// As que a estante mostra, na ordem dela.
    pub const SHOWN: [Self; 5] = [Self::Body, Self::Motion, Self::Near, Self::Far, Self::Trick];

    pub fn name(self) -> &'static str {
        t!(match self {
            // Toda máquina nasce com a Fornalha, e ela não vai para a estante.
            Self::Core => "peca.fornalha",
            Self::Body => "familia.estrutura",
            Self::Motion => "familia.movimento",
            Self::Near => "familia.perto",
            Self::Far => "familia.longe",
            Self::Trick => "familia.truques",
        })
    }
}

pub struct Sheet {
    /// O nome do modelo e, na tabela de textos, da peça.
    pub id: &'static str,
    pub family: Family,
    pub charge: u32,
    pub hp: f32,
    pub mass: f32,
    /// A face da frente precisa ficar livre.
    pub mouth: bool,
    /// Em cima de outra peça, aponta para este lado em vez de para o céu.
    pub lying: Option<u8>,
}

impl Part {
    pub const ALL: [Self; 21] = [
        Self::Furnace,
        Self::Block,
        Self::Plate,
        Self::Head,
        Self::Rotor,
        Self::Wheel,
        Self::Rocket,
        Self::Fan,
        Self::Driver,
        Self::Rider,
        Self::Saw,
        Self::Spikes,
        Self::Fist,
        Self::Spring,
        Self::Repeater,
        Self::Cannon,
        Self::Emitter,
        Self::Coil,
        Self::Magnet,
        Self::Reliquary,
        Self::Barrel,
    ];

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.sheet().id == id)
    }

    pub fn sheet(self) -> &'static Sheet {
        macro_rules! sheet {
            ($id:literal, $family:ident, $charge:literal, $hp:literal, $mass:literal, $mouth:literal, $lying:expr) => {{
                static S: Sheet = Sheet {
                    id: $id,
                    family: Family::$family,
                    charge: $charge,
                    hp: $hp,
                    mass: $mass,
                    mouth: $mouth,
                    lying: $lying,
                };
                &S
            }};
        }
        match self {
            Self::Furnace => sheet!("fornalha", Core, 0, 110., 2.2, false, None),
            Self::Block => sheet!("bloco", Body, 1, 60., 0.7, false, None),
            Self::Plate => sheet!("placa", Body, 2, 190., 1.2, true, None),
            Self::Head => sheet!("cabeca", Body, 3, 80., 0.8, false, None),
            Self::Rotor => sheet!("rotor", Body, 3, 80., 0.8, false, None),
            Self::Wheel => sheet!("roda", Motion, 1, 60., 0.5, false, None),
            Self::Rocket => sheet!("rojao", Motion, 3, 50., 0.6, true, Some(2)),
            Self::Fan => sheet!("ventilador", Motion, 3, 55., 0.7, true, Some(0)),
            Self::Saw => sheet!("serra", Near, 3, 80., 0.8, true, Some(0)),
            Self::Spikes => sheet!("espinhos", Near, 2, 100., 0.7, true, None),
            Self::Fist => sheet!("punho", Near, 3, 80., 1.0, true, Some(0)),
            Self::Spring => sheet!("mola", Near, 2, 60., 0.5, true, None),
            Self::Repeater => sheet!("repetidora", Far, 4, 55., 0.8, true, Some(0)),
            Self::Cannon => sheet!("canhao", Far, 5, 65., 1.4, true, Some(0)),
            Self::Emitter => sheet!("emissor", Far, 4, 60., 0.8, true, Some(0)),
            Self::Coil => sheet!("bobina", Far, 4, 50., 0.8, false, None),
            Self::Magnet => sheet!("ima", Trick, 4, 60., 1.0, false, None),
            Self::Reliquary => sheet!("relicario", Trick, 4, 80., 0.8, false, None),
            Self::Barrel => sheet!("barril", Trick, 2, 25., 0.7, false, None),
            Self::Driver => sheet!("piloto", Motion, 1, 70., 0.4, false, None),
            Self::Rider => sheet!("carona", Motion, 1, 70., 0.4, false, None),
        }
    }

    pub fn name(self) -> &'static str {
        t!(&format!("peca.{}", self.sheet().id))
    }
    pub fn about(self) -> &'static str {
        t!(&format!("peca.{}.sobre", self.sheet().id))
    }

    pub fn seat(self) -> bool {
        matches!(self, Self::Driver | Self::Rider)
    }
    /// O que gira e leva junto quem está preso nele.
    pub fn turns(self) -> bool {
        matches!(self, Self::Head | Self::Rotor)
    }
    pub fn melee(self) -> bool {
        use Part::*;
        matches!(self, Saw | Spikes | Fist | Spring | Plate | Barrel | Magnet)
    }
    pub fn shoots(self) -> bool {
        use Part::*;
        matches!(self, Repeater | Cannon | Emitter | Coil)
    }

    /// O que a peça faz com a magia de um Relicário encostado nela.
    pub fn relays(self) -> Option<&'static str> {
        use Part::*;
        let near = matches!(self, Fist | Saw | Spikes | Spring | Plate | Barrel);
        let far = matches!(self, Cannon | Repeater | Emitter | Coil);
        let does = near || far || matches!(self, Fan | Rocket);
        does.then(|| t!(&format!("peca.{}.magia", self.sheet().id)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub part: Part,
    pub dir: u8,
    /// A peça em que esta foi presa. Só a Fornalha não tem.
    pub on: Option<Key>,
}

impl Piece {
    /// Roda virada para a frente da máquina.
    pub fn rolls(&self) -> bool {
        self.part == Part::Wheel && self.dir == FRONT
    }
}

/// Lado da gêmea no espelho. A roda atravessada é igual dos dois lados.
fn twin_dir(part: Part, dir: u8) -> u8 {
    if part == Part::Wheel {
        dir
    } else {
        mirror_dir(dir)
    }
}

/// Um projeto. A ordem das peças é a de montagem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan(pub Vec<(Key, Piece)>);

impl Default for Plan {
    fn default() -> Self {
        let core = Piece {
            part: Part::Furnace,
            dir: 0,
            on: None,
        };
        Self(vec![(CORE, core)])
    }
}

/// Quanto cabe num projeto e em campo ao mesmo tempo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub project: u32,
    pub field: u32,
}

impl Limits {
    pub const PROLOGUE: Self = Self {
        project: 16,
        field: 32,
    };
    /// Os dos protótipos de arena, usados na comparação.
    pub const FULL: Self = Self {
        project: 30,
        field: 60,
    };
}

impl Plan {
    /// Monta em passos: peça, face, tipo e direção. Sempre com espelho.
    pub fn build(steps: &[(Key, u8, Part, Option<u8>)]) -> Self {
        steps
            .iter()
            .fold(Self::default(), |p, &(on, d, part, dir)| {
                p.attach(on, d, part, dir, true, Limits::FULL)
                    .unwrap_or_else(|e| panic!("{} em {on:?}/{d}: {e}", part.sheet().id))
                    .0
            })
    }

    pub fn get(&self, k: Key) -> Option<Piece> {
        self.0.iter().find(|(q, _)| *q == k).map(|(_, p)| *p)
    }
    pub fn has(&self, k: Key) -> bool {
        self.get(k).is_some()
    }
    pub fn remove(&mut self, k: Key) {
        self.0.retain(|(q, _)| *q != k);
    }
    pub fn put(&mut self, k: Key, piece: Piece) {
        match self.0.iter_mut().find(|(q, _)| *q == k) {
            Some((_, p)) => *p = piece,
            None => self.0.push((k, piece)),
        }
    }
    pub fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        self.0.iter().map(|(k, _)| *k)
    }
    pub fn count(&self, part: Part) -> u32 {
        self.0.iter().filter(|(_, p)| p.part == part).count() as u32
    }
    pub fn charge(&self) -> u32 {
        self.0.iter().map(|(_, p)| p.part.sheet().charge).sum()
    }
    pub fn mass(&self) -> f32 {
        self.0.iter().map(|(_, p)| p.part.sheet().mass).sum()
    }
    /// Vale para usar: tem algo além da Fornalha.
    pub fn ready(&self) -> bool {
        self.0.len() > 1
    }

    /// As mesmas peças nos mesmos lugares, viradas para o mesmo lado.
    pub fn same(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self.0.iter().all(|(k, p)| {
                other
                    .get(*k)
                    .is_some_and(|q| q.part == p.part && q.dir == p.dir)
            })
    }

    /// Para onde a peça pode apontar, o melhor lado primeiro. `d` é a face em que
    /// ela foi presa. Na roda, é o lado para onde ela rola: em frente ou atravessada.
    pub fn directions(&self, k: Key, d: u8, part: Part) -> Vec<u8> {
        let sheet = part.sheet();
        if part == Part::Wheel {
            return vec![FRONT, RIGHT];
        }
        if !sheet.mouth {
            return vec![0];
        }
        let order = match (d < 4, sheet.lying) {
            (true, _) => [d, 0, 1, 3, 2, 4],
            (_, Some(l)) => [l, 0, 1, 2, 3, 4],
            _ => [4, 0, 1, 2, 3, 3],
        };
        let mut out = vec![];
        for x in order {
            if x != opposite(d) && !self.has(beside(k, x)) && !out.contains(&x) {
                out.push(x);
            }
        }
        out
    }

    /// Por que a peça não entra ali. `None` quando entra.
    pub fn refuse(&self, on: Key, d: u8, part: Part, limits: Limits) -> Option<String> {
        let (k, sheet) = (beside(on, d), part.sheet());
        if part.seat() && d != UP {
            return Some(t!("recusa.banco_em_cima").into());
        }
        if self
            .get(beside(k, DOWN))
            .is_some_and(|below| below.part.seat())
        {
            return Some(t!("recusa.ja_senta").into());
        }
        if part.seat() && self.count(part) > 0 {
            return Some(t!("recusa.um_banco").into());
        }
        if !self.has(on) {
            return Some(t!("recusa.solta").into());
        }
        if !inside(k) {
            return Some(t!("recusa.tamanho").into());
        }
        if self.has(k) {
            return Some(t!("recusa.ocupada").into());
        }
        if part == Part::Wheel && (k[1] > 0 || d == UP) {
            return Some(t!("recusa.roda").into());
        }
        for x in 0..5 {
            if let Some(b) = self.get(beside(k, opposite(x)))
                && b.part.sheet().mouth
                && b.dir == x
            {
                return Some(t!("recusa.tapa", peca = b.part.name()));
            }
        }
        let total = self.charge() + sheet.charge;
        if total > limits.project {
            return Some(t!("recusa.carga", total = total, limite = limits.project));
        }
        if self.directions(k, d, part).is_empty() {
            return Some(t!("recusa.sem_lado").into());
        }
        None
    }

    /// Prende `part` na face `d` da peça `on`. Com espelho, repete do outro lado
    /// se couber. Devolve o projeto novo e as casas que entraram.
    pub fn attach(
        &self,
        on: Key,
        d: u8,
        part: Part,
        dir: Option<u8>,
        mirrored: bool,
        limits: Limits,
    ) -> Result<(Self, Vec<Key>), String> {
        if let Some(e) = self.refuse(on, d, part, limits) {
            return Err(e);
        }
        let k = beside(on, d);
        let ways = self.directions(k, d, part);
        let dir = dir.filter(|x| ways.contains(x)).unwrap_or(ways[0]);
        let mut next = self.clone();
        next.put(
            k,
            Piece {
                part,
                dir,
                on: Some(on),
            },
        );
        let (mut placed, twin) = (vec![k], mirror(k));
        if mirrored && twin != k {
            let (on2, d2, dir2) = (mirror(on), mirror_dir(d), twin_dir(part, dir));
            if next.has(on2)
                && next.refuse(on2, d2, part, limits).is_none()
                && next.directions(twin, d2, part).contains(&dir2)
            {
                next.put(
                    twin,
                    Piece {
                        part,
                        dir: dir2,
                        on: Some(on2),
                    },
                );
                placed.push(twin);
            }
        }
        Ok((next, placed))
    }

    fn held(&self, mut k: Key) -> bool {
        for _ in 0..60 {
            if k == CORE {
                return self.has(CORE);
            }
            match self.get(k).and_then(|p| p.on) {
                Some(on) => k = on,
                None => return false,
            }
        }
        false
    }

    /// Depois de perder peças: quem ficou órfão gruda no vizinho que ainda está
    /// preso à Fornalha. Devolve o que caiu.
    pub fn settle(&mut self) -> Vec<(Key, Piece)> {
        loop {
            let mut changed = false;
            for i in 0..self.0.len() {
                let (k, piece) = self.0[i];
                if k == CORE || piece.on.is_some_and(|on| self.has(on)) {
                    continue;
                }
                for d in [DOWN, BACK, RIGHT, LEFT, FRONT, UP] {
                    let v = beside(k, d);
                    if !self.has(v) || !self.held(v) || piece.part.sheet().mouth && piece.dir == d {
                        continue;
                    }
                    self.0[i].1.on = Some(v);
                    changed = true;
                    break;
                }
            }
            if !changed {
                break;
            }
        }
        let fallen: Vec<_> = self
            .0
            .iter()
            .filter(|(k, _)| !self.held(*k))
            .copied()
            .collect();
        self.0.retain(|(k, _)| !fallen.iter().any(|(q, _)| q == k));
        fallen
    }

    /// Tira uma peça e, com espelho, a gêmea dela.
    pub fn detach(&self, k: Key, mirrored: bool) -> Self {
        let mut next = self.clone();
        let Some(piece) = self.get(k).filter(|_| k != CORE) else {
            return next;
        };
        next.remove(k);
        let twin = mirror(k);
        if mirrored && twin != k && next.get(twin).is_some_and(|q| q.part == piece.part) {
            next.remove(twin);
        }
        next.settle();
        next
    }

    /// Aponta a peça para o próximo lado livre.
    pub fn turn(&self, k: Key, mirrored: bool) -> Option<Self> {
        let piece = self
            .get(k)
            .filter(|p| p.part.sheet().mouth || p.part == Part::Wheel)?;
        let on = piece.on?;
        let d = (0..6).find(|&i| beside(on, i) == k)?;
        let ways: Vec<u8> = if piece.part == Part::Wheel {
            self.directions(k, d, piece.part)
        } else {
            (0..5)
                .filter(|&x| x != opposite(d) && !self.has(beside(k, x)))
                .collect()
        };
        if ways.len() < 2 {
            return None;
        }
        let now = ways.iter().position(|x| *x == piece.dir);
        let dir = ways[now.map_or(0, |i| (i + 1) % ways.len())];
        let mut next = self.clone();
        next.put(k, Piece { dir, ..piece });
        let twin = mirror(k);
        if mirrored
            && twin != k
            && let Some(q) = next.get(twin).filter(|q| q.part == piece.part)
        {
            let dir = twin_dir(piece.part, dir);
            if piece.part == Part::Wheel || !next.has(beside(twin, dir)) {
                next.put(twin, Piece { dir, ..q });
            }
        }
        Some(next)
    }

    /// Cabeça ou Rotor de quem esta peça depende. `None` se é do chassi.
    pub fn pivot(&self, k: Key) -> Option<Key> {
        let mut v = self.get(k)?.on;
        for _ in 0..60 {
            let at = v?;
            let p = self.get(at)?;
            if p.part.turns() {
                return Some(at);
            }
            v = p.on;
        }
        None
    }

    /// Armas que tocam este Relicário e giram junto com ele.
    pub fn fed_by(&self, k: Key) -> Vec<Key> {
        let turn = self.pivot(k);
        (0..6)
            .map(|d| beside(k, d))
            .filter(|v| {
                self.get(*v).is_some_and(|p| p.part.relays().is_some()) && self.pivot(*v) == turn
            })
            .collect()
    }

    /// Lados da Fornalha sem nenhuma peça na frente. É por ali que ela apanha.
    pub fn exposed(&self) -> usize {
        (0..4).filter(|&d| !self.has(beside(CORE, d))).count()
    }

    /// Rodas que puxam. A atravessada só pesa.
    pub fn wheels(&self) -> u32 {
        self.0.iter().filter(|(_, p)| p.rolls()).count() as u32
    }

    pub fn speed(&self) -> f32 {
        match self.wheels() {
            0 => 0.,
            n => speed_of(self.mass(), n),
        }
    }

    pub fn hp(&self) -> f32 {
        self.0.iter().map(|(_, p)| p.part.sheet().hp).sum()
    }

    pub fn name(&self) -> String {
        if let Some((name, _)) = MODELS.iter().find(|(_, p)| p().same(self)) {
            return t!(name).into();
        }
        use Part::*;
        let [car, tower, top, engine] = BASES;
        let base = if self.wheels() > 0 {
            car
        } else if self.count(Head) > 0 {
            tower
        } else if self.count(Rotor) > 0 {
            top
        } else {
            engine
        };
        let runic = self.count(Reliquary) > 0;
        let guns = [
            Cannon, Emitter, Coil, Repeater, Saw, Fist, Spring, Spikes, Fan, Barrel, Magnet,
        ];
        let best = guns.into_iter().filter(|g| self.count(*g) > 0).fold(
            None,
            |best: Option<(Part, u32)>, g| {
                let weight = self.count(g) * g.sheet().charge;
                match best {
                    Some((_, w)) if w >= weight => best,
                    _ => Some((g, weight)),
                }
            },
        );
        match best {
            Some((g, _)) => {
                let tail = if runic { "arma_runica" } else { "arma" };
                t!(&format!("maquina.{base}.{tail}"), arma = g.name())
            }
            None if runic => t!(&format!("maquina.{base}.runica")).into(),
            None if !self.ready() => t!("maquina.vazia").into(),
            None if self.wheels() > 0 => t!("maquina.carroca").into(),
            None => t!("maquina.barricada").into(),
        }
    }

    /// O que o jogador deveria saber antes de testar.
    pub fn advice(&self) -> Option<String> {
        for (k, p) in &self.0 {
            if p.part.turns() && !self.0.iter().any(|(_, q)| q.on == Some(*k)) {
                return Some(t!("conselho.nada_preso", peca = p.part.name()));
            }
        }
        if self.0.len() == 1 {
            return Some(t!("conselho.primeira").into());
        }
        if self.count(Part::Wheel) > self.wheels() {
            return Some(t!("conselho.vire_a_roda").into());
        }
        (self.wheels() == 1).then(|| t!("conselho.uma_roda").to_owned())
    }
}

pub fn speed_of(mass: f32, wheels: u32) -> f32 {
    (2.6 + wheels.min(8) as f32 * 6.5 / mass).clamp(2.4, 7.)
}

/// De que jeito a máquina anda, na tabela de textos: carro, torre, pião e engenho.
pub const BASES: [&str; 4] = ["carro", "torre", "piao", "engenho"];

/// O nome, na tabela de textos, e como se monta.
type Model = (&'static str, fn() -> Plan);

/// Projetos com nome próprio: os que o prólogo entrega.
pub const MODELS: [Model; 3] = [
    ("maquina.carrinho", cart),
    ("maquina.carro_de_serra", saw_cart),
    ("maquina.carro_da_dupla", duo_cart),
];

pub fn cart() -> Plan {
    Plan::build(&[
        (CORE, FRONT, Part::Block, None),
        (CORE, RIGHT, Part::Wheel, None),
        ([0, 0, -1], RIGHT, Part::Wheel, None),
    ])
}

pub fn saw_cart() -> Plan {
    Plan::build(&[
        (CORE, FRONT, Part::Block, None),
        (CORE, RIGHT, Part::Wheel, None),
        ([0, 0, -1], RIGHT, Part::Wheel, None),
        ([0, 0, -1], FRONT, Part::Saw, None),
    ])
}

/// O "Touro a jato", o primeiro desenho do Tobias: dois espinhos na frente, quatro rodas e
/// dois rojões atrás.
pub fn jet_bull() -> Plan {
    Plan::build(&[
        (CORE, FRONT, Part::Block, None),
        ([0, 0, -1], RIGHT, Part::Block, None),
        ([0, 0, -1], FRONT, Part::Spikes, None),
        ([1, 0, -1], FRONT, Part::Spikes, None),
        (CORE, RIGHT, Part::Wheel, None),
        (CORE, BACK, Part::Block, None),
        ([0, 0, 1], RIGHT, Part::Wheel, None),
        ([0, 0, 1], BACK, Part::Rocket, None),
        ([0, 0, 1], UP, Part::Block, None),
        ([0, 1, 1], BACK, Part::Rocket, None),
    ])
}

pub fn duo_cart() -> Plan {
    Plan::build(&[
        (CORE, FRONT, Part::Block, None),
        (CORE, RIGHT, Part::Wheel, None),
        (CORE, BACK, Part::Block, None),
        ([0, 0, 1], RIGHT, Part::Wheel, None),
        ([0, 0, -1], FRONT, Part::Saw, None),
        (CORE, UP, Part::Driver, None),
        ([0, 0, 1], UP, Part::Rider, None),
    ])
}
