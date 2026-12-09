import sys,io,re,struct,collections
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
t,va=text(N)
def fns_with(disp):
    s=set(); pat=struct.pack('<I',disp)
    for m in re.finditer(re.escape(pat),t):
        i=m.start()
        # modrm disp32 with base not rsp/rbp: crude, check byte before is modrm with mod=10
        mr=t[i-1]
        if (mr>>6)==2 and (mr&7) not in (4,5):
            f=owner(SN,va+i)
            if f: s.add(f)
    return s
A=fns_with(0x5e0); B=fns_with(0x5b0)
both=A&B
print(len(A),len(B),len(both))
res=[]
for f in sorted(both):
    sz=int(PN[f]['size'])
    if sz>60000: continue
    I=insns(N,f,sz)
    r5e=[i for i in I if re.search(r'\[(r\w+) \+ 0x5e0\]',i.op_str) and 'rbp' not in i.op_str and 'rsp' not in i.op_str]
    r5b=[i for i in I if re.search(r'\[(r\w+) \+ 0x5b0\]',i.op_str) and 'rbp' not in i.op_str and 'rsp' not in i.op_str]
    if r5e and r5b: res.append((f,sz,len(r5e),len(r5b),[(hex(i.address-0x140000000),i.mnemonic,i.op_str) for i in (r5b+r5e)][:4]))
for x in res[:40]: print(hex(x[0]),x[1:4],x[4])
