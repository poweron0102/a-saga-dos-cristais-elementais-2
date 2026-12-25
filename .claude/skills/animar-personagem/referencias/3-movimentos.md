# Etapa 3: movimentos

## Aproveitar os da Mine

A Mine tem 42 movimentos aprovados, em `prototipos/tripo/mine/ferramentas/clipes.py`. `rodar.sh animar` leva todos para o corpo novo: copia o giro do tronco, põe mãos e pés nos mesmos lugares em proporção ao tamanho do braço e da perna, e balança as peças soltas do próprio personagem.

No `corpo.json`:

- `movimentos`: lista de nomes. Sem ela, vão todos.
- `mao_direita`: a direita da Mine segura o cajado, e isso não serve para todo mundo.

| Modo | O que a mão direita faz |
|---|---|
| `fase` | Balança contra a esquerda. Padrão ao andar e correr |
| `descansa` | Fica solta ao lado. Padrão nos gestos |
| `espelha` | Imita a esquerda. Padrão no resto |
| `ferramenta` | Segura igual à Mine. Use com arma na mão |

`{"padrao": "ferramenta"}` vale para todos; `{"martelar": "ferramenta"}` só para um.

- `alcance`, `fecha`, `torcao_antebraco`, `mao_no_chao`: ajustes finos de braço e mão.

Movimento aproveitado é ponto de partida. O jeito da Mine é dela: num personagem importante, refaça parada, corrida e ataque para terem a personalidade dele, e pergunte ao Nathan qual é.

## Criar um movimento

Copie [exemplos/clipes_extra.py](../exemplos/clipes_extra.py) para a pasta de trabalho. Nome repetido substitui o da Mine.

```python
Clipe('martelar', .70, [(0, {}), (.22, dict(peito=(-12, 0, -22), maoD=(-.215, -.020, .690))), (.34, {...}), (.70, {})],
      laco=True, parte=GUARDA, impacto=.34, legenda='Martelar')
```

- Cada chave é `(tempo, o que muda)` e parte de `parte`, não da chave anterior.
- Ângulos do tronco em graus: (frente, lado E, torce para E). Posição de mãos e pés nas medidas da Mine, mesmo para outro corpo.
- `maoE/D` posição; `dedoE`, `palmaE` para onde olham; `cajado` para onde aponta o cabo; `fechaE/D` de 0 a 1; `cotE/D`, `joelhoE/D` para onde dobra; `segueD=0` solta a mão do peito, para apoiar no chão.
- `extra=função(p, t, f)` muda a pose por conta: respirar, marcha, tremer. `vento` empurra as peças soltas.
- `impacto` é o segundo em que o golpe acerta. O jogo usa para soltar o efeito.
- `velocidade` é quanto o chão anda por segundo. Sem ela, o pé patina.

Personagem sem nada na mão: para a direita fazer algo diferente da esquerda, dê ao clipe um `direita`, outro `Clipe` escrito como se fosse a mão esquerda. Ele sai em espelho. Exemplo: a esquiva em `prototipos/tripo/rudeus/clipes_extra.py`.

O que deixa bom:

- Golpe tem preparo, batida e volta: preparo e volta mais lentos, batida em 2 ou 3 quadros.
- O corpo vai antes da mão. Mexa quadril e peito, a mão termina o gesto. A cabeça gira ao contrário do peito e continua olhando o alvo.
- Num golpe, **as pernas quase não mexem**. O jogo toca só da cintura para cima enquanto o personagem corre.
- Parado também respira.
- Braço todo esticado treme. Pare um pouco antes.
- Laço repete a primeira chave no fim. O script espera as molas entrarem no ritmo e depois grava.

## Problemas que já apareceram

- **Joelho atravessa o chão** ao ajoelhar: suba o `corpo` ou abra os pés.
- **Pulso torcido como papel de bala:** 55% da torção vai para o antebraço (`torcao_antebraco`).
- **Capa e saia passam pela perna**, ou a mão dá volta no cajado: veja o pano e as mãos em [2-esqueleto](2-esqueleto.md#roupa-larga-sobre-braço-e-perna).
- **Chaves opostas** (cajado para a frente, depois para trás em 0,1 s) viram um giro impossível. Mantenha a direção parecida ou dê uma chave no meio.
- **Mudou uma coisa e parece igual:** confira se rodou `ossos` depois de mudar peso, e `animar` depois de mudar movimento.
