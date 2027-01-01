"""Abre a axila esquerda com uma lâmina, e refaz nariz, boca e queixo numa superfície lisa."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
ob=carregar(MODELO); me=ob.data
me.transform(ob.matrix_world); ob.matrix_world=Matrix(); bpy.context.view_layer.objects.active=ob; ob.select_set(True)
bpy.ops.mesh.customdata_custom_splitnormals_clear()
# axila esquerda: lâmina fina entre manga e corpete
bm=bmesh.new(); z0,z1=.434,.517
v=[bm.verts.new(p) for p in ((.0885,-.13,z0),(.1015,-.13,z0),(.1015,.13,z0),(.0885,.13,z0),(.0968,-.13,z1),(.0988,-.13,z1),(.0988,.13,z1),(.0968,.13,z1))]
for f in ((0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)): bm.faces.new([v[i] for i in f])
lm=bpy.data.meshes.new('l'); bm.to_mesh(lm); l=bpy.data.objects.new('l',lm); bpy.context.scene.collection.objects.link(l)
b=ob.modifiers.new('b','BOOLEAN'); b.operation='DIFFERENCE'; b.object=l; b.solver='EXACT'; n0=len(me.polygons)
bpy.ops.object.modifier_apply(modifier='b'); bpy.data.objects.remove(l); me=ob.data; diz('axila',n0,len(me.polygons))
bm=bmesh.new(); bm.from_mesh(me); bmesh.ops.triangulate(bm,faces=[f for f in bm.faces if len(f.verts)>3])
corte=[x for x in bm.verts if .085<x.co.x<.105 and x.co.z<.53 and x.co.z>.43 and -.09<x.co.y<.06]
es=[e for e in bm.edges if e.calc_length()>.008 and all(x in set(corte) for x in e.verts)]
bmesh.ops.subdivide_edges(bm,edges=es,cuts=3,use_grid_fill=False); bmesh.ops.triangulate(bm,faces=[f for f in bm.faces if len(f.verts)>3])
corte=[x for x in bm.verts if .085<x.co.x<.105 and .43<x.co.z<.53 and -.09<x.co.y<.06]
for _ in range(25): bmesh.ops.smooth_vert(bm,verts=corte,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
diz('abertas',sum(len(e.link_faces)!=2 for e in bm.edges))
# nariz
bm.verts.ensure_lookup_table()
tip=min((x for x in bm.verts if abs(x.co.x)<.02 and .66<x.co.z<.73),key=lambda x:x.co.y); c=tip.co.copy(); diz('ponta do nariz',c)
for z in np.arange(c.z-.04,c.z+.041,.008):
    q=[x.co.y for x in bm.verts if abs(x.co.x-c.x)<.003 and abs(x.co.z-z)<.004 and x.co.y<-.08]; print('  perfil',round(z,3),round(min(q),4) if q else None)
base=lambda x,z:np.stack([x*0+1,z,z*z,z**3,x*x,x*x*z,x**4,x],-1)
am=np.array([x.co for x in bm.verts if abs(x.co.x)<.078 and .637<x.co.z<.722 and x.co.y<-.1])
am=am[(((am[:,0])/.040)**2+((am[:,2]-.662)/.019)**2>1)&(np.hypot(am[:,0],am[:,2]-c.z)>.027)&(np.hypot(np.abs(am[:,0])-.07,am[:,2]-.745)>.045)]
f=lambda x,z:base(x*10,(z-.67)*10); k=np.linalg.lstsq(f(am[:,0],am[:,2]),am[:,1],rcond=None)[0]; diz('ajuste do rosto, erro',np.abs(f(am[:,0],am[:,2])@k-am[:,1]).mean().round(5),len(am))
q=[x for x in bm.verts if x.co.y<-.1 and (x.co.x/.044)**2+((x.co.z-.662)/.022)**2<1]
for _ in range(30): bmesh.ops.smooth_vert(bm,verts=q,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
rosto=[x for x in bm.verts if x.co.y<-.1 and (x.co.x/.060)**2+((x.co.z-.671)/.043)**2<1]
for v in range(1):
    es=[e for e in {e for x in rosto for e in x.link_edges} if e.calc_length()>.007]
    bmesh.ops.subdivide_edges(bm,edges=es,cuts=1); bmesh.ops.triangulate(bm,faces=[f_ for f_ in bm.faces if len(f_.verts)>3])
    rosto=[x for x in bm.verts if x.co.y<-.1 and (x.co.x/.060)**2+((x.co.z-.671)/.043)**2<1]
for _ in range(80): bmesh.ops.smooth_vert(bm,verts=rosto,factor=.5,use_axis_x=True,use_axis_z=True)
for x in rosto:
    e=((x.co.x/.060)**2+((x.co.z-.671)/.043)**2)**.5; t=min(1,(1-e)/.3); t=t*t*(3-2*t)
    r=math.hypot(x.co.x-c.x,(x.co.z-c.z)*(1.15 if x.co.z<c.z else .9)); g=max(0,1-(r/.021)**2)**2
    x.co.y=x.co.y*(1-t)+(float((f(np.array([x.co.x]),np.array([x.co.z]))@k)[0])-.0068*g)*t
diz('rosto',len(rosto))
lado=[x for x in bm.verts if .068<x.co.x<.0968 and .425<x.co.z<.508 and abs(x.co.y+.012)<.047]
for _ in range(25): bmesh.ops.smooth_vert(bm,verts=lado,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
bm.normal_update(); bm.to_mesh(me); me.shade_smooth()
bpy.ops.export_scene.gltf(filepath=arq('c1.glb')); bpy.ops.wm.save_as_mainfile(filepath=arq('c1.blend'))
cena(); cena().display.shading.show_cavity=True
fs=[]
for i,v in enumerate([(0,0,.0,.70,.3),(90,0,-.09,.70,.25),(35,5,0,.70,.3),(0,-25,.09,.48,.2),(180,0,-.09,.49,.2),(0,-60,.09,.48,.2)]): fs.append(arq(f'c1_{i}.png')); foto(fs[-1],v)
mosaico(fs,3,arq('c1.png'),2)
