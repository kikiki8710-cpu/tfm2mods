import sys,re,struct; sys.path.insert(0,'MIG'); from _x063 import *
for nm,img,S,P in (('old',O,SO,PO),('new',N,SN,PN)):
    d,secs=img; tx=[s for s in secs if s[0]==b'.text'][0]; _,va,vs,ro=tx; blob=d[ro:ro+vs]
    hits=[]
    for m in re.finditer(rb'\x48\x8b\x49\x68',blob):
        r=m.start()+va
        seg=blob[m.start():m.start()+24]
        if b'\x83\x39' in seg: hits.append(r)
    fns=sorted(set(owner(S,r) for r in hits))
    print(nm,len(hits),len(fns))
    for f in fns[:40]:
        sz=int(P[f]['size']); ins=insns(img,f,sz)
        ds=[i.op_str for i in ins if re.search(r'\[r\w+ \+ 0x[0-9a-f]{3,5}\]',i.op_str) and 'rsp' not in i.op_str and 'rip' not in i.op_str]
        print('  %x sz=%d'%(f,sz), ds[:8])
