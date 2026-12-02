from h import *
import re
ins=insns(N,0x2c27850,int(PN[0x2c27850]['size']))
for k,i in enumerate(ins):
    s=i.op_str
    if re.search(r'\[rbx \+ 0x(190|1a0|3490|4900|470|1eb0)\]',s):
        print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,s))
