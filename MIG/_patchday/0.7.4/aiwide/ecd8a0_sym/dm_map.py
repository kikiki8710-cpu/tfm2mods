import sys; sys.argv=['x','3','70']
src=open('dm_run.py',encoding='utf-8').read()
src=src.replace("    r=cmpev(m.ev,m2.ev)\n","    MAPUP(dz.log[:lo],dz.log[lo:])\n    r=cmpev(m.ev,m2.ev)\n")
MP=collections=None
import collections
MP=collections.defaultdict(collections.Counter)
def MAPUP(a,b):
    da=collections.defaultdict(list); db=collections.defaultdict(list)
    for k,w,v,n in a: da[k].append(w)
    for k,w,v,n in b: db[k].append(w)
    for k in da:
        if k not in db: MP[('only-o',)][da[k][0]]+=1; continue
        for x,y in zip(da[k],db[k]): MP[x][y]+=1
        if len(da[k])!=len(db[k]): MP[('cntdiff',len(da[k]),len(db[k]))][(da[k][0],db[k][0])]+=1
    for k in db:
        if k not in da: MP[('only-n',)][db[k][0]]+=1
src=src.replace("from dm_sym import *\n","")
from dm_sym import *
exec(src)
mn={k:{x.address-B:x for x in D[k]} for k in D}
print('MAPPING')
g=collections.defaultdict(set)
for x,c in MP.items():
    if isinstance(x,tuple): print(x,{(hex(q) if isinstance(q,int) else tuple(hex(z) for z in q)):n for q,n in c.items()}); continue
    for y in c: g[x].add(y)
inv=collections.defaultdict(set)
for x in g:
    for y in g[x]: inv[y].add(x)
seen=set()
for x in sorted(g):
    if x in seen: continue
    A_,B_=set([x]),set()
    while True:
        b=set(y for q in A_ for y in g[q]); a=set(q for y in b for q in inv[y])
        if a==A_ and b==B_: break
        A_|=a;B_|=b
    seen|=A_
    ma=sorted(mn['o'][q].mnemonic for q in A_); mb=sorted(mn['n'][q].mnemonic for q in B_)
    if ma!=mb: print(['%x %s'%(q,mn['o'][q].mnemonic) for q in sorted(A_)],'<->',['%x %s'%(q,mn['n'][q].mnemonic) for q in sorted(B_)])
