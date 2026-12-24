"""Escreve a tabela de clipes que o protótipo em Rust lê. Uso: clipes.json saida.rs"""
import json
import sys

clipes = json.load(open(sys.argv[1]))
with open(sys.argv[2], 'w') as f:
    f.write('// Gerado por prototipos/tripo/mine/gerar.sh a partir dos clipes do modelo.\n')
    f.write(f'const CLIPS: [Clip; {len(clipes)}] = [\n')
    for c in clipes:
        f.write('    Clip {\n')
        f.write(f'        name: "{c["nome"]}",\n        label: "{c["legenda"]}",\n        length: {float(round(c["dura"], 3))},\n')
        f.write(f'        looped: {str(c["laco"]).lower()},\n        pace: {float(round(c["velocidade"], 3))},\n        hit: {float(c["impacto"] or 0)},\n')
        f.write('    },\n')
    f.write('];\n')
