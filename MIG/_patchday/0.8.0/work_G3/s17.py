import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
t,va=text(N)
own=set()
for pat in (bytes.fromhex('ba48070000'),bytes.fromhex('b948070000')):
    i=t.find(pat)
    while i>=0: own.add(owner(SN,va+i)); i=t.find(pat,i+1)
print(len(own))
for f in sorted(own):
    if f is None or f not in PN: continue
    I=insns(N,f,int(PN[f]['size']))
    hits=[i for i in I if i.mnemonic=='mov' and re.search(r'qword ptr \[\w+( [+-] 0x\w+)?\], 0x23$',i.op_str)]
    if hits: print(hex(f),int(PN[f]['size']),len(CN['caller'].get(f,[])),[h.op_str for h in hits][:3])
print('callers of 24141b0', [hex(x) for x in CN['caller'].get(0x24141b0,[])], info('n',0x24141b0))
