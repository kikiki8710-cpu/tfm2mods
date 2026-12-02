from h import *
from util import *
print('BUILD old/new qword [r..],imm stores:')
for side,img,P,f in (('o',O,PO,0x27d07f0),('n',N,PN,0x2cae940)):
    for i in insns(img,f,int(P[f]['size'])):
        if i.mnemonic=='mov' and i.op_str.startswith('qword ptr [r') and ', 0x' in i.op_str: print('  ',side,'%x'%(i.address-0x140000000),i.op_str)
print('DROP old 0x26ac240 / new 0x2b83d40')
for img,f in ((O,0x26ac240),(N,0x2b83d40)):
    print(rd(img,f,24).hex())
    for i in insns(img,f,40)[:10]: print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
print('new DROP in pdata?',0x2b83d40 in PN)
n,c=refs(N,SN,0x2b83d40); print('new DROP refs',n,[(hex(a or 0),op,v) for (a,op),v in c.most_common(5)])
n,c=refs(O,SO,0x26ac240); print('old DROP refs',n,[(hex(a or 0),op,v) for (a,op),v in c.most_common(5)])
# pattern search
import re
t,va=text(N)
pat=re.compile(rb'\x48\x8b\x11\x48\x83\xfa\xff\x74.\x48\x83\xea.',re.S)
for mm in pat.finditer(t): 
    a=va+mm.start(); print('pattern hit %x sub=%x'%(a,t[mm.start()+12]), 'refs',refs(N,SN,a)[0])
