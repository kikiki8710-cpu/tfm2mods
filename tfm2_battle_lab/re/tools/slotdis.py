import struct, re, sys
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
EXE,ABI,TBL,LAYOUT=sys.argv[1],sys.argv[2],int(sys.argv[3],16),sys.argv[4]
only=sys.argv[5].split(',') if len(sys.argv)>5 else None
d=open(EXE,'rb').read()
pe=struct.unpack_from('<I',d,0x3c)[0]; n=struct.unpack_from('<H',d,pe+6)[0]; opt=struct.unpack_from('<H',d,pe+20)[0]
base=struct.unpack_from('<Q',d,pe+24+24)[0]
secs=[]
for i in range(n):
    o=pe+24+opt+40*i; vs,va,rs,rp=struct.unpack_from('<IIII',d,o+8); secs.append((va,vs,rp,rs))
def off(va):
    r=va-base
    for a,vs,rp,rs in secs:
        if a<=r<a+max(vs,rs): return rp+r-a
fields=[]
for line in open(ABI,encoding='utf-8',errors='replace'):
    m=re.match(r'field %s\.(\w+) offset=(\d+)'%LAYOUT,line)
    if m: fields.append((m.group(1),int(m.group(2))))
md=Cs(CS_ARCH_X86,CS_MODE_64)
for name,o in fields:
    if o==0 or (only and name not in only): continue
    q=struct.unpack_from('<Q',d,off(TBL+o))[0]
    code=d[off(q):off(q)+160]
    ins=[]
    for x in md.disasm(code,q):
        ins.append('%s %s'%(x.mnemonic,x.op_str))
        if x.mnemonic in('ret','jmp') or len(ins)>=14: break
    print('%-24s +%-4d rva=0x%x | %s'%(name,o,q-base,' ; '.join(ins)))
