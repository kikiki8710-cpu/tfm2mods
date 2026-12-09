import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
def find(img,P,C,bh):
    out=[]
    for c in C['callee'].get(bh,[]):
        if c not in P: continue
        I=insns(img,c,int(P[c]['size']))
        if any(i.mnemonic=='call' and 'ptr [r9 + 0x30]' in i.op_str for i in I): out.append(c)
    return out
o=find(O,PO,CO,0x2c4df70); n=find(N,PN,CN,0x311c4d0); print([hex(x) for x in o],[hex(x) for x in n])
for img,P,f in ((O,PO,o[0]),(N,PN,n[0])):
    I=insns(img,f,int(P[f]['size']))
    for k,i in enumerate(I):
        if k<40 and re.search(r'mov qword ptr \[rbp \+ 0x\w+\], r(cx|dx)',i.mnemonic+' '+i.op_str): print(' entry %x %s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
        if 'ptr [r9 + 0x30]' in i.op_str:
            print('\n'.join('  %x: %s %s'%(j.address-0x140000000,j.mnemonic,j.op_str) for j in I[k-30:k+1]))
    print('=====')
