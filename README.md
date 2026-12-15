# A Saga dos Cristais Elementais 2

Jogo feito em **Rust** com **Bevy 0.20**.

## Requisitos

- Rust toolchain atualizada (`rustc >= 1.97.1`)
- No Linux (Ubuntu/Debian/Zorin OS), pacotes de desenvolvimento exigidos pelo Bevy:

```bash
sudo apt update
sudo apt install -y libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev clang mold
```

## Comandos úteis

```bash
# Rodar em modo dev (com dynamic linking para recompilação rápida)
cargo run --features dev

# Rodar build padrão
cargo run

# Rodar testes
cargo test

# Rodar clippy
cargo clippy --all-targets

# Build de release
cargo build --release
```

## Documentação

- [Game Design Document (GDD)](docs/GDD.md) — visão do jogo, lore arcanopunk, mecânicas de Rudeus e Mine e escopo do MVP (Tutorial)
- [Arquitetura Técnica do MVP](docs/MVP_ARCHITECTURE.md) — plugins Bevy 0.20, dependências, matriz 3D de construções, `PlayerIntent` e roadmap em 5 marcos

## Estrutura inicial

- `src/main.rs` — inicialização do `App`, janela (`1280x720`) e `DefaultPlugins`
- `src/game/mod.rs` — `GamePlugin`, estados (`MainMenu`, `Playing`) e cena inicial com os quatro cristais elementais
- `assets/` — diretório para sprites, áudio, fontes e cenas do jogo
- `docs/` — documentação de game design e arquitetura técnica
