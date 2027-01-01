"""Tapa os furos, faz o forro da saia, as pernas até o quadril e o pescoço por dentro, e junta tudo."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
bpy.ops.wm.open_mainfile(filepath=arq('c3.blend')); cab,cor=bpy.data.objects['cabeca'],bpy.data.objects['corpo']
def lacos(bm):
    ab={e for e in bm.edges if len(e.link_faces)==1}; r=[]
    while ab:
        e=ab.pop(); c=[e.verts[0],e.verts[1]]
        while c[-1] is not c[0]:
            n=next(x for x in c[-1].link_edges if x in ab); ab.discard(n); c.append(n.other_vert(c[-1]))
        r.append(c[:-1])
    return sorted(r,key=len,reverse=True)
def tapar(bm,c,maior=None,alisa=40):
    """Triangulação de menor área (programação dinâmica); depois refina e alisa por dentro."""
    n=len(c); p=np.array([v.co for v in c]); W=np.zeros((n,n)); K=np.zeros((n,n),int)
    ix={v:i for i,v in enumerate(c)}; ja={(min(ix[a],ix[b]),max(ix[a],ix[b])) for v in c for e in v.link_edges for a,b in [e.verts] if a in ix and b in ix}
    for g in range(2,n):
        for i in range(n-g):
            j=i+g; k=np.arange(i+1,j)
            x=np.cross(p[k]-p[i],p[j]-p[i]); a=np.linalg.norm(x,axis=1)/2
            per=((p[k]-p[i])**2).sum(1)+((p[j]-p[k])**2).sum(1)
            w=W[i,k]+W[k,j]+a+.02*per; q=w.argmin(); W[i,j]=w[q]+(9. if (i,j) in ja and g<n-1 else 0.); K[i,j]=k[q]
    fs=[];pi=[(0,n-1)]
    while pi:
        i,j=pi.pop()
        if j-i<2: continue
        k=K[i,j]
        try: fs.append(bm.faces.new((c[i],c[k],c[j])))
        except ValueError: diz('face repetida')
        pi+=[(i,k),(k,j)]
    borda=set(c)
    if maior:
        for _ in range(4):
            dentro=set(fs); es=[e for e in {e for f in fs for e in f.edges} if e.calc_length()>maior and all(f in dentro for f in e.link_faces)]
            if not es: break
            bmesh.ops.subdivide_edges(bm,edges=es,cuts=1)
            nv=[f for f in bm.faces if len(f.verts)>3]; 
            tri=bmesh.ops.triangulate(bm,faces=nv)['faces']; fs=list({f for f in fs if f.is_valid}|set(tri))
        den=[v for v in {v for f in fs for v in f.verts} if v not in borda]
        ie=[e for e in {e for f in fs for e in f.edges} if all(f in set(fs) for f in e.link_faces)]
        for _ in range(3):
            pass
            for _ in range(alisa//3): bmesh.ops.smooth_vert(bm,verts=den,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
    return fs
def zip_(bm,a,b,cx,cy):
    an=lambda v:math.atan2(v.co.y-cy,v.co.x-cx)
    def ord_(l):
        s=sum(((an(l[(i+1)%len(l)])-an(l[i])+math.pi)%(2*math.pi))-math.pi for i in range(len(l)))
        l=l if s>0 else l[::-1]; i=min(range(len(l)),key=lambda i:an(l[i])); return l[i:]+l[:i]
    a,b=ord_(a),ord_(b); i=j=0; na,nb=len(a),len(b)
    ta=[an(v) for v in a]; tb=[an(v) for v in b]
    ta=list(np.maximum.accumulate(ta))+[ta[0]+2*math.pi]; tb=list(np.maximum.accumulate(tb))+[tb[0]+2*math.pi]
    while i<na or j<nb:
        if j==nb or (i<na and ta[i+1]<=tb[j+1]): bm.faces.new((a[i%na],a[(i+1)%na],b[j%nb])); i+=1
        else: bm.faces.new((a[i%na],b[(j+1)%nb],b[j%nb])); j+=1
# --- cabeça
bm=bmesh.new(); bm.from_mesh(cab.data)
while l:=lacos(bm): c=l[-1]; diz('cabeça: furo de',len(c)); tapar(bm,c,.022 if len(c)>40 else None)
bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]); bm.to_mesh(cab.data); n1=len(bm.faces); bm.free()
# --- corpo
bm=bmesh.new(); bm.from_mesh(cor.data); m0=BVHTree.FromBMesh(bm); ls=lacos(bm)
diz([ (len(c),np.array([v.co for v in c]).mean(0).round(3).tolist()) for c in ls])
alto=lambda c:np.mean([v.co.z for v in c])>.2
while l:=[c for c in lacos(bm) if alto(c)]: tapar(bm,l[-1],.03 if len(l[-1])>30 else None)
bai=lacos(bm); barra=bai[0]; pernas=bai[1:]
cy=np.mean([v.co.y for v in barra])
def anel(z,n,folga,ths=None):
    t=np.linspace(-math.pi,math.pi,n,endpoint=False) if ths is None else np.array(ths); m=max(24,n); jan=math.pi/n if ths is None else .02
    r=[]
    for a in t:
        ds=[]
        for q in np.linspace(-jan,jan,7):
            d=Vector((math.cos(a+q),math.sin(a+q),0)); h=m0.ray_cast(Vector((0,cy,z))+d*.30,-d)
            if h[0] is not None: ds.append((h[0]-Vector((0,cy,z))).length)
        r.append(min(ds)/math.cos(jan)*0+min(ds)-folga)
    return [bm.verts.new((math.cos(a)*x,cy+math.sin(a)*x,z)) for a,x in zip(t,r)]
ths=[math.atan2(v.co.y-cy,v.co.x) for v in barra]
a1=[]
for v,a in zip(barra,ths):
    d=Vector((math.cos(a),math.sin(a),0)); r=(Vector((v.co.x,v.co.y-cy,0))).length-.008; a1.append(bm.verts.new((d.x*r,cy+d.y*r,v.co.z+.007)))
n0=len(bm.faces)
for i in range(len(barra)):
    k=(i+1)%len(barra); bm.faces.new((barra[i],barra[k],a1[k])); bm.faces.new((barra[i],a1[k],a1[i]))
a2,a3,a4=anel(.185,40,.007),anel(.27,32,.007),anel(.355,24,.008)
for x,y in ((a1,a2),(a2,a3),(a3,a4)): zip_(bm,x,y,0,cy)
top=bm.verts.new((0,cy,.362)); [bm.faces.new((a4[i],a4[(i+1)%24],top)) for i in range(24)]
diz('forro',len(bm.faces)-n0,'tri; raio do topo',min((v.co-Vector((0,cy,v.co.z))).length for v in a4))
ax=[v for v in bm.verts if .090<abs(v.co.x)<.105 and .498<v.co.z<.532 and -.05<v.co.y<.03]
for _ in range(4): bmesh.ops.smooth_vert(bm,verts=ax,factor=.5,use_axis_x=True,use_axis_y=True,use_axis_z=True)
for c in pernas:
    p=np.array([v.co for v in c]); m=p.mean(0); s=1 if m[0]>0 else -1; an=np.arctan2(p[:,1]-m[1],p[:,0]-m[0]); ant=c
    for z,x,r,k in ((.235,.055,.044,.55),(.345,.047,.040,1.)):
        novo=[]
        for q,a in zip(p,an):
            alvo=np.array([s*.047+math.cos(a)*.040,-.012+math.sin(a)*.044,0]); b=q*(1-k)+alvo*k; novo.append(bm.verts.new((b[0],b[1],z)))
        for i in range(len(c)):
            j=(i+1)%len(c); bm.faces.new((ant[i],ant[j],novo[j])); bm.faces.new((ant[i],novo[j],novo[i]))
        ant=novo
    t=bm.verts.new((s*.047,-.012,.352)); [bm.faces.new((ant[i],ant[(i+1)%len(c)],t)) for i in range(len(c))]
# pescoço por dentro
rx,ry,cyn=.0425,.044,-.018; an_=[]; tt=np.linspace(0,2*math.pi,20,endpoint=False); rr=[]
for t in tt:
    d=Vector((math.cos(t),math.sin(t),0)); h=m0.ray_cast(Vector((0,cyn,.599))+d*.09,-d)[0] if d.y<.25 else None
    e=1/math.hypot(math.cos(t)/rx,math.sin(t)/ry); r=(h-Vector((0,cyn,.599))).length if h else e; rr.append((r if abs(r-e)<.012 else e)-.0008)
diz('raios do pescoço',np.round(rr,3).tolist())
for z,k in ((.56,.96),(.606,1.),(.668,.93)): an_.append([bm.verts.new((math.cos(t)*r*k,cyn+math.sin(t)*r*k,z)) for t,r in zip(tt,rr)])
for a,b in zip(an_,an_[1:]):
    for i in range(20): j=(i+1)%20; bm.faces.new((a[i],a[j],b[j])); bm.faces.new((a[i],b[j],b[i]))
for a,z in((an_[0],.552),(an_[2],.671)):
    t=bm.verts.new((0,cyn,z)); [bm.faces.new((a[i],a[(i+1)%20],t)) for i in range(20)]
bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]); bm.to_mesh(cor.data); n2=len(bm.faces); bm.free()
bpy.ops.object.select_all(action='DESELECT') if bpy.context.object else None
bpy.ops.wm.save_as_mainfile(filepath=arq('c4p.blend'))
cab.select_set(True); cor.select_set(True); bpy.context.view_layer.objects.active=cab; bpy.ops.object.join(); ob=bpy.context.object; ob.name=ob.data.name='iris'; ob.data.shade_smooth(); ob.data.set_sharp_from_angle(angle=math.radians(62))     # barra e pontas: sem isso a sombra sai serrilhada
bm=bmesh.new(); bm.from_mesh(ob.data); diz('triângulos',n1,n2,len(bm.faces),'arestas ruins',sum(len(e.link_faces)!=2 for e in bm.edges),'nulas',sum(f.calc_area()<1e-9 for f in bm.faces)); bm.free()
bpy.ops.export_scene.gltf(filepath=arq('c4.glb')); bpy.ops.wm.save_as_mainfile(filepath=arq('c4.blend'))
cena(); cena().display.shading.show_cavity=True; cena().display.shading.color_type='SINGLE'
fs=[]
for v in ((0,0,0,.5,1.06),(180,0,0,.5,1.06),(270,0,0,.5,1.06),(35,10,0,.5,1.06),(0,0,0,.72,.5),(0,-55,0,.2,.5),(325,10,-.03,.54,.3),(200,-15,.0,.56,.4)): fs.append(arq(f'c4_{len(fs)}.png')); foto(fs[-1],v)
mosaico(fs,4,arq('c4.png'),2); diz('fim')
