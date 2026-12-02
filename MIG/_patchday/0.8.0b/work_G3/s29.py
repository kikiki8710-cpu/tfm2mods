from h import *
import re
def ctx(img,P,f,d,before=4,after=2,maxn=3):
    ins=insns(img,f,int(P[f]['size'])); n=0
    for k,i in enumerate(ins):
        if re.search(r'\[r(?:[a-d]x|si|di|[0-9]+) \+ %s\]'%hex(d),i.op_str):
            print('  -- %x'%(i.address-0x140000000))
            for j in ins[k-before:k+after]: print('     %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
            n+=1
            if n>=maxn: break
print('OLD 129b2f0 0x13d8'); ctx(O,PO,0x129b2f0,0x13d8)
print('OLD 976bf0 0x13d8'); ctx(O,PO,0x976bf0,0x13d8)
print('NEW e28910 0x1770'); ctx(N,PN,0xe28910,0x1770)
print('OLD 976bf0 0x960'); ctx(O,PO,0x976bf0,0x960,6,2)
