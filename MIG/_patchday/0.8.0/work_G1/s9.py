import sys,re,struct;sys.path.insert(0,'.')
from h import *
import numpy as np
def e9(img,tgt,op=0xe9):
    s=sec(img,b'.text'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    a=np.frombuffer(blob,dtype=np.uint8); idx=np.nonzero(a[:-4]==op)[0]
    rel=(a[idx+1].astype(np.int64)|(a[idx+2].astype(np.int64)<<8)|(a[idx+3].astype(np.int64)<<16)|(a[idx+4].astype(np.int64)<<24))
    rel=np.where(rel>=2**31,rel-2**32,rel); return [int(va+h) for h in idx[(va+idx+5+rel)==tgt]]
t=0x1bc94f0
print('jmp', [hex(x) for x in e9(N,t)])
print('rdata ptr', [hex(x) for x in findall(N,struct.pack('<Q',B+t),b'.rdata')])
print('lea rip', [hex(x)+'@'+hex(owner(SN,x)) for x in riprefs(N,t)])
# rip-relative any insn: search 4-byte disp patterns broadly
s=sec(N,b'.text'); _,va,vs,ro,rs=s; blob=N[0][ro:ro+min(vs,rs)]
hits=[]
for m in re.finditer(rb'\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]',blob):
    i=m.start(); d=struct.unpack_from('<i',blob,i+2)[0]
    if va+i+6+d==t: hits.append(va+i-1)
print('any lea', [hex(x)+'@'+hex(owner(SN,x)) for x in hits])
