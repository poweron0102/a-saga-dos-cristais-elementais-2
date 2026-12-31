# Íris do zero: guia de quem modela

A Íris é modelada em código, no Blender, sem a Tripo. Cada parte é um arquivo em `ferramentas/partes/`, com uma função `construir()` que devolve uma lista de `Peca`. `montar.py` junta, abre a UV, pinta, fotografa e exporta.

## Alvo

- **Aparência:** as imagens em `../../tripo/iris/imagens/`. `frente.png`, `lado-direito.png` e `costas.png` mandam na forma. `1-ficha-iris.png` é o desenho original, e dela vem a lira.
- **Estilo:** igual ao da Mine e do Rudeus: boneco liso, volumes gordos e arredondados, silhueta forte, poucos detalhes grandes, cor chapada com degradê suave. Sem contorno preto, sem linha de desenho, sem fio fino.
- As imagens têm contorno escuro porque são desenho. **Não copie o contorno.** O que nele é linha vira relevo ou sulco de verdade.

## Regras

1. **Nada de Tripo.** Não abra `iris_forma.glb`, `iris_limpa.*` nem a pasta `exame/`: são resultado dela. Não use gerador 3D nem de imagem.
2. **Medidas em `medidas.py`.** É o contrato entre as partes. Ninguém muda esse arquivo nem `atelie.py` e `montar.py` sozinho: anote o que falta no relatório. Função que só a sua parte usa fica no seu arquivo.
3. **Cada um mexe só no próprio arquivo** em `partes/`.
4. **Peça fechada** sempre que der. Casca aberta só onde a abertura fica escondida. Nenhuma face virada: `conferir` avisa.
5. **Peças que se encostam se atravessam um pouco** (0,004 a 0,010), para não abrir fresta quando ela se mexer. Faces quase no mesmo lugar piscam no jogo: deixe pelo menos 0,003 entre superfícies paralelas.
6. **Vai ter esqueleto depois.** Nas dobras (cotovelo, pulso, dedos, joelho) ponha pelo menos 3 anéis de malha. A saia é oca, com forro, e as pernas vão até o quadril.
7. **Triângulos contam.** O total ficou em 21,8 mil; a Mine tem 17,9 mil sem os acessórios e o Rudeus 18,9 mil. Gaste onde a silhueta e o rosto precisam; superfície lisa e escondida leva pouco.
8. Lado E é o esquerdo dela, em +X. Modele o E e use `.espelho()`.

## Fotografar

```
ferramentas/rodar.sh <pasta> --partes cabelo --fundo rosto,tronco --vistas frente,lado,34
```

- `--fundo` mostra outras partes em cor lisa, só para contexto. Se a parte ainda não existe, use o manequim: `rascunho.cranio`, `rascunho.tronco`, `rascunho.saia`, `rascunho.cabelo`, `rascunho.manga`, `rascunho.mao`, `rascunho.perna`.
- `--barro` pula a pintura: é o mais rápido para acertar a forma. `--arame` mostra a malha.
- Vistas: `frente lado costas esq 34 34d 34c rosto rosto34 rosto34d rostolado cima jogo`. De perto: `--vista nome:azimute,elevação,x,z,altura`.
- `frente`, `lado`, `costas`, `rosto` e `rostolado` geram também `cmp_*.png`: referência, modelo e silhuetas (vermelha é a referência, azul é o modelo).
- São no máximo 3 rodadas por vez na máquina. Peça só as vistas de que precisa.
- `textura.png` é a pintura aberta.

## Pintura

A `tinta` de cada peça recebe uma `Tela` (posição, normal, `st`, sombra de contato) e devolve cor, aspereza, metal e relevo. Comece por `pintura_base`, que dá o mesmo tratamento a todas. As cores estão em `medidas.COR` e as asperezas em `medidas.RUG`. A sombra pintada é leve: quem ilumina é o jogo.
