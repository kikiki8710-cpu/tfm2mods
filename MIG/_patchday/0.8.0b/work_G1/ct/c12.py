import sys; sys.path.insert(0,'.'); from h import *
import collections
for img,S,nm in ((O,SO,'old'),(N,SN,'new')):
    for key in (b'asset/base/ui/layout/training',b'asset/base/ui/layout/main',b'asset/base/ui/layout/strategy'):
        tg=collections.Counter()
        for s in findall(img,key,b'.rdata'):
            nxt=rd(img,s+len(key),1)
            for r in riprefs(img,s):
                # next call within 40 bytes
                for x in cs.disasm(rd(img,r,80),B+r):
                    if x.mnemonic=='call':
                        tg[x.op_str]+=1; break
        print(nm,key.decode(),dict(tg))
