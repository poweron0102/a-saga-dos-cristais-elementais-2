"""Separa as peças pelas sementes do pecas.json."""
import os,sys; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../../.claude/skills/criar-tripo/scripts'))
from uvlib import *
cfg=ler_config(); ob=carregar(MODELO,cfg); diz('ok'); m=Malha(ob); diz('malha')
nomes,lab,_=separar_pecas(m,cfg,True); diz(dict(zip(nomes,np.bincount(lab,minlength=len(nomes)))))
np.savez(arq('rotulos.npz'),lab=lab,nomes=nomes,P=m.P,T=m.T)
pintar(ob,lab,cores(len(nomes))); import os
if os.path.exists(arq('sem_foto')): diz('fim'); sys.exit()
cena()
fs=[]
for n in ['corpo_frente','corpo_costas','alto_frente','alto_esquerda','tranca','tranca3q','tranca_lado','tranca_atras','axila','nuca','por_baixo','nuca_tras']:
    fs.append(arq(f'p_{n}.png')); foto(fs[-1],vistas(cfg)[n])
mosaico(fs,4,arq('p.png'),2); diz('fim')
