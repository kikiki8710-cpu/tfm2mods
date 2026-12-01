# -*- coding: utf-8 -*-
"""등록 객체가 가리키는 클로저 vtable(RVA)의 호출 함수에서 만들어지는 문자열을 읽는다(실행 없음)."""
import sys,json,struct,re,bisect,pefile,capstone
from capstone import x86 as X
pe=pefile.PE(r'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe',fast_load=True)
pe.parse_data_directories(directories=[3])
fn=[(x.struct.BeginAddress,x.struct.EndAddress) for x in pe.DIRECTORY_ENTRY_EXCEPTION];st=[a for a,_ in fn]
S=[(s.VirtualAddress,s.VirtualAddress+max(s.Misc_VirtualSize,s.SizeOfRawData),s.get_data(),s.Name.rstrip(b'\0').decode()) for s in pe.sections]
def img(r,n):
    for a,b,d,_ in S:
        if a<=r and r+n<=b: return d[r-a:r-a+n]
def sec(r):
    for a,b,_,n in S:
        if a<=r<b: return n
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64);md.detail=True
def strings(f,depth=0):
    i=bisect.bisect_right(st,f)-1
    end=fn[i][1] if fn[i][0]==f else f+0x300
    parts=[];calls=[];lens=[]
    for ins in md.disasm(img(f,end-f),f):
        for op in ins.operands:
            if op.type==X.X86_OP_MEM and op.mem.base==X.X86_REG_RIP:
                t=ins.address+ins.size+op.mem.disp
                if sec(t)=='.rdata':
                    if ins.mnemonic.startswith('movu') or ins.mnemonic.startswith('mova'):
                        parts.append((ins.address,img(t,16)))
                    elif ins.mnemonic=='lea': parts.append((ins.address,('lea',t)))
            if op.type==X.X86_OP_IMM and ins.mnemonic in('movabs','mov') :
                v=op.imm&0xffffffffffffffff
                b=struct.pack('<Q',v).rstrip(b'\0')
                if len(b)>=2 and all(32<=c<127 for c in b): parts.append((ins.address,b))
                elif ins.mnemonic=='mov' and ins.reg_name(ins.operands[0].reg)=='r8d' if ins.operands[0].type==X.X86_OP_REG else False: lens.append(v)
        if ins.mnemonic=='call' and ins.operands[0].type==X.X86_OP_IMM: calls.append(ins.operands[0].imm)
        if ins.mnemonic=='jmp' and ins.operands[0].type==X.X86_OP_IMM and not(f<=ins.operands[0].imm<end): calls.append(ins.operands[0].imm)
    out=[]
    for a,p in parts:
        if isinstance(p,tuple):
            b=img(p[1],64) or b'';m=re.match(rb'[ -~]{3,}',b)
            if m: out.append('lea:'+m.group().decode())
        elif all(32<=c<127 for c in p): out.append(p.decode())
    return out,lens,calls
if __name__=='__main__':
    for a in sys.argv[1:]:
        v=int(a,16);w=struct.unpack('<8Q',img(v,64))
        print(hex(v),[hex(x-0x140000000) if x>0x140000000 else x for x in w])
        for k in(3,4,5):
            r=w[k]-0x140000000
            if sec(r)=='.text': print('  slot',k,hex(r),strings(r))
