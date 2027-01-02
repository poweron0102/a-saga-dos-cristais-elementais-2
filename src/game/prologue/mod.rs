//! O jogo novo: o prólogo, num mapa só, com altura e oito áreas emendadas por estradas, e
//! a cidade que vem depois dele. As regras ficam em `rules`; aqui ficam os mapas, o
//! roteiro e a tela.
pub mod bench;
#[cfg(any(test, feature = "lab"))]
pub mod bot;
pub mod city;
mod companion;
pub mod cutscene;
pub mod feats;
pub mod folk;
pub mod game;
pub mod kit;
pub mod rooms;
mod script;
pub mod sculpt;
pub mod view;
