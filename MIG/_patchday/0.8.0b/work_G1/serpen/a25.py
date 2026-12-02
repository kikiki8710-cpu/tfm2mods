from fp import *
import collections
def argstrs(img,tgt,n=400):
    c=collections.Counter()
    for s in e8fast(img,tgt)[:n]:
        L=list(cs.disasm(rd(img,s-40,45),B+s-40))
        for i in L:
            m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
            if m and i.mnemonic=='lea':
                t=i.address+i.size+int(m.group(1),16)-B; b=(rd(img,t,40) or b'').split(b'\0')[0]
                if b.startswith(b'asset'): c[b[:32]]+=1
    return c
for nm,img,t in (('old 3b4100',O,0x3b4100),('new 3bfc60',N,0x3bfc60),('new c96080',N,0xc96080)):
    c=argstrs(img,t); print(nm, sum(c.values()), c.most_common(6))
