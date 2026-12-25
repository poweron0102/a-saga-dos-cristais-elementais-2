//! O prólogo novo: seis salas com altura, a magia da Mine, as máquinas do Rudeus,
//! a fuga e a Caldeira. As regras ficam em `rules`; aqui ficam salas, roteiro e tela.
pub mod bench;
#[cfg(any(test, feature = "lab"))]
pub mod bot;
mod companion;
pub mod game;
pub mod kit;
pub mod rooms;
mod script;
pub mod sculpt;
pub mod view;
