from h import *
from util import *
import re
def scan(img,S,P):
    t,va=text(img); res1=[];res2=[]
    for m in re.finditer(re.escape(b'\x10\x0d\x00\x00'),t):
        pos=m.start()
        for back in (2,3,4):
            st=pos-back
            ins=list(cs.disasm(t[st:st+16],0x140000000+va+st,1))
            if not ins: continue
            i=ins[0]
            if i.size!=back+4 or '+ 0xd10]' not in i.op_str: continue
            a=i.address-0x140000000
            if i.mnemonic=='cmp': res2.append((hex(a),i.op_str,hex(owner(S,a) or 0)))
            if i.mnemonic=='mov':
                # window 80B after
                w=list(cs.disasm(t[st:st+120],0x140000000+va+st))
                s=' | '.join(x.mnemonic+' '+x.op_str for x in w[:14])
                if '+ 0xd08]' in s and re.search(r'sub .*\*8 - 8\]',s): res1.append((hex(a),i.op_str,hex(owner(S,a) or 0)))
            break
    return res1,res2
for name,img,S,P in (('OLD',O,SO,PO),('NEW',N,SN,PN)):
    r1,r2=scan(img,S,P); print(name,'①',r1); print(name,'②',r2)
