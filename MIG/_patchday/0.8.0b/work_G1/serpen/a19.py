from fp import *
import collections
def rcand(f,top=6):
    v=collections.Counter()
    for c in callers(CN,f):
        for o in GMR.get(c,[]):
            for x in callees(CO,o): v[x]+=1
    for g in callees(CN,f):
        for o in GMR.get(g,[]):
            for x in callers(CO,o): v[x]+=1
    return [(hex(x),n,IO[x]['size'] if x in IO else None,len(callers(CO,x))) for x,n in v.most_common(top)]
for f in (0xe868f0,0x260d6d0,0x23fd640,0xeab780):
    print(hex(f),IN[f]['size'],'rcand',rcand(f))
print(strs(N,0xe868f0,IN[0xe868f0]['size'])[:20])
print(strs(N,0x23fd640,IN[0x23fd640]['size'])[:20])
