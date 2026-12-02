# 전역 disp 대응: 구 함수의 disp 값 D 를 쓰는 명령 -> 신 짝 함수(같은 skel/유일 head)의 같은 위치 명령 disp
import sys,re,collections,struct,difflib
from h import *
RX=re.compile(r'\[(r\w+)(?: \+ r\w+\*\d)? ([+-]) (0x[0-9a-f]+)\]')
def text(img):
    d,secs=img; name,va,vs,ro=secs[0]; return d[ro:ro+vs],va
def hits(img,val):
    t,va=text(img); pat=struct.pack('<I',val); i=t.find(pat); out=[]
    while i>=0: out.append(i+va); i=t.find(pat,i+1)
    return out
def owners(img,S,val):
    return collections.Counter(owner(S,h) for h in hits(img,val))
def peer(f):
    p=PO.get(f)
    if not p: return None,'nofn'
    s=FN['by_skel'].get(p['skel'],[])
    if len(s)==1: return s[0],'skel'
    h=FN['by_head'].get(p['head'],[])
    if len(h)==1: return h[0],'head'
    return None,'amb%d/%d'%(len(s),len(h))
def disps(i):
    return [(r,(1 if sgn=='+' else -1)*int(d,16)) for r,sgn,d in RX.findall(i.op_str)]
def key(i):
    return i.mnemonic+'|'+re.sub(r'0x[0-9a-f]+','N',i.op_str)
def pairfn(o,n,want=None):
    A=insns(O,o,int(PO[o]['size'])); B=insns(N,n,int(PN[n]['size']))
    res=collections.Counter()
    if len(A)==len(B) and all(a.mnemonic==b.mnemonic for a,b in zip(A,B)):
        it=zip(A,B)
    else:
        sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
        l=[]
        for a0,b0,sz in sm.get_matching_blocks():
            for k in range(sz): l.append((A[a0+k],B[b0+k]))
        it=l
    for a,b in it:
        for (ra,da),(rb,db) in zip(disps(a),disps(b)):
            if ra in('rsp','rbp','rip') : continue
            if want is None or da in want: res[(da,db)]+=1
    return res
def dispmap(vals,maxfn=400,minsize=0):
    want=set(vals); fns=collections.Counter()
    for v in vals:
        for f,c in owners(O,SO,v).items():
            fns[f]+=c
    tot=collections.Counter(); bad=collections.Counter(); perfn=collections.defaultdict(list)
    for f,c in fns.most_common(maxfn):
        n,how=peer(f)
        if n is None: bad[how.split('/')[0][:3]]+=1; continue
        if int(PO[f]['size'])>60000: bad['big']+=1; continue
        r=pairfn(f,n,want)
        tot.update(r)
        for k,c2 in r.items(): perfn[k].append((f,n,c2))
    return tot,bad,fns,perfn
if __name__=='__main__':
    vals=[int(x,16) for x in sys.argv[1:]]
    tot,bad,fns,perfn=dispmap(vals)
    print('fns',len(fns),'bad',dict(bad))
    for (a,b),c in sorted(tot.items()):
        print('  %s -> %s x%d'%(hex(a),hex(b),c), [('%x'%f,'%x'%n) for f,n,_ in perfn[(a,b)][:3]])
