# Íris

Personagem da vila: elfa, barda, guarda as Memórias.
Referência original: `imagens/1-ficha-iris.png` (ficha aprovada no MangaMaker, look_e5185ff86b05)

## Decisões
- O Nathan escolheu a Íris antes da Brasa e gera a imagem no Nano Banana do navegador (25/12/2026).
- Identifica a personagem: orelhas pontudas, cabelo verde-azulado (#155F6C) com uma trança sobre o ombro direito dela, vestido comprido (#194554), corpete e manguitos de couro (#48352E), pele #FEE3D3.
- Proposta, esperando o Nathan ver na imagem: sem cadarço no corpete e barra do vestido com faixa lisa no lugar do bordado.
- Fica para o Blender: a lira e a tira que a prende na cintura. Precisa mostrar o que segura a lira no corpo.

## Registro

| Data | Etapa | Modo e opções | Saldo antes → depois | Arquivo | Defeito ou observação |
|---|---|---|---|---|---|
| 25/12/2026 | Imagem | `prompt.txt`; ficha + Mine; 3:4, 2K | 0 | `imagens/frente.png` (864×1152) | Gerada pelo Nathan; boa para a Tripo. Mais clara que a ficha: cabelo #3E7980, vestido #2C505B, corpete #593F37. Unhas pintadas de verde. Falta o Nathan aprovar |
| 26/12/2026 | Vistas | Tripo, múltiplas vistas | não informado | `imagens/lado-direito.png`, `imagens/costas.png` | Falta o lado esquerdo. Boas. As mechas viradas da nuca aparecem na frente e nas costas, mas não no lado direito |

## Para o esqueleto
- Cabelo quase todo preso à cabeça. Só a trança balança: uma corrente de uns 4 ossos, sem par, com `pende` e batendo no peito e no braço direito (`bate_em`).
- São duas alças no corpete: a do ombro direito dela fica escondida pela trança na vista da frente.
- O trabalho maior é o vestido comprido: pano simulado, como a saia da Mine.

## Modo da forma
- Mine e Rudeus foram Smart Mesh, pela lembrança do Nathan (26/12/2026). Os arquivos combinam: 18.062 e 18.427 triângulos; a Mine tem 51 partes soltas, o Rudeus 14 (o corpo todo em uma só).
- A 3.1 ainda não foi testada em personagem. A Íris seria o primeiro teste, e o resultado vale para os outros moradores.

## Exame da forma: aprovada pelo Nathan em 26/12/2026, com os consertos e o nariz suavizado
Arquivo: `iris_forma.glb`, como veio. 974.094 triângulos, um pedaço só, sem UV nem textura: é resultado da 3.1 pelo peso; saldo e opções não informados. Fotos em `exame/`.
- **Bom:** rosto, orelhas, mechas, costas, duas alças, dedos separados, palma para a coxa, uma trança só, sem sobra nem buraco.
- **Trança:** grudada no corpete e na manga do ombro até z 0,48; a ponta é livre. Cortar e fechar o corpete por baixo.
- **Mangas:** grudadas no tronco até z 0,48.
- **Vestido:** maciço. Não há perna por dentro; elas começam na barra. Abrir a saia e continuar as pernas até o quadril.
- **Nariz:** pontudo demais de lado. Suavizar.
- **Olhos e boca:** só relevo, sem íris nem cavidade. Refeitos na etapa do rosto.
- **Redução para 18 mil no Blender (teste):** silhueta e mãos boas; rosto perde o relevo de olhos e boca. Consertar antes, reduzir depois, dando mais malha ao rosto. Não precisa da retopologia paga.

## Malha limpa (26/12/2026), esperando o Nathan ver
`iris_limpa.glb` / `.blend`: 18.546 triângulos, 5 peças fechadas, sem buraco. Refazer: `ferramentas/refazer.sh <pasta>` (1 minuto). Fotos: `exame/antes_depois.png` e `exame/poses.png`.
- **Peças:** cabeça com cabelo e trança; corpo com vestido; duas pernas; pescoço por dentro.
- **Corpo espelhado:** a metade esquerda dela virou as duas, porque a direita estava grudada na trança. A alça que a trança escondia agora existe inteira.
- **Vestido:** oco, com forro; as pernas vão até o quadril.
- **Rosto:** nariz virou botão. O relevo da boca foi apagado: a textura pinta a boca, e a etapa do rosto faz a de verdade.
- **Para o esqueleto:** o braço ergue sem puxar o corpete; a trança solta do corpo de z 0,63 para baixo. Poses testadas com pesos improvisados, não com o esqueleto.
- **Próximo:** separar a UV desta malha. `ferramentas/pecas.json` tem as sementes, mas foram marcadas antes do corte: conferir.
