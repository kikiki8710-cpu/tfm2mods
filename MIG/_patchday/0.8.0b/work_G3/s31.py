from dm import *
import collections
want=[0x1670,0x1748,0x1750,0x1758,0xbf0,0xcc8,0xcd0,0xcd8,0x960,0x13d8,0x13d0,0x14b0]
fo={v:set(owners(O,SO,v)) for v in want}
cand=(fo[0x1670]&fo[0x1750])|(fo[0xbf0]&fo[0xcd0])|(fo[0x13d8]&fo[0x14b0])
print('cands',len(cand))
tot=collections.Counter(); per=collections.defaultdict(list)
for f in cand:
    if f is None or f not in PO or PO[f]['size']>60000: continue
    n,how=peer(f)
    if n is None:
        # try head ambiguous by size
        continue
    r=pairfn(f,n,set(want))
    for k,c in r.items(): tot[k]+=c; per[k].append('%x>%x'%(f,n))
for (a,b),c in sorted(tot.items()): print(hex(a),'->',hex(b),c,per[(a,b)][:4])
