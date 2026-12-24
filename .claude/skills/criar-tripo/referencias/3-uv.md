# Etapa 4: separar a UV

Você marca onde fica cada peça (cabelo, rosto, luva...) em fotos do modelo. Os scripts cortam, abrem, encaixam, exportam e conferem. Nenhum retalho mistura duas peças.

Ferramenta: `.claude/skills/criar-tripo/scripts/rodar.sh <passo> <modelo.glb> <pasta>`. Usa `blender` do PATH ou o Blender do flatpak. Testado no Blender 5.3 com modelos de 18 mil triângulos: cerca de 1 minuto no total.

Trabalhe numa pasta temporária, uma por modelo. O arquivo original nunca é alterado.

## Fluxo

1. **`olhar`**: mede a malha e gera `fotos.png` (visão geral) e `foto_<vista>.png` de 900×900, com linha a cada 100 pixels e linha forte no 500.
   - Confira se o modelo está de pé e se `foto_corpo_frente.png` mostra a frente. Se não, crie o `pecas.json` com `"girar_z"` em graus e repita.
   - Veja a lista de pedaços soltos. Se quase toda peça já é um pedaço solto, ou se é um objeto simples, pule para o passo 3 sem `pecas.json`. Se quase tudo está num pedaço só, faça o passo 2.
2. **`pecas`**: escreva `<pasta>/pecas.json` e rode. Abra `pecas.png`, corrija as sementes e repita até as cores baterem. É aqui que a qualidade se decide; duas a quatro rodadas é normal.
3. **`cortar`**: gera `modelo_uv.glb`, `modelo_uv.fbx` (para a Tripo), `modelo_uv.obj` (reserva) e `modelo_uv.blend` (com as costuras marcadas).
4. **`conferir`**: compara o GLB com o original, o FBX e o OBJ com o GLB, mostra o uso da textura e gera `prova.png` e `folha.png`. Sai com erro se algum teste falhar. **Olhe as duas imagens**: os números não acusam corte feio.

Copie para a pasta do modelo o `.glb`, o `.fbx`, o `.obj` e o `.blend` como `<nome>_uv.*`, mais `prova.png`, `folha.png` e `pecas.json`. Diga o que ficou imperfeito e siga para [4-textura](4-textura.md).

## pecas.json

Comece por `exemplos/rudeus-pecas.json`, um personagem completo que funciona. Para cabelo comprido, comece por `exemplos/mine-pecas.json`. As sementes só valem para o modelo em que foram marcadas; as opções das peças servem de ponto de partida.

```json
{
 "pecas": {
  "rosto": {"textura": 1.6, "direcoes": ["frente"], "angulo": 115, "distorcao": 1.5, "esticado": 0.16,
            "frente_inteira": {"y_max": -0.045, "z_max": 0.775, "queixo_z": 0.645}},
  "luva": {"par": true, "palma_abaixo_de": 0.36},
  "cinto": {"comprida": true}
 },
 "vistas": {"rosto_dir": [35, 10, 0, 0.72, 0.2]},
 "sementes": {
  "rosto": {"alto_frente": [[450, 734], [324, 684]]},
  "luva": {"baixo_frente": [[805, 387]]},
  "cinto": {"baixo_frente": [[584, 355]]}
 }
}
```

**Sementes**: `peça -> vista -> lista de [x, y]` em pixels da `foto_<vista>.png`, com origem no canto de cima à esquerda. O rótulo se espalha pela superfície e para nos vincos.
- Marque o meio da peça, longe das bordas, e em todos os lados dela: frente, costas e laterais.
- Se uma cor vazou, ponha uma semente da peça certa dentro da área vazada. Costuma resolver mais do que mexer na semente antiga.
- Cabelo com pontas precisa de muitas sementes, mais ou menos uma por mecha grande.
- Pele encostada em cabelo (testa, têmpora, orelha) é onde mais se erra. Crie uma vista aproximada.
- Leia o pixel na `foto_` ou `pecas_` individual. `fotos.png` e `pecas.png` são reduzidas e a imagem pode chegar redimensionada até você; converta antes de anotar.

**Vistas prontas**: `corpo_`, `alto_` e `baixo_` com `frente`, `direita`, `costas` e `esquerda`; mais `de_cima`, `de_baixo`, `alto_3q_dir` e `alto_3q_esq`. A direita é a do observador (x positivo). Vista extra: `[azimute, elevação, deslocamento lateral, altura do centro, largura vista]`. Depois de criar uma, rode `olhar` de novo.

**Medidas**: o modelo é tratado com altura 1, pé em z=0, centro em x=0 e frente em y negativo.

**Opções de cada peça** (todas opcionais):

| Opção | Padrão | Para quê |
|---|---|---|
| `par` | não | Peça que existe dos dois lados: marque só o lado x>0. O corte sai igual nos dois |
| `comprida` | não | Faixa, cinto, punho: libera retalho longo ou em anel |
| `textura` | 1 | Mais pixels para a parte visível. Rosto 1,6 funciona bem |
| `frente_inteira` | não | Rosto: a área com y < `y_max` e z < `z_max` nasce num retalho só. `queixo_z` deixa a parte de baixo do queixo de fora |
| `frente_inteira.separar_atras` | não | Rosto: a parte da cabeça escondida pelo cabelo vira outra peça e não rouba nitidez. Ponha `y_max` depois das orelhas |
| `fora_e_dentro` | não | Cabelo comprido: `{"eixo_y": 0, "corte": -0.1}` separa o lado de fora do de dentro. O corte cai na borda das mechas e não no meio delas |
| `palma_abaixo_de` | não | Mão: abaixo dessa altura, divide em palma e dorso |
| `direcoes` | frente, costas | Por onde começar a cortar. Bota: baixo, frente, costas |
| `angulo` | 80 | Quanto o retalho inicial pode curvar |
| `distorcao` / `esticado` | 1,38 / 0,09 | Maior = menos retalhos e mais esticamento |
| `preenchimento` | 0,52 | Maior = retalhos menos espalhados |

No topo do arquivo cabem `girar_z`, `malha` (nome, se o GLB tiver várias) e `margem` (padrão 0,0018).

## O que olhar no resultado

- `prova.png`: quadrados do xadrez parecidos entre si. No rosto são menores de propósito. Rosto sem emenda fora da franja; pares iguais.
- `folha.png`: cada cor é uma peça. Muitas lascas minúsculas costumam ser sujeira da malha do Tripo, não erro do corte.
- Uso da textura entre 55% e 60% é o normal para personagem com cabelo espetado.
- Corte em lugar ruim quase sempre vem de peça mal separada. Volte ao passo 2 antes de mexer nos números.

## Limites

- **Modelo que já tem textura:** no GLB e no `.blend` a UV nova entra como segunda camada e as texturas continuam na antiga (FBX e OBJ só levam a nova). Veja o fim de [4-textura](4-textura.md).
- Só triângulos. Acima de 60 mil, reduza a malha antes.
- Não conserta malha. Triângulos soltos ficam como vieram; avise o usuário em vez de apagar.

## Por que não usar UVgami ou PartUV

Verificado em 24/12/2026, no UVgami 2.7.0. A licença do motor do UVgami proíbe uso comercial acionado por script, e o jogo pode ser vendido. Uma pessoa usando a interface pode. O PartUV com IA exige placa NVIDIA (o PC do Nathan é AMD) e não permite uso comercial. Se ele quiser o UVgami, quem opera é ele.
