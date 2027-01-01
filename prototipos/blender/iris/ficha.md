# Íris do zero

Elfa, barda da vila, modelada em código no Blender. Nada da Tripo entrou na malha nem na pintura. Situação em 01/01/2027: **forma, pintura, esqueleto, expressões e movimentos prontos**. Os movimentos esperam aprovação, e ela ainda não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `iris.glb` | Modelo final, 21.752 triângulos, textura de 2048 em PNG. Três objetos: `IrisCorpo`, `IrisRosto` e `IrisLira` |
| `iris.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/giro_com_mine_e_rudeus.mp4` | Volta completa dos três dentro do jogo |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 94,5% de frente, 95,3% de lado e 93,8% de costas |
| `../../tripo/iris/iris_animado.glb`, `clipes.json` | Modelo animado: 101 ossos, 29 formas de rosto, 32 movimentos |
| `vivo.py`, `vivo/` | Receita da animação |
| `medidas.py` | Ponte de poucas linhas: as ferramentas de `comum/` procuram as medidas aqui, e as da Íris moram em `ferramentas/` |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Tudo ao lado da Mine, dentro do jogo |
| `GUIA.md` | Como o ateliê funciona, para mexer nela ou fazer outro personagem |

## Refazer

```
ferramentas/rodar.sh <pasta> --tam 2048 --final        # 55 s; grava iris.glb e iris.blend
ferramentas/vitrine.sh <pasta> iris.glb frente rosto   # fotos dentro do jogo, sem janela
ferramentas/vitrine.sh <pasta> iris.glb giro           # volta completa em 48 fotos
```

`vitrine.sh` usa o binário de `target/debug`, já compilado com `dev,lab`. O modelo recebe ali um movimento parado de mentira, porque a vitrine só abre modelo com movimento.

## Decisões tomadas aqui, para o Nathan confirmar

- **Lira e cinto entraram**, a partir da ficha original. O cinto é azul-petróleo com fivela, como no desenho. A lira é um objeto à parte.
- **Cabelo e vestido foram afastados no tom**: no jogo ficavam quase iguais.
- **Olho azul-ardósia escuro**, com um pouco mais de cor que na referência, para a pupila se ler.
- **Sem brilho pintado no cabelo:** Mine e Rudeus também não têm.

## Referências usadas

`../../tripo/iris/imagens/`: a frente (gerada pelo Nathan), o lado e as costas (imagens 2D que a Tripo fez a partir da frente) e a ficha original. A malha da Tripo (`iris_forma.glb`, `iris_limpa.glb`) não foi aberta.

## Defeitos que sobraram

- Bem de perto aparecem quinas retas no contorno do lóbulo da orelha, dos dedos, da barra e da trança.
- A mecha virada do lado direito dela mostra um degrau leve sob a orelha e uma lasca escura de poucos pixels, vista por trás.
- A faixa clara dá um pequeno degrau nos vales fundos da saia, vista de cima.
- As imagens discordam na altura da ponta da orelha (0,78 de frente, 0,80 de lado): segue a de frente.

## Animação

```
../comum/entregar.sh iris <pasta>            # refaz tudo dos fontes, confere, copia o modelo e grava os dois vídeos
../comum/vivo.sh rosto iris <pasta>          # só as expressões
../comum/vivo.sh corpo iris <pasta>          # ossos, movimentos, GLB e conferência; 1 min 40 s
../comum/vivo.sh atravessa iris <pasta> saia coxa,canela,pe_ saia
../comum/filmar.sh corpo <pasta> <saida.mp4> <pasta>/iris_animado.glb mine
```

- **O modelo é o mesmo.** Todos os pontos do `iris.glb` estão no animado, com a mesma posição e a mesma UV, menos 99 da boca, que agora abre, e 243 tirados por `esconde`: o alto do forro e das pernas, que a saia cobre. A pintura só muda num retângulo em volta da boca.
- **`vivo.py`**: boca num rosto raso, pontas do cílio no olho fechado, íris que não fura a pele ao olhar de lado.
- **`vivo/corpo.json`**: ossos, saia de pano, trança de 4 ossos, encaixes e quando cada lira aparece (`mostra`).
- **`vivo/pesos_extra.py`**: cabelo em 5 correntes, mechas do rosto, dobra da manga e dedos soltos para dedilhar.
- **`vivo/acessorios_extra.py`**: a lira da mão, cópia da que pende do cinto.
- **`vivo/lira_viva.py`**: a lira do cinto é uma dobradiça com peso. Ela abre, vira em volta da alça e sai do lugar quando a saia a empurra, por isso o osso `lira1` grava giro e lugar, como os do pano. O arquivo também deita no chão a saia que sobra quando ela se ajoelha; sem isso a barra dobrava para dentro e furava o colo.
- **`vivo/clipes_extra.py`**: os movimentos. Só dela: `tocar`, `cantar`, `lembrar`. Refeitos para ela: `parada`, `andar`, as corridas, `conversa`, `rir`, `pensar`, `susto`, `comemorar`, `acenar`, `triste`, `abatida`, `abatida_fica`, `levantar`, `reviver`. Da Mine, com passo mais curto ou mãos mudadas: `esquiva`, `empurrada`, `escorregar`, `usar`, `apontar`, `conversa_brava`, `tedio`, `dar_de_ombros`, `pousar`, `guarda`, `dano`, `cair`.

**A lira:** no cinto em 30 movimentos, na mão em `tocar` e `cantar`; nos dois lugares só durante a passagem, como está abaixo. Mão que encosta nela é escrita nos eixos da lira (`pousa`, `segura`, `dedilhar`), e a mão no colo, nos da saia (`na_coxa`): elas andam junto.

Piores números: malha esticada 1,86 (`cair`) e 1,82 (`escorregar`); pé 0,009 abaixo do chão (`levantar`, sob a saia); perna contra a saia 4 pontos nos 32 movimentos (`correr_tras`, `esquiva`, `levantar`, `pousar`) e nenhum em `andar`, `conversa`, `tocar` e `cantar`; lira contra a saia até 0,011 em `esquiva` e 0,004 no resto; ponta dos dedos da mão direita até 0,014 dentro do pano quando pousa no colo (`levantar`). Laços sem salto. O aviso de `mao` em `apontar` (1 ponto) é falso: a mão passa por fora.

**Sobrou:**

- Enquanto ela toca, a alça vazia continua no cinto. Não há gesto de pegar a lira: na passagem entre os movimentos, por uns 3 quadros, uma encolhe no cinto e a outra cresce na mão.
- De joelhos, a saia espalhada no chão faz a barra um pouco recortada, e o pé fica até 0,009 abaixo do chão por alguns quadros, coberto por ela.
- `pousar`, `dano`, `apontar` e `esquiva` viram a mão depressa, como os da Mine e os da Odete.
- Parada, há um vinco claro e leve acima dos cantos da boca; em `brava`, um risquinho claro no canto de dentro do olho.
- Os nomes dos movimentos próprios aparecem sem o asterisco no vídeo: `filmar.sh` só reconhece os escritos com `Clipe(`.

**Falta:** ligar no jogo. O movimento não mexe no rosto, e o jogo ainda não sabe que expressão usar nos três novos: `lembrar` pede `serena`, que fecha os olhos; `tocar` e `cantar` ficam bem com `alegre`. Sem isso ela lembra de olhos abertos, como no vídeo.
