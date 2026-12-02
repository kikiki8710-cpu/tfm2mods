from fp import *
import collections
def hist(img,I,f,lo,hi):
    c=collections.Counter()
    for i in insns(img,f,I[f]['size']):
        for m in re.finditer(r'\+ (0x[0-9a-f]+)\]',i.op_str):
            v=int(m.group(1),16)
            if lo<=v<=hi: c[v]+=1
    return c
ho=hist(O,IO,0x1c1ca30,0x10000,0x16000); hn=hist(N,IN,0x1ba2ab0,0x10000,0x16000)
print('old n',len(ho),'new n',len(hn))
ko=sorted(ho); kn=sorted(hn)
# try delta 0xd0
for d in (0xd0,):
    same=sum(1 for k in ko if hn.get(k+d)==ho[k]); print('delta',hex(d),'exact-count matches',same,'/',len(ko))
for k in ko:
    print(hex(k), ho[k], '-> +0xd0', hex(k+0xd0), hn.get(k+0xd0), '| same', hn.get(k))
print('new only', [(hex(k),hn[k]) for k in kn if (k-0xd0) not in ho])
