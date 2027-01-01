"""Reduz a forma da Tripo para 150 mil triângulos, para os consertos rodarem rápido."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=MODELO)
ob=[o for o in bpy.data.objects if o.type=='MESH'][0]; bpy.context.view_layer.objects.active=ob; ob.select_set(True)
bpy.ops.mesh.customdata_custom_splitnormals_clear()
m=ob.modifiers.new('d','DECIMATE'); m.ratio=150000/len(ob.data.polygons); bpy.ops.object.modifier_apply(modifier='d'); ob.data.shade_smooth()
bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
bpy.ops.wm.save_as_mainfile(filepath=arq('media.blend')); bpy.ops.export_scene.gltf(filepath=arq('media.glb')); diz(len(ob.data.polygons))
