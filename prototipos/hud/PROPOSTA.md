# Proposta: HUD nova

Protótipo jogável: [hud.html](hud.html). Abra no navegador, sem instalar nada. É a batalha do [arsenal](../arsenal/PROPOSTA.md), com as máquinas do Rudeus e as magias da Mine. Só a interface mudou. `../arsenal`, `../magia` e o código do jogo não foram alterados.

- `J` troca entre a HUD do arsenal e a nova, no meio da luta.
- `L` abre o laboratório: provoca cada situação, ajusta os tempos e copia os ajustes para colar na conversa.
- `Q`, segurado, mostra tudo o que saiu da tela.

| Antes | Depois |
|---|---|
| ![Antes](telas/antes.png) | ![Depois](telas/luta.png) |
| 24,6% da tela coberta, 78 palavras e teclas | 9,5% coberta, 3 palavras, dos nomes das façanhas |

As duas telas são da mesma luta, com meio segundo entre elas. Sem luta a HUD nova cobre 0%.

## O problema

- **Título fixo:** "Onda 1 de 6, Patrulha" ocupa o alto da tela do começo ao fim.
- **Manual na tela:** 8 comandos escritos o tempo todo, mesmo depois de aprendidos.
- **Números que não pedem ação:** Carga em campo só importa na hora de montar outra máquina.
- **Façanhas fixas:** uma lista de metas opcionais do lado da luta.
- **Informação longe da ação:** vida nos cantos de cima, e avisos numa caixa no meio.
- **Cara de site:** doze caixas azuis iguais, com borda fina.

## O que os outros jogos fazem

| Jogo | O que vale copiar |
|---|---|
| ![Children of Morta](referencias/children-of-morta.jpg) **Children of Morta** | Dois heróis, um kit em cada canto de baixo, e um arco no chão sob os pés. É a referência mais próxima |
| ![Hades](referencias/hades.jpg) **Hades** | Vida embaixo, moeda no outro canto, nada de título durante a luta. Barra no alto só para chefe |
| ![Death's Door](referencias/deaths-door.jpg) **Death's Door** | Zero texto: só ícones e marcas num canto |
| ![Curse of the Dead Gods](referencias/curse-of-the-dead-gods.jpg) **Curse of the Dead Gods** | Tudo na borda de baixo. O centro fica limpo mesmo com muito efeito |

Imagens oficiais das páginas na Steam: [Children of Morta](https://store.steampowered.com/app/330020), [Hades](https://store.steampowered.com/app/1145360), [Death's Door](https://store.steampowered.com/app/894020), [Curse of the Dead Gods](https://store.steampowered.com/app/1123770). São só para estudo; não publique junto com o jogo.

### Quanto tempo cada coisa fica

| Informação | Jogo | Tempo |
|---|---|---|
| Nome da área | Hades | espera 0,65 s, fica 2,75 s, some em 0,5 s |
| Nome da área | World of Warcraft | entra em 0,5 s, fica 1 s, some em 2 s |
| Título | Minecraft | entra em 0,5 s, fica 3,5 s, some em 1 s |
| Quanto de moeda ganhou | Hades | 2,2 s, some em 0,4 s |
| HUD inteira, sem nada que a chame de volta | Hades | recolhe após 16 s, em 0,5 s |
| HUD inteira, no último golpe da sala | Hades | some por cerca de 1 s |
| Vida do inimigo | Hades | só aparece depois do primeiro golpe |
| Alerta de vida baixa | Hades | abaixo de 35%, pulsa a cada 1,65 s |

Hades vem dos scripts Lua do próprio jogo, lidos numa [cópia no GitHub](https://github.com/zhang-wen-guang/Hades) (`UIData.lua`, `UIPresentation.lua`, `CombatPresentation.lua`). World of Warcraft, do [código da interface](https://github.com/Gethe/wow-ui-source/blob/live/Interface/AddOns/Blizzard_FrameXML/Mainline/ZoneText.lua). Minecraft, da [wiki](https://minecraft.wiki/w/Commands/title). Children of Morta, Death's Door e Curse of the Dead Gods foram analisados só por imagem, sem tempo medido.

Duas ideias a mais: em Elden Ring, com a HUD em Automático, [um botão a traz de volta por um instante](https://eldenring.wiki.gg/wiki/HUD), que virou o nosso `Q`. E a diretriz de acessibilidade do Xbox pede que [o jogador possa mudar esses tempos](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/116).

## A regra

**Só fica na tela o que muda a próxima decisão.** O resto aparece quando acontece, no lugar onde acontece, e sai.

1. **No chão:** vida, estrago e perigo, em volta de quem apanhou.
2. **Nos cantos de baixo:** um kit por herói. Rudeus à esquerda com 4 máquinas, em casas quadradas como a grade da Oficina. Mine à direita com 4 magias, em hexágonos como o Grimório. O lugar nunca muda. Quem você controla fica maior.
3. **No meio:** só por segundos.

### Ícone no lugar de palavra

O rosto fica inteiro dentro da moldura. O anel grosso em volta é a vida. O fino é a Carga do Rudeus e a mana da Mine.

Segurando `Q`, cada número aparece **dentro do seu ícone**: coração para a vida, engrenagem para a Carga, cristal azul para a mana. O mesmo ícone, em cima de cada casa, diz quanto custa a máquina ou a magia. Os inimigos que faltam viram retrato com a quantidade. Os comandos são a exceção: tecla e nome, numa lista no canto de cima.

![Ícones com o número dentro](telas/icones.png)

As teclas só aparecem com `Q`, e na dica da primeira vez. Fora do `Q`, palavra só no título e no nome da façanha.

## Quando cada coisa aparece

| Informação | Aparece | Some |
|---|---|---|
| Título da onda | 0,9 s depois da onda anterior | 2,75 s depois. Texto maior ganha 0,34 s por palavra |
| Kits | Começa a luta, ou você usa algo | 6 s depois da última ação. Na hora, ao vencer a onda |
| Retrato sozinho | Alguém está abaixo de 60% de vida, sem luta | Quando se cura |
| Vida no chão | Levou dano ou se curou | 2,5 s. Abaixo de 35% não some |
| Estrago da máquina | Levou dano, ou o Rudeus chega perto dela quebrada | 3 s |
| Vida do inimigo | Só Escudeiro, depois de um golpe | 2 s |
| Barra no alto | Golem em campo | Quando ele cai |
| Carga | Segurando `1` a `4`, junto da mira | Ao soltar |
| Façanha | Ao conseguir | 3 s |
| Dica de tecla | Primeira vez que ela serve | 6 s, ou assim que você a usa |
| Últimos inimigos | Restam 5 ou menos | Um ícone some a cada queda |
| Seta na borda | Parceiro, máquina em pane ou os 3 últimos inimigos fora da tela | Quando voltam |
| Borda vermelha | Seu herói abaixo de 35% | Quando se cura |

![Título](telas/titulo.png)

Entrar é rápido (0,16 s) e sair é lento (0,55 s): o que chega precisa ser visto, o que sai não pode chamar atenção.

## O que mudou de forma

| Antes | Agora |
|---|---|
| "Mine está sem mana" numa caixa | O retrato dela treme e o cristal, com a mana que resta, sai de cima dela |
| "Punho rúnico volta em 5 s" | A casa já mostra os segundos. Ao insistir, ela treme |
| "Você perdeu a Muralha móvel" | A casa quebra e começa a contar |
| "Fornalha em pane! Jogue nos inimigos e pule com E" | Anel vermelho que esvazia em volta da máquina, com `E` ou o martelo em cima |
| "Derrube a parede rachada" fixo | Título uma vez, depois um marcador sobre a parede |
| Carga 44 de 60 | Na mira: quanto cabe e **qual máquina volta para a mochila**, que antes só se descobria depois |
| Todo dano vira número, com nomes de efeito soltos | Só o número, e só de 25 para cima |
| "Chegue mais perto para subir" | Um timão riscado em cima do Rudeus |

| Mirando | Perigo |
|---|---|
| ![Mirando](telas/mirar.png) | ![Vida baixa e máquina em pane](telas/perigo.png) |
| **Chefe** | **Segurando Q** |
| ![Chefe](telas/chefe.png) | ![Segurando Q](telas/segurar-q.png) |

O painel "Chamar inimigos" era ferramenta de teste e foi para o laboratório.

## No jogo, depois de aprovado

1. `ui/hud.rs` é refeito em cima dos protótipos. Os kits já servem para dois jogadores: cada um olha o seu canto.
2. Arcos no chão são malhas simples no mundo. Molduras e retratos são imagens comuns.
3. Um lugar só guarda os tempos, e as opções ganham: HUD automática, sempre ou mínima, duração dos avisos, tamanho, números de dano.
4. Nome do setor segue a regra do título. Diálogo da vila esconde os kits.

Ainda não desenhado: botões de controle no lugar das teclas, e a janela de fraqueza dos chefes da campanha.

## Decidido

- Um kit por canto, embaixo, com a vida em volta do retrato.
- Teclas só ao segurar `Q`.
- Título 2,75 s e kits 6 s.
- Sem texto, nem no `Q`: ícone com o número dentro. Só a lista de comandos usa palavras.

## Para você decidir

As façanhas ficaram só como estrelas no `Q`, sem dizer como conseguir cada uma. Essa explicação pode ir para a pausa ou para a Oficina. Ou sai de vez?

## Editar o protótipo

O código fica em `src/`: `hud.js` é a HUD, `laboratorio.js` são as ferramentas de teste.

- `node prototipos/hud/montar.mjs` gera o `hud.html`.
- `node prototipos/hud/testar.mjs` joga num navegador sem janela e confere tempos, dicas, `Q`, `J`, a área coberta e se o anel não encosta no rosto.
