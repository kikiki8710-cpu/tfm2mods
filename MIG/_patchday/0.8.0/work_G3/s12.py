import sys,io,re,collections
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
RX=re.compile(r'\[(r\w+) \+ (0x[0-9a-f]+)\]')
def hist(img,f,P):
    H=collections.Counter(); ex=collections.defaultdict(list)
    for i in insns(img,f,int(P[f]['size'])):
        for r,d in RX.findall(i.op_str):
            if r in('rsp','rbp','rip'): continue
            d=int(d,16)
            if 0x60<=d<=0x4a0: H[d]+=1; ex[d].append(i.mnemonic+' '+i.op_str)
    return H,ex
Ho,eo=hist(O,0x2926c60,PO); Hn,en=hist(N,0x253da70,PN)
keys=sorted(set(Ho)|set(Hn))
for k in keys:
    flag='' if Ho[k]==Hn[k] else ' <<'
    if k in (0xce,0x168,0x180,0x198,0x1b0,0x3c0,0x410,0x418,0x47e) or flag:
        print('%5x o%3d n%3d%s'%(k,Ho[k],Hn[k],flag), (eo[k][:2] if Ho[k]!=Hn[k] else ''), (en[k][:2] if Ho[k]!=Hn[k] else ''))
