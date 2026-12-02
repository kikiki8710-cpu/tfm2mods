from h import *
from util import *
print('old BUILD callers',[hex(x) for x in CO['caller'][0x27d07f0]])
print('new 2cae940 callers',[hex(x) for x in CN['caller'][0x2cae940]])
print('new 2cb21c0 callees',[hex(x) for x in CN['callee'][0x2cb21c0]])
print('old 27d3940 callees',[hex(x) for x in CO['callee'][0x27d3940]])
def seq(img,P,f,tgt,after=25,before=6):
    ins=insns(img,f,int(P[f]['size']))
    for k,i in enumerate(ins):
        if i.mnemonic=='call' and i.op_str==hex(0x140000000+tgt):
            print('--- @%x'%(i.address-0x140000000))
            for j in ins[k-before:k+after]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
            break
print('OLD BH BUILD seq'); seq(O,PO,0x27741e0,0x27d07f0)
print('NEW BH BUILD seq'); seq(N,PN,0x2c4df70,0x2cae940)
