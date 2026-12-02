from h import *
import re
for img,P,f in ((O,PO,0x976bf0),(N,PN,0xe28910)):
    ins=insns(img,f,int(P[f]['size']))
    print('==',hex(f))
    for k,i in enumerate(ins):
        if i.op_str=='qword ptr [rax + 0x10], 0xffffffffffffffff':
            print('  ', ' ; '.join('%x %s %s'%(j.address-0x140000000,j.mnemonic,j.op_str) for j in ins[k:k+4]))
