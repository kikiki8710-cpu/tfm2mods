import sys,io,re,struct
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
t,va=text(N)
import numpy as np
def leas(tgt):
    out=[]
    a=np.frombuffer(t,dtype=np.uint8)
    idx=np.nonzero(((a==0x48)|(a==0x4c)))[0]
    for i in idx.tolist():
        if i+7>len(t) or t[i+1]!=0x8d: continue
        modrm=t[i+2]
        if modrm&0xc7!=0x05: continue
        disp=struct.unpack_from('<i',t,i+3)[0]
        if va+i+7+disp==tgt: out.append(va+i)
    return out
for name,tgt in (('line',0x4b3291a),('ct',0x4b32658)):
    L=leas(tgt); print(name,[(hex(x),hex(owner(SN,x))) for x in L][:10])
    for x in L[:3]:
        print(dis(N,x,10,before=0x10))
