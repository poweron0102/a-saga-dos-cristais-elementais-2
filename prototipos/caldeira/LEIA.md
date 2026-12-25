# Caldeira

Abra [caldeira.blend](caldeira.blend) no Blender 5.3. **Espaço** reproduz a sequência a 24 quadros por segundo. Use o **0 do teclado numérico** para acompanhar as câmeras dos ataques. A [prévia em vídeo](movimentos.mp4) mostra os movimentos principais.

| Quadro inicial | Ação |
| ---: | --- |
| 1 | Repouso |
| 50 e 119 | Andar e correr apoiada nas mãos |
| 174 | Abrir a barriga e cuspir fogo curto |
| 257 | Recolher a mão esquerda, estender o canudo e beber |
| 410 | Soltar vapor de longo alcance e voltar à cor de brasa |
| 493, 572 e 615 | Soco direito, investida e atordoamento |
| 678 e 831 | Beber com a direita e tentar se soltar do canal |
| 872 | Pulinhos sobre a mão esquerda |
| 937 e 978 | Braço esquerdo preso e pulinhos sobre a mão direita |
| 1043 e 1122 | Soco esquerdo e fornalha exposta |

## Edição

A coleção **Caldeira** contém as peças rígidas. Os ossos ficam em **Movimento**. Para vê-los, ligue as sobreposições com **Shift + Alt + Z**. A faixa no editor de animação não linear organiza as ações. Os sufixos `.L` e `.R` indicam a esquerda e a direita da própria Caldeira. Em `Pulinhos`, o sufixo identifica a mão que sobrou.

A boca abre antes do disparo. O osso `Jato` marca a saída comum aos dois ataques. A cor azul no vão dos dentes indica que a Caldeira bebeu água. Os efeitos ficam em uma coleção própria. O disco de água indica a altura do canal durante a sucção.

## Uso no jogo

O [GLB](../../assets/modelos/caldeira.glb) tem 16 clipes, origem no chão e frente em +Z. Os clipes são feitos no lugar para a física do jogo controlar o avanço. As distâncias abaixo correspondem ao tempo de apoio das mãos.

| Ciclo | Quadros a 24 fps | Avanço por ciclo |
| --- | ---: | ---: |
| Andar | 34 | 2,25 |
| Correr | 18 | 3,93 |
| Investida | 14 | 4,56 |
| Pulinhos | 32 | 0,86 |

Os ossos `Braço.L`, `Braço.R`, `Placa` e `Boca` são independentes. A perda permanente de uma peça entre clipes, a escolha do ataque, os alcances de dano e o deslocamento cabem à lógica do jogo.

Para atualizar o GLB após editar o modelo, rode na raiz do projeto. A exportação exclui o estúdio e a água de demonstração.

```bash
flatpak run org.blender.Blender -b "$PWD/prototipos/caldeira/caldeira.blend" -P "$PWD/tools/exportar_caldeira.py"
```
