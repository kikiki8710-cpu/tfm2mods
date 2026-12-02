from h import *
import re
for f in (0x3473900,0x30296c0,0xb2f700):
    print(info('n',f))
    ins=insns(N,f,int(PN[f]['size'])); n=0
    for k,i in enumerate(ins):
        if re.search(r'\+ 0x19290\]',i.op_str):
            print('-- %x'%(i.address-0x140000000))
            for j in ins[k:k+6]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
            n+=1
            if n>2: break
