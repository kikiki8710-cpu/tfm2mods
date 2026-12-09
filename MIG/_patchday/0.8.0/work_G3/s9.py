import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
from dm import owners
for img,S,v,tag in ((O,SO,0x19290,'o'),(N,SN,0x192e8,'n')):
    c=owners(img,S,v); print(tag,hex(v),[(hex(k),n) for k,n in c.most_common(10)])
    for f,_ in c.most_common(3):
        P=PO if tag=='o' else PN
        I=insns(img,f,int(P[f]['size'])); out=[]
        for k,i in enumerate(I):
            if ('0x%x]'%v) in i.op_str:
                out.append(' '.join('%s %s'%(j.mnemonic,j.op_str) for j in I[k:k+3]))
        print('  ',hex(f),out[:3])
# alloc 0x2a0 + key store 0x298
for img,S,tag in ((O,SO,'o'),(N,SN,'n')):
    t,va=text(img)
    pat=bytes.fromhex('4d89b42498020000') # mov [r12+0x298],r14
    i=t.find(pat); hits=[]
    while i>=0: hits.append(owner(S,va+i)); i=t.find(pat,i+1)
    print(tag,'mov [r12+0x298],r14 owners',[hex(x) for x in hits][:10])
    pat=bytes.fromhex('4d89b42408020000')
    i=t.find(pat); hits=[]
    while i>=0: hits.append(owner(S,va+i)); i=t.find(pat,i+1)
    print(tag,'mov [r12+0x208],r14 owners',[hex(x) for x in hits][:10])
