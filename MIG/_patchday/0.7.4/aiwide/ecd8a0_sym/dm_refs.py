from dm_dis import *
import re
def scan(k,targets):
    nm,va,sz,po=I[k].secs[0]
    data=I[k].code(va,sz); out={t:[] for t in targets}
    import numpy as np
    a=np.frombuffer(data,dtype=np.uint8)
    for s in range(4):
        n=(len(data)-s)//4
        v=np.frombuffer(data[s:s+4*n],dtype='<i4').astype(np.int64)
        pos=va+s+4*np.arange(n)
        for extra in(4,5,8,6):
            tt=pos+extra+v
            for t in targets:
                for q in pos[tt==t]: out[t].append((int(q),extra))
    return out
import bisect
fo=sorted(x for x in __import__('json').load(open('F:/claude/tfm2mods/MIG/_patchday/0.7.4/aiwide/pairs.json')))
P=json.load(open('F:/claude/tfm2mods/MIG/_patchday/0.7.4/aiwide/pairs.json'))
ko=sorted(int(a,16) for a in P); kn={int(b,16):int(a,16) for a,b in P.items()}; kns=sorted(kn)
import pickle
idx={'o':sorted(pickle.load(open('F:/claude/tfm2mods/_fnidx_073.pkl','rb'))['idx']),'n':sorted(pickle.load(open('F:/claude/tfm2mods/_fnidx_074.pkl','rb'))['idx'])}
def fn(k,a): 
    l=idx[k]; return l[bisect.bisect_right(l,a)-1]
for k,ts in(('o',[0x5809060,0x5808fd0]),('n',[0x5801108,0x5801060,0x5800fd0])):
    r=scan(k,ts)
    for t in ts:
        c=collections.Counter()
        for q,e in r[t]:
            f=fn(k,q); f=f if k=='o' else kn.get(f,-f); c[f]+=1
        print(k,hex(t),len(r[t]),sorted((hex(a),b) for a,b in c.items()))
        # show non-read insns
        for q,e in r[t]:
            b=I[k].code(q-3,12)
            op=b[1:3].hex() if True else ''
            if b[1:3].hex() not in('803d',): print('   ',hex(q),b.hex())
