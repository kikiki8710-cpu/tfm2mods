import sys,io,re,struct,collections
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
import numpy as np
t,va=text(N)
a=np.frombuffer(t,dtype=np.uint8)
idx=np.nonzero(a==0x8d)[0]
rng=[(0x482f300,0x482fd00),(0x4b43100,0x4b43c00)]
hits=collections.defaultdict(list)
for j in idx.tolist():
    i=j-1
    if i<0 or t[i] not in (0x48,0x4c): continue
    if t[j+1]&0xc7!=0x05: continue
    tgt=va+i+7+struct.unpack_from('<i',t,i+3)[0]
    for lo,hi in rng:
        if lo<=tgt<hi: hits[tgt].append(va+i)
for k in sorted(hits): print(hex(k),[(hex(x),hex(owner(SN,x) or 0)) for x in hits[k]][:6])
