# Etapa 6: no jogo e no vídeo

## Filmar

`scripts/filmar.sh` copia o código para uma pasta temporária, troca o modelo lá e filma. O projeto não muda. Aceita um ou dois GLBs.

```
filmar.sh corpo pasta saida.mp4 rudeus.glb assets/modelos/mine.glb
SO="correr esquiva" filmar.sh corpo pasta saida.mp4 rudeus.glb
filmar.sh rosto pasta saida.mp4 rudeus.glb
```

- A primeira vez compila por uns 2 minutos. Os 42 movimentos com dois personagens levam mais uns 2: **rode em segundo plano**, ou escolha poucos com `SO`.
- Os movimentos vêm do `clipes.json` da pasta. Os dois GLBs precisam ter todos eles.
- Sai também uma folha `_folha.png`. Olhe a folha antes de mostrar o vídeo. A luz do jogo mostra defeito que o Blender esconde.
- "`filmar.patch` não serve mais": `mine/demo.rs` mudou. Abra o patch, são poucas trocas (modelo, câmera, legenda), refaça e grave de novo.
- Fala com boca sincronizada: no roteiro, `mine fala N` toca as 12 falas do prólogo.

## Vitrine

`cargo elenco` abre uma janela com todos os bonecos, movimentos, rostos e falas sobre o mapa de relevo (`src/game/visuals/cast.rs`). O Nathan usa para avaliar. Um `prototipos/tripo/<nome>/<nome>_animado.glb` aparece sozinho na lista; o de `assets/modelos/` vale mais que ele. Nome bonito e grupo de movimento novo: `LABELS` em `cast/roster.rs`. Falas: `lines`, no mesmo arquivo.

## Trocar a malha ou o rosto sem regravar movimentos

Quando os ossos não mudam, gere o GLB com um movimento só e traga os outros do GLB que está no jogo:

```
rodar.sh ossos novo.blend pasta && rodar.sh animar pasta novo.glb parada
python3 prototipos/tripo/rudeus/ferramentas/enxerta.py assets/modelos/<nome>.glb novo.glb saida.glb
```

Regravar tudo pode trazer poses diferentes das aprovadas. Foi assim a troca da boca do Rudeus.

## Como o jogo usa

O prólogo usa os modelos animados de `assets/modelos/`: a dupla e os ratos em `src/game/prologue/view/actors.rs`, a Caldeira em `view/boss.rs`. O laboratório continua: `CRISTAIS_MINE=1 cargo run --features lab`. O que os dois usam em comum está em `src/game/visuals/mine.rs`.

- **Trocar um modelo do prólogo:** basta trocar o GLB em `assets/modelos/`, com os mesmos nomes de movimento e de osso. O martelo prende em `pega_D` e o escudo em `antebraco_E`. O escudo não segue o giro do osso: `src/game/visuals/buckler.rs` o vira para fora do corpo, ergue na defesa e afasta a mão e o martelo dele.
- **Filmar a Caldeira de perto:** `prologo 6 normal robo; ritmo 12; wait 400; filma solo; filma perto caldeira 11; filma frente; filma fogo; filme 95 pasta` em `CRISTAIS_LAB`. Vale também `beber`, `vapor`, `soco`, `mao` e `gelo`.

- **Tabela de movimentos:** `mine/clips.rs` é gerado por `prototipos/tripo/mine/ferramentas/tabela_rust.py` a partir do `clipes.json`. Não edite à mão. Um segundo `.json` acrescenta os movimentos que só outro personagem tem; é assim que o `gerar.sh` da Mine preserva os golpes do Rudeus. O código pede pelo nome `parada`, `guarda`, `correr`, `cair` e `pousar`: todo personagem precisa deles.
- **Movimento de um personagem só** (os golpes do Rudeus) vai no fim da tabela. Quem não o tem no GLB usa `guarda` no lugar.
- **Correr e atacar ao mesmo tempo:** o grafo separa pernas e resto pelo começo do nome do osso (`raiz, quadril, coxa, canela, pe_, saia, cinto`). Osso novo de perna ou roupa de baixo entra nessa lista.
- **Rosto:** `mine/face.rs` mistura as formas em expressões, pisca, move o olhar e segue o texto da fala. Procura pelo nome e ignora a forma que faltar.
- **Material:** `skin.wesl` dá a luz de pele e pano igual à do cenário. O padrão do Bevy destoa. Onde o mapa de metal é alto, ele espelha céu claro e chão escuro; o mapa sozinho não deixava o dourado com cara de metal.
- **Sumiço na borda da tela:** a caixa do modelo é a da pose parada. Por isso o `NoFrustumCulling`.
- **Tamanho:** `SIZE` 2,36, porque o modelo tem altura 1.
- Custo medido na Mine: perto de 1 ms por quadro. Meça com a máquina livre; outra conversa compilando estraga a conta.

## Entregar

1. GLB, `corpo.json`, `clipes_extra.py`, `acessorios_extra.py` e o vídeo em `prototipos/tripo/<nome>/`.
2. `ficha.md` atualizada, com os comandos para refazer.
3. O vídeo na resposta, dizendo quais movimentos são da Mine e quais são próprios.
4. Colocar em `assets/modelos/` e ligar no jogo só depois de ele aprovar. Aí guarde cópia do que sai, rode testes e clippy com `--features lab` e filme de novo com os arquivos já no lugar.
