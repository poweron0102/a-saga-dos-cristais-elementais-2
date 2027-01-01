//! Opções do jogador, separadas do progresso, e a leitura e gravação de tudo que se guarda.
use super::lang::{Lang, t};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};

const FILE: &str = "save/ajustes.ron";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Minimo,
    Baixo,
    Medio,
    Alto,
    Ultra,
    Personalizado,
}

impl Preset {
    pub const LIST: [Self; 5] = [
        Self::Minimo,
        Self::Baixo,
        Self::Medio,
        Self::Alto,
        Self::Ultra,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Minimo => t!("qualidade.minimo"),
            Self::Baixo => t!("qualidade.baixo"),
            Self::Medio => t!("qualidade.medio"),
            Self::Alto => t!("qualidade.alto"),
            Self::Ultra => t!("qualidade.ultra"),
            Self::Personalizado => t!("qualidade.personalizado"),
        }
    }
}

/// De que controle são os botões que o jogo mostra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Buttons {
    /// Os da marca do controle ligado.
    #[default]
    Auto,
    Xbox,
    PlayStation,
    Nintendo,
}

impl Buttons {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Xbox, Self::PlayStation, Self::Nintendo];

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => t!("botoes.auto"),
            Self::Xbox => "Xbox",
            Self::PlayStation => "PlayStation",
            Self::Nintendo => "Nintendo",
        }
    }
    /// O próximo da lista, ou o anterior, dando a volta.
    pub fn turn(self, next: bool) -> Self {
        let i = Self::ALL.iter().position(|b| *b == self).unwrap_or(0);
        let by = if next { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(i + by) % Self::ALL.len()]
    }
}

#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Lang,
    pub buttons: Buttons,
    pub preset: Preset,
    /// Falso até a primeira medição automática.
    pub measured: bool,
    /// Resolução do 3D em porcentagem. A interface fica sempre nativa.
    pub scale: u32,
    /// Baixa a resolução do 3D sozinho quando o ritmo cai.
    pub adaptive: bool,
    /// Pontos que o ajuste automático tirou de `scale` nesta sessão.
    #[serde(skip)]
    pub relief: u32,
    /// Lado do mapa de sombras. Zero usa só a sombra redonda dos personagens.
    pub shadows: u32,
    /// Amostras de MSAA: 1, 2 ou 4.
    pub msaa: u32,
    pub fxaa: bool,
    pub bloom: bool,
    /// Porcentagem de partículas.
    pub particles: u32,
    /// Máximo de luzes dinâmicas de magia.
    pub lights: u32,
    pub vsync: bool,
    /// Zero significa sem limite.
    pub fps_cap: u32,
    pub fullscreen: bool,
    pub show_fps: bool,
    pub shake: bool,
    pub flashes: bool,
    pub volume: u32,
    pub music: u32,
    pub voices: u32,
}

impl Default for Settings {
    fn default() -> Self {
        let mut s = Self {
            language: Lang::default(),
            buttons: Buttons::Auto,
            preset: Preset::Medio,
            measured: false,
            scale: 100,
            adaptive: true,
            relief: 0,
            shadows: 1024,
            msaa: 1,
            fxaa: false,
            bloom: false,
            particles: 60,
            lights: 2,
            vsync: true,
            fps_cap: 0,
            fullscreen: false,
            show_fps: false,
            shake: true,
            flashes: true,
            volume: 80,
            music: 60,
            voices: 100,
        };
        s.apply(Preset::Medio);
        s
    }
}

impl Settings {
    /// Resolução do 3D em uso agora, em porcentagem.
    pub fn resolution(&self) -> u32 {
        self.scale
            .saturating_sub(self.relief)
            .max(self.scale.min(50))
    }

    pub fn apply(&mut self, preset: Preset) {
        let (scale, shadows, msaa, fxaa, bloom, particles, lights) = match preset {
            Preset::Minimo => (60, 0, 1, false, false, 0, 0),
            Preset::Baixo => (80, 512, 1, false, false, 30, 0),
            Preset::Medio => (100, 1024, 1, false, false, 60, 2),
            Preset::Alto => (100, 2048, 2, false, false, 100, 4),
            Preset::Ultra => (100, 2048, 4, false, true, 100, 8),
            Preset::Personalizado => {
                self.preset = preset;
                return;
            }
        };
        self.preset = preset;
        self.scale = scale;
        self.shadows = shadows;
        self.msaa = msaa;
        self.fxaa = fxaa;
        self.bloom = bloom;
        self.particles = particles;
        self.lights = lights;
    }

    /// Reconhece quando os valores voltam a bater com uma predefinição.
    pub fn relabel(&mut self) {
        let current = self.clone();
        self.preset = Preset::LIST
            .into_iter()
            .find(|&p| {
                let mut probe = current.clone();
                probe.apply(p);
                Self {
                    preset: p,
                    ..current.clone()
                } == probe
            })
            .unwrap_or(Preset::Personalizado);
    }

    pub fn load() -> Self {
        if let Some(saved) = read::<Self>(FILE) {
            return saved.sane();
        }
        let mut s = Self::first(handheld());
        // O laboratório sempre começa na mesma, para as capturas não mudarem de máquina.
        if !sandboxed() {
            s.language = Lang::of_device();
        }
        s
    }

    /// A primeira vez neste aparelho. O celular começa leve, e a medição cuida do resto.
    fn first(handheld: bool) -> Self {
        let mut s = Self::default();
        if handheld {
            s.apply(Preset::Baixo);
        }
        s
    }

    fn sane(mut self) -> Self {
        self.scale = self.scale.clamp(40, 100);
        self.shadows = [0, 512, 1024, 2048]
            .into_iter()
            .min_by_key(|s: &u32| s.abs_diff(self.shadows))
            .unwrap();
        self.msaa = if self.msaa >= 4 {
            4
        } else {
            self.msaa.clamp(1, 2)
        };
        self.particles = self.particles.min(100);
        self.lights = self.lights.min(12);
        self.volume = self.volume.min(100);
        self.music = self.music.min(100);
        self.voices = self.voices.min(100);
        self
    }

    pub fn save(&self) {
        write(FILE, self);
    }
}

/// Grava em `save/` ou, na web, no navegador.
pub fn write(path: &str, value: &impl Serialize) -> bool {
    if sandboxed() {
        return true;
    }
    let text = match ron::ser::to_string_pretty(value, ron::ser::PrettyConfig::default()) {
        Ok(text) => text,
        Err(e) => {
            warn!("não foi possível gravar {path}: {e}");
            return false;
        }
    };
    store(path, &text)
}

#[cfg(target_arch = "wasm32")]
fn store(path: &str, text: &str) -> bool {
    super::web::write(path, text)
}

/// Grava por arquivo temporário, para uma queda não corromper o save.
#[cfg(not(target_arch = "wasm32"))]
fn store(path: &str, text: &str) -> bool {
    let path = Path::new(path);
    let result = (|| {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(tmp, path)
    })();
    if let Err(e) = &result {
        warn!("não foi possível gravar {}: {e}", path.display());
    }
    result.is_ok()
}

/// O laboratório e os testes nunca leem nem gravam os arquivos de quem joga.
pub fn sandboxed() -> bool {
    #[cfg(feature = "lab")]
    let scripted = super::lab::requested().is_some();
    #[cfg(not(feature = "lab"))]
    let scripted = false;
    cfg!(test) || scripted
}

/// Lê um arquivo de `save/`, se existir e for válido.
pub fn read<T: serde::de::DeserializeOwned>(path: &str) -> Option<T> {
    ron::from_str(&fetch(path)?).ok()
}

/// O texto de um arquivo de `save/`.
pub fn fetch(path: &str) -> Option<String> {
    if sandboxed() {
        return None;
    }
    #[cfg(target_arch = "wasm32")]
    return super::web::read(path);
    #[cfg(not(target_arch = "wasm32"))]
    fs::read_to_string(path).ok()
}

/// O dedo é o ponteiro principal deste aparelho? Só serve para o jogo já abrir certo:
/// dali em diante vale o que se usa.
pub fn handheld() -> bool {
    #[cfg(target_arch = "wasm32")]
    return super::web::fingers();
    #[cfg(not(target_arch = "wasm32"))]
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_are_recognized_after_manual_changes() {
        let mut s = Settings::default();
        s.apply(Preset::Alto);
        s.shadows = 0;
        s.relabel();
        assert_eq!(s.preset, Preset::Personalizado);
        s.shadows = 2048;
        s.relabel();
        assert_eq!(s.preset, Preset::Alto);
        let weird: Settings = ron::from_str("(scale: 3, shadows: 900, msaa: 9)").unwrap();
        let weird = weird.sane();
        assert_eq!((weird.scale, weird.shadows, weird.msaa), (40, 1024, 4));
        // Quem já jogava antes de haver outras línguas continua na mesma.
        assert_eq!(weird.language, Lang::default());
        let other: Settings = ron::from_str("(language: \"en\", volume: 30)").unwrap();
        assert_eq!((other.language.name(), other.volume), ("English", 30));
        // O celular começa leve, sem que isso conte como escolha de quem joga.
        let first = Settings::first(true);
        assert_eq!((first.preset, first.measured), (Preset::Baixo, false));
    }
}
