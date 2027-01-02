#!/usr/bin/env python3
"""Passa as pessoas prontas dos figurantes para o formato do jogo.

Lê `combos.json` e `clipes.json` de `prototipos/blender/figurantes/` e escreve
`assets/data/figurantes.ron`. Rode de novo quando mudar uma cor, uma peça ou um movimento.

    python3 tools/figurantes.py
"""
import json
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
DE = RAIZ / "prototipos/blender/figurantes"
PARA = RAIZ / "assets/data/figurantes.ron"


def cores(mapa):
    return "{" + ", ".join(f'"{k}": 0x{v.lstrip("#").upper()}' for k, v in mapa.items()) + "}"


def main():
    pessoas = json.loads((DE / "combos.json").read_text())["pessoas"]
    clipes = json.loads((DE / "clipes.json").read_text())
    saida = ["// Feito por tools/figurantes.py.", "(", "    clipes: {"]
    for c in clipes:
        a, b = c["abre"]
        saida.append(f'        "{c["nome"]}": ({float(a)}, {float(b)}),')
    saida += ["    },", "    pessoas: ["]
    for p in pessoas:
        pecas = ", ".join(f'"{x}"' for x in p["pecas"])
        por = ", ".join(f'"{k}": {cores(v)}' for k, v in p.get("por_peca", {}).items())
        saida.append(
            f'        (nome: "{p["nome"]}", pecas: [{pecas}], cores: {cores(p["cores"])}, '
            f'por_peca: {{{por}}}, largo: {float(p["largo"])}, altura: {float(p["altura"])}, '
            f'cabeca: {float(p["cabeca"])}),'
        )
    saida += ["    ],", ")", ""]
    PARA.write_text("\n".join(saida))
    print(PARA)


if __name__ == "__main__":
    main()
