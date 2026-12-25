//! Peças das máquinas do Rudeus: encaixe por face, espelho e leitura do projeto.
//! Porte de `prototipos/arsenal/src/maquina.js`, com os bancos do prólogo.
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
    pub const SHOWN: [(Self, &'static str); 5] = [
        (Self::Body, "Estrutura"),
        (Self::Motion, "Movimento"),
        (Self::Near, "De perto"),
        (Self::Far, "De longe"),
        (Self::Trick, "Truques"),
    ];
}

pub struct Sheet {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub charge: u32,
    pub hp: f32,
    pub mass: f32,
    /// A face da frente precisa ficar livre.
    pub mouth: bool,
    /// Em cima de outra peça, aponta para este lado em vez de para o céu.
    pub lying: Option<u8>,
    pub about: &'static str,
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
            ($id:literal, $name:literal, $family:ident, $charge:literal, $hp:literal, $mass:literal, $mouth:literal, $lying:expr, $about:literal) => {{
                static S: Sheet = Sheet {
                    id: $id,
                    name: $name,
                    family: Family::$family,
                    charge: $charge,
                    hp: $hp,
                    mass: $mass,
                    mouth: $mouth,
                    lying: $lying,
                    about: $about,
                };
                &S
            }};
        }
        match self {
            Self::Furnace => sheet!(
                "fornalha",
                "Fornalha",
                Core,
                0,
                110.,
                2.2,
                false,
                None,
                "O coração a vapor. Tudo que se prende nela funciona. Se cair, a máquina explode."
            ),
            Self::Block => sheet!(
                "bloco",
                "Bloco",
                Body,
                1,
                60.,
                0.7,
                false,
                None,
                "Dá forma e protege. Também atropela."
            ),
            Self::Plate => sheet!(
                "placa",
                "Blindagem",
                Body,
                2,
                190.,
                1.2,
                true,
                None,
                "Aguenta muito, para tiro e varre inimigos pela frente."
            ),
            Self::Head => sheet!(
                "cabeca",
                "Cabeça",
                Body,
                3,
                80.,
                0.8,
                false,
                None,
                "Olha sempre para o inimigo. O que estiver preso nela mira junto."
            ),
            Self::Rotor => sheet!(
                "rotor",
                "Rotor",
                Body,
                3,
                80.,
                0.8,
                false,
                None,
                "Gira sem parar. O que estiver preso nele vira hélice."
            ),
            Self::Wheel => sheet!(
                "roda",
                "Roda",
                Motion,
                1,
                60.,
                0.5,
                false,
                None,
                "Com rodas a máquina caça sozinha, ou você sobe e dirige."
            ),
            Self::Rocket => sheet!(
                "rojao",
                "Rojão",
                Motion,
                3,
                50.,
                0.6,
                true,
                Some(2),
                "Arranque violento para o lado oposto da chama. Voa por cima de buraco."
            ),
            Self::Fan => sheet!(
                "ventilador",
                "Ventilador",
                Motion,
                3,
                55.,
                0.7,
                true,
                Some(0),
                "Sopra inimigos para longe e espalha o fogo deles. Devolve pedrada."
            ),
            Self::Saw => sheet!(
                "serra",
                "Serra",
                Near,
                3,
                80.,
                0.8,
                true,
                Some(0),
                "Corta sem parar tudo que encosta. Fatia de verdade."
            ),
            Self::Spikes => sheet!(
                "espinhos",
                "Espinhos",
                Near,
                2,
                100.,
                0.7,
                true,
                None,
                "Quanto mais rápida a batida, maior o estrago."
            ),
            Self::Fist => sheet!(
                "punho",
                "Punho",
                Near,
                3,
                80.,
                1.0,
                true,
                Some(0),
                "Soca quem chega perto e manda para longe. Quebra parede rachada."
            ),
            Self::Spring => sheet!(
                "mola",
                "Mola",
                Near,
                2,
                60.,
                0.5,
                true,
                None,
                "Arremessa quem encosta, inimigo ou herói, para o alto e para a frente dela."
            ),
            Self::Repeater => sheet!(
                "repetidora",
                "Repetidora",
                Far,
                4,
                55.,
                0.8,
                true,
                Some(0),
                "Virotes rápidos em linha reta."
            ),
            Self::Cannon => sheet!(
                "canhao",
                "Canhão",
                Far,
                5,
                65.,
                1.4,
                true,
                Some(0),
                "Bala explosiva em arco. Passa por cima de muro e dá coice."
            ),
            Self::Emitter => sheet!(
                "emissor",
                "Lança-chamas",
                Far,
                4,
                60.,
                0.8,
                true,
                Some(0),
                "Cospe fogo da fornalha. Com magia da Mine, cospe o elemento dela."
            ),
            Self::Coil => sheet!(
                "bobina",
                "Bobina",
                Far,
                4,
                50.,
                0.8,
                false,
                None,
                "Raio que salta entre inimigos. Molhados conduzem longe."
            ),
            Self::Magnet => sheet!(
                "ima",
                "Ímã",
                Trick,
                4,
                60.,
                1.0,
                false,
                None,
                "Puxa autômatos para perto. Ponha algo cruel ao lado."
            ),
            Self::Reliquary => sheet!(
                "relicario",
                "Relicário",
                Trick,
                4,
                80.,
                0.8,
                false,
                None,
                "Engole a magia da Mine e a repete. A arma encostada nele passa a dispará-la."
            ),
            Self::Barrel => sheet!(
                "barril",
                "Barril",
                Trick,
                2,
                25.,
                0.7,
                false,
                None,
                "Explode numa batida forte, com fogo ou quando quebra."
            ),
            Self::Driver => sheet!(
                "piloto",
                "Banco piloto",
                Motion,
                1,
                70.,
                0.4,
                false,
                None,
                "Rudeus senta aqui e dirige. Vai em cima de outra peça."
            ),
            Self::Rider => sheet!(
                "carona",
                "Banco carona",
                Motion,
                1,
                70.,
                0.4,
                false,
                None,
                "Mine vai junto e lança magia daqui. Vai em cima de outra peça."
            ),
        }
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
        Some(match self {
            Cannon => "a bala abre a magia onde cair",
            Fist => "o soco solta a magia",
            Saw => "o corte solta a magia",
            Spikes => "a batida solta a magia",
            Spring => "o arremesso solta a magia",
            Repeater => "um virote em cada seis leva a magia",
            Emitter => "a magia sai na ponta do jato",
            Coil => "a magia sai onde o raio termina",
            Fan => "sopra a magia para longe",
            Rocket => "solta a magia ao acender",
            Plate => "a pancada recebida solta a magia",
            Barrel => "a explosão solta a magia em dobro",
            _ => return None,
        })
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
            return Some("O banco vai em cima de uma peça.".into());
        }
        if self
            .get(beside(k, DOWN))
            .is_some_and(|below| below.part.seat())
        {
            return Some("Aí em cima já senta alguém.".into());
        }
        if part.seat() && self.count(part) > 0 {
            return Some("Um banco desses por máquina.".into());
        }
        if !self.has(on) {
            return Some("Encaixe em uma peça da máquina.".into());
        }
        if !inside(k) {
            return Some("Passou do tamanho máximo.".into());
        }
        if self.has(k) {
            return Some("Já tem uma peça aqui.".into());
        }
        if part == Part::Wheel && (k[1] > 0 || d == UP) {
            return Some("Roda vai rente ao chão, do lado de uma peça de baixo.".into());
        }
        for x in 0..5 {
            if let Some(b) = self.get(beside(k, opposite(x)))
                && b.part.sheet().mouth
                && b.dir == x
            {
                return Some(format!("Taparia a frente de {}.", b.part.sheet().name));
            }
        }
        let total = self.charge() + sheet.charge;
        if total > limits.project {
            return Some(format!("Passou da Carga: {total} de {}.", limits.project));
        }
        if self.directions(k, d, part).is_empty() {
            return Some("Não sobra lado livre para apontar.".into());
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
            return (*name).into();
        }
        use Part::*;
        let base = if self.wheels() > 0 {
            "Carro"
        } else if self.count(Head) > 0 {
            "Torre"
        } else if self.count(Rotor) > 0 {
            "Pião"
        } else {
            "Engenho"
        };
        let rune = match (self.count(Reliquary) > 0, base) {
            (false, _) => "",
            (_, "Torre") => " rúnica",
            _ => " rúnico",
        };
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
            Some((g, _)) => format!("{base} de {}{rune}", g.sheet().name),
            None if !rune.is_empty() => format!("{base}{rune}"),
            None if !self.ready() => "Vazio".into(),
            None if self.wheels() > 0 => "Carroça".into(),
            None => "Barricada".into(),
        }
    }

    /// O que o jogador deveria saber antes de testar.
    pub fn advice(&self) -> Option<String> {
        for (k, p) in &self.0 {
            if p.part.turns() && !self.0.iter().any(|(_, q)| q.on == Some(*k)) {
                return Some(format!(
                    "{} sem nada preso. Encaixe uma arma nela.",
                    p.part.sheet().name
                ));
            }
        }
        if self.0.len() == 1 {
            return Some("Clique em uma face da Fornalha para encaixar a primeira peça.".into());
        }
        if self.count(Part::Wheel) > self.wheels() {
            return Some("Roda atravessada não puxa a máquina. Vire com R.".into());
        }
        (self.wheels() == 1)
            .then(|| "Uma roda só arrasta de lado. Ponha pelo menos duas.".to_owned())
    }
}

pub fn speed_of(mass: f32, wheels: u32) -> f32 {
    (2.6 + wheels.min(8) as f32 * 6.5 / mass).clamp(2.4, 7.)
}

type Model = (&'static str, fn() -> Plan);

/// Projetos com nome próprio: os que o prólogo entrega.
pub const MODELS: [Model; 3] = [
    ("Carrinho", cart),
    ("Carro de Serra", saw_cart),
    ("Carro da dupla", duo_cart),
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
