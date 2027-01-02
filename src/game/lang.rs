//! Os textos do jogo, numa tabela por língua em `assets/idiomas/`. O código só conhece as
//! chaves: `t!("menu.sair")`, ou `t!("quem.controle", n = 2)` quando a frase tem lugares a
//! preencher. As falas do roteiro ficam na mesma tabela, pelo nome da conversa.
//!
//! Uma língua nova é um arquivo a mais ali e uma linha em [`FILES`].
use super::settings::Settings;
use bevy::{prelude::*, window::PrimaryWindow};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    collections::HashMap,
    fmt::Display,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

/// O código de cada língua e a tabela dela. As tabelas vão dentro do programa: assim a
/// versão web já abre com os textos. O que faltar numa delas sai na primeira.
const FILES: &[(&str, &str)] = &[
    ("pt", include_str!("../../assets/idiomas/pt.ron")),
    ("en", include_str!("../../assets/idiomas/en.ron")),
];

/// O texto de uma chave, na língua de agora. Com `nome = valor`, preenche os `{nome}`.
macro_rules! t {
    ($key:expr) => {
        $crate::game::lang::text($key)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::game::lang::fill(
            $key,
            &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+],
        )
    };
}
pub(crate) use t;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    /// O nome da língua, escrito nela mesma.
    #[serde(rename = "nome")]
    name: String,
    #[serde(rename = "textos")]
    texts: HashMap<String, String>,
    #[serde(rename = "falas")]
    talks: HashMap<String, Vec<String>>,
}

fn tables() -> &'static [Table] {
    static TABLES: OnceLock<Vec<Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let read = |(code, text): &(&str, &str)| {
            ron::from_str(text).unwrap_or_else(|e| panic!("assets/idiomas/{code}.ron: {e}"))
        };
        FILES.iter().map(read).collect()
    })
}

/// Uma das línguas de [`FILES`]. Nas opções salvas fica o código dela.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lang(usize);

/// A língua em uso. É global porque as regras também dão nome às coisas, e elas não
/// conhecem o Bevy. Quem precisa saber que ela mudou olha [`Spoken`].
static NOW: AtomicUsize = AtomicUsize::new(0);

impl Lang {
    fn code(self) -> &'static str {
        FILES[self.0].0
    }
    pub fn name(self) -> &'static str {
        &tables()[self.0].name
    }
    pub fn find(code: &str) -> Option<Self> {
        FILES.iter().position(|f| f.0 == code).map(Self)
    }
    /// A próxima da lista, ou a anterior. Depois da última vem a primeira.
    pub fn turn(self, next: bool) -> Self {
        let by = if next { 1 } else { FILES.len() - 1 };
        Self((self.0 + by) % FILES.len())
    }

    /// A língua deste aparelho, para a primeira vez.
    pub fn of_device() -> Self {
        Self::like(locale().as_deref().unwrap_or(""))
    }
    /// `pt_BR.UTF-8` e `pt-BR` viram a tabela `pt`. Quem fala uma língua que ainda não há
    /// lê em inglês, e quem não diz nenhuma, em português.
    fn like(locale: &str) -> Self {
        let code = locale.split(['-', '_', '.']).next().unwrap_or("");
        if matches!(code, "" | "C" | "POSIX") {
            return Self::default();
        }
        let code = code.to_lowercase();
        Self::find(&code).or(Self::find("en")).unwrap_or_default()
    }
}

/// O que o sistema diz da língua de quem usa.
fn locale() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return super::web::language();
    #[cfg(not(target_arch = "wasm32"))]
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|v| !v.is_empty())
}

impl Serialize for Lang {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}
impl<'de> Deserialize<'de> for Lang {
    /// Uma língua que saiu do jogo não pode levar as outras opções junto.
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self::find(&String::deserialize(d)?).unwrap_or_default())
    }
}

/// Procura na língua de agora e, se faltar, na primeira.
fn look<T: ?Sized>(find: impl Fn(&'static Table) -> Option<&'static T>) -> Option<&'static T> {
    let all = tables();
    find(&all[NOW.load(Ordering::Relaxed)]).or_else(|| find(&all[0]))
}

/// O código da língua de agora.
pub fn code() -> &'static str {
    Lang(NOW.load(Ordering::Relaxed)).code()
}

#[cfg(test)]
fn table_of(code: &str) -> &'static Table {
    &tables()[Lang::find(code).unwrap().0]
}
#[cfg(test)]
pub fn talks_of(code: &str) -> &'static HashMap<String, Vec<String>> {
    &table_of(code).talks
}
#[cfg(test)]
pub fn text_of(code: &str, key: &str) -> &'static str {
    &table_of(code).texts[key]
}

pub fn text(key: &str) -> &'static str {
    #[cfg(test)]
    tests::SEEN.with_borrow_mut(|s| s.insert(key.to_owned()));
    look(|t| t.texts.get(key).map(String::as_str)).unwrap_or_else(|| {
        debug_assert!(false, "falta o texto {key} em assets/idiomas/pt.ron");
        "?"
    })
}

pub fn fill(key: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut out = text(key).to_owned();
    for (name, value) in values {
        out = out.replace(&format!("{{{name}}}"), &value.to_string());
    }
    out
}

/// As falas de uma conversa, na forma `R alegre/apontar: texto`.
pub fn talk(id: &str) -> &'static [String] {
    look(|t| t.talks.get(id).map(Vec::as_slice)).unwrap_or_else(|| {
        debug_assert!(false, "falta a conversa {id} em assets/idiomas/pt.ron");
        &[]
    })
}

/// A língua que está na tela. Muda quando alguém escolhe outra nas opções, e é a deixa
/// para refazer o que já estava escrito.
#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub struct Spoken(pub Lang);

/// Começa na língua das opções, antes de qualquer tela existir.
pub fn plugin(app: &mut App) {
    let lang = app.world().resource::<Settings>().language;
    NOW.store(lang.0, Ordering::Relaxed);
    app.insert_resource(Spoken(lang))
        .add_systems(Startup, entitle)
        .add_systems(
            PreUpdate,
            (follow, entitle.run_if(resource_changed::<Spoken>))
                .chain()
                .run_if(resource_changed::<Settings>),
        );
}

fn follow(settings: Res<Settings>, mut spoken: ResMut<Spoken>) {
    if spoken.set_if_neq(Spoken(settings.language)) {
        NOW.store(settings.language.0, Ordering::Relaxed);
    }
}

/// O nome do jogo na janela.
fn entitle(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut window in &mut windows {
        window.title = t!("jogo.nome").into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            city::yard::DRILLS,
            game::{Voice, cue},
            kit,
        },
        rules::{
            Feat,
            parts::{Family, Part},
            spell::{Effect, Form, Glyph, Rune, Trigger, glyph_on, when},
        },
        visuals::mine,
    };
    use std::{cell::RefCell, collections::HashSet, path::Path};

    thread_local! {
        /// As chaves pedidas neste teste.
        pub static SEEN: RefCell<HashSet<String>> = RefCell::default();
    }

    /// Todo o código do jogo, menos os testes deste arquivo.
    fn source() -> String {
        fn read(dir: &Path, all: &mut String) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    read(&path, all);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let end = text
                        .find("mod tests {")
                        .filter(|_| path.ends_with("lang.rs"));
                    all.push_str(&text[..end.unwrap_or(text.len())]);
                }
            }
        }
        let mut all = String::new();
        read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all
    }

    /// Os `{nomes}` de uma frase, em ordem.
    fn places(text: &str) -> Vec<&str> {
        let mut all: Vec<&str> = text
            .split('{')
            .skip(1)
            .map(|p| p.split_once('}').expect("chave aberta").0)
            .collect();
        all.sort();
        all
    }

    /// As línguas têm as mesmas chaves, com os mesmos lugares a preencher.
    #[test]
    fn as_tabelas_dizem_as_mesmas_coisas() {
        let mut wrong = vec![];
        let first = &tables()[0];
        for ((code, _), table) in FILES.iter().zip(tables()) {
            for (key, text) in &first.texts {
                match table.texts.get(key) {
                    None => wrong.push(format!("{code}: falta o texto {key}")),
                    Some(t) if t.trim().is_empty() => {
                        wrong.push(format!("{code}: o texto {key} está vazio"));
                    }
                    Some(t) if places(t) != places(text) => {
                        wrong.push(format!("{code}: {key} pede {:?}", places(text)));
                    }
                    _ => {}
                }
            }
            for key in table.texts.keys().filter(|k| !first.texts.contains_key(*k)) {
                wrong.push(format!("{code}: sobra o texto {key}"));
            }
            for (id, lines) in &first.talks {
                let Some(talk) = table.talks.get(id) else {
                    wrong.push(format!("{code}: falta a conversa {id}"));
                    continue;
                };
                let heads = |all: &[String]| -> Vec<_> {
                    let head = |l: &String| l.split_once(": ").map(|l| l.0.to_owned());
                    all.iter().map(head).collect()
                };
                if heads(talk) != heads(lines) {
                    wrong.push(format!("{code}: {id} pede {:?}", heads(lines)));
                }
            }
            for id in table.talks.keys().filter(|k| !first.talks.contains_key(*k)) {
                wrong.push(format!("{code}: sobra a conversa {id}"));
            }
        }
        wrong.sort();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// Numa chave repetida vale a última, sem aviso nenhum.
    #[test]
    fn nenhuma_chave_se_repete() {
        for (code, text) in FILES {
            let mut seen = HashSet::new();
            for line in text.lines() {
                let key = line
                    .trim()
                    .strip_prefix('"')
                    .and_then(|l| l.split_once("\": "));
                if let Some((key, _)) = key {
                    assert!(seen.insert(key), "{code}: {key} aparece duas vezes");
                }
            }
            let table = &tables()[Lang::find(code).unwrap().0];
            assert_eq!(seen.len(), table.texts.len() + table.talks.len());
        }
    }

    /// Pede o texto de tudo cuja chave é montada na hora.
    fn name_everything() {
        for p in Part::ALL {
            p.name();
            p.about();
            p.relays();
        }
        for f in Family::SHOWN {
            f.name();
        }
        for f in Feat::ALL {
            f.name();
            f.about();
        }
        for d in &DRILLS {
            d.name();
        }
        for r in Rune::ALL {
            r.name();
            r.about();
            kit::shelf(r);
            if let Rune::Trigger(t) = r {
                when(t, Form::Dart, None);
                when(t, Form::Dart, Some("x"));
            }
            if let Rune::Form(f) = r {
                f.bare();
                for g in Glyph::ALL {
                    glyph_on(g, f);
                }
            }
        }
        for e in Effect::ALL {
            e.name();
            e.deed();
        }
        for base in crate::game::rules::parts::BASES {
            for tail in ["arma", "runica", "arma_runica"] {
                text(&format!("maquina.{base}.{tail}"));
            }
        }
        assert_eq!(Trigger::ALL.len(), 3);
    }

    /// O código não pede chave que falta, e a tabela não guarda texto que ninguém usa.
    #[test]
    fn o_codigo_e_a_tabela_combinam() {
        let first = &tables()[0];
        let code = source();
        SEEN.with_borrow_mut(HashSet::clear);
        name_everything();
        let seen = SEEN.take();
        let literals: HashSet<&str> = code.split('"').collect();
        let mut wrong = vec![];
        for key in first.texts.keys() {
            if !literals.contains(key.as_str()) && !seen.contains(key) {
                wrong.push(format!("ninguém usa o texto {key}"));
            }
        }
        // Uma chave se reconhece pela primeira parte, que é um dos assuntos da tabela.
        let topic = |key: &str| key.split_once('.').map(|k| k.0.to_owned());
        let topics: HashSet<_> = first.texts.keys().filter_map(|k| topic(k)).collect();
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c);
        for key in literals.iter().filter(|k| k.chars().all(plain)) {
            let known = topic(key).is_some_and(|t| topics.contains(&t));
            if known && !first.texts.contains_key(*key) {
                wrong.push(format!("falta o texto {key}"));
            }
        }
        wrong.sort();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// Toda conversa do roteiro está na tabela, com todos os passos, e o contrário.
    #[test]
    fn o_roteiro_e_a_tabela_combinam() {
        let script = concat!(
            include_str!("prologue/script.rs"),
            include_str!("prologue/cutscene.rs"),
            include_str!("prologue/city/story.rs"),
            include_str!("prologue/city/yard.rs")
        );
        let mut asked: HashSet<String> = HashSet::new();
        let id = |call: &str| call.split('"').nth(1).unwrap().to_owned();
        for call in ["say(", "say_with(", "shout("] {
            // A primeira parte do arquivo vem antes de qualquer chamada.
            for rest in script.split(call).skip(1) {
                if rest.trim_start().starts_with('"') {
                    asked.insert(id(rest));
                }
            }
        }
        for rest in script.split(".clue(").skip(1) {
            let steps = rest.split_once("&[").unwrap().1.split_once(']').unwrap().0;
            let count = steps.split(',').filter(|s| !s.trim().is_empty()).count();
            asked.extend((0..count).map(|k| format!("{}-{k}", id(rest))));
        }
        for rest in script.split(" secret(").skip(1) {
            // O nome do segredo vem antes, e o da conversa é o último.
            let call = rest.split_once(");").unwrap().0;
            if call.trim_start().starts_with("cx(") {
                asked.insert(call.split('"').rev().nth(1).unwrap().to_owned());
            }
        }
        // Na cidade, uma missão se pede numa cena, e o papo de cada morador fica na ficha dele.
        let city = script
            .split(" meet(&cx, ")
            .chain(script.split(" meet(cx, "));
        for rest in city.skip(1).filter(|r| r.starts_with('"')) {
            asked.insert(id(rest));
        }
        for rest in script.split("talk_over(").skip(1) {
            let args = rest.trim_start().trim_start_matches("cx,").trim_start();
            if args.starts_with('"') {
                asked.insert(id(args));
            }
        }
        for rest in script
            .split("queue(")
            .skip(1)
            .filter(|r| r.starts_with('"'))
        {
            asked.insert(id(rest));
        }
        for rest in script.split("bark(\"").skip(1) {
            asked.insert(id(&format!("\"{rest}")));
        }
        asked.extend((0..3).map(|k| format!("sopa_entregue-{k}")));
        for text in include_str!("prologue/folk.rs")
            .split('"')
            .chain(script.split('"'))
        {
            if text.starts_with("papo-") {
                asked.insert(text.to_owned());
            }
        }
        let told: HashSet<String> = tables()[0].talks.keys().cloned().collect();
        let missing: Vec<_> = asked.difference(&told).collect();
        let idle: Vec<_> = told.difference(&asked).collect();
        assert!(missing.is_empty(), "faltam na tabela: {missing:?}");
        assert!(idle.is_empty(), "sobram na tabela: {idle:?}");
        assert!(told.len() > 100);
    }

    /// Toda fala pede um rosto e um gesto que o modelo tem.
    #[test]
    fn as_falas_usam_rostos_e_gestos_que_existem() {
        for line in tables()[0].talks.values().flatten() {
            let (who, mood, act, text) = cue(line);
            mine::face::mood(mood);
            // Um morador também tem os gestos que são só dele.
            let own = match who {
                Voice::Folk(soul) => soul.own(act).is_some(),
                _ => false,
            };
            if !own {
                mine::clip(act);
            }
            assert!(!text.is_empty(), "{line}");
        }
    }

    #[test]
    fn preencher_troca_todos_os_lugares() {
        assert_eq!(t!("quem.controle", n = 2), "Controle 2");
        assert_eq!(t!("fim.segredos_de", total = 7, n = 3), "3 de 7");
    }

    #[test]
    fn a_lingua_do_aparelho_escolhe_a_tabela() {
        let [pt, en] = ["pt", "en"].map(|c| Lang::find(c).unwrap());
        for (locale, lang) in [
            ("pt_BR.UTF-8", pt),
            ("pt-PT", pt),
            ("PT", pt),
            ("en_US.UTF-8", en),
            ("en", en),
            ("ja-JP", en),
            ("C.UTF-8", pt),
            ("", pt),
        ] {
            assert_eq!(Lang::like(locale), lang, "{locale}");
        }
    }

    #[test]
    fn a_lingua_salva_e_um_codigo() {
        let en = Lang::find("en").unwrap();
        assert_eq!(ron::to_string(&en).unwrap(), "\"en\"");
        assert_eq!(ron::from_str::<Lang>("\"en\"").unwrap(), en);
        // De uma versão que tinha outra língua.
        assert_eq!(ron::from_str::<Lang>("\"xx\"").unwrap(), Lang::default());
        assert_eq!(en.turn(true).turn(false), en);
    }
}
