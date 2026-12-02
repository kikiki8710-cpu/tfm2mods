from h import *
from util import *
import collections
def calls_after(img,P,f,pat,n=4):
    ins=insns(img,f,int(P[f]['size'])); c=collections.Counter()
    for k,i in enumerate(ins):
        if i.op_str==pat:
            for j in ins[k+1:k+n]:
                if j.mnemonic=='call': c[j.op_str]+=1; break
    return c
print('OLD loop after lea rdx,[rbx+0x490]',calls_after(O,PO,0x27584d0,'rdx, [rbx + 0x490]'))
print('NEW loop after lea rdx,[rbx+0x470]',calls_after(N,PN,0x2c27850,'rdx, [rbx + 0x470]'))
for side,img,S,P,bh,cands in (('o',O,SO,PO,0x27741e0,[0x2277890,0x2277a00]),('n',N,SN,PN,0x2c4df70,[0x3057200,0x3057370])):
    for c in cands:
        n,cnt=refs(img,S,c)
        print(side,hex(c),'E8/E9 refs',n,[(hex(a or 0),op,v) for (a,op),v in cnt.most_common(5)])
