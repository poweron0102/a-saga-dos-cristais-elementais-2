# Proposta: o carrinho em campo

> **Recusada em 31/12/2026**, depois de jogada. Fica como histórico. O que vale está em [REGRAS.md](../../docs/REGRAS.md#o-carrinho-e-o-relicário).

Protótipo jogável: [carrinho.html](carrinho.html). Abra no navegador, sem instalar nada. Usa a Oficina, o Grimório e a arena do [arsenal](../arsenal/PROPOSTA.md), que não foi alterado. Os projetos e as magias daqui ficam guardados à parte. Os modelos das peças são os antigos: os novos estão só no jogo.

## Como se joga

| Ação | Tecla |
|---|---|
| Montar um carro | Segurar `1` a `4`, mirar e soltar |
| Arremessar | Três marteladas (segurar o clique), olhando para onde ele deve ir |
| Chamar de volta | Tocar no número dele |
| Subir, descer | `E` |
| Derrapar e arrancar | Segurar `Espaço` numa curva e largar |
| Pular fora | `E` com o carro correndo |
| Prender magia no Relicário | Mirar no carro e `Z`, `X`, `C` ou `V` |
| Com a Mine: pedir o arremesso | `Q` |
| Marcar um alvo (Cão de caça) | Tocar no número mirando no inimigo |

## Os quatro carros

| Carro | Para sentir |
|---|---|
| Carro de Serra | O arremesso puro. Sem Relicário, a magia escorre |
| Carro do Relicário | Encosta na Serra e na Fornalha |
| Aríete | Pesado: vai a 8 casas em vez de 13, e não para em ninguém |
| Cão de caça | A Cabeça encosta nas rodas, e ele obedece a um alvo |

Nos Modelos (`M`) há mais dois: **Riscador**, que marca o chão com a magia, e **Bumerangue**, com rodas só de um lado, que sai em curva.

## Os números

| | |
|---|---|
| Velocidade do arremesso | 7,5 + 32 / massa, de 8,5 a 13,6 |
| Dano ao atropelar, quando alguém mandou | 1,5 vez |
| Estrago na parede, arremessado | 18% do normal, e nada com Placa |
| Arranque da derrapagem | cresce até 1,1 s segurando |
| Relicário | 4 magias. Cada lançamento ocupa um lugar |
| Magia que sai pulando fora | 1,4 vez |

Arremessado ou chamado, ele raspa na beirada e não cai.

## O Relicário

A magia fica presa no ponto em que bateu. O nível que acertou o carro se gasta para abrir a porta, e só o que vinha depois fica guardado. Magia de um nível só some.

| Tecla | Magia | O que fica |
|---|---|---|
| `Z` | Dardo de Fogo | Nada |
| `X` | Dardo de Ar que solta Onda de Gelo | Onda de Gelo |
| `C` | Dardo de Terra que solta Onda de Fogo | Onda de Fogo |
| `V` | Onda de Fogo que solta Dardo de Terra | Dardo de Terra |

Conta o nível que chega no carro: se só o último o alcança, também não fica nada.

Em paz, a Mine enche o pente sozinha com a última que você pediu. Na luta, quem escolhe é você.

## Editar

- `node prototipos/carrinho/montar.mjs` gera o `carrinho.html`.
- `node prototipos/carrinho/testar.mjs` prova o arremesso, a volta, a direção e o Relicário. Aceita um filtro, como `testar.mjs relic`.
