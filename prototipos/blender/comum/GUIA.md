# Boneco do zero, em código: guia de quem modela

Vale para todos os personagens depois da Íris. É o método do `../iris/GUIA.md`, com as ferramentas daqui, que servem a qualquer personagem. **A Íris é o exemplo de qualidade e de código**: veja `../iris/fotos/lado_a_lado.png` antes de começar.

Cada personagem tem uma pasta:

| Arquivo | O que é |
|---|---|
| `imagens/ref_frente.png`, `ref_lado.png`, `ref_costas.png` (e `ref_esq.png`, se houver) | As vistas que mandam na forma, na mesma escala e com fundo transparente |
| `imagens/frente.png`, `vistas.png` | As imagens inteiras, para ver detalhe |
| `imagens/1-ficha.png` | O desenho original. Vale para tirar dúvida de cor e de detalhe |
| `medidas.py` | Medidas, cores e a lista `PARTES`. É o contrato entre as partes |
| `partes/*.py` | Cada parte tem `construir()`, que devolve uma lista de `Peca` |
| `<nome>.glb`, `<nome>.blend`, `ficha.md`, `fotos/` | O que se entrega |

## Alvo

- **Estilo igual ao da Mine, do Rudeus e da Íris:** boneco liso, volumes gordos e arredondados, silhueta forte, poucos detalhes grandes, cor chapada com degradê suave. Sem fio fino.
- **Não copie o contorno preto nem o brilho pintado das imagens.** O que no desenho é linha vira relevo ou sulco de verdade.
- O que uma vista esconde, as outras mostram. Se elas discordam, a frente manda; anote na ficha.
- Costas e lado valem tanto quanto a frente: no jogo a câmera vê tudo.

## Medir nas referências

Em toda `ref_*.png` a altura total são 2000 pixels: `x = (coluna − 1400) / 2000` e `z = (2120 − linha) / 2000`. Na vista de lado o personagem olha para a direita: `y = −(coluna − 1400) / 2000`. Nas costas, o lado esquerdo dele (E, +X) aparece à esquerda.

O modelo tem altura 1, pé em z=0, frente em −Y, lado esquerdo do personagem (E) em +X. Modele o E e use `.espelho()`.

## Regras

1. **Nada de Tripo nem de outro gerador 3D.** Não gere imagens. Não compile o jogo, não rode `cargo`, não mexa em `src/`, `assets/` nem no git.
2. **Mexa só na pasta do seu personagem.** `comum/` e as pastas dos outros são só leitura. Se faltar algo em `comum/`, faça no seu arquivo e conte no relatório.
3. **Aproveite o que existe: copie para `partes/` e adapte.** Não importe de outro personagem.
   - `../iris/ferramentas/partes/rosto.py`: malha do rosto com anéis em volta do olho, pálpebra, íris, cílio, sobrancelha, boca pintada. Troque as constantes do alto do arquivo e as cores. A orelha dela é de elfa.
   - `maos.py`: mão inteira com 5 dedos, a partir de `M.BRACO` e das constantes. Vira luva trocando raio, pintura e unhas.
   - `tronco.py`: grade em volta do corpo, gola, manga, alça que assenta no corpo, botão, manguito. `saia.py`: saia com forro, pernas, sapato. `cabelo.py`: calota de mechas; `tranca.py` e `lira.py`: tiras e objetos.
   - Outros personagens já prontos em `../*/partes/`, com `ficha.md`.
   - Onde os nomes de objeto são `IrisCorpo`, `IrisRosto`: aqui são só `Corpo` (padrão) e `Rosto` (o que se mexe nas expressões: pele do rosto, olhos, cílios, sobrancelhas).
4. **Peça fechada** sempre que der; casca aberta só onde a abertura fica escondida. Nenhuma face virada: `conferir` avisa.
5. **Peças que se encostam se atravessam um pouco** (0,004 a 0,010). Entre superfícies paralelas deixe pelo menos 0,003, senão piscam no jogo.
6. **Vai ter esqueleto depois.** Pelo menos 3 anéis de malha em cada dobra (ombro, cotovelo, pulso, dedos, joelho). Saia, manto e capa têm avesso; as pernas vão até o quadril. Acessório preso ao corpo mostra o que o prende.
7. **Triângulos:** até 24 mil no total (a Íris tem 21,8 mil, a Mine 17,9 mil). Gaste no rosto e na silhueta.
8. **Metal** usa `metal=1.` e aspereza perto de 0,32 a 0,42, com a cor da ficha. **Pano escuro** fica esbranquiçado no jogo: veja `PANO_METAL` nas medidas da Íris. **O que brilha** devolve `emi` (cor sRGB da luz) na tinta, além da cor.

## Fotografar

```
comum/rodar.sh <personagem> <pasta temporária> --partes cabelo --fundo rosto,tronco --vistas frente,lado,34
comum/rodar.sh <personagem> <pasta temporária> --tam 2048 --final            # grava <nome>.glb e <nome>.blend
comum/vitrine.sh <pasta temporária> <pasta>/<nome>.glb frente lado costas rosto rosto_lado     # dentro do jogo, 4 s por foto
comum/vitrine.sh <pasta temporária> mine frente rosto                        # um protagonista, para comparar
```

- `--barro` pula a pintura: é o mais rápido para acertar a forma. `--arame` mostra a malha. Sem `--partes`, monta tudo.
- Vistas: `frente lado costas esq 34 34d 34c rosto rosto34 rosto34d rostolado cima jogo`. De perto: `--vista nome:azimute,elevação,x,z,altura`.
- `frente lado costas esq rosto rostolado` geram também `cmp_*.png`: referência, modelo e as duas silhuetas (vermelha a referência, azul o modelo), e imprimem quanto coincide.
- Em `medidas.py`: `PARTES` (ordem de montagem), `ROSTO_VISTA = (z do centro, altura vista)` para as vistas de rosto e, se o corpo for largo, `CORPO_VISTA = altura vista`.
- **A máquina é um notebook usado por outras pessoas ao mesmo tempo.** Só use Blender e jogo por esses dois scripts, que fazem fila. Uma rodada por vez, com só as vistas de que precisa, sempre em primeiro plano. Nada de laço de tentativas automáticas.
- Pasta temporária: a sua, fora do projeto. Imagem grande gasta contexto: abra as `cmp_*` que importam, não todas.

## Ordem que funciona

1. Veja as referências e escreva `medidas.py`: contorno da cabeça, do cabelo ou chapéu, do tronco, das pernas, linha do braço, olhos, nariz e boca. **Meça na imagem**, não chute.
2. Forma de tudo em `--barro`, com as três silhuetas. Passe para a pintura quando elas coincidirem 90% ou mais.
3. Rosto: é onde se olha primeiro. Olhos, sobrancelha e boca no lugar da referência, com a mesma expressão.
4. Pintura, depois as fotos no jogo. **Cor se julga no jogo**, ao lado da Mine e do Rudeus.
5. Critique o seu modelo como quem vai reprovar: frestas, peça que flutua, peça que atravessa, degrau, quina, mancha, cabelo de massinha, mão torta, costas vazias. Corrija e olhe de novo.

## Entregar

- `<nome>.glb` e `<nome>.blend` com textura de 2048, na pasta do personagem.
- `fotos/contra_a_referencia.png` (as `cmp_` de frente, lado e costas empilhadas) e `fotos/jogo_*.png` (frente, lado, costas, rosto).
- `ficha.md` curta, como a da Íris: situação, como refazer, decisões que o Nathan precisa confirmar, defeitos que sobraram, notas para o esqueleto (linha da boca, nariz, pontas de tecido, o que balança).
- Relatório final em até 15 linhas: triângulos, coincidência das silhuetas, avisos do `conferir`, o que ficou ruim. Diga a verdade: defeito escondido volta.

## O que os primeiros ensinaram

- **A luz do jogo clareia cor escura.** Cabelo, couro e pano escuros da Brasa ficaram um pouco abaixo da ficha para sair certos no jogo.
- **Cabelo em massa** (cacho, onda) funciona como um volume só, com gomos meio enterrados e emenda macia (`smin` e `volume`), sulco escuro e topo claro. Cordas compridas cruzadas leem como trança. Veja `../brasa/partes/cabelo.py`.
- Sombra de contato de uma peça que balança (cabelo, pano) deixa mancha poligonal na pele vizinha: baixe a força dela ali.
- Use as sobras de triângulo no contorno do ombro e das pontas de tecido: é onde a quina reta aparece.
- **Cabelo liso** com sulcos paralelos, iguais e fundos lê como gomo de abóbora: poucos sulcos, rasos, de larguras diferentes, que não vão de ponta a ponta.
- **Cabelo espetado:** ponta isolada em pé no meio da massa lê como chifre. A mecha corre deitada e só a ponta escapa.
- **Brilho no alto da cabeça** é o defeito mais comum no jogo: suba a aspereza do cabelo e evite vincos finos, que picotam a luz.
- Canto de boca escuro e largo lê como batom borrado.
