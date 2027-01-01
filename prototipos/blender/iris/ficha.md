# Íris do zero

Elfa, barda da vila, modelada em código no Blender. Nada da Tripo entrou na malha nem na pintura. Situação em 31/12/2026: **forma e pintura prontas, esperando o Nathan aprovar**. Não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `iris.glb` | Modelo final, 21.752 triângulos, textura de 2048 em PNG. Três objetos: `IrisCorpo`, `IrisRosto` e `IrisLira` |
| `iris.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/giro_com_mine_e_rudeus.mp4` | Volta completa dos três dentro do jogo |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 94,5% de frente, 95,3% de lado e 93,8% de costas |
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

## Para o esqueleto

- Testada com pesos improvisados: braço a 60°, cotovelo a 70°, cabeça a 30° e perna a 35°. Estica no máximo 1,63; o limite do projeto é 2,6. Piscar estica a pele até 7 no canto de dentro do olho: olhe isso na etapa do rosto.
- A boca é só pintura e relevo; `boca.py` faz a de verdade. Linha em z 0,6645, canto em x 0,027, nariz em 0,6925.
- Trança: osso da cabeça acima de z 0,62 e uma corrente de 4 ossos dali para baixo.
- Saia: pano simulado. O forro recebe o mesmo peso do pano na mesma coluna e altura; peso da canela até 0,5.
- Manga: a passagem do braço para o antebraço pede uns 0,06 de comprimento, e os três últimos anéis seguem o manguito. Cada unha vai inteira no osso da ponta do dedo.
- Lira: a travessa fica em (0,0939, -0,0765, 0,3709). `encosta()`, em `lira.py`, devolve o encaixe.
