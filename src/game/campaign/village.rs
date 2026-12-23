//! Vila da Cidadela-Forja: moradores, portais, loja e pátio de treino.
use super::{
    Progress, REACTOR, Sector, Upgrade, VILLAGE,
    script::{After, Cinema, talk},
};
use crate::game::{
    Tick,
    combat::Layer,
    decay,
    enemies::{Enemy, Kind, spawn},
    ground,
    heroes::Hero,
    intent::{ControlMode, PlayerIntent},
    maps::Terrain,
    simulating,
    tutorial::{RoomEntity, Run},
};
use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NpcId {
    Brasa,
    Selenio,
    Odete,
    Varga,
    Tico,
    Nilo,
    Iris,
    Faisca,
}

impl NpcId {
    pub const ALL: [Self; 8] = [
        Self::Brasa,
        Self::Selenio,
        Self::Odete,
        Self::Varga,
        Self::Tico,
        Self::Nilo,
        Self::Iris,
        Self::Faisca,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Brasa => "Mestra Brasa",
            Self::Selenio => "Arquimago Selênio",
            Self::Odete => "Dona Odete",
            Self::Varga => "Capitã Varga",
            Self::Tico => "Tico",
            Self::Nilo => "Nilo",
            Self::Iris => "Íris",
            Self::Faisca => "Faísca",
        }
    }
    /// Nome do modelo em `visuals::creatures`.
    pub fn model(self) -> &'static str {
        match self {
            Self::Brasa => "brasa",
            Self::Selenio => "selenio",
            Self::Odete => "odete",
            Self::Varga => "varga",
            Self::Tico => "tico",
            Self::Nilo => "nilo",
            Self::Iris => "iris",
            Self::Faisca => "faisca",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Brasa => 0xffa05c,
            Self::Selenio => 0xc8a4ff,
            Self::Odete => 0xffd873,
            Self::Varga => 0xff9c9c,
            Self::Tico => 0xa9e08a,
            Self::Nilo => 0x8fd0ff,
            Self::Iris => 0x7fe6cf,
            Self::Faisca => 0x86f6ff,
        }
    }
    pub fn shop(self) -> Option<Upgrade> {
        match self {
            Self::Brasa => Some(Upgrade::Carga),
            Self::Selenio => Some(Upgrade::Mana),
            Self::Odete => Some(Upgrade::Vida),
            Self::Varga => Some(Upgrade::Dano),
            _ => None,
        }
    }
    fn home(self) -> (Vec2, Vec2) {
        // Posição e para onde olha.
        match self {
            Self::Brasa => (Vec2::new(-8., 0.6), Vec2::new(0.7, 0.7)),
            Self::Selenio => (Vec2::new(8., 0.6), Vec2::new(-0.4, 0.9)),
            Self::Odete => (Vec2::new(-9., 10.4), Vec2::new(0.8, 0.5)),
            Self::Varga => (Vec2::new(2.6, -8.), Vec2::new(0., 1.)),
            Self::Tico => (Vec2::new(8.6, 9.), Vec2::new(-0.4, 0.9)),
            Self::Nilo => (Vec2::new(-16., 2.4), Vec2::new(-0.9, 0.4)),
            Self::Iris => (Vec2::new(4.6, 3.6), Vec2::new(0.3, 0.9)),
            Self::Faisca => (Vec2::new(-1.5, 8.), Vec2::new(0.3, 0.9)),
        }
    }
}

#[derive(Component)]
pub struct Npc {
    pub id: NpcId,
    pub facing: Vec2,
    home: Vec2,
    wander: f32,
}

/// Portais dos setores e do Reator.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Doorway {
    Sector(Sector),
    Reactor,
}

/// Com quem dá para interagir agora.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Nearby(pub Option<Contact>);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Contact {
    Npc(NpcId),
    Door(Doorway),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    Nothing,
    Story,
    Shop,
}

pub fn news(id: NpcId, p: &Progress) -> News {
    if !p.saw(&talk(id, p).0) {
        return News::Story;
    }
    match id.shop().and_then(|u| p.price(u)) {
        Some(price) if price <= p.fragments => News::Shop,
        _ => News::Nothing,
    }
}

pub const PORTALS: [(Doorway, Vec2); 5] = [
    (Doorway::Sector(Sector::Fogo), Vec2::new(-14., -12.)),
    (Doorway::Sector(Sector::Agua), Vec2::new(-8., -12.)),
    (Doorway::Sector(Sector::Terra), Vec2::new(8., -12.)),
    (Doorway::Sector(Sector::Ar), Vec2::new(14., -12.)),
    (Doorway::Reactor, Vec2::new(0., -12.4)),
];

pub fn plugin(app: &mut App) {
    app.init_resource::<Nearby>().add_systems(
        FixedUpdate,
        (stroll, approach)
            .chain()
            .after(Tick::Intents)
            .before(Tick::Heroes)
            .run_if(simulating),
    );
}

pub fn populate(commands: &mut Commands) {
    for id in NpcId::ALL {
        let (home, facing) = id.home();
        let mut e = commands.spawn((
            RoomEntity,
            Npc {
                id,
                facing: facing.normalize(),
                home,
                wander: 3.,
            },
            Visibility::default(),
            Transform::from_translation(ground(home, 0.)),
        ));
        if id != NpcId::Faisca {
            e.insert((Collider::cylinder(0.42, 2.4), Layer::Environment.layers()));
        }
    }
    for (door, at) in PORTALS {
        commands.spawn((
            RoomEntity,
            door,
            Visibility::default(),
            Transform::from_translation(ground(at, 0.)),
        ));
    }
    for at in [
        Vec2::new(13., 7.),
        Vec2::new(17., 8.),
        Vec2::new(14.6, 10.6),
    ] {
        spawn(commands, at, Enemy::of(Kind::Dummy));
    }
}

/// Faísca passeia pela praça e guia a primeira visita.
fn stroll(
    time: Res<Time<Fixed>>,
    run: Res<Run>,
    terrain: Res<Terrain>,
    progress: Res<Progress>,
    mode: Res<ControlMode>,
    heroes: Query<(&Transform, &Hero), Without<Npc>>,
    mut npcs: Query<(&mut Npc, &mut Transform)>,
) {
    if run.room != VILLAGE {
        return;
    }
    let dt = time.delta_secs();
    let Some(leader) = heroes
        .iter()
        .find(|(_, h)| mode.human(h.id))
        .map(|(t, _)| t.translation.xz())
    else {
        return;
    };
    for (mut n, mut t) in &mut npcs {
        let pos = t.translation.xz();
        if n.id != NpcId::Faisca {
            // Moradores olham para quem chega perto.
            let d = leader - pos;
            let goal = if d.length() < 3.6 {
                d.normalize_or(n.facing)
            } else {
                n.id.home().1.normalize()
            };
            let next = n.facing.lerp(goal, (dt * 7.).min(1.));
            n.facing = next.normalize_or(goal);
            continue;
        }
        // Primeiro até Brasa, depois até Varga, depois passeio livre.
        let goal = if !progress.saw("Mestra Brasa-0") {
            Some(NpcId::Brasa.home().0 + Vec2::new(1.9, 1.4))
        } else if progress.cleared.len() <= 4 && !progress.saw("Capitã Varga-0") {
            Some(NpcId::Varga.home().0 + Vec2::new(-1.6, 1.4))
        } else {
            None
        };
        let (target, pace) = match goal {
            // Deixa que a vejam antes de sair, e espera quem ficou para trás.
            Some(_) if n.wander > 0. => {
                decay(&mut n.wander, dt);
                (pos, 0.)
            }
            Some(g) if leader.distance(pos) < 7. || pos.distance(g) < 0.6 => (g, 4.6),
            Some(_) => (pos, 0.),
            None => {
                decay(&mut n.wander, dt);
                if n.wander == 0. {
                    let k = time.elapsed_secs() * 1.7;
                    n.home = Vec2::new(k.sin() * 5., 5.5 + k.cos() * 2.5);
                    n.wander = 5.;
                }
                (n.home, 2.4)
            }
        };
        let d = target - pos;
        if d.length() > 0.4 && pace > 0. {
            let dir = terrain.heading(pos, target);
            n.facing = dir.normalize_or(n.facing);
            t.translation = ground(pos + dir * dt * pace, 0.);
        } else if leader.distance(pos) < 4. {
            n.facing = (leader - pos).normalize_or(n.facing);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn approach(
    run: Res<Run>,
    mode: Res<ControlMode>,
    mut nearby: ResMut<Nearby>,
    mut progress: ResMut<Progress>,
    mut cinema: ResMut<Cinema>,
    mut heroes: Query<(&Transform, &Hero, &mut PlayerIntent)>,
    npcs: Query<(&Npc, &Transform)>,
    doors: Query<(&Doorway, &Transform)>,
) {
    if run.room != VILLAGE {
        nearby.set_if_neq(Nearby(None));
        return;
    }
    let mut found = None;
    for (at, h, mut input) in &mut heroes {
        if !mode.human(h.id) {
            continue;
        }
        let pos = at.translation.xz();
        let contact = npcs
            .iter()
            .map(|(n, t)| (Contact::Npc(n.id), t.translation.xz().distance(pos)))
            .chain(
                doors
                    .iter()
                    .map(|(d, t)| (Contact::Door(*d), t.translation.xz().distance(pos) - 0.4)),
            )
            .filter(|(_, d)| *d < 2.)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((contact, _)) = contact else {
            continue;
        };
        found = found.or(Some(contact));
        // Só E / RB: o clique que avança a fala não pode reabrir a conversa.
        if !input.special || cinema.busy() {
            continue;
        }
        input.special = false;
        match contact {
            Contact::Npc(id) => {
                let (key, lines) = talk(id, &progress);
                progress.witness(&key);
                cinema.play(lines, id.shop().map_or(After::Nothing, After::Shop));
            }
            Contact::Door(Doorway::Sector(s)) => cinema.play([], After::Portal(s)),
            Contact::Door(Doorway::Reactor) => {
                if progress.open(REACTOR) {
                    cinema.play([], After::Reactor);
                } else {
                    let left = 4 - progress.count();
                    cinema.play(
                        [super::script::Beat::Say(
                            super::script::Speaker::Npc(NpcId::Varga),
                            match left {
                                1 => "Falta um cristal para o portão do Reator ceder.",
                                2 => "Faltam dois cristais para o portão do Reator ceder.",
                                3 => "Faltam três cristais para o portão do Reator ceder.",
                                _ => "O portão do Reator só cede com os quatro cristais.",
                            },
                        )],
                        After::Nothing,
                    );
                }
            }
        }
    }
    nearby.set_if_neq(Nearby(found));
}
