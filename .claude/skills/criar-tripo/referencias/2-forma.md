# Etapas 2 e 3: forma na Tripo e exame

## O que pedir a ele

Preços vistos no site em 24/12/2026. Confirme no botão.

| Opção | Créditos | Quando |
|---|---|---|
| Versão 3.1, sem textura | 15 | Padrão: objeto, inimigo, teste de personagem |
| Versão 3.5, sem textura | 30 | Só se a 3.1 falhar |
| Smart Mesh P2.0, sem textura | 100 | Personagem principal, depois do teste na 3.1 |
| Partes separadas | +30 | Quando as peças precisam se mexer sozinhas |
| Retopologia, Malha Smart desligada | 5 | Sempre que a forma vier pesada |
| Retopologia, Malha Smart ligada | 35 | Evite |

Diga exatamente: imagens a enviar (as 4 vistas), versão, **textura desligada**, partes sim ou não, quad não, preço esperado. Se a forma sair ruim, use primeiro o "Tentar novamente grátis".

Triângulos: personagem 10 a 18 mil, chefe 12 mil no corpo, inimigo 1 a 5 mil, objeto 800. A redução tem de vir **antes** da UV. Depois ele exporta em GLB, sem textura.

Se ele quiser que a extensão do navegador faça os cliques, use `prototipos/tripo/para-o-navegador/PROMPT-2-tripo.txt` como base e atualize as etapas: ele é anterior a esta skill e manda texturizar antes da UV.

## Exame

Rode `olhar` no GLB e abra `fotos.png`, `corte_rosto.png` e as fotos das mãos. Diga a ele o que achou **antes** de seguir para a UV. Depois da textura, refazer a forma custa tudo de novo.

| Olhe | Bom | Ruim |
|---|---|---|
| Boca, no corte do rosto | Qualquer uma: é refeita na etapa 7 | Só reprova se a pele em volta estiver torta ou derretida |
| Em volta da boca | Pele lisa: uns 2% da altura do modelo até o nariz e 4% até a ponta do queixo | Nariz colado na boca ou queixo curto: o riso e o grito não cabem |
| Atrás da boca | Vazio de uns 5% da altura do modelo | Malha cheia: a cavidade não cabe |
| Olhos e sobrancelhas | Íris e sobrancelha em peças soltas | Íris só pintada: o olhar terá de ser feito na textura |
| Mãos | Dedos separados, palma para a coxa | Dedos fundidos; palma para a frente pede giro antes do esqueleto (mesmo script) |
| Axilas, virilha, cabelo e capa | Vão visível | Grudado |
| Costas | Fazem sentido | Derretidas ou inventadas |
| Linhas `SOBRA` | Nenhuma | Lascas e bicos: anote o ponto, saem na etapa 6 |

Vista aproximada: acrescente em `"vistas"` no `pecas.json` e rode de novo. Mão esquerda dele, por exemplo: `"mao": [0, 0, 0.24, 0.34, 0.2]`.

## Personagem na versão 3.1

Testado na Íris em 26/12/2026: a aparência é ótima, mas vem num bloco só, com 974 mil triângulos. Cabelo comprido gruda no corpo, a saia é maciça e não há perna dentro dela. Dá para consertar sem crédito: `prototipos/tripo/iris/ferramentas/` separa cabeça e corpo, espelha o lado limpo, abre a saia, faz pernas e pescoço e reduz para 18 mil. As medidas e as sementes são dela; em outro personagem, meça de novo.
