# 범버전 정렬 헬퍼
import sys,re,struct,pickle,bisect,difflib,collections; sys.path.insert(0,'C:/tfm2mods/MIG')
from _x063 import load,insns,cs,rd
V={}
def ver(v):
    if v in V: return V[v]
    img=load(r"C:\Users\jungs\Desktop\claude\tfm2\tfm2_%s\TeamfightManager2.exe"%v)
    P=pickle.load(open('C:/tfm2mods/_fnidx_%s.pkl'%v.replace('.','')[1:] if False else 'C:/tfm2mods/_fnidx_0%s.pkl'%v.replace('.','')[1:],'rb'))['idx']
    S=sorted(P); bs=collections.defaultdict(list); bh=collections.defaultdict(list)
    for k,x in P.items(): bs[x['skel']].append(k); bh[x['head']].append(k)
    d,secs=img; tx=[s for s in secs if s[0]==b'.text'][0]; _,va,vs,ro=tx
    V[v]=dict(img=img,P=P,S=S,bs=bs,bh=bh,blob=d[ro:ro+vs],va=va)
    return V[v]
def owner(v,r):
    S=ver(v)['S']; i=bisect.bisect_right(S,r)-1; return S[i] if i>=0 else None
def gm(va_,vb,o):
    A=ver(va_); B=ver(vb); f=A['P'][o]; c=B['bs'].get(f['skel'],[])
    if len(c)==1: return c[0]
    h=B['bh'].get(f['head'],[])
    if len(h)==1: return h[0]
    same=[x for x in c if B['P'][x]['size']==f['size']]
    return same[0] if len(same)==1 else None
def fins(v,f): X=ver(v); return insns(X['img'],f,int(X['P'][f]['size']))
RX=re.compile(r'\[(r\w+)(?: \+ r\w+\*\d)? \+ (0x[0-9a-f]+)\]')
def key(i): return i.mnemonic+'|'+re.sub(r'0x[0-9a-f]+','N',i.op_str)
def align(va_,fa,vb,fb,lo=0,hi=1<<40,sites=False):
    A=fins(va_,fa); B=fins(vb,fb)
    sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
    P=collections.Counter(); L=[]
    for a0,b0,sz in sm.get_matching_blocks():
        for k in range(sz):
            for (ra,da),(rb,db) in zip(RX.findall(A[a0+k].op_str),RX.findall(B[b0+k].op_str)):
                if ra in ('rsp','rbp','rip'): continue
                da,db=int(da,16),int(db,16)
                if lo<=da<=hi: P[(da,db)]+=1; L.append((A[a0+k].address-0x140000000,B[b0+k].address-0x140000000,da,db))
    return (P,sm.ratio(),L) if sites else (P,sm.ratio())
def owners_with(v,disps):
    X=ver(v); res=None
    for t in disps:
        s=set()
        for m in re.finditer(re.escape(struct.pack('<I',t)),X['blob']):
            r=m.start()+X['va']; o=owner(v,r)
            if o is not None and r<o+int(X['P'][o]['size']): s.add(o)
        res=s if res is None else res&s
    return res
IMM=re.compile(r'(?<![\w\[+] )(?:, |^)(0x[0-9a-f]+|\d+)$')
def imm_align(va_,fa,vb,fb):
    A=fins(va_,fa); B=fins(vb,fb)
    sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
    P=collections.Counter()
    for a0,b0,sz in sm.get_matching_blocks():
        for k in range(sz):
            ia,ib=A[a0+k],B[b0+k]
            if ia.mnemonic in ('call','jmp') or ia.mnemonic.startswith('j'): continue
            na=re.findall(r'(?:^|, )(-?0x[0-9a-f]+|-?\d+)$',ia.op_str); nb=re.findall(r'(?:^|, )(-?0x[0-9a-f]+|-?\d+)$',ib.op_str)
            if na and nb: P[(ia.mnemonic,int(na[0],0),int(nb[0],0))]+=1
    return P,sm.ratio()
