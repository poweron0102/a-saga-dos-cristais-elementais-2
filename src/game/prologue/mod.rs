//! O prólogo novo: um mapa só, com altura e oito áreas emendadas por estradas, a magia
//! da Mine, as máquinas do Rudeus, a fuga e a Caldeira. As regras ficam em `rules`;
//! aqui ficam o mapa, o roteiro e a tela.
pub mod bench;
#[cfg(any(test, feature = "lab"))]
pub mod bot;
mod companion;
pub mod cutscene;
pub mod game;
pub mod kit;
pub mod rooms;
mod script;
pub mod sculpt;
pub mod view;
