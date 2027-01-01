# Mestra Brasa

Ferreira da vila, modelada em código no Blender. Nada da Tripo entrou nela. Situação em 31/12/2026: **modelo, esqueleto, 29 formas de rosto e 32 movimentos prontos**. Ainda não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `brasa.glb` | Modelo final, 23.984 triângulos, textura de 2048. Dois objetos: `BrasaCorpo` e `BrasaRosto` |
| `brasa.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 95,4% de frente, 92,6% de lado e 95,2% de costas |
| `fotos/lado_a_lado.png` | Mine, Brasa e Rudeus dentro do jogo |
| `fotos/jogo_*.png` | Frente, lado, costas e rosto dentro do jogo |

## Refazer

```
../comum/rodar.sh brasa <pasta> --tam 2048 --final      # cerca de 1 minuto; copie brasa.glb e brasa.blend da pasta
../comum/vitrine.sh <pasta> brasa.glb frente lado costas rosto
```

## Para o Nathan confirmar

- **Nó da bandana.** As vistas discordam: de costas ele fica alto, de lado fica baixo e atrás da orelha, e de frente as pontas aparecem ao lado do pescoço. Ficou no meio das costas, um pouco abaixo do desenho, com pontas mais compridas, para aparecerem de frente.
- **Bandana atrás da orelha.** De lado, o desenho tem uma faixa que desce por trás da orelha até o nó. Ela não existe aqui, porque contradiz a vista de costas.
- **Cabelo.** Uma massa só, coberta de gomos redondos fundidos e com seis pontinhas viradas por lado.
- **Fuligem** na bochecha direita dela, com dois respingos, como na ficha original.
- **Cores escuras abaixo da ficha** (cabelo, regata, couro, calça): a luz do jogo as clareia.

## O que outros personagens aproveitam

| Arquivo | O que copiar | Onde mexer |
|---|---|---|
| `partes/rosto.py` | Rosto, olhos e **orelha redonda** (`orelha()`) | `ORELHA_CENTRO`, `_ALTO`, `_LARGO`, `_ABRE`, `_PENDE`, `_SAI`, `_LOBULO`; o relevo está em `ORELHA_ANEIS` |
| `partes/maos.py` | **Luva grossa** e cano com debrum | `M.BRACO`, `ESCALA`, `DEDOS`, `RAIO_PUNHO`; o cano está em `BOCA`, `DOBRA` e `PUNHO` |
| `partes/pernas.py` | **Calça e bota** | `M.CALCA` (quadril), `M.CANELA` (perna), `DOBRAS`, `BOLSO`; bota em `SOLA`, `PE`, `CANO` e `FIVELA` |
| `partes/tronco.py` | Regata, gola alta, **braço nu** e viés da cava | `M.TRONCO`, `OMBROS`, `GOLA`, `BRACO` |
| `partes/placa.py` | `placa()` e `tira()`: pano ou couro com espessura e avesso | Os argumentos |
| `partes/cabelo.py` | **Massa cacheada** (`massa_de_gomos()`) | `M.CABELO` (contorno), `GOMOS`, `GOMO_RAIO`, `GOMO_FUNDO`, `EMENDA`, `PONTINHAS`; sem bandana, tire `_sob_o_pano` |

`rosto.py` usa `M.CRANIO`, `M.OLHO`, `NARIZ_Z`, `BOCA_Z` e `BOCA_MEIA`. `FULIGEM` e `mancha_de_fuligem` são só dela.

## Defeitos que sobraram

- Bem de perto, os gomos do cabelo são muito redondos e lembram um cacho de uvas; o contorno deles tem quinas leves.
- As pontinhas viradas para a câmera, vistas de costas, parecem ganchinhos.
- O cacho grande da testa é mais liso, visto de lado, do que o S do desenho.
- Uma marca clara muito leve no alto do ombro, só vista de muito perto.
- Quinas retas no contorno da correia da bota e das alças do avental.
- As dobras da calça são mais deitadas e regulares que as do desenho.
- O laço das costas sai um pouco da silhueta, visto de lado.

## Animação

| Arquivo | O que é |
|---|---|
| `../../tripo/brasa/brasa_animado.glb` e `clipes.json` | O modelo animado: 63 ossos, 24.682 triângulos, 7,3 MB |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Todos os movimentos e as 21 expressões, ao lado da Mine |
| `vivo.py` | Acertos do rosto: a fuligem não estica quando a boca mexe, e o cílio fecha limpo |
| `vivo/corpo.json` | Juntas, regra de peso de cada peça, pano do avental, pontas que balançam |
| `vivo/clipes_extra.py` | Movimentos próprios |
| `vivo/acessorios_extra.py` | Martelo de forja |

Para refazer, na pasta `prototipos/blender`:

```
comum/vivo.sh rosto brasa <pasta>
comum/vivo.sh corpo brasa <pasta>                               # esqueleto, 32 movimentos, GLB e conferência
comum/vivo.sh atravessa brasa <pasta> avental_saia coxa,canela saia
TAM=480x640 comum/filmar.sh corpo <pasta> brasa/fotos/movimentos.mp4 <pasta>/brasa_animado.glb mine
```

- **Próprios (10):** `parada` (punho na cintura), `andar` firme, `conversa` de gestos largos, `martelar`, `limpar_testa`, `cruzar_bracos`, `abatida`, `abatida_fica`, `levantar` (mãos nas coxas: o braço dela não chega ao chão na pose da Mine) e `reviver`. Os outros 22 são os da Mine, nas proporções dela; em `rir`, `pensar` e `susto` a mão fica um pouco mais longe do rosto, porque a luva é grossa e entrava na boca aberta.
- **Martelo:** preso no encaixe `pega_martelo`, só aparece em `martelar`. `pega_D` e `pega_E` ficam livres para o jogo. O impacto é aos 0,53 s.
- **Avental:** é um pano simulado aberto, preso na faixa (z 0,405) e empurrado por calça e bota. `"emenda_soma": true` em `corpo.json` é necessário: sem isso, a emenda do laço enfia o avental na coxa em `correr`.
- **Quadril empurra o avental:** `"bacia"` e `"bacia_z"` em `corpo.json`; sem eles a barriga da calça fura o avental em `esquiva` e `empurrada`. O `atravessa` não enxerga isso, porque só conta ossos `_E` e `_D`: confira por foto.
- **Peso do avental:** `"peso": [0.14, 0.40]`. Com o padrão, o vento de `cair` amassa a barra em bicos.
- **Balançam:** pontas da bandana e laço das costas, com limite pequeno.
- **Rígidos:** cabelo, bandana e orelhas na cabeça; o cano da luva no antebraço; a barra da calça na canela, junto da bota.
- **Juntas:** ombro (0,084; 0,005; 0,551), cotovelo (0,150; 0,006; 0,476), pulso (0,226; 0,003; 0,380), gancho em z 0,284.

**Falta:** ligar no jogo, som da batida do martelo e uma bigorna diante dela em `martelar`.
