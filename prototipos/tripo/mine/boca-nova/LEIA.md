# Boca nova da Mine, sem gastar crédito

**Substituída em 28/12/2026** pela boca de [`prototipos/bocas`](../../../bocas/PROPOSTA.md). O script desta pasta foi feito para o `boca.py` antigo e não roda igual com o atual.

Aprovada pelo Nathan e no projeto desde 24/12/2026: os dois patches foram aplicados e o script oficial é `../ferramentas/etapa2b_boca.py`. Esta pasta é só o registro do teste, ainda com a pintura antiga.

- `mine_boca.glb`: a Mine inteira, com esqueleto e os 42 movimentos, só com a boca trocada. Formas com os mesmos nomes, mais `boca_sorrisao`.
- `etapa2b_boca.py`: roda entre a etapa 2 e a 3 de `gerar.sh`: `-- 2-rosto.blend 2b.blend`. Usa `scripts/boca.py` da skill animar-personagem.
- `rosto.patch`: faz `rosto.py` aceitar a boca nova na etapa 4.
- `face.patch`: humor `sorrisao` e pesos de `riso` e `grito`, que estavam baixos por causa da boca antiga.

Entra **depois** da textura nova da Tripo: a boca é repintada em cima da pele que estiver lá.
