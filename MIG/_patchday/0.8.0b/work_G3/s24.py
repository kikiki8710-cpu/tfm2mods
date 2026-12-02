from h import *
from util import *
import re,struct,collections
def users(img,S,val):
    t,va=text(img); b=struct.pack('<I',val); s=set()
    for m in re.finditer(re.escape(b),t): s.add(owner(S,va+m.start()))
    return s
for side,img,S,P,v,keys in (('o',O,SO,PO,0x17938,(0x1f8,0x200,0x208,0x210)),('n',N,SN,PN,0x19270,(0x288,0x290,0x298,0x2a0))):
    us=users(img,S,v); c=collections.Counter(); ex={}
    for f in us:
        if f not in P or P[f]['size']>40000: continue
        for i in insns(img,f,int(P[f]['size'])):
            for d in keys:
                if i.mnemonic in('lea','mov') and re.search(r'\+ %s\]'%hex(d),i.op_str):
                    k=(i.mnemonic,d,'store' if i.op_str.startswith(('qword ptr','dword','byte')) else 'load'); c[k]+=1; ex.setdefault(k,(hex(f),hex(i.address-0x140000000),i.op_str))
        for i in insns(img,f,int(P[f]['size'])):
            if i.mnemonic=='mov' and re.match(r'e?[cd]x, 0x(210|2a0)$',i.op_str.replace('r','')): c[('alloc',i.op_str)]+=1
    for k,n in sorted(c.items(),key=lambda x:str(x[0])): print(side,k,n,ex.get(k))
