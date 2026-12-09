import sys,io,re,collections
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from dm import *
import time; t=time.time()
want=None
r=pairfn(0x2926c60,0x253da70,None)
print('t',time.time()-t)
agg=collections.defaultdict(collections.Counter)
for (a,b),c in r.items(): agg[a][b]+=c
for a in sorted(agg):
    if 0xc0<=a<=0x4a0: print('%5x ->'%a, ' '.join('%x:%d'%(b,c) for b,c in agg[a].most_common(4)))
