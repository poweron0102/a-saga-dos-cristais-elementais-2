//! O rosto da Mine: humores prontos, piscar, olhar e boca que acompanha o texto.
//! Tudo aqui é conta sobre números, sem depender do modelo.
use bevy::prelude::*;

/// Nome do humor e quanto de cada forma do rosto ele usa.
pub const MOODS: [(&str, &[(&str, f32)]); 18] = [
    ("neutra", &[]),
    ("sorrisao", &[("boca_sorrisao", 1.), ("sobr_brava", 0.35)]),
    (
        "alegre",
        &[
            ("boca_sorriso", 1.),
            ("sobr_alta", 0.6),
            ("olhos_riso", 0.12),
        ],
    ),
    (
        "riso",
        &[("olhos_riso", 1.), ("boca_riso", 1.), ("sobr_alta", 0.8)],
    ),
    (
        "confiante",
        &[
            ("boca_torta", 1.),
            ("sobr_brava", 0.45),
            ("olhos_brava", 0.35),
        ],
    ),
    (
        "ironica",
        &[
            ("olhos_tedio", 0.75),
            ("sobr_torta", 1.),
            ("boca_torta", 0.8),
        ],
    ),
    (
        "tedio",
        &[
            ("olhos_tedio", 1.),
            ("boca_bico", 0.5),
            ("sobr_torta", 0.35),
            ("olhar_E", 0.35),
        ],
    ),
    (
        "pensativa",
        &[
            ("olhar_cima", 0.6),
            ("olhar_E", 0.5),
            ("sobr_torta", 0.7),
            ("boca_bico", 0.7),
        ],
    ),
    (
        "brava",
        &[
            ("sobr_brava", 1.),
            ("olhos_brava", 1.),
            ("boca_triste", 0.75),
        ],
    ),
    (
        "grito",
        &[
            ("sobr_brava", 1.),
            ("olhos_susto", 0.7),
            ("iris_pequena", 0.35),
            ("boca_grito", 0.9),
        ],
    ),
    (
        "esforco",
        &[
            ("sobr_brava", 1.),
            ("olhos_brava", 0.7),
            ("boca_dentes", 0.9),
        ],
    ),
    (
        "medo",
        &[
            ("olhos_susto", 1.),
            ("iris_pequena", 0.75),
            ("sobr_triste", 1.),
            ("boca_triste", 0.7),
        ],
    ),
    (
        "espanto",
        &[
            ("olhos_susto", 1.),
            ("iris_pequena", 0.45),
            ("sobr_alta", 1.),
            ("fala_O", 0.9),
        ],
    ),
    (
        "triste",
        &[
            ("sobr_triste", 1.),
            ("olhos_triste", 1.),
            ("boca_triste", 0.9),
            ("olhar_baixo", 0.5),
        ],
    ),
    (
        "dor",
        &[
            ("piscar_E", 1.),
            ("piscar_D", 0.75),
            ("sobr_brava", 0.9),
            ("boca_dentes", 1.),
        ],
    ),
    (
        "serena",
        &[("piscar_E", 1.), ("piscar_D", 1.), ("boca_sorriso", 0.6)],
    ),
    (
        "piscadela",
        &[("piscar_E", 1.), ("boca_sorriso", 1.), ("sobr_alta", 0.7)],
    ),
    (
        "sono",
        &[
            ("piscar_E", 0.72),
            ("piscar_D", 0.72),
            ("sobr_triste", 0.4),
            ("fala_O", 0.25),
        ],
    ),
];

pub fn mood(name: &str) -> usize {
    MOODS
        .iter()
        .position(|m| m.0 == name)
        .unwrap_or_else(|| panic!("rosto {name} não existe"))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mask {
    Mood(usize),
}

/// Forma da boca num instante da fala.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouth {
    Shut,
    A,
    E,
    I,
    O,
    U,
}

impl Mouth {
    fn shape(self) -> Option<&'static str> {
        Some(match self {
            Self::Shut => return None,
            Self::A => "fala_A",
            Self::E => "fala_E",
            Self::I => "fala_I",
            Self::O => "fala_O",
            Self::U => "fala_U",
        })
    }
}

/// Um trecho da fala: começo em segundos, forma, abertura e letra do texto.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub at: f32,
    pub mouth: Mouth,
    pub open: f32,
    #[cfg_attr(not(feature = "lab"), allow(dead_code))]
    pub letter: usize,
}

/// Segundos por vogal. Fala animada de desenho, perto de sete sílabas por segundo.
const SYLLABLE: f32 = 0.135;

/// Lê o texto em português e devolve a boca ao longo do tempo.
pub fn read(text: &str) -> Vec<Beat> {
    let letters: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    let mut beats = vec![];
    let mut at = 0.;
    // A frase que termina em exclamação abre mais a boca.
    let loud = if text.contains('!') { 1.25 } else { 1.08 };
    for (i, &c) in letters.iter().enumerate() {
        let next = letters.get(i + 1).copied().unwrap_or(' ');
        let before = if i > 0 { letters[i - 1] } else { ' ' };
        let mouth = match c {
            'a' | 'á' | 'à' | 'â' | 'ã' => Mouth::A,
            'e' | 'é' | 'ê' => Mouth::E,
            'i' | 'í' | 'y' => Mouth::I,
            'o' | 'ó' | 'ô' | 'õ' => Mouth::O,
            // "que", "gui": o u não soa.
            'u' if "qg".contains(before) && "eiéêí".contains(next) => continue,
            'u' | 'ú' | 'ü' | 'w' => Mouth::U,
            // Lábios fechados. São o que mais vende a sincronia.
            'm' | 'b' | 'p' => {
                beats.push(Beat {
                    at,
                    mouth: Mouth::Shut,
                    open: 0.,
                    letter: i,
                });
                at += 0.055;
                continue;
            }
            'f' | 'v' => {
                beats.push(Beat {
                    at,
                    mouth: Mouth::I,
                    open: 0.35,
                    letter: i,
                });
                at += 0.05;
                continue;
            }
            ',' | ':' | ';' => {
                beats.push(Beat {
                    at,
                    mouth: Mouth::Shut,
                    open: 0.,
                    letter: i,
                });
                at += 0.20;
                continue;
            }
            '.' | '!' | '?' => {
                beats.push(Beat {
                    at,
                    mouth: Mouth::Shut,
                    open: 0.,
                    letter: i,
                });
                at += 0.30;
                continue;
            }
            _ => continue,
        };
        // Vogal colada em outra é ditongo: cada uma dura menos.
        let glued = "aeiouáéíóúâêôãõà".contains(next) || "aeiouáéíóúâêôãõà".contains(before);
        let strong = "áéíóúâêôãõ".contains(c);
        let open = loud * if strong { 1.05 } else { 0.92 };
        beats.push(Beat {
            at,
            mouth,
            open,
            letter: i,
        });
        at += SYLLABLE
            * if glued {
                0.7
            } else if strong {
                1.25
            } else {
                1.
            };
    }
    beats.push(Beat {
        at,
        mouth: Mouth::Shut,
        open: 0.,
        letter: letters.len(),
    });
    beats
}

#[derive(Component)]
pub struct Face {
    names: Vec<String>,
    now: Vec<f32>,
    pub mask: Mask,
    pub line: Option<usize>,
    /// Olhar dirigido de fora (x: esquerda/direita do personagem, y: cima/baixo).
    pub gaze: Option<Vec2>,
    beats: Vec<Beat>,
    clock: f32,
    /// Tempo até a próxima piscada e o ponto em que ela está.
    blink: (f32, f32),
    glance: (f32, Vec2, Vec2),
    seed: u32,
}

impl Face {
    pub fn new(names: &[String]) -> Self {
        for (mood, shapes) in MOODS {
            for (shape, _) in shapes {
                if !names.iter().any(|n| n == shape) {
                    error!("o rosto {mood} pede a forma {shape}, que o modelo não tem");
                }
            }
        }
        Self {
            names: names.to_vec(),
            now: vec![0.; names.len()],
            mask: Mask::Mood(0),
            line: None,
            gaze: None,
            beats: vec![],
            clock: 0.,
            blink: (1.4, 1.),
            glance: (1., Vec2::ZERO, Vec2::ZERO),
            seed: 7,
        }
    }

    pub fn speak(&mut self, text: &str) {
        self.beats = read(text);
        self.clock = 0.;
    }

    pub fn hush(&mut self) {
        self.beats.clear();
    }

    /// Quantas letras do balão já apareceram.
    #[cfg_attr(not(feature = "lab"), allow(dead_code))]
    pub fn letters(&self) -> usize {
        let end = self.beats.last().map_or(0, |b| b.letter);
        self.beats
            .iter()
            .find(|b| b.at > self.clock)
            .map_or(end, |b| b.letter)
    }

    fn chance(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    /// Boca da fala neste instante, já caminhando para a próxima.
    fn mouth(&self) -> Option<(Mouth, f32)> {
        if self.beats.is_empty() || self.clock > self.beats.last()?.at + 0.12 {
            return None;
        }
        // A boca chega um pouco antes do som, como na animação tradicional.
        let t = self.clock + 0.04;
        self.beats
            .iter()
            .rev()
            .find(|b| b.at <= t)
            .map(|b| (b.mouth, b.open))
    }

    pub fn step(&mut self, dt: f32, out: &mut [f32]) {
        self.clock += dt;
        let mut goal = vec![0f32; self.names.len()];
        let mut add = |name: &str, v: f32| {
            if let Some(i) = self.names.iter().position(|n| n == name) {
                goal[i] += v;
            }
        };
        let speech = self.mouth();
        let Mask::Mood(mood) = self.mask;
        let mut shut = 0f32;
        for (shape, v) in MOODS[mood].1 {
            // Falando, a boca do humor só tempera a boca da fala.
            let keep = match speech {
                Some(_) if shape.starts_with("fala") => 0.,
                Some((Mouth::Shut, _)) if shape.starts_with("boca") => 0.55,
                Some(_) if shape.starts_with("boca") => 0.22,
                _ => 1.,
            };
            add(shape, v * keep);
            if shape.starts_with("piscar") || *shape == "olhos_riso" {
                shut = shut.max(*v);
            }
        }
        if let Some((mouth, open)) = speech
            && let Some(shape) = mouth.shape()
        {
            add(shape, open);
        }
        // Piscar: fecha rápido, abre mais devagar, às vezes em dobro.
        self.blink.0 -= dt;
        if self.blink.0 <= 0. {
            let r = self.chance();
            self.blink = (if r < 0.16 { 0.26 } else { 1.6 + r * 3.4 }, 0.);
        }
        self.blink.1 += dt;
        let b = self.blink.1;
        let lid = if b < 0.06 {
            b / 0.06
        } else {
            (1. - (b - 0.06) / 0.12).max(0.)
        };
        // Olhar: segue o alvo pedido ou pula para um ponto perto e fica lá um tempo.
        let to = if let Some(target) = self.gaze {
            target.clamp(Vec2::splat(-1.), Vec2::splat(1.))
        } else {
            self.glance.0 -= dt;
            if self.glance.0 <= 0. {
                let (x, y, wait) = (self.chance(), self.chance(), self.chance());
                let calm = if speech.is_some() { 0.35 } else { 0.6 };
                self.glance.2 = Vec2::new((x - 0.5) * calm, (y - 0.5) * calm * 0.5);
                self.glance.0 = 0.7 + wait * 2.2;
            }
            self.glance.2
        };
        let rate = if self.gaze.is_some() { 20. } else { 28. };
        self.glance.1 = self.glance.1.lerp(to, 1. - (-rate * dt).exp());
        let look = self.glance.1;
        // O olho fechado do humor já conta. A piscada só completa.
        let lid = lid * (1. - shut);
        for (i, name) in self.names.iter().enumerate() {
            let rate = if name.starts_with("fala") {
                26.
            } else if name.starts_with("boca") {
                20.
            } else {
                13.
            };
            self.now[i] += (goal[i] - self.now[i]) * (1. - (-rate * dt).exp());
            let extra = match name.as_str() {
                "piscar_E" | "piscar_D" => lid * (1. - self.now[i]).max(0.),
                "olhar_E" => look.x.max(0.),
                "olhar_D" => (-look.x).max(0.),
                "olhar_cima" => look.y.max(0.),
                "olhar_baixo" => (-look.y).max(0.),
                _ => 0.,
            };
            if let Some(w) = out.get_mut(i) {
                *w = (self.now[i] + extra).clamp(0., 1.35);
            }
        }
        // Pálpebra meio fechada por humor e piscada somam. Sem isto passariam do ponto.
        if lid > 0. {
            for (i, name) in self.names.iter().enumerate() {
                if name.starts_with("olhos_") {
                    out[i] *= 1. - lid;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shapes(text: &str) -> Vec<Mouth> {
        read(text).iter().map(|b| b.mouth).collect()
    }

    #[test]
    fn labios_fecham_em_m_b_p() {
        use Mouth::*;
        assert_eq!(shapes("mapa"), [Shut, A, Shut, A, Shut]);
        assert_eq!(shapes("bota"), [Shut, O, A, Shut]);
    }

    #[test]
    fn u_mudo_nao_mexe_a_boca() {
        use Mouth::*;
        assert_eq!(shapes("que"), [E, Shut]);
        assert_eq!(shapes("quase"), [U, A, E, Shut]);
    }

    #[test]
    fn o_tempo_so_anda_para_a_frente_e_a_fala_termina() {
        let beats = read("Rudeus. Ela está olhando pra mim.");
        assert!(beats.windows(2).all(|w| w[0].at <= w[1].at));
        let end = beats.last().unwrap();
        assert_eq!(end.letter, 33);
        assert!((1.5..4.5).contains(&end.at), "{}", end.at);
    }
}
