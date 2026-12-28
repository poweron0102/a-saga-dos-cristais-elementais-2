# Regras para agentes

Jogo em Rust com Bevy 0.20, num crate só. O que o jogo faz e como rodar está no [README.md](README.md).

## Compilar e testar

O notebook tem 8 threads e 15 GB de memória. Sozinha, uma mudança pequena recompila em 10 a 20 s; com três agentes compilando juntos, já levou de 2 a 5 minutos.

- **Um agente compilando por vez.** Vale para `cargo build`, `run`, `test`, `check` e `clippy`, inclusive em cópias do projeto. Subagentes em paralelo podem ler e escrever código, mas só um compila; o principal junta as partes e testa. Diga isso no pedido de cada subagente.
- **Use sempre `--features dev,lab`** em `build`, `run`, `test`, `check` e `clippy`, para aproveitar o mesmo cache. Isso vale mesmo onde o README mostra só `dev`.
- **Junte as mudanças antes de compilar.** Durante o trabalho, rode só os testes do que mudou (`cargo test --features dev,lab prologue::view`). A suíte inteira roda uma vez, no fim.
- **Não use `--release` para testar.** Leva 6 minutos ou mais. Só quando a pessoa pedir ou para medir desempenho da versão final.
- **Antes de entregar mudança em Rust,** rode uma vez `cargo clippy --all-targets`, sem `--features`: é assim que o jogo final compila, e um erro ali não aparece com `dev,lab`.
- **Não mexa em `[profile.*]`, nas dependências nem nos `rustflags` sem necessidade.** Isso recompila o Bevy inteiro.

## Revisão

- **Uma rodada de revisão por padrão.** Corrija o que ela confirmar e rode os testes.
- Segunda rodada só quando a pessoa pedir ou quando as correções mexerem em algo arriscado: regras de luta, saves ou o caminho do prólogo. Nesse caso, revise só as correções.
