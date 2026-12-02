from h import *
import re,collections
def cnt(img,P,f,ds):
    c=collections.Counter()
    for i in insns(img,f,int(P[f]['size'])):
        for d in ds:
            if re.search(r'\+ %s\]'%hex(d),i.op_str): c[hex(d)]+=1
    return c
print('old 2258f10',cnt(O,PO,0x2258f10,[0x1f8,0x200,0x208,0x210]))
print('new 30296c0',cnt(N,PN,0x30296c0,[0x288,0x290,0x298,0x2a0]))
# show contexts of +0x208 in old and +0x298 in new
for img,P,f,d in ((O,PO,0x2258f10,0x208),(N,PN,0x30296c0,0x298)):
    ins=insns(img,f,int(P[f]['size'])); n=0
    for k,i in enumerate(ins):
        if re.search(r'\+ %s\]'%hex(d),i.op_str):
            print(' %x: %s %s || prev: %s'%(i.address-0x140000000,i.mnemonic,i.op_str,'; '.join(j.mnemonic+' '+j.op_str for j in ins[k-3:k])))
            n+=1
            if n>3: break
