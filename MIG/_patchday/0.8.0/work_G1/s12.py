import sys,collections;sys.path.insert(0,'.')
from pd import *
C=[0xc8,0x640,0x6f0,0x208,0x108,0x2a8,0x2b0,0x143c8,0x300,0x308,0x143d0,0x149b0,0x149b8,0x6a8,0x738,0x800,0x818,0x920,0x880,0x918,0x1b40,0x14a30,0x14a38,0x14a00,0x14a08,0x143d8,0x143e0,0x149f8]
fns={'MOBATICK':(0x1ba2ab0,0x1c0da30),'SERPEN':(0x1b63c70,0x1bc94f0),'DMGB':(0x1b66ac0,0x1bcbc90),'DMGA':(0x1ca5de0,0x1f41cc0)}
# seedctor / world init
for nm,o in [('seedctor',0x1b3ab90),('worldinit',0x1b1ba10)]:
    if o in IO:
        g=GM.get(o); c=cand(o,2)
        print(nm,hex(o),IO[o]['size'],'GM',hex(g) if g else None,c)
        n=g or int(c[1][0][0],16); fns[nm]=(o,n)
agg=collections.defaultdict(collections.Counter)
for nm,(o,n) in fns.items():
    r,p,s=posdiff(o,n)
    for (r1,v1,r2,v2),c in p.items():
        if r1 in('rbp','rsp'): continue
        if int(v1,16) in C: agg[int(v1,16)][(v2,nm)]+=c
    for (r1,v1),c in s.items():
        if r1 in('rbp','rsp'): continue
        if int(v1,16) in C: agg[int(v1,16)][('same',nm)]+=c
for k in C: print(hex(k), dict(agg[k]))
