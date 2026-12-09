import sys,json,collections; sys.path.insert(0,'.'); from h import *
def strva(img,s):
    r=[]
    for sn in (b'.rdata',):
        r+=findall(img,s,sn)
    return r
def lea_then_call(img, sbytes):
    out=collections.Counter()
    for sa in strva(img,sbytes):
        for ref in riprefs(img,sa):
            ins=list(cs.disasm(rd(img,ref,80),B+ref))
            for i in ins[:10]:
                if i.mnemonic=='call' and i.op_str.startswith('0x'):
                    out[hex(int(i.op_str,16)-B)]+=1; break
    return out
for s in [b'asset/base/ui/layout/training', b'asset/base/ui/layout/ingame', b'asset/base/ui/layout/main',b'asset/base/ui/layout/strategy']:
    print(s, 'old', dict(lea_then_call(O,s)), ' new', dict(lea_then_call(N,s)))
sk=IO[0x3bfc60]['skel']; print('old peers', [(hex(x),len(callers(CO,x))) for x in PO['by_skel'][sk]][:40])
skn=IN[0x3c8840]['skel']; print('new peers', [(hex(x),len(callers(CN,x))) for x in PN['by_skel'][skn]][:40])
print('0xc96080 old size', IO[0xc96080]['size'], IO[0xc96080]['skel']==sk)
