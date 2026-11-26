import sys
sys.path.insert(0,sys.argv[1])
import numpy as np
from pe import PE
from capstone import Cs,CS_ARCH_X86,CS_MODE_64
p=PE(sys.argv[2]); md=Cs(CS_ARCH_X86,CS_MODE_64)
_,va,vs,rp,rs=p.sec('.text')
t=np.frombuffer(p.d[rp:rp+rs],dtype=np.uint8)
n=len(t)-4
disp=(t[:n].astype(np.int64)|(t[1:n+1].astype(np.int64)<<8)|(t[2:n+2].astype(np.int64)<<16)|(t[3:n+3].astype(np.int64)<<24))
disp=np.where(disp>=2**31,disp-2**32,disp)
pos=np.arange(n,dtype=np.int64)+va
for tg in sys.argv[3:]:
    tg=int(tg,16)
    for k in (0,1,2,4):
        hits=np.nonzero(pos+4+k+disp==tg)[0]
        for h in hits:
            a=va+h
            # try decode from a-2..a-4
            for back in (2,3,4,5,6):
                s=a-back
                ins=list(md.disasm(p.d[p.off(s):p.off(s)+16],p.base+s,1))
                if ins and ins[0].size==back+4+k and 'rip' in ins[0].op_str:
                    f=p.func_of(s)
                    print(hex(tg),hex(s),ins[0].mnemonic,ins[0].op_str,'fn',hex(f[0]) if f else '?')
                    break
