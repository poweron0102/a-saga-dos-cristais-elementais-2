"""trocar.py animado.glb pintura.(png) saida.glb : troca só a imagem de cor, sem mexer em malha, ossos e movimentos."""
import struct,json,sys
b=open(sys.argv[1],'rb').read(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); B=b[28+n:28+n+j['buffers'][0]['byteLength']]
novo=open(sys.argv[2],'rb').read()
i=j['textures'][j['materials'][0]['pbrMetallicRoughness']['baseColorTexture']['index']]['source']; vi=j['images'][i]['bufferView']
out=bytearray()
for k,v in enumerate(j['bufferViews']):
    o=v.get('byteOffset',0); d=novo if k==vi else B[o:o+v['byteLength']]
    out+=b'\0'*(-len(out)%4); v['byteOffset']=len(out); v['byteLength']=len(d); out+=d
out+=b'\0'*(-len(out)%4); j['buffers'][0]['byteLength']=len(out)
J=json.dumps(j,separators=(',',':')).encode(); J+=b' '*(-len(J)%4)
open(sys.argv[3],'wb').write(struct.pack('<4sII',b'glTF',2,28+len(J)+len(out))+struct.pack('<I4s',len(J),b'JSON')+J+struct.pack('<I4s',len(out),b'BIN\0')+out)
