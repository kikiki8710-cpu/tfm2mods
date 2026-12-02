from h import *
from util import *
import re
def scan(img,P,S,alloc,keyoff,valsz):
    t,va=text(img); out=[]
    # find 'mov ecx/edx, alloc' imm32 encodings: b9/ba + imm32
    for op in (b'\xb9',b'\xba'):
        pat=op+alloc.to_bytes(4,'little')
        for m in re.finditer(re.escape(pat),t):
            a=va+m.start(); f=owner(S,a)
            if f is None or f not in P or P[f]['size']>4000: continue
            ins=insns(img,f,int(P[f]['size']))
            has=[i for i in ins if re.search(r'\+ %s\]'%hex(keyoff),i.op_str)]
            mc=[i for i in ins if i.op_str.endswith(hex(valsz)) and i.mnemonic=='mov']
            if has: out.append((hex(f),int(P[f]['size']),len(CN['caller'].get(f,[])) if img is N else len(CO['caller'].get(f,[])),[(hex(i.address-0x140000000),i.mnemonic,i.op_str) for i in has[:3]],len(mc)))
    return out
print('OLD');[print(' ',x) for x in scan(O,PO,SO,0x210,0x208,0x1f8)]
print('NEW');[print(' ',x) for x in scan(N,PN,SN,0x2a0,0x298,0x288)]
