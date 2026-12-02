from h import *
import re
def ctx(img,f,d,n=6):
    ins=insns(img,f,int((PO if img is O else PN)[f]['size'])); out=[]
    for k,i in enumerate(ins):
        if re.search(r'\[r(?:[a-d]x|si|di|[0-9]+) \+ %s\]'%hex(d),i.op_str):
            out.append('%x %s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
    return out[:n]
for d in (0x47e,0x410,0x418,0x3c0):
    print('== ',hex(d)); print('  O',ctx(O,0x219a6f0,d)); print('  N',ctx(N,0x2926c60,d))
