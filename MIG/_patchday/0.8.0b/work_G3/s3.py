from h import *
import sys
def show(img,P,loop,tgt,before=14,after=3):
    ins=insns(img,loop,int(P[loop]['size']))
    for k,i in enumerate(ins):
        if i.mnemonic=='call' and i.op_str==hex(0x140000000+tgt):
            print('--- call @%x'%(i.address-0x140000000))
            for j in ins[max(0,k-before):k+after]:
                print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
print('=== OLD'); show(O,PO,0x27584d0,0x27741e0)
print('=== NEW'); show(N,PN,0x2c27850,0x2c4df70)
