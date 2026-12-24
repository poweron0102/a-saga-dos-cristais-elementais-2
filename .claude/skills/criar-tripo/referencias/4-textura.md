# Etapa 5: textura na Tripo com a nossa UV

Caminho testado com o Rudeus em 24/12/2026.

1. Ele importa o **FBX, não o GLB** (`<nome>_uv.fbx`). Com o GLB, a Tripo espremeu a UV em 1/16 da folha e perdeu a precisão; ampliar depois não recupera. Causa desconhecida.
2. Na importação, gira até o modelo ficar de frente (no Rudeus, Y = 90) e deixa **"Usar UV Original" ligado**.
3. Em Smart UV, compara a "Ocupação do espaço UV" com o uso que o `conferir` mostrou. Se vier perto de 0,3%, não gera textura: tenta o OBJ, que ainda não foi testado lá. **Não clica em "Desdobrar UV"**: custa 20 e provavelmente troca o nosso corte.
4. Em **Textura**: aba de múltiplas vistas com as 4 imagens aprovadas, **"Remover iluminação" ligado**, 4K. Preço esperado: 20.
   - **"Sem costura"** custa 10 e sai em 2K, que é o tamanho usado no jogo. Testado na Mine em 24/12/2026: sem emenda nem mancha, olhos mais limpos que os da textura antiga, UV intacta. Em troca, menos desenho pintado (mechas, pregas) e cores mais apagadas, que se corrigem aqui. Boa escolha para personagem cartoon.
5. Olha todos os lados na Tripo. Defeito pequeno se corrige aqui de graça; refaça lá só se o rosto ou uma peça inteira sair errada.
6. Em **PBR**: gera os materiais. Preço esperado: 5.
7. Exporta em GLB.

**Por que remover a iluminação:** a sombra pintada soma com a luz do jogo e não gira junto com o personagem. Medido: na Mine, com a opção **desligada**, a pele do rosto varia 17% de claro a escuro, quase tudo por causa da forma, e o cabelo 15%. No Rudeus, com ela **ligada**, 6% e 2%. O passo `voltou` mede isso e marca `ALTA`.

**Modelo que já tem textura e UV ruim:** prefira refazer a UV e texturizar de novo na Tripo (15 com "Sem costura", 25 sem; passos em [6-retexturizar](6-retexturizar.md)) a transferir a pintura antiga. A transferência copia o que existe, inclusive a resolução baixa. Se ele não quiser gastar, há uma função pronta, `transferir`, em `prototipos/tripo/mine/ferramentas/uv.py`: leia e adapte uma cópia.
