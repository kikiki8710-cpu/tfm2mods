from fp import *
import collections
def lea_then_call(img,S,I,s,maxgap=8):
    c=collections.Counter()
    for r in riprefs(img,s):
        ow=owner(S,r)
        L=list(cs.disasm(rd(img,r,120),B+r))
        for i in L[1:maxgap]:
            if i.mnemonic=='call' and i.op_str.startswith('0x'): c[int(i.op_str,16)-B]+=1; break
    return c
for strn in (b'asset/base/ui/layout/ingame', b'asset/base/ui/layout/main'):
    for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
        hits=findall(img,strn,b'.rdata')
        tot=collections.Counter()
        for h in hits: tot+=lea_then_call(img,S,I,h)
        print(nm,strn,len(hits),[(hex(k),v) for k,v in tot.most_common(4)])
# Stats exact
for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
    hits=[h for h in findall(img,b'Stats',b'.rdata')]
    tot=collections.Counter()
    for h in hits:
        b=rd(img,h-1,7)
        tot+=lea_then_call(img,S,I,h)
    print(nm,'Stats hits',len(hits),[(hex(k),v) for k,v in tot.most_common(6)])
print('ARG_STR clones new', [ (hex(x),IN[x]['size'],len(callers(CN,x))) for x in PN['by_skel'].get(IN[0x1cf7cd0]['skel'],[])])
print('ARG_STR clones old', [ (hex(x),IO[x]['size'],len(callers(CO,x))) for x in PO['by_skel'].get(IO[0x1d9e400]['skel'],[])])
print('UILOADER clones new count', len(PN['by_skel'].get(IN[0x3bfc60]['skel'],[])))
