import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
for img,f,P in ((O,0x30296c0,PO),(N,0x30ab890,PN)):
    I=insns(img,f,int(P[f]['size']))
    for k,i in enumerate(I):
        if re.search(r'0x19(290|2e8)\]',i.op_str):
            print(' '.join('%x:%s %s'%(j.address-0x140000000,j.mnemonic,j.op_str) for j in I[k:k+5]))
    print('--')
for f in (0xa4aea0,0x1995980):
    print(info('n',f)); I=insns(N,f,int(PN[f]['size']))
    print('  ',[ (i.mnemonic+' '+i.op_str) for i in I if re.search(r'0x2[89a][0-9a-f]\b|0x2[89a][0-9a-f]\]',i.op_str)][:12])
for f in (0xdce460,):
    print(info('o',f)); I=insns(O,f,int(PO[f]['size']))
    print('  ',[ (i.mnemonic+' '+i.op_str) for i in I if re.search(r'0x2[89a][0-9a-f]\b|0x2[89a][0-9a-f]\]',i.op_str)][:12])
