"""Solta cabeça+cabelo+trança do corpo, espelha a metade esquerda do corpo, abre a saia e reduz."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
import collections
d=np.load(arq('rotulos.npz')); lab,nomes,P,T=d['lab'],list(d['nomes']),d['P'],d['T']
I={n:i for i,n in enumerate(nomes)}; CAB=np.isin(lab,[I[n] for n in('cabelo','tranca','rosto','orelha')])
C=P[T].mean(1); CAB&=~((lab==I['rosto'])&(np.hypot(C[:,0]/.052,(C[:,1]+.016)/.058)<1)&(C[:,2]<.648)); diz('vizinhas'); E={}
for i,t in enumerate(T.tolist()):
    for a,b in((0,1),(1,2),(2,0)): E.setdefault((min(t[a],t[b]),max(t[a],t[b])),[]).append(i)
viz=[[] for _ in T]
for l in E.values():
    if len(l)==2: viz[l[0]].append(l[1]); viz[l[1]].append(l[0])
for lado in (True,False,True):          # ilhota do lado errado troca de lado
    vis=np.zeros(len(T),bool); gs=[]
    for s in np.flatnonzero(CAB==lado):
        if vis[s]: continue
        g=[s];vis[s]=True
        for x in g:
            for y in viz[x]:
                if not vis[y] and CAB[y]==lado: vis[y]=True;g.append(y)
        gs.append(g)
    gs.sort(key=len,reverse=True); diz('cabeça' if lado else 'corpo',[len(g) for g in gs][:8])
    for g in gs[1:]: CAB[g]=not lado
bpy.ops.wm.read_factory_settings(use_empty=True)
def malha(nome,P,T):
    me=bpy.data.meshes.new(nome); u,inv=np.unique(T,return_inverse=True)
    me.from_pydata(P[u].tolist(),[],inv.reshape(-1,3).tolist()); o=bpy.data.objects.new(nome,me); bpy.context.scene.collection.objects.link(o); return o
cab,cor=malha('cabeca',P,T[CAB]),malha('corpo',P,T[~CAB])
# ---- corpo: metade esquerda espelhada, saia sem fundo
bm=bmesh.new(); bm.from_mesh(cor.data)
bmesh.ops.bisect_plane(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:],dist=1e-5,plane_co=(0,0,0),plane_no=(1,0,0),clear_inner=True)
bmesh.ops.bisect_plane(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:],dist=1e-5,plane_co=(0,0,.603),plane_no=(0,0,1),clear_outer=True)
bmesh.ops.triangulate(bm,faces=bm.faces[:]); bm.normal_update()
fundo=[f for f in bm.faces if f.normal.z<-.25 and .10<f.calc_center_median().z<.19]
bmesh.ops.delete(bm,geom=fundo,context='FACES')
bm.faces.ensure_lookup_table(); vis=set(); gs=[]
for f in bm.faces:
    if f in vis: continue
    g=[f];vis.add(f)
    for x in g:
        for e in x.edges:
            for y in e.link_faces:
                if y not in vis: vis.add(y); g.append(y)
    gs.append(g)
gs.sort(key=len,reverse=True); diz('meio corpo',[(len(g),[round(v,2) for v in g[0].calc_center_median()]) for g in gs[:6]])
bmesh.ops.delete(bm,geom=[f for g in gs[2:] for f in g],context='FACES')
for v in bm.verts:
    if abs(v.co.x)<2e-5: v.co.x=0
g=bmesh.ops.duplicate(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:])['geom']
for v in g:
    if isinstance(v,bmesh.types.BMVert): v.co.x=-v.co.x
bmesh.ops.reverse_faces(bm,faces=[f for f in g if isinstance(f,bmesh.types.BMFace)])
bmesh.ops.remove_doubles(bm,verts=[v for v in bm.verts if v.co.x==0],dist=1e-6)
bm.to_mesh(cor.data); diz('corpo',len(bm.faces),'eixo aberto',sum(len(e.link_faces)==1 and all(v.co.x==0 for v in e.verts) for e in bm.edges)); bm.free()
# ---- bordas limpas
def bordas(o,alisa):
    bm=bmesh.new(); bm.from_mesh(o.data)
    for _ in range(8):
        ruim=[v for v in bm.verts if sum(len(e.link_faces)==1 for e in v.link_edges)>2]
        orelha=[f for f in bm.faces if sum(len(e.link_faces)==1 for e in f.edges)>=2]
        if not ruim and not orelha: break
        bmesh.ops.delete(bm,geom=list({f for v in ruim for f in v.link_faces}|set(orelha)),context='FACES')
    b=[v for v in bm.verts if any(len(e.link_faces)==1 for e in v.link_edges)]
    for _ in range(alisa):
        n={v:sum((e.other_vert(v).co for e in v.link_edges if len(e.link_faces)==1),Vector())/2 for v in b}
        for v,q in n.items(): v.co=v.co.lerp(q,.5)
    b=set(b); viz_=[v for v in {e.other_vert(x) for x in b for e in x.link_edges} if v not in b]
    for _ in range(3): bmesh.ops.smooth_vert(bm,verts=viz_,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
    bm.to_mesh(o.data)
bordas(cab,12); bordas(cor,12)
bm=bmesh.new(); bm.from_mesh(cab.data); q=[v for v in bm.verts if abs(v.co.x-.011)<.022 and v.co.z<.602 and v.co.y>.02]; diz('nuca',len(q))
for _ in range(25): bmesh.ops.smooth_vert(bm,verts=q,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
bm.to_mesh(cab.data); bm.free()
# ---- redução com importância
def reduzir(o,alvo,imp,fator):
    vg=o.vertex_groups.new(name='solta')
    p=np.array([v.co for v in o.data.vertices]); w=1-np.clip(imp(p),0,1)
    for q in np.unique(w.round(2)): vg.add(np.flatnonzero(w.round(2)==q).tolist(),float(q),'REPLACE')
    m=o.modifiers.new('d','DECIMATE'); m.ratio=alvo/len(o.data.polygons); m.vertex_group='solta'; m.vertex_group_factor=fator
    bpy.context.view_layer.objects.active=o; bpy.ops.object.modifier_apply(modifier='d'); o.vertex_groups.clear(); diz(o.name,len(o.data.polygons))
def ic(p):   # rosto
    r=(np.abs(p[:,0])<.105)&(p[:,1]<-.095)&(p[:,2]>.63)&(p[:,2]<.80); return np.where(r,np.where((p[:,2]>.70)|(np.hypot(p[:,0],p[:,2]-.693)<.024),1.,.25),0.)
def ib(p):   # mãos, axilas
    w=np.zeros(len(p)); w[np.abs(p[:,0])>.215]=.5; w[(np.abs(p[:,0])>.08)&(np.abs(p[:,0])<.115)&(p[:,2]>.44)&(p[:,2]<.56)]=.5; w[(np.abs(p[:,0])>.045)&(np.abs(p[:,0])<.095)&(np.abs(p[:,1]+.01)>.03)&(p[:,2]>.485)&(p[:,2]<.565)]=.7; return w
reduzir(cab,9000,ic,.02); reduzir(cor,8300,ib,.02)
bpy.ops.wm.save_as_mainfile(filepath=arq('c3.blend'))
for o in (cab,cor):
    bm=bmesh.new(); bm.from_mesh(o.data); ab=[e for e in bm.edges if len(e.link_faces)==1]; vs={}
    for e in ab:
        for v in e.verts: vs.setdefault(v,[]).append(e)
    seen=set()
    for v in vs:
        if v in seen: continue
        c=[v];seen.add(v)
        for x in c:
            for e in vs[x]:
                y=e.other_vert(x)
                if y not in seen: seen.add(y);c.append(y)
        q=np.array([x.co for x in c]); print(' ',o.name,'furo',len(c),q.min(0).round(3),q.max(0).round(3),'ramos',sum(len(vs[x])!=2 for x in c))
cena(); cena().display.shading.show_cavity=True; cena().display.shading.color_type='SINGLE'
for o in (cab,cor): o.data.shade_smooth()
fs=[]
def f(o,v):
    for x in (cab,cor): x.hide_render=x is not o
    fs.append(arq(f'c3_{len(fs)}.png')); foto(fs[-1],v)
for v in ((0,0,0,.72,.55),(180,-30,0,.7,.55),(0,-60,0,.62,.45),(215,-10,.05,.55,.35)): f(cab,v)
for v in ((0,0,0,.33,.75),(180,30,0,.45,.6),(0,-60,0,.2,.5),(330,20,-.05,.52,.3)): f(cor,v)
mosaico(fs,4,arq('c3.png'),2); diz('fim')
