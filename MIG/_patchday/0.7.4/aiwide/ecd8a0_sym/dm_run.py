from dm_sym import *
import time,pickle
PIN={0xecd8e8:None}
cnt=collections.Counter()
LEN=collections.defaultdict(lambda:[0,0])
R=random.Random(int(sys.argv[1]) if len(sys.argv)>1 else 1)
TLIM=float(sys.argv[2]) if len(sys.argv)>2 else 60
cur=[]
def bias(key,where):
    c0,c1=cnt[(where,0)],cnt[(where,1)]
    r=R.random()
    l0=LEN[(where,0)]; l1=LEN[(where,1)]
    if r<0.55 and l0[1]>3 and l1[1]>3:
        a=l0[0]/l0[1]; b=l1[0]/l1[1]
        v=R.random()<b/(a+b+1)
        if a>6*b: v=False
        if b>6*a: v=True
    elif r<0.85: v=c1<c0 if c0!=c1 else R.random()<0.5
    else: v=R.random()<0.5
    return v
def pr(t,d):
    if isinstance(t,int): return hex(t)
    if not isinstance(t,tuple): return repr(t)
    if d==0: return '..'
    if t and t[0]=='ld': return '[%s]%d'%(pr(t[1],d-1),t[2])
    if t and t[0]=='lin': return '('+' + '.join([pr(x,d-1)+('' if k==1 else '*%s'%hex(k if k<1<<63 else k-(1<<64))) for x,k in t[2]]+[hex(t[1])])+')'
    return '('+','.join(pr(x,d-1) for x in t)+')'
def sig(t): return pr(t,7)[:700]
MS={}
def stripS(k,t):
    if not isinstance(t,tuple): return t
    q=MS.get(id(t)) if isinstance(t,T) else None
    if q is not None: return q
    if t and t[0]=='S': q=N('S*')
    elif t and t[0]=='lin' and any(a[0]=='S' for a,_ in t[2]): q=N('SPTR')
    else: 
        q=tuple(stripS(k,x) for x in t)
        q=N(*q) if isinstance(t,T) else q
    if isinstance(t,T): MS[id(t)]=q
    return q
def segmap(seg):
    d={}
    for a,n,v,w in seg: d[(a,n)]=(v,w)
    return d
MJ={}
def junk(t):
    if not isinstance(t,tuple): return False
    if isinstance(t,T) and id(t) in MJ: return MJ[id(t)]
    q=True if (t and isinstance(t[0],str) and t[0] in('junk','uninit')) else any(junk(x) for x in t)
    if isinstance(t,T): MJ[id(t)]=q
    return q
argmis=collections.defaultdict(collections.Counter)   # (callee, wo, wn, argi) -> counter ok/mis/junk
snapmis=collections.defaultdict(collections.Counter)
EX={}
SP=collections.defaultdict(collections.Counter)
BPO=-(0x40+0x288-0x80)
def cmpev(eo,en):
    for i,(a,b) in enumerate(zip(eo,en)):
        sa,ea=a; sb,eb=b
        ma,mb=segmap(sa),segmap(sb)
        if ma.keys()!=mb.keys() or any(ma[q][0]!=mb[q][0] for q in ma):
            df=[q for q in set(ma)|set(mb) if q not in ma or q not in mb or ma[q][0]!=mb[q][0]]
            q=df[0]
            # tolerate stack ptr valued
            real=[q for q in df if not(q in ma and q in mb and stripS(0,ma[q][0])==stripS(0,mb[q][0]))]
            if real:
                q=real[0]
                return ('STORE',ma.get(q,(None,0))[1],mb.get(q,(None,0))[1]),(i,sig(q),[ (sig(ma[q][0]) if q in ma else None, sig(mb[q][0]) if q in mb else None) for q in real[:1]])
        if ea[0]!=eb[0]: return ('EVKIND',ea[-1],eb[-1]),(i,sig(ea),sig(eb))
        if ea[0]=='atomic':
            if ea[:4]!=eb[:4]: return ('ATOMIC',ea[4],eb[4]),(i,sig(ea),sig(eb))
        elif ea[0]=='call':
            if stripS(0,ea[1])!=stripS(0,eb[1]): return ('CALLEE',ea[5],eb[5]),(i,sig(ea[1]),sig(eb[1]))
            for j in range(7):
                x=(ea[2]+ea[3])[j]; y=(eb[2]+eb[3])[j]
                if x is None and y is None: continue
                key=(str(ea[1])[:40],hex(ea[5]),hex(eb[5]),j)
                if x==y: argmis[key]['ok']+=1
                elif stripS(0,x)==stripS(0,y):
                    argmis[key]['okS']+=1
                    if isS('o',parts(x)[1]) and isS('n',parts(y)[1]): SP[((parts(x)[0]-BPO)&M64,(parts(y)[0]-BPO)&M64)][hex(ea[5])+'/'+hex(eb[5])+'#'+str(j)]+=1
                    else: SP['nonplain'][key]+=1
                elif (x is not None and junk(x)) or (y is not None and junk(y)): argmis[key]['junk']+=1
                else:
                    argmis[key]['MIS']+=1; EX.setdefault(key,(sig(x),sig(y)))
                sx,sy=ea[4][j],eb[4][j]
                if sx is not None and sy is not None:
                    dx,dy=dict(sx),dict(sy)
                    for q in set(dx)|set(dy):
                        k2=key[:4]+(q,)
                        if q not in dx or q not in dy: snapmis[k2]['one']+=1
                        elif dx[q]==dy[q] or stripS(0,dx[q])==stripS(0,dy[q]): snapmis[k2]['ok']+=1
                        else:
                            snapmis[k2]['MIS']+=1; EX.setdefault(k2,(sig(dx[q]),sig(dy[q])))
    if len(eo)!=len(en): return ('LEN',0,0),(len(eo),len(en))
    return None
visO,visN,edO,edN=set(),set(),set(),set()
ends=collections.Counter(); bad=collections.Counter(); exs={}
newc=collections.Counter(); exn={}
t0=time.time(); NR=0; same=0
while time.time()-t0<TLIM:
    NR+=1
    dz=Decider(R.random())
    m=M('o',dz,bias); m.run(F['o'][0])
    if m.end=='MAXN': ends['maxn']+=1; continue
    lo=len(dz.log)
    for j,(key,w,v,nw) in enumerate(dz.log):
        if nw==1:
            cnt[(w,int(v))]+=1
            l=LEN[(w,int(v))]; l[0]+=lo-j; l[1]+=1
    m2=M('n',dz); m2.run(F['n'][0])
    ends[(m.end,m2.end)]+=1
    visO|=m.vis; visN|=m2.vis; edO|=m.edges; edN|=m2.edges
    for key,w,v,nw in dz.log[lo:]:
        if nw==1: newc[w]+=1; exn.setdefault(w,(NR,sig(key)))
        if nw==1: break
    r=cmpev(m.ev,m2.ev)
    if r is None and m.end!=m2.end: r=('END',0,0),(m.end,m2.end)
    if r:
        kk=tuple(hex(q) if isinstance(q,int) else str(q) for q in r[0]); bad[kk]+=1
        if kk not in exs: exs[kk]=r[1]
    else: same+=1
print('runs',NR,'same',same,'ends',ends.most_common(12))
tot={k:len([x for x in D[k] if x.mnemonic!='nop']) for k in D}
print('cov o',len([x for x in D['o'] if x.address-B in visO and x.mnemonic!='nop']),tot['o'],'n',len([x for x in D['n'] if x.address-B in visN and x.mnemonic!='nop']),tot['n'])
def ranges(k,vis):
    out=[];st=None
    for x in D[k]:
        a=x.address-B
        if a not in vis and x.mnemonic!='nop':
            if st is None: st=a
            e=a
        elif x.mnemonic!='nop' and st is not None: out.append('%x-%x'%(st,e)); st=None
    if st is not None: out.append('%x-%x'%(st,e))
    return out
print('unvis o',ranges('o',visO)); print('unvis n',ranges('n',visN))
def alledges(k):
    s=set()
    for x in D[k]:
        if x.mnemonic[0]=='j' and x.mnemonic!='jmp':
            s.add((x.address-B,x.operands[0].imm-B)); s.add((x.address-B,x.address-B+x.size))
    return s
for k,e in(('o',edO),('n',edN)):
    mis=alledges(k)-e; print('cond edges',k,len(alledges(k)),'missing',len(mis),['%x>%x'%p for p in sorted(mis)])
print('BAD');
for k,c in bad.most_common(15): print(c,k,exs[k])
print('NEWCOND')
for k,c in newc.most_common(25): print(c,hex(k),exn[k])
print('ARGMIS')
for k,c in sorted(argmis.items(),key=lambda p:p[0][1]):
    if c['MIS']: print(k,dict(c),EX.get(k))
print('SNAPMIS')
SNAP=len(sys.argv)>3
for k,c in sorted(snapmis.items(),key=lambda p:(p[0][1],p[0][3],p[0][4])):
    if c['MIS'] and SNAP: print(k,dict(c),EX.get(k))

print('STACKPTR')
for k,c in SP.items(): print(k if isinstance(k,str) else tuple(hex(q if q<1<<63 else q-(1<<64)) for q in k),dict(list(c.items())[:30]))
