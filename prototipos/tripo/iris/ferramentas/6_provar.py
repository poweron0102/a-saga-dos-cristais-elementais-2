"""Fotos de perto e poses de teste, com pesos improvisados."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
bpy.ops.wm.open_mainfile(filepath=arq('c4p.blend')); cab,cor=bpy.data.objects['cabeca'],bpy.data.objects['corpo']
for o in (cab,cor): o.data.shade_smooth()
cena(); cena().display.shading.show_cavity=True; cena().display.shading.color_type='SINGLE'
fs=[]
def f(n,v): fs.append(arq(n+'.png')); foto(fs[-1],v)
f('v_rosto',(0,0,0,.69,.24)); f('v_pescoco',(0,-15,0,.59,.22)); f('v_boca',(30,0,0,.66,.12))
cab.hide_render=True; f('v_corpo_f',(0,10,0,.5,.3)); f('v_corpo_c',(180,20,0,.52,.3)); cab.hide_render=False
cor.hide_render=True; f('v_cab_t',(180,-20,.06,.55,.3)); cor.hide_render=False
# movimento: ossos simples por rotação com peso
def P(o): 
    a=np.empty(len(o.data.vertices)*3,np.float32); o.data.vertices.foreach_get('co',a); return a.reshape(-1,3).astype(float)
def S_(o,p): o.data.vertices.foreach_set('co',p.astype(np.float32).ravel()); o.data.update()
def gira(p,w,c,eixo,g):
    a=np.radians(g)*w; k=np.array(eixo,float); k/=np.linalg.norm(k); v=p-c; ca,sa=np.cos(a)[:,None],np.sin(a)[:,None]
    return c+v*ca+np.cross(k,v)*sa+k*(v@k)[:,None]*(1-ca)
ss=lambda x:(lambda t:t*t*(3-2*t))(np.clip(x,0,1))
h,b=P(cab),P(cor)
def braco(p,s,g,eixo=(0,1,0)):
    d=np.array([s*.6,0,-.8]); o=np.array([s*.088,-.01,.535]); 
    w=ss(((p-o)@d+.022)/.05)*(s*p[:,0]>.085)*np.where((p[:,2]<.51)&(s*p[:,0]<.0965),0,1)*((p[:,2]>.25)|(s*p[:,0]>.22))
    w=np.where((p[:,2]<.425)&(s*p[:,0]<.10+(.425-p[:,2])*.75),0,w); return gira(p,w,o,eixo,g)
tr=ss((.63-h[:,2])/.13)*(h[:,0]<-.03)*(h[:,1]<.03)*(h[:,0]>-.14)
S_(cor,braco(braco(b,1,-75),-1,40)); h2=gira(h,tr,np.array([-.085,-.05,.63]),(0,1,0),28); S_(cab,h2)
f('m_braco',(0,0,0,.5,1.06)); f('m_braco2',(20,-5,.03,.52,.42)); f('m_tras',(200,5,0,.55,.5))
S_(cor,b); h3=gira(gira(h,tr,np.array([-.085,-.05,.63]),(1,0,0),-25),np.ones(len(h)),np.array([0,-.012,.612]),(0,0,1),35); S_(cab,h3); f('m_cabeca',(0,0,0,.62,.55))
S_(cab,gira(h,np.ones(len(h)),np.array([0,-.012,.612]),(1,0,0),-18)); f('m_cima',(20,0,0,.62,.45))
pe=(b[:,2]<.36)&(np.hypot((np.abs(b[:,0])-.055),b[:,1]+.02)<.062)&(b[:,0]>0); 
S_(cab,h); f('d_axila',(0,0,.1,.48,.14)); f('d_axila2',(180,0,-.1,.48,.14)); f('d_nuca',(180,-30,0,.6,.2)); f('d_lado',(75,0,0,.45,.2)); mosaico(fs,4,arq('v.png'),2); diz('fim')
