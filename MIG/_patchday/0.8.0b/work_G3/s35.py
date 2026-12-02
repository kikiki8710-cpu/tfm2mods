from h import *
from util import *
import re,struct
def find_disp_insn(img,S,P,val,pat,limit=50):
    t,va=text(img); out=set()
    for m in re.finditer(re.escape(struct.pack('<I',val)),t):
        a=va+m.start(); f=owner(S,a)
        if f is None or f not in P: continue
        out.add(f)
    res=[]
    for f in out:
        if P[f]['size']>200000: continue
        for i in insns(img,f,int(P[f]['size'])):
            if re.search(pat,i.mnemonic+' '+i.op_str): res.append((hex(f),hex(i.address-0x140000000),i.mnemonic,i.op_str))
    return res
print('OLD validation: [rcx+0xe8e8]')
for r in find_disp_insn(O,SO,PO,0xe8e8,r'mov r\d+, qword ptr \[rcx \+ 0xe8e8\]')[:10]: print('  ',r)
print('NEW validation: [rcx+0xefe8]')
for r in find_disp_insn(N,SN,PN,0xefe8,r'mov r\d+, qword ptr \[rcx \+ 0xefe8\]')[:10]: print('  ',r)
