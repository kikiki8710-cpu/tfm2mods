from fp import *
for f in (0xc96080,0x3bfc60,0x30b6730):
    print(hex(f), IN[f]['size'], 'skel==old', IN[f]['skel']==IO[0x3b4100]['skel'], 'callers', len(callers(CN,f)), rd(N,f,16).hex(' '))
print('old', IO[0x3b4100]['size'], len(callers(CO,0x3b4100)))
print(prof(0x23fbb40,0x30ee1d0))
# callers mapping vote: old callers of 0x3b4100 -> GM -> do they call 0xc96080 or 0x3bfc60?
import collections
v=collections.Counter()
for c in callers(CO,0x3b4100):
    g=GM.get(c)
    if g:
        cs_=set(callees(CN,g))
        for t in (0xc96080,0x3bfc60): 
            if t in cs_: v[hex(t)]+=1
print('caller lineage vote', v)
