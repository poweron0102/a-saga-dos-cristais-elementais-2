"""Etapa 1: malha limpa, UV nova e texturas transferidas. Uso: -- original.glb saida.blend"""
import os
import sys
import bpy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import malha
import rosto
import uv

origem, saida = sys.argv[sys.argv.index('--') + 1:][:2]
corpo, face = malha.importar(origem)
uv.refazer(corpo, face, rosto.Rosto(face), lado=4096)
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
