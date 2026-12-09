import sys,io,re,struct,collections
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
def scan(img,S,P,dview,dtick):
    t,va=text(img)
    fns=set()
    for m in re.finditer(re.escape(struct.pack('<I',dview)),t):
        i=m.start()
        if i>=3 and t[i-2]==0x8d and t[i-3] in (0x48,0x4c,0x49,0x4d):
            f=owner(S,va+i)
            if f: fns.add(f)
    out=[]
    for f in sorted(fns):
        sz=int(P[f]['size'])
        if sz>200000: continue
        I=insns(img,f,sz)
        hv=[i for i in I if i.mnemonic=='lea' and ('+ 0x%x]'%dview) in i.op_str]
        ht=[i for i in I if ('+ 0x%x]'%dtick) in i.op_str and 'rbp' not in i.op_str and 'rsp' not in i.op_str]
        if ht: out.append((f,len(hv),[(hex(i.address-0x140000000),i.mnemonic,i.op_str) for i in ht][:3]))
    return len(fns),out
for tag,img,S,P,dt in (('o',O,SO,PO,0xd28),('n',N,SN,PN,0xd40)):
    n,out=scan(img,S,P,0xa58,dt); print(tag,'fns with lea +0xa58:',n)
    for x in out[:15]: print('  ',hex(x[0]),x[1],x[2])
