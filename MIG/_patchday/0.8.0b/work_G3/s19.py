from h import *
import re
def grepdisp(img,P,f,pat,ctx=4,maxn=4):
    ins=insns(img,f,int(P[f]['size'])); n=0
    for k,i in enumerate(ins):
        if re.search(pat,i.op_str):
            print('-- %x'%(i.address-0x140000000))
            for j in ins[k-1:k+ctx]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
            n+=1
            if n>=maxn: break
print('OLD 0x17958'); grepdisp(O,PO,0x27741e0,r'\+ 0x17958\]',8,3)
print('NEW 0x19290'); grepdisp(N,PN,0x2c4df70,r'\+ 0x19290\]',8,3)
