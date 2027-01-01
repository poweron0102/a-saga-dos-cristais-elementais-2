//! Efeitos e trilha. As faixas vêm de `tools/sons.py` e ficam em laço.
use super::{
    GameState, PlayState,
    bosses::BossCue,
    campaign::{
        VILLAGE,
        script::{Beat, Cinema},
        terrain::{Frost, Gate, Weather},
    },
    combat::{Pulse, Shot},
    constructs::ConstructRoot,
    enemies::{Enemy, Fallen, Kind, Pattern},
    hazards::Strike,
    heroes::{Hero, survival::Vitality},
    settings::Settings,
    tutorial::Run,
};
use bevy::{audio::Volume, ecs::system::SystemParam, prelude::*};
use std::collections::HashMap;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .add_systems(Startup, preload)
            .add_systems(Update, (score, fade))
            .add_systems(
                Update,
                (feedback, battle, talk, warnings).run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnEnter(PlayState::TutorialComplete), |mut s: Speaker| {
                s.play("vitoria", 0.5);
            })
            .add_systems(OnEnter(PlayState::Defeat), |mut s: Speaker| {
                s.play("queda", 0.55);
            });
    }
}

const EFFECTS: [&str; 22] = [
    "metal",
    "portal",
    "prisma",
    "runa",
    "vapor",
    "impacto",
    "explosao",
    "esquiva",
    "cura",
    "fragmento",
    "foco",
    "confirmar",
    "fala",
    "aviso",
    "janela",
    "rugido",
    "portao",
    "dano",
    "gelo",
    "vento",
    "queda",
    "vitoria",
];

/// Efeitos já carregados, para o primeiro golpe não engasgar.
#[derive(Resource)]
struct Library {
    list: HashMap<&'static str, Handle<AudioSource>>,
    last: HashMap<&'static str, f32>,
}

fn preload(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Library {
        list: EFFECTS
            .into_iter()
            .map(|n| (n, assets.load(format!("sfx/{n}.ogg"))))
            .collect(),
        last: default(),
    });
}

#[derive(SystemParam)]
pub struct Speaker<'w, 's> {
    commands: Commands<'w, 's>,
    library: Option<ResMut<'w, Library>>,
    settings: Res<'w, Settings>,
    time: Res<'w, Time<Real>>,
}

impl Speaker<'_, '_> {
    pub fn play(&mut self, name: &'static str, volume: f32) {
        self.play_at(name, volume, 1.);
    }
    /// Com `speed` abaixo de 1, o som sai mais grave.
    pub fn play_at(&mut self, name: &'static str, volume: f32, speed: f32) {
        let now = self.time.elapsed_secs();
        let Some(library) = &mut self.library else {
            return;
        };
        // Vários acertos no mesmo instante soam como um só.
        if library.last.get(name).is_some_and(|t| now - t < 0.07) || self.settings.volume == 0 {
            return;
        }
        library.last.insert(name, now);
        let Some(source) = library.list.get(name) else {
            return;
        };
        self.commands.spawn((
            AudioPlayer(source.clone()),
            PlaybackSettings::DESPAWN
                .with_speed(speed)
                .with_volume(Volume::Linear(volume * self.settings.volume as f32 / 100.)),
        ));
    }
}

/// Música pedida por quem tem roteiro próprio. `Some(None)` é silêncio.
#[derive(Resource, Default, PartialEq)]
pub struct Score(pub Option<Option<&'static str>>);

/// Faixa em execução. As que saem de cena somem aos poucos.
#[derive(Component)]
struct Track {
    name: &'static str,
    level: f32,
    leaving: bool,
}

fn score(
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<State<GameState>>,
    run: Res<Run>,
    enemies: Query<&Enemy>,
    time: Res<Time<Real>>,
    asked: Res<Score>,
    mut calm: Local<f32>,
    mut tracks: Query<&mut Track>,
) {
    let boss = enemies.iter().any(|e| e.boss);
    *calm = if run.engaged {
        3.5
    } else {
        (*calm - time.delta_secs()).max(0.)
    };
    let wanted = match game.get() {
        _ if let Some(asked) = asked.0 => asked.unwrap_or_default(),
        GameState::MainMenu => "vila",
        _ if run.room == VILLAGE => "vila",
        _ if boss => "chefe",
        // Uma pausa curta entre ondas não derruba a música de combate.
        _ if *calm > 0. => "combate",
        _ => "aventura",
    };
    let mut found = false;
    for mut t in &mut tracks {
        let leaving = t.name != wanted;
        found |= !leaving;
        if t.leaving != leaving {
            t.leaving = leaving;
        }
    }
    if !found && !wanted.is_empty() {
        commands.spawn((
            Track {
                name: wanted,
                level: 0.,
                leaving: false,
            },
            AudioPlayer::new(assets.load(format!("musica/{wanted}.ogg"))),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT),
        ));
    }
}

fn fade(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    speech: Query<&AudioSink, (With<super::voice::Speech>, Without<Track>)>,
    mut under: Local<f32>,
    mut tracks: Query<(Entity, &mut Track, Option<&mut AudioSink>)>,
) {
    // A trilha abaixa enquanto alguém fala.
    let talking = speech.iter().any(|s| !s.is_paused());
    let to = if talking { 1. } else { 0. };
    *under += (to - *under) * (1. - (-5. * time.delta_secs()).exp());
    let step = time.delta_secs().min(0.1) / 1.4;
    for (e, mut t, sink) in &mut tracks {
        t.level = (t.level + if t.leaving { -step } else { step }).clamp(0., 1.);
        if t.leaving && t.level == 0. {
            commands.entity(e).despawn();
            continue;
        }
        if let Some(mut sink) = sink {
            let master = settings.volume as f32 * settings.music as f32 / 10000.;
            sink.set_volume(Volume::Linear(
                0.42 * t.level * master * (1. - 0.45 * *under),
            ));
        }
    }
}

#[derive(Default)]
struct Cues {
    overheated: bool,
    cleared: bool,
    upgraded: bool,
    memories: usize,
    ice: usize,
    gates: usize,
    gust: bool,
}

#[allow(clippy::too_many_arguments)]
fn feedback(
    mut speaker: Speaker,
    run: Res<Run>,
    weather: Res<Weather>,
    progress: Res<super::campaign::Progress>,
    mut last: Local<Cues>,
    pulses: Query<&Pulse, Added<Pulse>>,
    shots: Query<&Shot, Added<Shot>>,
    enemies: Query<&Enemy>,
    builds: Query<(), Added<ConstructRoot>>,
    frosts: Query<(), With<Frost>>,
    gates: Query<(), With<Gate>>,
) {
    let now = Cues {
        overheated: enemies.iter().any(|e| e.pattern == Pattern::Overheat),
        cleared: run.cleared,
        upgraded: run.upgraded,
        memories: progress.memories.len(),
        ice: frosts.iter().count(),
        gates: gates.iter().count(),
        gust: weather.gust().is_some(),
    };
    if now.overheated && !last.overheated {
        speaker.play("vapor", 0.5);
    }
    if (run.cleared && !last.cleared && run.room != 4)
        || (run.upgraded && !last.upgraded)
        || pulses.iter().any(|p| p.end.is_some())
    {
        speaker.play("prisma", 0.31);
    }
    if !builds.is_empty() || pulses.iter().any(|p| p.color == 0xffc372) {
        speaker.play("metal", 0.19);
    }
    if pulses.iter().any(|p| p.color == 0x6effb4) {
        speaker.play("cura", 0.34);
    }
    if shots.iter().any(|s| s.mine) {
        speaker.play("runa", 0.21);
    }
    if now.memories > last.memories {
        speaker.play("fragmento", 0.5);
    }
    if now.ice > last.ice {
        speaker.play("gelo", 0.3);
    }
    // Só conta como portão aberto quando a sala continua a mesma.
    if now.gates < last.gates && run.pending.is_none() && run.step > 0 {
        speaker.play("portao", 0.5);
    }
    if now.gust && !last.gust {
        speaker.play("vento", 0.4);
    }
    *last = now;
}

/// Golpes sofridos, quedas e avisos de ataque.
fn battle(
    mut speaker: Speaker,
    heroes: Query<(&Hero, &Vitality)>,
    fallen: Query<&Fallen, Added<Fallen>>,
    strikes: Query<Ref<Strike>>,
    mut last: Local<[f32; 2]>,
    mut dashing: Local<[bool; 2]>,
) {
    for (i, (h, v)) in heroes.iter().enumerate().take(2) {
        if v.hp < last[i] - 0.5 {
            speaker.play("dano", 0.4);
        }
        last[i] = v.hp;
        if h.dashing > 0. && !dashing[i] {
            speaker.play("esquiva", 0.22);
        }
        dashing[i] = h.dashing > 0.;
    }
    for f in &fallen {
        if matches!(f.kind, Kind::Boss(_)) {
            speaker.play("rugido", 0.7);
        } else {
            speaker.play("explosao", 0.3);
        }
    }
    let mut warn = false;
    let mut boom = false;
    for s in &strikes {
        warn |= s.is_added() && !s.ally && s.total > 0.5;
        boom |= s.left <= 0. && s.left > -0.03 && s.blocks + s.foes > 25. && s.total > 0.3;
    }
    if warn {
        speaker.play("aviso", 0.16);
    }
    if boom {
        speaker.play("explosao", 0.34);
    }
}

fn warnings(mut speaker: Speaker, mut cues: MessageReader<BossCue>) {
    for cue in cues.read() {
        match cue {
            BossCue::Window => speaker.play("janela", 0.6),
            BossCue::Phase => speaker.play("rugido", 0.55),
            BossCue::Missed => speaker.play("vapor", 0.4),
        }
    }
}

/// Um estalo suave a cada poucas letras, e o rugido na entrada do chefe.
fn talk(
    mut speaker: Speaker,
    state: Res<State<PlayState>>,
    cinema: Res<Cinema>,
    mut last: Local<(usize, usize)>,
) {
    if *state.get() != PlayState::Scene {
        return;
    }
    let Some(beat) = cinema.beat() else {
        return;
    };
    let total = beat.text().chars().count();
    let now = (cinema.at, cinema.letters().min(total) / 4);
    if now == *last {
        return;
    }
    let fresh = now.0 != last.0;
    *last = now;
    match beat {
        Beat::Say(..) if cinema.letters() < total => speaker.play("fala", 0.13),
        Beat::Quake(_) if fresh => speaker.play("rugido", 0.6),
        Beat::Card(..) if fresh => speaker.play("confirmar", 0.3),
        _ => {}
    }
}
