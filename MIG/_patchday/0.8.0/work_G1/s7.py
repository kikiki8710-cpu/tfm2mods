import sys,re,collections;sys.path.insert(0,'.')
from h import *
def lea_owners(img,S,s):
    out=collections.Counter()
    for sa in findall(img,s,b'.rdata'):
        for ref in riprefs(img,sa):
            out[hex(owner(S,ref))]+=1
    return out
for s in [b'game_core::simulation::game\x00', b'game_core::simulation::game']:
    print(s,'old',lea_owners(O,SO,s),'new',lea_owners(N,SN,s))
print(cand(0x1ba2ab0,6))
