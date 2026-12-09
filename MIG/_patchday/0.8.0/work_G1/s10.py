import sys,re,collections;sys.path.insert(0,'.')
from h import *
def lea_call(img,S,s,exact=True):
    out=[]
    for sa in findall(img,s,b'.rdata'):
        for ref in riprefs(img,sa):
            ins=list(cs.disasm(rd(img,ref,60),B+ref))
            for i in ins[:8]:
                if i.mnemonic=='call' and i.op_str.startswith('0x'):
                    out.append((hex(ref),hex(owner(S,ref)),hex(int(i.op_str,16)-B))); break
    return out
print('old', lea_call(O,SO,b'Stats'))
print('new', lea_call(N,SN,b'Stats'))
sk=IO[0x2ecc820]['skel']
print('old peers',[(hex(x),len(callers(CO,x))) for x in PO['by_skel'][sk]])
print('new peers',[(hex(x),len(callers(CN,x))) for x in PN['by_skel'].get(sk,[])])
