import sys,io,re,struct
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
def sec(img,nm):
    d,secs=img
    for name,va,vs,ro in secs:
        if name==nm: return d[ro:ro+vs],va
def ptrs(img,tgt):
    t,va=sec(img,b'.rdata'); p=struct.pack('<Q',0x140000000+tgt); out=[]; i=t.find(p)
    while i>=0: out.append(va+i); i=t.find(p,i+1)
    return out
def slots(img,at,lo=-6,hi=8):
    t,va=sec(img,b'.rdata'); r=[]
    for k in range(lo,hi):
        v=struct.unpack_from('<Q',t,at-va+k*8)[0]; r.append((k,v-0x140000000 if v>0x140000000 else v))
    return r
po=ptrs(O,0x2926c60); print('old ptr',[hex(x) for x in po])
for p in po:
    for k,v in slots(O,p): print('  o %+d %x %s'%(k,v,info('o',v) if v in PO else ''))
for c in (0x253da70,0xb6950,0x8484c0,0x973cf0,0x2d1cf20,0x3077750):
    pn=ptrs(N,c); print('new cand',hex(c),info('n',c),[hex(x) for x in pn])
    for p in pn:
        for k,v in slots(N,p): print('  n %+d %x %s'%(k,v,info('n',v) if v in PN else ''))
