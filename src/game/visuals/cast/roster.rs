//! Quem aparece na vitrine e o que cada um sabe fazer.
use crate::game::{
    campaign::village::NpcId,
    enemies::{BossKind, Kind},
    heroes::HeroId,
    magic::Rune,
    visuals::{
        art::{At, Painter},
        creatures, foes, mine, models,
        motion::{Build, Feat},
    },
};
use std::path::Path;

/// Onde ficam os modelos ainda em avaliação, fora da pasta do jogo.
pub const DRAFTS: &str = "prototipos/tripo";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Figure {
    Hero(HeroId),
    Foe(Kind, Option<Rune>, bool),
    Npc(NpcId),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// Arquivo GLB com esqueleto, no endereço que o Bevy entende.
    Model(String),
    /// Boneco de peças, desenhado em código.
    Pieces(Figure),
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// Nome curto, usado nos roteiros e para achar as falas.
    pub key: String,
    pub name: String,
    pub group: &'static str,
    pub body: Body,
}

impl Figure {
    pub fn paint(self, p: &mut Painter, at: At) {
        match self {
            Self::Hero(id) => models::hero(p, at, id),
            Self::Foe(kind, rune, elite) => {
                foes::paint(p, at, kind, rune, elite);
                if kind == Kind::Boss(BossKind::Bragao) {
                    for i in 0..3 {
                        foes::slab(p, at, i);
                    }
                }
            }
            Self::Npc(id) => {
                creatures::paint(p, at, id.model());
            }
        }
    }

    pub fn build(self) -> Build {
        match self {
            Self::Foe(kind, _, elite) => {
                let build = Build::of(kind);
                let size = build.size * if elite { 1.2 } else { 1. };
                Build { size, ..build }
            }
            _ => Build::PERSON,
        }
    }

    pub fn feats(self) -> &'static [(Feat, &'static str)] {
        use Feat::*;
        match self {
            Self::Hero(HeroId::Rudeus) => &[
                (Idle, "Em repouso"),
                (Walk, "Andar"),
                (Swing, "Martelada"),
                (Guard, "Escudo"),
                (Dash, "Esquiva"),
                (Hurt, "Leva dano"),
                (Down, "Abatido"),
            ],
            Self::Hero(HeroId::Mine) => &[
                (Idle, "Em repouso"),
                (Walk, "Andar"),
                (Cast, "Lança magia"),
                (Dash, "Esquiva"),
                (Hurt, "Leva dano"),
                (Down, "Abatida"),
            ],
            Self::Foe(Kind::Dummy, ..) => &[
                (Idle, "Em repouso"),
                (Hurt, "Leva dano"),
                (Fall, "Derrotado"),
            ],
            Self::Foe(Kind::Boss(_), ..) => &[
                (Idle, "Em repouso"),
                (Walk, "Andar"),
                (Warn, "Arma o golpe"),
                (Charge, "Investida"),
                (Open, "Ponto fraco aberto"),
                (Hurt, "Leva dano"),
                (Stun, "Atordoado"),
                (Fall, "Derrotado"),
            ],
            Self::Foe(..) => &[
                (Idle, "Em repouso"),
                (Walk, "Andar"),
                (Warn, "Arma o golpe"),
                (Charge, "Investida"),
                (Hurt, "Leva dano"),
                (Stun, "Atordoado"),
                (Fall, "Derrotado"),
            ],
            Self::Npc(_) => &[(Idle, "Em repouso"), (Walk, "Andar")],
        }
    }
}

/// Modelos prontos em `assets/modelos` e, dos que ainda não entraram lá, os
/// `*_animado.glb` da pasta de protótipos. Um personagem novo aparece sozinho.
fn models_on_disk(root: &Path) -> Vec<(String, String)> {
    let names = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    };
    let mut found: Vec<(String, String)> = names(&root.join("assets/modelos"))
        .into_iter()
        .filter_map(|f| Some((f.strip_suffix(".glb")?.to_owned(), format!("modelos/{f}"))))
        .collect();
    let drafts = root.join(DRAFTS);
    for dir in names(&drafts) {
        for file in names(&drafts.join(&dir)) {
            if let Some(key) = file.strip_suffix("_animado.glb")
                && !found.iter().any(|(k, _)| k == key)
            {
                found.push((key.to_owned(), format!("prototipos://{dir}/{file}")));
            }
        }
    }
    found
}

pub fn roster(root: &Path) -> Vec<Entry> {
    let title = |key: &str| {
        let mut letters = key.replace('_', " ").chars().collect::<Vec<_>>();
        if let Some(first) = letters.first_mut() {
            *first = first.to_uppercase().next().unwrap_or(*first);
        }
        letters.into_iter().collect::<String>()
    };
    let mut all: Vec<Entry> = models_on_disk(root)
        .into_iter()
        .map(|(key, path)| Entry {
            name: title(&key),
            group: "Modelos 3D",
            body: Body::Model(path),
            key,
        })
        .collect();
    let mut add = |group, key: &str, name: &str, figure| {
        // Quem já tem modelo novo fica com o nome, e o boneco de peças ganha outro.
        let taken = all.iter().any(|e: &Entry| e.key == key);
        let tail = if taken { "_pecas" } else { "" };
        all.push(Entry {
            key: format!("{key}{tail}"),
            name: name.into(),
            group,
            body: Body::Pieces(figure),
        });
    };
    let dupla = "Dupla no jogo de hoje";
    add(dupla, "mine_pecas", "Mine", Figure::Hero(HeroId::Mine));
    add(
        dupla,
        "rudeus_pecas",
        "Rudeus",
        Figure::Hero(HeroId::Rudeus),
    );
    use Kind::*;
    for (key, name, kind, rune, elite) in [
        ("automato", "Autômato", Automaton, None, false),
        (
            "automato_elite",
            "Autômato de elite",
            Automaton,
            Some(Rune::Earth),
            true,
        ),
        ("lancador", "Lançador", Shooter, Some(Rune::Fire), false),
        ("golem", "Golem", Golem, Some(Rune::Earth), false),
        ("vespa", "Vespa", Wasp, Some(Rune::Air), false),
        ("sentinela", "Sentinela", Sentry, Some(Rune::Water), false),
        ("boneco", "Boneco de treino", Dummy, None, false),
    ] {
        add("Inimigos", key, name, Figure::Foe(kind, rune, elite));
    }
    for (key, name, boss) in [
        ("caldeira_pecas", "Caldeira", BossKind::Caldeira),
        ("ignara", "Ignara", BossKind::Ignara),
        ("mare", "Maré-Funda", BossKind::Mare),
        ("bragao", "Bragão", BossKind::Bragao),
        ("zefira", "Zéfira", BossKind::Zefira),
        ("aurelia", "Aurélia", BossKind::Aurelia),
    ] {
        add("Chefes", key, name, Figure::Foe(Boss(boss), None, false));
    }
    for id in NpcId::ALL {
        add("Moradores", id.model(), id.name(), Figure::Npc(id));
    }
    all
}

/// Clipe do arquivo, grupo na lista e nome na tela. Vale para qualquer
/// personagem, e por isso os nomes não dizem quem é.
const LABELS: [(&str, &str, &str); 46] = [
    ("parada", "Parado", "Em repouso"),
    ("guarda", "Parado", "Em guarda"),
    ("flutuar", "Parado", "Flutuando no vapor"),
    ("andar", "Andar e correr", "Andar"),
    ("correr", "Andar e correr", "Correr"),
    ("correr_tras", "Andar e correr", "Correr de costas"),
    ("correr_E", "Andar e correr", "Correr para a esquerda"),
    ("correr_D", "Andar e correr", "Correr para a direita"),
    ("esquiva", "Andar e correr", "Esquiva"),
    ("escorregar", "Andar e correr", "Escorregar no gelo"),
    ("cair", "Andar e correr", "Cair"),
    ("pousar", "Andar e correr", "Pousar"),
    ("golpe_1", "Martelo e escudo", "Golpe 1: batida"),
    ("golpe_2", "Martelo e escudo", "Golpe 2: varrida"),
    ("golpe_3", "Martelo e escudo", "Golpe 3: marretada"),
    ("contra", "Martelo e escudo", "Contra-ataque"),
    ("dardo", "Magias", "Dardo"),
    ("sopro", "Magias", "Sopro"),
    ("onda", "Magias", "Onda"),
    ("muro", "Magias", "Muro"),
    ("selo", "Magias", "Selo"),
    ("orbita", "Magias", "Órbita"),
    ("elo", "Magias", "Elo"),
    ("curar", "Magias", "Cura"),
    ("dano", "Dano e queda", "Leva dano"),
    ("empurrada", "Dano e queda", "Resiste ao vento"),
    ("abatida", "Dano e queda", "Cai de joelhos"),
    ("abatida_fica", "Dano e queda", "Espera ajuda"),
    ("levantar", "Dano e queda", "Levanta"),
    ("reviver", "Dano e queda", "Ajuda a levantar"),
    ("usar", "Objetos", "Usa ou pega"),
    ("abrir_livro", "Objetos", "Abre o livro"),
    ("ler_livro", "Objetos", "Lê o livro"),
    ("carona", "Objetos", "No banco de carona"),
    ("carona_lancar", "Objetos", "Lança da carona"),
    ("conversa", "Conversa", "Conversa"),
    ("conversa_brava", "Conversa", "Dá bronca"),
    ("tedio", "Conversa", "Sem paciência"),
    ("apontar", "Conversa", "Aponta"),
    ("dar_de_ombros", "Conversa", "Dá de ombros"),
    ("rir", "Conversa", "Ri"),
    ("susto", "Conversa", "Leva um susto"),
    ("pensar", "Conversa", "Pensa"),
    ("comemorar", "Conversa", "Comemora"),
    ("acenar", "Conversa", "Acena"),
    ("triste", "Conversa", "Fica triste"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Move {
    Clip(String),
    Feat(Feat),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    pub group: &'static str,
    pub label: String,
    pub what: Move,
    pub length: f32,
    pub looped: bool,
}

/// Movimentos de um arquivo, na ordem da lista acima. O que ela não conhece vai
/// para o fim, com o próprio nome.
pub fn clips(mut found: Vec<(String, f32)>) -> Vec<Act> {
    let place = |name: &str| LABELS.iter().position(|l| l.0 == name);
    found.sort_by_key(|(name, _)| (place(name).unwrap_or(LABELS.len()), name.clone()));
    found
        .into_iter()
        .map(|(name, length)| {
            let (group, label) = match place(&name) {
                Some(i) => (LABELS[i].1, LABELS[i].2.to_owned()),
                None => ("Próprios", name.replace('_', " ")),
            };
            Act {
                group,
                label,
                length: length.max(0.05),
                looped: mine::known(&name).is_none_or(|c| c.looped),
                what: Move::Clip(name),
            }
        })
        .collect()
}

/// O escudo erguido não é um clipe do arquivo: o jogo levanta o braço por cima da
/// guarda.
pub const RAISED: &str = "Escudo erguido";

pub fn raised(acts: &[Act]) -> Option<Act> {
    let guard = acts
        .iter()
        .find(|a| a.what == Move::Clip("guarda".into()))?;
    Some(Act {
        group: "Próprios",
        label: RAISED.into(),
        ..guard.clone()
    })
}

pub fn feats(figure: Figure) -> Vec<Act> {
    figure
        .feats()
        .iter()
        .map(|&(feat, label)| Act {
            group: "Movimentos",
            label: label.into(),
            what: Move::Feat(feat),
            length: feat.length(figure.build()),
            looped: feat.looped(),
        })
        .collect()
}

/// Expressões de `mine::face`, na mesma ordem.
pub const FACES: [(&str, &str); 21] = [
    ("neutra", "Neutro"),
    ("sorrisao", "Sorrisão"),
    ("alegre", "Alegria"),
    ("riso", "Riso"),
    ("confiante", "Confiança"),
    ("ironica", "Ironia"),
    ("tedio", "Tédio"),
    ("pensativa", "Dúvida"),
    ("brava", "Raiva"),
    ("grito", "Grito"),
    ("esforco", "Esforço"),
    ("medo", "Medo"),
    ("espanto", "Espanto"),
    ("triste", "Tristeza"),
    ("dor", "Dor"),
    ("serena", "Serenidade"),
    ("piscadela", "Piscadela"),
    ("sono", "Sono"),
    ("corada", "Corada"),
    ("emburrada", "Emburrada"),
    ("terna", "Ternura"),
];

/// Falas do Rudeus no prólogo, com o rosto e o gesto de cada uma.
const RUDEUS: [(&str, &str, &str); 8] = [
    ("Conserto é carinho. Com martelo.", "confiante", "conversa"),
    (
        "Parede rachada não é parede. É porta com preguiça.",
        "ironica",
        "apontar",
    ),
    (
        "Só pra deixar claro: eu vou na frente.",
        "confiante",
        "conversa",
    ),
    ("O que ela está fazendo?", "espanto", "susto"),
    ("Um banco! De couro! Com mola!", "sorrisao", "comemorar"),
    ("Avisa antes!", "brava", "conversa_brava"),
    (
        "Autômato não nada. Estamos salvos.",
        "alegre",
        "dar_de_ombros",
    ),
    ("Estou pensando onde.", "pensativa", "pensar"),
];

pub fn lines(key: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match key {
        "mine" => &mine::demo::LINES,
        "rudeus" => &RUDEUS,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::visuals::mine::{face, known};

    #[test]
    fn todo_movimento_listado_existe() {
        for (name, ..) in LABELS {
            assert!(known(name).is_some(), "{name}");
        }
    }

    #[test]
    fn os_rostos_seguem_a_ordem_do_jogo() {
        assert!(
            FACES
                .iter()
                .map(|f| f.0)
                .eq(face::MOODS.iter().map(|m| m.0))
        );
    }

    #[test]
    fn falas_pedem_rosto_e_gesto_que_existem() {
        for (text, mood, gesture) in RUDEUS {
            assert!(FACES.iter().any(|f| f.0 == mood), "{text}");
            assert!(known(gesture).is_some(), "{text}");
        }
    }

    #[test]
    fn movimento_desconhecido_vai_para_o_fim() {
        let acts = clips(vec![
            ("martelada".into(), 0.5),
            ("correr".into(), 0.467),
            ("parada".into(), 3.2),
        ]);
        let labels: Vec<_> = acts.iter().map(|a| a.label.as_str()).collect();
        assert_eq!(labels, ["Em repouso", "Correr", "martelada"]);
        assert_eq!(acts[2].group, "Próprios");
    }

    #[test]
    fn nomes_dos_bonecos_nao_se_repetem() {
        let all = roster(Path::new(env!("CARGO_MANIFEST_DIR")));
        for (i, e) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|o| o.key != e.key), "{}", e.key);
        }
    }
}
