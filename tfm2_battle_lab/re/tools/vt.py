import sys,struct
sys.path.insert(0,sys.argv[1])
from pe import PE
from capstone import Cs,CS_ARCH_X86,CS_MODE_64
p=PE(sys.argv[2]); md=Cs(CS_ARCH_X86,CS_MODE_64)
vt=int(sys.argv[3],16); n=int(sys.argv[4])
for i in range(n):
    q=struct.unpack_from('<Q',p.d,p.off(vt+8*i))[0]
    r=q-p.base if q else 0
    s=''
    if i>=3 and q and p.off(r) is not None:
        ins=[]
        for x in md.disasm(p.d[p.off(r):p.off(r)+80],q):
            ins.append(x.mnemonic+' '+x.op_str)
            if x.mnemonic in('ret','jmp') or len(ins)>=6: break
        s=' | '.join(ins)
    print('+0x%03x 0x%x %s'%(8*i,r,s))
