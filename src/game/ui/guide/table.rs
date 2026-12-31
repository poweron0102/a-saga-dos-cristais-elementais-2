//! O que cada botão faz, em cada situação. No prólogo tudo sai de [`keys`], a tabela das
//! dicas do jogo: mudou lá, muda aqui. A vila ainda tem os comandos antigos.
use super::Book;
use crate::game::{
    lang::t,
    prologue::view::{
        glyphs::{Key, cited},
        hands::Gear,
        widgets::{Deed, Seat, keys},
    },
    rules::{MINE, RUDEUS},
    ui::{GOLD, MINT, PINK},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub keys: Vec<Key>,
    pub text: String,
}

/// Uma situação com botões próprios.
pub struct View {
    /// O nome na tabela de textos.
    pub name: &'static str,
    pub faces: &'static [&'static str],
    pub ink: u32,
}

const VIEWS: [View; 3] = [
    View {
        name: "heroi.rudeus",
        faces: &["r_rudeus"],
        ink: GOLD,
    },
    View {
        name: "heroi.mine",
        faces: &["r_mine"],
        ink: PINK,
    },
    View {
        name: "guia.carro",
        faces: &["r_rudeus", "r_mine"],
        ink: MINT,
    },
];

pub fn views(book: Book) -> &'static [View] {
    match book {
        Book::Prologue { .. } => &VIEWS,
        // Na vila não há carro.
        Book::Village => &VIEWS[..2],
    }
}

pub fn commands(book: Book, view: usize, gear: Gear) -> Vec<Command> {
    let Book::Prologue { coop } = book else {
        return village(view, gear);
    };
    let seat = |who, rides| Seat {
        who,
        gear,
        coop,
        rides,
        crew: rides && !coop,
        pick: [0; 2],
    };
    match view {
        0 => lines(&seat(RUDEUS, false), &|_| true),
        1 => lines(&seat(MINE, false), &|_| true),
        _ => {
            let mut all = lines(&seat(RUDEUS, true), &|_| true);
            if coop {
                // A dois, um dirige e a outra atira.
                let hers = |d| matches!(d, Deed::Aim | Deed::Cast(_));
                all.retain(|c| c.keys != keys(Deed::Aim, &seat(RUDEUS, true)));
                all.extend(lines(&seat(MINE, true), &hers));
            }
            all
        }
    }
}

/// As linhas de quem está neste lugar. O que é de segurar entra na linha do toque quando
/// o botão é o mesmo.
fn lines(s: &Seat, fits: &dyn Fn(Deed) -> bool) -> Vec<Command> {
    let rudeus = s.who == RUDEUS;
    let pick = |on: bool, yes: &'static str, no: &'static str| t!(if on { yes } else { no });
    let mut all: Vec<(Vec<Deed>, String)> = vec![
        (
            vec![Deed::Walk],
            pick(s.rides, "comando.dirigir", "comando.andar").into(),
        ),
        (vec![Deed::Aim], t!("comando.mirar").into()),
        (vec![Deed::Hammer], t!("comando.martelo").into()),
        (vec![Deed::Guard], t!("comando.escudo").into()),
        (
            vec![Deed::Dodge],
            pick(rudeus, "comando.contra_atacar", "comando.esquivar").into(),
        ),
    ];
    let four = |deed: fn(usize) -> Deed| (0..4).map(deed).collect::<Vec<_>>();
    if s.gear.pad() {
        // Cada magia é um botão de um lado do controle.
        for i in 0..4 {
            let text = if s.rides {
                t!("comando.mine_magia", n = i + 1)
            } else {
                t!("comando.magia", n = i + 1)
            };
            all.push((vec![Deed::Cast(i)], text));
        }
    } else {
        let text = pick(s.rides, "comando.mine_lanca", "comando.lancar");
        all.push((four(Deed::Cast), text.into()));
    }
    all.extend([
        (
            vec![Deed::Pick],
            pick(rudeus, "comando.escolher_magia", "comando.escolher_maquina").into(),
        ),
        (four(Deed::Ask), t!("comando.pedir").into()),
        (four(Deed::Summon), t!("comando.segurar.chamar").into()),
        (vec![Deed::Next], t!("comando.outra_maquina").into()),
        (
            vec![Deed::Mount],
            t!(match (s.rides, rudeus) {
                (true, _) => "comando.descer",
                (_, true) => "comando.subir",
                _ => "comando.carona",
            })
            .into(),
        ),
        (
            vec![Deed::Recall],
            pick(
                Deed::Recall.holds(s.gear),
                "comando.segurar.recolher",
                "comando.recolher",
            )
            .into(),
        ),
        (vec![Deed::Heal], t!("comando.curar").into()),
        (
            vec![Deed::HealAlly],
            pick(
                rudeus,
                "comando.segurar.curar_mine",
                "comando.segurar.curar_rudeus",
            )
            .into(),
        ),
        (
            vec![Deed::Swap],
            pick(rudeus, "comando.jogar_mine", "comando.jogar_rudeus").into(),
        ),
        (vec![Deed::Bench], t!("comando.menus").into()),
        (vec![Deed::Skip], t!("comando.passar").into()),
        (vec![Deed::See], t!("comando.ver").into()),
        (vec![Deed::Pause], t!("comando.pausar").into()),
    ]);
    let mut out: Vec<Command> = vec![];
    for (deeds, text) in all {
        if !fits(deeds[0]) {
            continue;
        }
        let keys: Vec<Key> = deeds.iter().flat_map(|d| keys(*d, s)).collect();
        if keys.is_empty() {
            continue;
        }
        let holds = deeds[0].holds(s.gear);
        match out.iter_mut().find(|c| c.keys == keys) {
            Some(c) if holds => {
                c.text = t!("comando.tocar_ou_segurar", toque = c.text, acao = text);
            }
            Some(c) => c.text = format!("{}. {text}", c.text),
            None if holds => out.push(Command {
                keys,
                text: t!("comando.segurar", acao = text),
            }),
            None => out.push(Command { keys, text }),
        }
    }
    out
}

/// O que os dois têm igual na vila e nos setores. O par de `intent::bindings`.
const SHARED: [(&str, &str); 7] = [
    ("{WASD|L}", "Andar"),
    ("{Setas,mouse|R}", "Mirar"),
    ("{C|}", "Segurar: reanimar"),
    (
        "{|R3}",
        "Segurar: reanimar. Com um golpe junto: ordem ao parceiro",
    ),
    ("{F|L3}", "Trocar de herói"),
    ("{Tab|select}", "Oficina e Grimório"),
    ("{Esc|start}", "Pausar"),
];
const HIS: [(&str, &str); 9] = [
    ("{J,esq|RT,X}", "Martelo, reparo e coleta"),
    ("{K,dir|LT}", "Escudo e aparo"),
    ("{E|RB}", "Implantar ou conversar"),
    ("{Espaço|A}", "Esquivar"),
    ("{Q|LB}", "Curar-se. Segurar: curar o aliado"),
    ("{1,2,3|lados,cima}", "Escolher o projeto"),
    ("{R|baixo}", "Girar o projeto"),
    ("{H|B}", "Desmontar na mira"),
    ("{Z,X,V,B|}", "Pedir ataque, proteção, infusão ou volta"),
];
const HERS: [(&str, &str); 10] = [
    ("{J,esq|RT}", "Projétil, 9 de mana"),
    ("{K,dir|LT}", "Área, 24 de mana"),
    ("{E|RB}", "Infusão, 18 de mana, ou conversar"),
    ("{1|A}", "Runa de Fogo"),
    ("{2|B}", "Runa de Água"),
    ("{3|X}", "Runa de Terra"),
    ("{4|Y}", "Runa de Ar"),
    ("{Espaço|LB}", "Esquivar"),
    ("{Q|cima}", "Curar-se. Segurar: curar o aliado"),
    ("{Z,X,B|}", "Pedir ataque, proteção ou volta"),
];

fn village(view: usize, gear: Gear) -> Vec<Command> {
    let own = if view == RUDEUS { &HIS[..] } else { &HERS[..] };
    let all = SHARED[..2].iter().chain(own).chain(&SHARED[2..]);
    all.map(|(keys, text)| Command {
        keys: cited(keys, gear),
        text: (*text).into(),
    })
    .filter(|c| !c.keys.is_empty())
    .collect()
}
