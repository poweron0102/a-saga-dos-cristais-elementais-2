//! A dublagem. As falas gravadas ficam em `assets/vozes/<língua>/`, e a tabela ao lado diz
//! quanto cada uma dura e a hora de cada palavra. Tudo vem de `tools/dublagem.py`.
//!
//! Uma língua sem tabela aqui, ou uma fala sem gravação, continua só com o texto.
use super::{lang, settings::Settings};
use bevy::{audio::Volume, ecs::system::SystemParam, prelude::*};
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

const FILES: &[(&str, &str)] = &[
    ("pt", include_str!("../../assets/vozes/pt.ron")),
    ("en", include_str!("../../assets/vozes/en.ron")),
];

/// Uma fala gravada: a duração e o começo e o fim de cada palavra, em centésimos.
#[derive(Deserialize)]
pub struct Take(u32, Vec<(u32, u32)>);

type Table = HashMap<String, Take>;

fn tables() -> &'static [Table] {
    static TABLES: OnceLock<Vec<Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let read = |(code, text): &(&str, &str)| {
            ron::from_str(text).unwrap_or_else(|e| panic!("assets/vozes/{code}.ron: {e}"))
        };
        FILES.iter().map(read).collect()
    })
}

/// A gravação desta fala na língua de agora.
pub fn take(name: &str) -> Option<&'static Take> {
    let at = FILES.iter().position(|f| f.0 == lang::code())?;
    tables()[at].get(name)
}

/// Onde cada palavra do texto começa e acaba, em letras.
fn words(text: &str) -> Vec<(usize, usize)> {
    let mut all = vec![];
    let mut open = None;
    let mut n = 0;
    for c in text.chars() {
        match (c.is_whitespace(), open) {
            (false, None) => open = Some(n),
            (true, Some(from)) => {
                all.push((from, n));
                open = None;
            }
            _ => {}
        }
        n += 1;
    }
    all.extend(open.map(|from| (from, n)));
    all
}

impl Take {
    pub fn seconds(&self) -> f32 {
        self.0 as f32 / 100.
    }

    /// Cada palavra: de que letra a que letra, e de que segundo a que segundo.
    pub fn spans(&self, text: &str) -> Vec<(usize, usize, f32, f32)> {
        words(text)
            .into_iter()
            .zip(&self.1)
            .map(|((from, to), &(a, b))| (from, to, a as f32 / 100., b as f32 / 100.))
            .collect()
    }

    /// Quantas letras do texto já foram ditas neste instante.
    pub fn letters(&self, text: &str, t: f32) -> f32 {
        let mut shown = 0.;
        for (from, to, a, b) in self.spans(text) {
            if t < a {
                break;
            }
            let k = ((t - a) / (b - a).max(0.01)).min(1.);
            shown = from as f32 + (to - from) as f32 * k;
        }
        shown
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Voices>().add_systems(
        PostUpdate,
        retune.run_if(resource_exists_and_changed::<Settings>),
    );
}

/// O som de uma fala.
#[derive(Component)]
pub struct Speech;

struct On {
    /// O número da fala e o nome dela. A mesma conversa pode voltar.
    key: (u32, String),
    sound: Entity,
    source: Handle<AudioSource>,
}

#[derive(Resource, Default)]
struct Voices {
    on: Option<On>,
    /// As próximas falas, já carregando.
    ahead: Vec<Handle<AudioSource>>,
}

fn level(s: &Settings) -> Volume {
    Volume::Linear((s.volume * s.voices) as f32 / 10000.)
}

/// Quem ouve as falas: uma por vez.
#[derive(SystemParam)]
pub struct Booth<'w, 's> {
    commands: Commands<'w, 's>,
    voices: ResMut<'w, Voices>,
    assets: Res<'w, AssetServer>,
    settings: Res<'w, Settings>,
    sinks: Query<'w, 's, &'static AudioSink, With<Speech>>,
}

impl Booth<'_, '_> {
    pub fn on(&self) -> bool {
        self.settings.volume > 0 && self.settings.voices > 0
    }

    fn load(&self, name: &str) -> Handle<AudioSource> {
        let code = lang::code();
        self.assets.load(format!("vozes/{code}/{name}.ogg"))
    }

    /// Diz esta fala, e cala a que estava no ar. Pedir de novo a mesma não faz nada.
    pub fn say(&mut self, id: u32, name: &str) {
        let on = self.voices.on.as_ref();
        if on.is_some_and(|on| on.key.0 == id && on.key.1 == name) {
            return;
        }
        self.hush();
        let source = self.load(name);
        let sound = self
            .commands
            .spawn((
                Speech,
                AudioPlayer(source.clone()),
                PlaybackSettings::DESPAWN.with_volume(level(&self.settings)),
            ))
            .id();
        self.voices.on = Some(On {
            key: (id, name.into()),
            sound,
            source,
        });
    }

    pub fn hush(&mut self) {
        if let Some(on) = self.voices.on.take() {
            // Quem chegou ao fim já saiu sozinho.
            self.commands.entity(on.sound).try_despawn();
        }
    }

    /// A fala no ar já começou a soar? Um arquivo que falta não prende a conversa.
    pub fn started(&self) -> bool {
        self.voices.on.as_ref().is_some_and(|on| {
            let state = self.assets.load_state(&on.source);
            state.is_loaded() || state.is_failed()
        })
    }

    pub fn hold(&self, still: bool) {
        for sink in &self.sinks {
            if still != sink.is_paused() {
                if still { sink.pause() } else { sink.play() }
            }
        }
    }

    /// Deixa prontas as que vêm a seguir.
    pub fn prepare<'n>(&mut self, names: impl Iterator<Item = &'n str>) {
        let next = names.map(|n| self.load(n)).collect();
        self.voices.ahead = next;
    }
}

/// O volume das opções vale também para a fala que está no ar.
fn retune(settings: Res<Settings>, mut sinks: Query<&mut AudioSink, With<Speech>>) {
    for mut sink in &mut sinks {
        sink.set_volume(level(&settings));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Todas as falas dubladas de uma língua: o nome do arquivo e o texto.
    fn script(code: &str) -> Vec<(String, &'static str)> {
        let mut all: Vec<_> = lang::talks_of(code)
            .iter()
            .flat_map(|(id, lines)| {
                let text = |l: &'static String| crate::game::prologue::game::cue(l).3;
                lines
                    .iter()
                    .enumerate()
                    .map(move |(i, l)| (format!("{id}-{i}"), text(l)))
            })
            .collect();
        for i in 1..=4 {
            let text = lang::text_of(code, &format!("abertura.{i}"));
            all.push((format!("abertura-{i}"), text));
        }
        all
    }

    /// Mudou o texto, muda a gravação: `uv run --with numpy tools/dublagem.py --lingua pt`.
    #[test]
    fn a_dublagem_acompanha_o_texto() {
        let mut wrong = vec![];
        for ((code, _), table) in FILES.iter().zip(tables()) {
            let script = script(code);
            for (name, text) in &script {
                // Sem gravação, a fala sai só no texto.
                let Some(take) = table.get(name) else {
                    println!("{code}: falta a voz de {name}");
                    continue;
                };
                if take.1.len() != words(text).len() {
                    wrong.push(format!("{code}: a voz de {name} é de outro texto"));
                }
                let file = format!("assets/vozes/{code}/{name}.ogg");
                if !Path::new(env!("CARGO_MANIFEST_DIR")).join(&file).exists() {
                    wrong.push(format!("falta {file}"));
                }
                let order = take.1.iter().flat_map(|w| [w.0, w.1]).chain([take.0]);
                if !order.is_sorted() {
                    wrong.push(format!("{code}: {name} tem palavra fora de hora"));
                }
            }
            for name in table.keys() {
                if !script.iter().any(|s| s.0 == *name) {
                    wrong.push(format!("{code}: sobra a voz {name}"));
                }
            }
        }
        wrong.sort();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn as_letras_seguem_a_voz() {
        let take = Take(200, vec![(10, 50), (100, 180)]);
        let text = "Olá, você!";
        assert_eq!(take.letters(text, 0.), 0.);
        assert!((take.letters(text, 0.3) - 2.).abs() < 0.01);
        // Na pausa entre as palavras o texto espera.
        assert!((take.letters(text, 0.9) - 4.).abs() < 0.01);
        assert!((take.letters(text, 2.) - 10.).abs() < 0.01);
    }
}
