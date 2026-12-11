# ctx 함수 집합(구 함수에 ctx disp32 존재) → GM 쌍 → 명령정렬 disp 대응 (base reg 무시, rsp/rbp/rip 제외)
import sys,re,struct,difflib,collections; sys.path.insert(0,'MIG'); from _x063 import *
ctxs=[int(x,16) for x in sys.argv[1].split(',')]
lo,hi=int(sys.argv[2],16),int(sys.argv[3],16)
verbose = len(sys.argv)>4
bs=collections.defaultdict(list); bh=collections.defaultdict(list)
for k,v in PN.items(): bs[v['skel']].append(k); bh[v['head']].append(k)
def gm(o):
    f=PO[o]; c=bs.get(f['skel'],[])
    if len(c)==1: return c[0]
    h=bh.get(f['head'],[])
    if len(h)==1: return h[0]
    same=[x for x in c if PN[x]['size']==f['size']]
    return same[0] if len(same)==1 else None
d,secs=O; tx=[s for s in secs if s[0]==b'.text'][0]; _,va,vs,ro=tx
blob=d[ro:ro+vs]
owners=None
for c in ctxs:
    s=set()
    for m in re.finditer(re.escape(struct.pack('<I',c)),blob):
        o=owner(SO,m.start()+va)
        if o is not None and PO.get(o) and m.start()+va < o+int(PO[o]['size']): s.add(o)
    owners = s if owners is None else owners & s
RX=re.compile(r'\[(r\w+)(?: \+ r\w+\*\d)? \+ (0x[0-9a-f]+)\]')
def key(i): return i.mnemonic+'|'+re.sub(r'0x[0-9a-f]+','N',i.op_str)
tot=collections.defaultdict(collections.Counter); fnc=collections.defaultdict(set)
print('owners',len(owners))
for o in sorted(owners):
    n=gm(o)
    if n is None: print('  nomatch %x'%o); continue
    A=insns(O,o,int(PO[o]['size'])); B=insns(N,n,int(PN[n]['size']))
    sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
    P=collections.Counter()
    for a0,b0,sz in sm.get_matching_blocks():
        for k in range(sz):
            for (ra,da),(rb,db) in zip(RX.findall(A[a0+k].op_str),RX.findall(B[b0+k].op_str)):
                if ra in ('rsp','rbp','rip'): continue
                da,db=int(da,16),int(db,16)
                if lo<=da<=hi: P[(da,db)]+=1
    for (a,b),c in P.items(): tot[a][b]+=c; fnc[(a,b)].add(o)
    if verbose: print('  %x->%x r=%.2f'%(o,n,sm.ratio()), ' '.join('%x>%x%s'%(a,b,'' if c==1 else '*%d'%c) for (a,b),c in sorted(P.items())))
for a in sorted(tot):
    print(hex(a), [(hex(b),c,len(fnc[(a,b)])) for b,c in tot[a].most_common(5)])
