"""필드 오프셋을 쓰는 명령 찾기: python fieldw.py 870 880  (add/mov [reg+disp32], … 만)"""
import sys; sys.path.insert(0,'F:/claude/tfm2mods/tfm2_battle_lab/re/tools')
from rr import p
from capstone import Cs,CS_ARCH_X86,CS_MODE_64
md=Cs(CS_ARCH_X86,CS_MODE_64)
_,va,vs,rp,rs=p.sec('.text'); t=p.d[rp:rp+rs]
for a in sys.argv[1:]:
    d=int(a,16); pat=d.to_bytes(4,'little'); i=0; out=[]
    while True:
        i=t.find(pat,i)
        if i<0: break
        for back in (3,4,2,5):
            s=va+i-back
            ins=list(md.disasm(p.d[p.off(s):p.off(s)+15],p.base+s,1))
            if ins and ins[0].size>=back+4 and ('+ 0x%x]'%d) in ins[0].op_str and ins[0].op_str.split(',')[0].strip().endswith(']') and ins[0].mnemonic in ('mov','add','sub','inc','dec'):
                if ins[0].op_str.split('[')[1].startswith(('rsp','rbp')): break
                f=p.func_of(s); out.append((hex(s),ins[0].mnemonic,ins[0].op_str,hex(f[0]) if f else '?')); break
        i+=1
    print('==',a,len(out)); [print('  ',*o) for o in out[:40]]
