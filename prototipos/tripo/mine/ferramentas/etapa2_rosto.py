"""Etapa 2: limpa a pintura escondida e cria as formas do rosto. Uso: -- entrada.blend saida.blend"""
import os
import sys
import bpy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pintura
import rosto

entrada, saida = sys.argv[sys.argv.index('--') + 1:][:2]
bpy.ops.wm.open_mainfile(filepath=entrada)
face = bpy.data.objects['MineRosto']
pintura.corrigir(face, rosto.Rosto(face))
rosto.montar(face)
bpy.ops.wm.save_as_mainfile(filepath=saida, compress=False)
