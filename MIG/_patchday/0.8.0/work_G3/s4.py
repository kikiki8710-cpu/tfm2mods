import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
print(dis(O,0x2b83d40,12))
print(rd(O,0x2b83d40,32).hex())
# pattern search in new .text
t,va=text(N)
pat=re.compile(re.escape(bytes.fromhex('488b114883faff74'))+b'.'+re.escape(bytes.fromhex('4883ea')),re.S)
for m in pat.finditer(t):
    a=va+m.start(); n,c=refs(N,SN,a)
    print('cand %x sub %x refs %d owners %d fn %s'%(a,t[m.start()+12],n,len(c),a in PN), [(hex(k[0]),v) for k,v in c.most_common(4)])
to,vo=text(O)
for m in pat.finditer(to):
    a=vo+m.start(); n,c=refs(O,SO,a)
    print('old %x sub %x refs %d'%(a,to[m.start()+12],n), [(hex(k[0]),v) for k,v in c.most_common(4)])
