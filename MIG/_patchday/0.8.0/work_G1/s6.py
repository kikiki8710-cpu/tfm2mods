import sys,re,struct;sys.path.insert(0,'.')
from h import *
def locs(img,f,I):
    out=[]
    for i in insns(img,f,I[f]['size']):
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m and i.mnemonic=='lea':
            t=i.address+i.size+int(m.group(1),16)-B
            b=rd(img,t,24)
            if b and len(b)==24:
                p,l,line,col=struct.unpack('<QQII',b)
                if 0<l<200 and 0x140000000<p<0x150000000:
                    s=rd(img,p-B,l)
                    if s and b'.rs' in s: out.append((s.decode('latin1')[-30:],line,col))
    return out
for f in [0x861130,0x861e70,0x862bb0]:
    print('old',hex(f),IO[f]['size'],rd(O,f,40).hex(), locs(O,f,IO))
sk=IO[0x861e70]['skel']; hd=IO[0x861e70]['head']
cands=set(PN['by_head'].get(hd,[]))|set(PN['by_head'].get(IO[0x861130]['head'],[]))|{0xe79920,0xe7a7a0}
for x in sorted(PN['by_skel'].get(IN[0xe79920]['skel'],[])): cands.add(x)
for f in sorted(cands):
    print('new',hex(f),IN[f]['size'],rd(N,f,40).hex(), locs(N,f,IN), 'callers',[hex(c) for c in callers(CN,f)])
for f in [0x861130,0x861e70,0x862bb0]: print('oldcallers',hex(f),[(hex(c),hex(GM.get(c,0))) for c in callers(CO,f)])
