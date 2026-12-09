import sys,io,re,collections,difflib
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from dm import *
o,n=0x2926c60,0x253da70
A=insns(O,o,int(PO[o]['size'])); B=insns(N,n,int(PN[n]['size']))
sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
pairs=[]
for a0,b0,sz in sm.get_matching_blocks():
    for k in range(sz): pairs.append((A[a0+k],B[b0+k]))
W={0xce,0x168,0x180,0x198,0x1b0,0x3c0,0x410,0x418,0x47e,0x490,0x478}
for a,b in pairs:
    da=[d for r,d in disps(a) if r not in('rsp','rbp','rip')]
    if any(d in W for d in da):
        print('%x %-45s | %x %s'%(a.address-0x140000000,a.mnemonic+' '+a.op_str,b.address-0x140000000,b.mnemonic+' '+b.op_str))
print('unpaired old uses:')
pa=set(id(a) for a,b in pairs)
for a in A:
    if id(a) in pa: continue
    da=[d for r,d in disps(a) if r not in('rsp','rbp','rip')]
    if any(d in W for d in da): print('  %x %s'%(a.address-0x140000000,a.mnemonic+' '+a.op_str))
print('first insns new:'); print(dis(N,n,40))
