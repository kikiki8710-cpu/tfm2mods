import struct, sys
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
EXE=sys.argv[1]; va=int(sys.argv[2],16); cnt=int(sys.argv[3])
d=open(EXE,'rb').read()
pe=struct.unpack_from('<I',d,0x3c)[0]; n=struct.unpack_from('<H',d,pe+6)[0]; opt=struct.unpack_from('<H',d,pe+20)[0]
base=struct.unpack_from('<Q',d,pe+24+24)[0]
secs=[]
for i in range(n):
    o=pe+24+opt+40*i; vs,a,rs,rp=struct.unpack_from('<IIII',d,o+8); secs.append((a,vs,rp,rs))
def off(v):
    r=v-base
    for a,vs,rp,rs in secs:
        if a<=r<a+max(vs,rs): return rp+r-a
def cstr(v):
    o=off(v)
    if o is None: return None
    s=d[o:o+60]
    try:
        t=s.split(b'\0')[0].decode('utf-8')
        if len(t)>=4 and all(32<=ord(c)<127 or ord(c)>0x3000 for c in t[:20]): return t[:60]
    except: pass
    return None
md=Cs(CS_ARCH_X86,CS_MODE_64); md.detail=False
o=off(va); k=0
for x in md.disasm(d[o:o+cnt*12],va):
    note=''
    if 'rip +' in x.op_str or 'rip -' in x.op_str:
        try:
            disp=int(x.op_str.split('rip ')[1].split(']')[0].replace('+ ','').replace('- ','-'),16)
            tgt=x.address+x.size+disp; s=cstr(tgt); note=' ; ->0x%x %s'%(tgt-base, repr(s) if s else '')
        except Exception as e: pass
    if x.mnemonic=='call' and x.op_str.startswith('0x'): note=' ; rva 0x%x'%(int(x.op_str,16)-base)
    print('%x: %s %s%s'%(x.address-base,x.mnemonic,x.op_str,note))
    k+=1
    if k>=cnt: break
