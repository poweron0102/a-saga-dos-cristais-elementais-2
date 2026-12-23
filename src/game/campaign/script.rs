//! Cenas e conversas: os textos e o tocador que os avança.
use super::{Progress, Sector, Upgrade, village::NpcId};
use crate::game::{
    PlayState,
    camera::{Framing, Shake},
    enemies::BossKind,
    heroes::HeroId,
    tutorial::Run,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Hero(HeroId),
    Npc(NpcId),
    Boss(BossKind),
}

impl Speaker {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hero(HeroId::Rudeus) => "Rudeus",
            Self::Hero(HeroId::Mine) => "Mine",
            Self::Npc(n) => n.name(),
            Self::Boss(b) => b.name(),
        }
    }
    /// Posição na folha de retratos 4 × 4.
    pub fn portrait(self) -> usize {
        match self {
            Self::Hero(HeroId::Rudeus) => 0,
            Self::Hero(HeroId::Mine) => 1,
            Self::Npc(n) => 2 + n as usize,
            Self::Boss(b) => match b {
                BossKind::Ignara => 10,
                BossKind::Mare => 11,
                BossKind::Bragao => 12,
                BossKind::Zefira => 13,
                BossKind::Aurelia => 14,
                BossKind::Caldeira => 15,
            },
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Hero(h) => h.color(),
            Self::Npc(n) => n.color(),
            Self::Boss(b) => match b {
                BossKind::Ignara | BossKind::Caldeira => 0xff8a5c,
                BossKind::Mare => 0x6fc3ff,
                BossKind::Bragao => 0xa8dc7a,
                BossKind::Zefira => 0xd5fff2,
                BossKind::Aurelia => 0xd8b4ff,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    Say(Speaker, &'static str),
    /// Leva a câmera a um ponto, com altura de enquadramento e duração.
    Look(Vec2, f32, f32),
    /// Cartão de nome com subtítulo.
    Card(&'static str, &'static str),
    /// Ilustração em tela cheia com legenda.
    Picture(&'static str, &'static str),
    Quake(f32),
}

impl Beat {
    pub fn text(&self) -> &'static str {
        match self {
            Self::Say(_, t) | Self::Picture(_, t) => t,
            _ => "",
        }
    }
    /// Tempo de falas curtas de câmera, que avançam sozinhas.
    fn timed(&self) -> Option<f32> {
        match self {
            Self::Look(_, _, s) => Some(*s),
            Self::Card(..) => Some(2.6),
            Self::Quake(_) => Some(0.),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum After {
    #[default]
    Nothing,
    Room(u8),
    Shop(Upgrade),
    Portal(Sector),
    Reactor,
    Credits,
}

/// Cena em andamento.
#[derive(Resource, Default)]
pub struct Cinema {
    pub beats: Vec<Beat>,
    pub at: usize,
    pub clock: f32,
    after: After,
    waiting: bool,
    /// Encerra a cena no primeiro passo. Usado nos testes.
    pub instant: bool,
}

/// Pedido de avanço ou de pulo, vindo dos controles.
#[derive(Resource, Default)]
pub struct Cue {
    pub next: bool,
    pub skip: bool,
}

/// Destino pedido pela última cena, lido pela interface.
#[derive(Resource, Default)]
pub struct Counter(pub After);

pub const LETTERS: f32 = 52.;

impl Cinema {
    pub fn play(&mut self, beats: impl Into<Vec<Beat>>, after: After) {
        self.beats = beats.into();
        self.at = 0;
        self.clock = 0.;
        self.after = after;
        self.waiting = true;
    }
    pub fn beat(&self) -> Option<&Beat> {
        self.beats.get(self.at)
    }
    /// Quantas letras da fala já apareceram.
    pub fn letters(&self) -> usize {
        (self.clock * LETTERS) as usize
    }
    pub fn busy(&self) -> bool {
        self.waiting
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Cinema>()
        .init_resource::<Cue>()
        .init_resource::<Counter>()
        .add_systems(
            Update,
            (
                begin.run_if(crate::game::simulating),
                roll.run_if(in_state(PlayState::Scene)),
            ),
        );
}

/// Prólogo, chegada à vila e epílogo. Só no jogo com janela.
pub fn tell(run: Res<Run>, mut progress: ResMut<Progress>, mut cinema: ResMut<Cinema>) {
    if cinema.busy() || run.pending.is_some() {
        return;
    }
    let (key, beats): (_, fn() -> Vec<Beat>) = match run.room {
        1 => ("abertura", opening),
        super::VILLAGE if progress.finished => ("epilogo", epilogue),
        super::VILLAGE => ("chegada", arrival),
        _ => return,
    };
    if !progress.saw(key) {
        progress.witness(key);
        let after = if key == "epilogo" {
            After::Credits
        } else {
            After::Nothing
        };
        cinema.play(beats(), after);
    }
}

fn begin(mut cinema: ResMut<Cinema>, mut state: ResMut<NextState<PlayState>>) {
    if cinema.waiting {
        cinema.waiting = false;
        state.set(PlayState::Scene);
    }
}

#[allow(clippy::too_many_arguments)]
fn roll(
    time: Res<Time<Real>>,
    mut cinema: ResMut<Cinema>,
    mut cue: ResMut<Cue>,
    mut run: ResMut<Run>,
    mut counter: ResMut<Counter>,
    mut state: ResMut<NextState<PlayState>>,
    mut framing: Option<ResMut<Framing>>,
    mut shake: Option<ResMut<Shake>>,
) {
    let c = &mut *cinema;
    let next = std::mem::take(&mut cue.next);
    let skip = std::mem::take(&mut cue.skip) || c.instant;
    let entering = c.clock == 0.;
    c.clock += time.delta_secs().clamp(0.0001, 0.1);
    let Some(&beat) = c.beats.get(c.at).filter(|_| !skip) else {
        if let Some(f) = &mut framing {
            f.0 = None;
        }
        c.beats.clear();
        c.at = 0;
        match std::mem::take(&mut c.after) {
            After::Nothing => state.set(run.playing_state()),
            After::Room(room) => {
                run.pending = Some(room);
                run.engaged = false;
                state.set(PlayState::Exploring);
            }
            other => {
                counter.0 = other;
                state.set(PlayState::Panel);
            }
        }
        return;
    };
    if entering {
        match beat {
            Beat::Look(at, height, _) => {
                if let Some(f) = &mut framing {
                    f.0 = Some((at, height));
                }
            }
            Beat::Quake(k) => {
                if let Some(s) = &mut shake {
                    s.0 = k;
                }
            }
            _ => {}
        }
    }
    let total = beat.text().chars().count();
    let advance = match beat.timed() {
        Some(s) => c.clock >= s || next,
        // O primeiro toque completa o texto. O segundo avança.
        None if next && c.letters() < total => {
            c.clock = total as f32 / LETTERS + 0.01;
            false
        }
        None => next,
    };
    if advance {
        c.at += 1;
        c.clock = 0.;
    }
}

use Beat::*;
const RUDEUS: Speaker = Speaker::Hero(HeroId::Rudeus);
const MINE: Speaker = Speaker::Hero(HeroId::Mine);
const fn npc(id: NpcId) -> Speaker {
    Speaker::Npc(id)
}
use NpcId::*;

pub fn opening() -> Vec<Beat> {
    vec![
        Picture(
            "cidade",
            "A Cidadela-Forja nasceu sobre quatro Veios de cristal: Fogo, Água, Terra e Ar.",
        ),
        Picture(
            "colapso",
            "Numa única noite, os quatro se apagaram. Ninguém nas duas guildas soube dizer por quê.",
        ),
        Picture(
            "dupla",
            "A Ordem mandou seu melhor artífice. O Conclave, sua melhor tecelã. Nenhum dos dois pediu companhia.",
        ),
        Say(RUDEUS, "Só pra deixar claro: eu vou na frente."),
        Say(MINE, "Ótimo. Assim você acha as armadilhas primeiro."),
    ]
}

pub fn arrival() -> Vec<Beat> {
    vec![
        Look(Vec2::new(0., 1.), 17., 2.2),
        Say(npc(Varga), "Vocês derrubaram a Caldeira? Os dois? Juntos?"),
        Say(MINE, "Ele bateu, eu pensei."),
        Say(RUDEUS, "Ela apontou, eu resolvi."),
        Look(Vec2::new(0., -10.), 17., 2.),
        Say(
            npc(Varga),
            "Quatro portais, quatro setores. Escolham qualquer um.",
        ),
        Look(Vec2::new(-8., 1.), 12., 1.4),
        Say(
            npc(Brasa),
            "Antes, passem na forja. A primeira melhoria é por minha conta.",
        ),
    ]
}

pub fn boss_intro(kind: BossKind, at: Vec2) -> Vec<Beat> {
    let b = Speaker::Boss(kind);
    let mut beats = vec![Look(at, 13., 1.3), Quake(0.9)];
    beats.extend(match kind {
        BossKind::Ignara => vec![
            Card("Ignara", "A Salamandra-Rainha"),
            Say(
                b,
                "O fogo voltou a dormir... e vocês me acordam com PASSOS?",
            ),
            Say(
                MINE,
                "Quando ela inchar, eu esfrio. Fica perto de um pilar.",
            ),
        ],
        BossKind::Mare => vec![
            Card("Maré-Funda", "O Leviatã"),
            Say(b, "Tudo que afunda me pertence."),
            Say(
                RUDEUS,
                "Ela só fica exposta com a cabeça pra fora. Congela essa coisa!",
            ),
        ],
        BossKind::Bragao => vec![
            Card("Bragão", "O Colosso de Basalto"),
            Say(b, "Eu. Sou. Parede."),
            Say(
                MINE,
                "Três placas no corpo. Ar, Explosão ou Estilhaços arrancam.",
            ),
        ],
        BossKind::Zefira => vec![
            Card("Zéfira", "A Fênix da Tempestade"),
            Say(b, "Nenhum martelo jamais tocou o meu céu."),
            Say(
                RUDEUS,
                "Então eu devolvo as penas dela no escudo. Uma hora ela desce.",
            ),
        ],
        BossKind::Aurelia => vec![
            Card("Aurélia", "A Arconte Prismática"),
            Say(
                b,
                "Eu forjei esta cidade. Eu teci as runas dela. Com as duas mãos.",
            ),
            Say(
                MINE,
                "Artífice e tecelã ao mesmo tempo? Isso não está em livro nenhum.",
            ),
            Say(
                b,
                "Claro que não. As guildas rasgaram a página quando me esqueceram.",
            ),
            Say(
                b,
                "Vou fundir os cristais num só e começar de novo. Sem Ordem. Sem Conclave.",
            ),
            Say(RUDEUS, "E sem as pessoas que moram lá em cima?"),
        ],
        BossKind::Caldeira => vec![Card("Autômato Caldeira", "Guardião da Antecâmara")],
    });
    beats
}

pub fn boss_defeat(kind: BossKind, sector: Option<Sector>) -> Vec<Beat> {
    let b = Speaker::Boss(kind);
    match kind {
        BossKind::Ignara => vec![
            Quake(1.),
            Say(b, "Que frio... que descanso bom..."),
            Card("Cristal do Fogo", "Morteiro e glifo Dividir liberados"),
            Say(MINE, "Ela não estava com raiva. Estava com febre."),
            Say(
                RUDEUS,
                "Alguém drenou o Veio e deixou ela queimando sozinha.",
            ),
        ],
        BossKind::Mare => vec![
            Quake(1.),
            Say(b, "A maré... volta... sempre volta..."),
            Card("Cristal da Água", "Escudo de Campo e glifo Eco liberados"),
            Say(RUDEUS, "Tem uma marca aqui. Engrenagem com runa dentro."),
            Say(MINE, "Nenhuma das guildas usa isso."),
        ],
        BossKind::Bragao => vec![
            Quake(1.4),
            Say(b, "Ela... pediu pra eu... esperar."),
            Card(
                "Cristal da Terra",
                "Aço Arcano e glifo Atravessar liberados",
            ),
            Say(MINE, "Ela quem?"),
            Say(RUDEUS, "Quem quer que seja, faz muito tempo."),
        ],
        BossKind::Zefira => vec![
            Quake(1.),
            Say(b, "O céu cabe nos dois. Que inveja."),
            Card("Cristal do Ar", "Bobina e glifo Acelerar liberados"),
            Say(RUDEUS, "Admite: aparar pena foi estiloso."),
            Say(MINE, "Foi. Não conta pra ninguém que eu disse."),
        ],
        BossKind::Aurelia => vec![
            Quake(1.6),
            Say(
                b,
                "Um conserta. A outra canta. E o cristal... responde aos dois.",
            ),
            Say(
                MINE,
                "Não precisa ser uma pessoa só. Dá trabalho, mas funciona.",
            ),
            Say(
                RUDEUS,
                "Vem com a gente. Tem uma página faltando num livro.",
            ),
            Say(b, "...Vocês brigam o tempo todo."),
            Say(MINE, "O tempo todo."),
            Picture(
                "final",
                "Naquela noite, a Ordem e o Conclave acenderam a mesma praça. E o nome de Aurélia voltou para a pedra da fonte.",
            ),
        ],
        BossKind::Caldeira => {
            let _ = sector;
            vec![Quake(1.)]
        }
    }
}

pub fn boss_again(kind: BossKind) -> Vec<Beat> {
    vec![Quake(1.), Card(kind.name(), "Vencido outra vez")]
}

pub fn epilogue() -> Vec<Beat> {
    vec![
        Look(Vec2::ZERO, 15., 2.4),
        Say(
            npc(Iris),
            "Quatro cores acesas, duas guildas na mesma mesa. Isso dá uma canção.",
        ),
        Say(npc(Odete), "Dá é um jantar. Sentem, os dois."),
        Say(RUDEUS, "Então... mesma dupla no próximo desastre?"),
        Say(MINE, "Só se eu for na frente."),
        Card("A Saga dos Cristais Elementais II", "Obrigado por jogar"),
    ]
}

/// Conversa de um morador conforme o progresso. A chave diz se já foi vista.
pub fn talk(id: NpcId, p: &Progress) -> (String, Vec<Beat>) {
    let n = p.count();
    let stage = match n {
        _ if p.finished => 4,
        0 if !p.saw(&key(id, 0)) => 0,
        0 | 1 => 1,
        2 | 3 => 2,
        _ => 3,
    };
    let me = npc(id);
    let lines: Vec<Beat> = match (id, stage) {
        (Brasa, 0) => vec![
            Say(
                me,
                "Mestra Brasa. Ferreira, chefe da Ordem e dona deste calor todo.",
            ),
            Say(
                me,
                "Mais Carga, mais peças em campo. Toma, essa primeira é presente.",
            ),
        ],
        (Brasa, 1) => vec![Say(
            me,
            "Blinda o núcleo. Torre bonita sem ferro na frente vira sucata bonita.",
        )],
        (Brasa, 2) => vec![
            Say(
                me,
                "Engrenagem com runa dentro? Meu avô raspava essa marca das bigornas velhas.",
            ),
            Say(me, "Dizia que dava azar. Acho que dava era vergonha."),
        ],
        (Brasa, 3) => vec![Say(
            me,
            "O Reator abriu. Leva tudo que couber na sua Carga.",
        )],
        (Brasa, _) => vec![Say(
            me,
            "Mandei gravar o nome da Aurélia na bigorna grande. Fundo, pra ninguém raspar.",
        )],
        (Selenio, 0) => vec![
            Say(
                me,
                "Selênio, arquimago do Conclave. Fale baixo, as runas escutam.",
            ),
            Say(
                me,
                "Posso alargar sua mana. E lembre: água apaga fogo, fogo consome ar...",
            ),
            Say(
                MINE,
                "...ar desgasta terra, terra represa água. Eu passei na prova, mestre.",
            ),
        ],
        (Selenio, 1) => vec![Say(
            me,
            "Duas runas, uma reação. A ordem não importa, a hora importa.",
        )],
        (Selenio, 2) => vec![Say(
            me,
            "Procurei seu símbolo nos arquivos. Achei uma página arrancada com muito cuidado.",
        )],
        (Selenio, 3) => vec![Say(
            me,
            "Uma tecelã que também forjava... Nós sabíamos. Que os cristais nos perdoem.",
        )],
        (Selenio, _) => vec![Say(
            me,
            "Devolvemos a página ao livro. Ficou torta. Está perfeita.",
        )],
        (Odete, 0) => vec![
            Say(
                me,
                "Ai, que magrinhos! Eu sou a Odete. Aqui ninguém desce pros setores de barriga vazia.",
            ),
            Say(
                me,
                "Meu caldo aguenta pancada. Traga uns Fragmentos que eu capricho.",
            ),
        ],
        (Odete, 1) => vec![Say(
            me,
            "Segura o botão de cura perto do amigo e ela vai pra ele. Dividir é tempero.",
        )],
        (Odete, 2) => vec![Say(
            me,
            "O pessoal da Ordem sentou com o do Conclave ontem. Foi por falta de cadeira, mas sentou.",
        )],
        (Odete, 3) => vec![Say(
            me,
            "Vão, resolvam e voltem. Vou deixar a panela no fogo.",
        )],
        (Odete, _) => vec![Say(
            me,
            "A moça da coroa repetiu três vezes. Disse que fazia uns trezentos anos.",
        )],
        (Varga, 0) => vec![
            Say(
                me,
                "Capitã Varga. Portão aberto, regra simples: quem entra, volta.",
            ),
            Say(
                me,
                "Cada setor tem três fases e um guardião. Treino comigo deixa o golpe mais pesado.",
            ),
        ],
        (Varga, 1) => vec![Say(
            me,
            "Marca vermelha no chão enche até estourar. Saia antes ou esquive na hora.",
        )],
        (Varga, 2) => vec![Say(
            me,
            "Metade dos portais calmos. Meus guardas voltaram a dormir. Obrigada.",
        )],
        (Varga, 3) => vec![Say(
            me,
            "O portão do Reator é aquele grande atrás de mim. Não vou mentir: é o pior deles.",
        )],
        (Varga, _) => vec![Say(me, "Quem entra, volta. Vocês cumpriram a regra.")],
        (Tico, 0) => vec![
            Say(
                me,
                "Uau! O Rudeus DE VERDADE! Eu sou o Tico! Posso ver o martelo? Posso segurar?",
            ),
            Say(RUDEUS, "Pode ver."),
            Say(
                me,
                "Aqui no pátio dá pra testar projeto nos bonecos! Eles aguentam tudo!",
            ),
        ],
        (Tico, 1) => vec![Say(
            me,
            "Ferro na frente, balista atrás! E a Mine pode infundir a torre inteira de uma vez!",
        )],
        (Tico, 2) => vec![Say(
            me,
            "Morteiro não acerta de perto. Eu descobri. O boneco também descobriu.",
        )],
        (Tico, 3) => vec![Say(
            me,
            "Quando eu crescer quero ser artífice E tecelão. Pode? O arquimago ficou quieto.",
        )],
        (Tico, _) => vec![Say(me, "A Aurélia vai me ensinar os dois! OS DOIS!")],
        (Nilo, 0) => vec![
            Say(me, "Nilo. Pesco aqui desde antes do canal ter nome."),
            Say(
                me,
                "Quer atravessar água funda? Gelo. Água com Ar. Dez segundos e olhe onde pisa.",
            ),
        ],
        (Nilo, 1) => vec![Say(
            me,
            "Rajada chegando, fique atrás de um bloco. Peixe esperto usa pedra.",
        )],
        (Nilo, 2) => vec![Say(
            me,
            "A água mudou de cheiro. Cheiro de coisa voltando pro lugar.",
        )],
        (Nilo, 3) => vec![Say(
            me,
            "Vi uma luz de quatro cores descendo pro Reator. Bonita. Triste, também.",
        )],
        (Nilo, _) => vec![Say(me, "Peguei um peixe hoje. Só um. Dia bom.")],
        (Iris, 0) => vec![
            Say(me, "Íris, barda. Eu junto as memórias que a cidade perdeu."),
            Say(
                me,
                "Em cada fase há um pergaminho escondido. Me traga e eu conto o que ele diz.",
            ),
        ],
        (Iris, _) => memories(me, p),
        (Faisca, 0) => vec![Say(
            me,
            "Yip! (A raposa de cristal cheira suas botas e aprova.)",
        )],
        (Faisca, 1) => vec![Say(me, "Yip yip! (Ela aponta o focinho para os portais.)")],
        (Faisca, 2) => vec![Say(me, "Prrr. (Duas cores novas brilham na cauda dela.)")],
        (Faisca, 3) => vec![Say(
            me,
            "...Yip. (Ela encosta a cabeça na sua mão. Está com medo.)",
        )],
        (Faisca, _) => vec![Say(me, "YIP! (Quatro cores. A cauda não para.)")],
    };
    (key(id, stage), lines)
}

fn key(id: NpcId, stage: u8) -> String {
    format!("{}-{stage}", id.name())
}

/// Íris lê as memórias encontradas, uma por setor, na ordem da história.
fn memories(me: Speaker, p: &Progress) -> Vec<Beat> {
    let found = p.memories.len();
    if found == 0 {
        return vec![Say(
            me,
            "Nenhum pergaminho ainda? Olhe os cantos que parecem inúteis. São os melhores.",
        )];
    }
    const PAGES: [&str; 6] = [
        "\"Hoje a Ordem me chamou de tecelã, e o Conclave me chamou de ferreira. Os dois como ofensa.\"",
        "\"Assentei a primeira pedra da praça com as duas mãos. Cabia todo mundo.\"",
        "\"Dividiram a oficina com uma parede. Pediram que eu escolhesse um lado para dormir.\"",
        "\"Bragão perguntou quanto tempo devia esperar. Eu disse: até eu voltar.\"",
        "\"Rasparam meu nome da fonte. A água continua saindo. Fui eu que fiz a bomba.\"",
        "\"Se ninguém lembra que era uma cidade só, eu faço ser uma só outra vez.\"",
    ];
    let mut beats = vec![Say(
        me,
        match found {
            1 => "Um pergaminho! Deixe-me ver a letra...",
            2..=5 => "Mais um pedaço. A letra é sempre a mesma.",
            _ => "Está quase tudo aqui. Escute do começo.",
        },
    )];
    let pages = (found * PAGES.len()).div_ceil(13).clamp(1, PAGES.len());
    beats.extend(PAGES[..pages].iter().map(|t| Say(me, t)));
    beats
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everyone_has_something_to_say_and_lines_fit_the_box() {
        let mut beats = opening();
        beats.extend(arrival());
        beats.extend(epilogue());
        for kind in [
            BossKind::Ignara,
            BossKind::Mare,
            BossKind::Bragao,
            BossKind::Zefira,
            BossKind::Aurelia,
        ] {
            beats.extend(boss_intro(kind, Vec2::ZERO));
            beats.extend(boss_defeat(kind, None));
        }
        for id in NpcId::ALL {
            let mut p = Progress::default();
            let first = talk(id, &p);
            assert!(!first.1.is_empty());
            p.witness(&first.0);
            for step in 0..6 {
                let (_, lines) = talk(id, &p);
                assert!(!lines.is_empty(), "{id:?}");
                beats.extend(lines);
                if step < 4 {
                    p.crystals[step] = true;
                    p.memories.extend([step as u8, 9]);
                } else {
                    p.finished = true;
                }
            }
        }
        for b in beats {
            assert!(b.text().chars().count() <= 135, "fala longa: {}", b.text());
        }
    }
}
