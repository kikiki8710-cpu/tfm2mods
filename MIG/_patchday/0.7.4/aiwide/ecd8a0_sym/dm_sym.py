import sys,random,collections,json,struct
from dm_dis import *
P=json.load(open('F:/claude/tfm2mods/MIG/_patchday/0.7.4/aiwide/pairs.json'))
CALLMAP={int(v,16):int(k,16) for k,v in P.items()}
EXTRA={0x3f54cd3:0x3f5cbb3,0x3f54fe0:0x3f5cec0,0x159d4c0:0x16487e0,0x3577330:0x357f4c0,0x3666b40:0x366ecd0,0x1bd2a40:0x1e8ec20,
0x3f84907:0x3f8c7e7,0x33a50:0x33a50,0x3feb2a0:0x3ff3170,0x3fa4460:0x3fac340}
for a,b in EXTRA.items():
    if a in CALLMAP and CALLMAP[a]!=b: print('callmap conflict',hex(a),hex(CALLMAP[a]),hex(b))
    CALLMAP.setdefault(a,b)
IDX={k:{x.address-B:i for i,x in enumerate(D[k])} for k in D}
def secof(k,r):
    for nm,va,sz,p in I[k].secs:
        if va<=r<va+sz: return nm
RT={k:collections.OrderedDict() for k in D}
for k in D:
    for x in D[k]:
        for op in x.operands:
            if op.type==X86_OP_MEM and op.mem.base==X86_REG_RIP:
                RT[k][x.address+x.size+op.mem.disp-B]=1
GM={}
DATA_O=sorted(r for r in RT['o'] if secof('o',r)=='.data')
DATA_N=sorted(r for r in RT['n'] if secof('n',r)=='.data')
if len(DATA_O)==len(DATA_N):
    for a,b in zip(DATA_O,DATA_N): GM[b]=a
def rd(k,r,n): return I[k].code(r,n)
def loc_sig(k,r):
    b=rd(k,r,24)
    p,l,ln,col=struct.unpack('<QQII',b)
    if B<p<B+0x8000000 and 0<l<400:
        try:
            s=rd(k,p-B,l).decode('ascii')
            if s.isprintable(): return ('loc',s,ln,col)
        except Exception: pass
    if B<p<B+0x8000000: return None
    return ('raw',bytes(b))

class T(tuple):
    def __new__(c,t):
        o=tuple.__new__(c,t); o.h=hash(t); return o
    def __hash__(s): return s.h
    def __eq__(s,o): return s is o
    def __ne__(s,o): return s is not o
TAB={}
def N(*t):
    o=TAB.get(t)
    if o is None:
        o=T(t); TAB[t]=o
    return o
M64=(1<<64)-1
ids={}
def tid(t):
    if t not in ids: ids[t]=len(ids)
    return ids[t]
def parts(t):
    if isinstance(t,int): return t,()
    if t[0]=='lin': return t[1],t[2]
    return 0,((t,1),)
def mk(c,d):
    it=[(a,k&M64) for a,k in d.items() if k&M64]
    c&=M64
    if not it: return c
    if c==0 and len(it)==1 and it[0][1]==1: return it[0][0]
    it.sort(key=lambda p:tid(p[0]))
    return N('lin',c,tuple(it))
def add(a,b,kb=1):
    ca,pa=parts(a); cb,pb=parts(b)
    d=dict(pa)
    for x,k in pb: d[x]=d.get(x,0)+k*kb
    return mk(ca+cb*kb,d)
def sub(a,b): return add(a,b,-1)
def mulc(a,c): return add(0,a,c)
def width(t):
    if isinstance(t,int): return t.bit_length()
    if t[0]=='tr': return t[1]
    if t[0]=='ld': return t[2]*8
    if t[0]=='w': return t[1]
    if t[0]=='op' and t[1]=='and': return min(width(x) for x in t[3])
    if t[0]=='op' and t[1]=='shr' and isinstance(t[3][1],int): return max(0,width(t[3][0])-t[3][1])
    if t[0]=='op' and t[1] in('or','xor'): return max(width(x) for x in t[3])
    if t[0]=='op' and t[2]<64: return t[2]
    return 64
def tr(w,t):
    if w>=64: return t
    m=(1<<w)-1
    if isinstance(t,int): return t&m
    if width(t)<=w: return t
    if t[0]=='tr': return tr(min(w,t[1]),t[2])
    if t[0]=='ins' and w<=t[1]: return tr(w,t[3])
    if t[0]=='ld' and w%8==0: return N('ld',t[1],w//8)
    if t[0]=='lin':
        c,pp=parts(t); out=0
        for a,k in pp:
            k&=m
            if not k: continue
            b=a
            if b[0]=='tr' and b[1]>=w: b=b[2]
            elif b[0]=='ins' and w<=b[1]: b=tr(w,b[3])
            elif b[0]=='ld' and w%8==0 and b[2]*8>w: b=N('ld',b[1],w//8)
            out=add(out,b,k)
        cc,pp2=parts(out)
        t2=mk((cc+c)&m,{a:k&m for a,k in pp2})
        if isinstance(t2,int): return t2&m
        if width(t2)<=w: return t2
        return N('tr',w,t2)
    if t[0]=='op' and t[1] in('and','or','xor'):
        return bit(t[1],w,tr(w,t[3][0]),tr(w,t[3][1]))
    return N('tr',w,t)
def sx(w,t):
    if isinstance(t,int):
        t&=(1<<w)-1
        return (t-(1<<w))&M64 if t>>(w-1) else t
    if width(t)<w: return t
    return N('op','sx%d'%w,64,(tr(w,t),))
def bit(o,w,a,b):
    a=tr(w,a);b=tr(w,b);m=(1<<w)-1
    if isinstance(a,int) and isinstance(b,int): return {'and':a&b,'or':a|b,'xor':a^b}[o]
    if isinstance(a,int): a,b=b,a
    if isinstance(b,int):
        if b==0: return 0 if o=='and' else a
        if o=='and' and b&(b+1)==0: return tr(b.bit_length(),a)
        if o=='or' and b==m: return m
    if a==b: return 0 if o=='xor' else a
    if isinstance(a,tuple) and isinstance(b,tuple) and tid(a)>tid(b): a,b=b,a
    return N('op',o,w,(a,b))
def opx(n,w,*a): return N('op',n,w,tuple(a))
def mul(w,a,b):
    a=tr(w,a);b=tr(w,b)
    if isinstance(a,int): a,b=b,a
    if isinstance(b,int): return tr(w,mulc(a,b))
    if tid(a)>tid(b): a,b=b,a
    return tr(w,opx('mul',64,a,b))
class Unk(Exception): pass

class Decider:
    def __init__(s,seed):
        s.memo={}; s.r=random.Random(seed); s.iv={}; s.ex={}; s.siv={}; s.log=[]
    def choose(s,key,n):
        if key not in s.memo: s.memo[key]=s.r.randrange(n)
        return s.memo[key]
    def known(s,key):
        k=key[0]
        if k=='ULT' and isinstance(key[2],int):
            lo,hi=s.iv.get(key[1],(0,M64))
            if hi<key[2]: return True
            if lo>=key[2]: return False
        if k=='EQ' and isinstance(key[2],int):
            lo,hi=s.iv.get(key[1],(0,M64))
            if not lo<=key[2]<=hi: return False
            if lo==hi==key[2]: return True
            if key[2] in s.ex.get(key[1],()): return False
        if k=='SLT' and isinstance(key[2],int):
            lo,hi=s.siv.get(key[1],(-(1<<63),(1<<63)-1))
            if hi<key[2]: return True
            if lo>=key[2]: return False
        return None
    def learn(s,key,v):
        k=key[0]
        if k=='ULT' and isinstance(key[2],int):
            lo,hi=s.iv.get(key[1],(0,M64))
            if v: hi=min(hi,key[2]-1)
            else: lo=max(lo,key[2])
            s.iv[key[1]]=(lo,hi)
        if k=='EQ' and isinstance(key[2],int):
            if v: s.iv[key[1]]=(key[2],key[2])
            else:
                s.ex.setdefault(key[1],set()).add(key[2])
                lo,hi=s.iv.get(key[1],(0,M64))
                if lo==key[2]: s.iv[key[1]]=(lo+1,hi)
        if k=='SLT' and isinstance(key[2],int):
            lo,hi=s.siv.get(key[1],(-(1<<63),(1<<63)-1))
            if v: hi=min(hi,key[2]-1)
            else: lo=max(lo,key[2])
            s.siv[key[1]]=(lo,hi)
    def dec(s,key,where,bias=None):
        if key in s.memo:
            s.log.append((key,where,s.memo[key],0)); return s.memo[key]
        v=s.known(key); new=1
        if v is None: v=bias(key,where) if bias else s.r.random()<0.5
        else: new=2
        s.memo[key]=v; s.learn(key,v)
        s.log.append((key,where,v,new))
        return v

def cond(dz,kind,w,a,b,where,bias):
    a=tr(w,a);b=tr(w,b);m=(1<<w)-1
    if isinstance(a,int) and isinstance(b,int):
        if kind=='EQ': return a==b
        if kind=='ULT': return a<b
        sa=a-(1<<w) if a>>(w-1) else a; sb=b-(1<<w) if b>>(w-1) else b
        return sa<sb
    if a==b: return kind=='EQ'
    if kind=='EQ':
        if isinstance(b,int): a0,c=a,b
        elif isinstance(a,int): a0,c=b,a
        else:
            L=tr(w,sub(a,b)); N=tr(w,sub(b,a))
            a0,c=(L,0) if tid(L)<=tid(N) else (N,0)
        if isinstance(a0,int): return a0==c
        if a0[0]=='lin' and w==64:
            cc,pp=parts(a0); a0=mk(0,dict(pp)); c=(c-cc)&m
            if len(pp)==1 and pp[0][1]==M64:
                a0=pp[0][0]; c=(-c)&m
        if width(a0)<64 and c>>width(a0): return False
        return dz.dec(('EQ',a0,c),where,bias)
    if kind=='ULT':
        if isinstance(b,int):
            if b==0: return False
            if width(a)<64 and b>=(1<<width(a)): return True
            if b==1: return cond(dz,'EQ',w,a,0,where,bias)
            return dz.dec(('ULT',a,b),where,bias)
        if isinstance(a,int):
            if a==m: return False
            return not cond(dz,'ULT',w,b,a+1,where,bias)
        return dz.dec(('ULT',a,b),where,bias)
    mx=(1<<(w-1))-1
    def s(c): return c-(1<<w) if c>>(w-1) else c
    if isinstance(b,int):
        if s(b)==-(1<<(w-1)): return False
        return dz.dec(('SLT',('w%d'%w,a),s(b)),where,bias)
    if isinstance(a,int):
        if s(a)==mx: return False
        return not dz.dec(('SLT',('w%d'%w,b),s(a)+1),where,bias)
    return dz.dec(('SLT',('w%d'%w,a),('w%d'%w,b)),where,bias)

REG={}
for fam in ('ax','bx','cx','dx'):
    REG['r'+fam]=(fam,64,0);REG['e'+fam]=(fam,32,0);REG[fam]=(fam,16,0);REG[fam[0]+'l']=(fam,8,0);REG[fam[0]+'h']=(fam,8,8)
for fam in('si','di','bp','sp'):
    REG['r'+fam]=(fam,64,0);REG['e'+fam]=(fam,32,0);REG[fam]=(fam,16,0);REG[fam+'l']=(fam,8,0)
for i in range(8,16):
    f='r%d'%i; REG[f]=(f,64,0);REG[f+'d']=(f,32,0);REG[f+'w']=(f,16,0);REG[f+'b']=(f,8,0)
ARGS=['cx','dx','r8','r9']
def isS(k,pp): return len(pp)==1 and pp[0][0]==N('S',k) and pp[0][1]==1
class M:
    def __init__(s,k,dz,bias=None,maxn=12000):
        s.k=k;s.dz=dz;s.bias=bias;s.end=None
        s.r={f:N('init',f) for f in set(v[0] for v in REG.values())}
        s.r['sp']=N('S',k)
        s.x={'xmm%d'%i:N('pair',N('ix',i,0),N('ix',i,1)) for i in range(16)}
        s.mem={}; s.ev=[]; s.seg=[]; s.fl=None; s.n=0; s.maxn=maxn; s.vis=set(); s.edges=set(); s.callw={}
    def get(s,name):
        f,w,sh=REG[name]; t=s.r[f]
        if sh: t=opx('shr',64,t,8) if not isinstance(t,int) else t>>8
        return tr(w,t)
    def set(s,name,v):
        f,w,sh=REG[name]
        if w==64: s.r[f]=v
        elif w==32: s.r[f]=tr(32,v)
        else:
            old=s.r[f]
            if isinstance(old,int) and isinstance(v,int):
                m=(1<<w)-1; s.r[f]=(old&~(m<<sh)&M64)|((v&m)<<sh); return
            if sh==0:
                v=tr(w,v)
                if isinstance(old,int) and old>>w==0: s.r[f]=v
                else: s.r[f]=N('ins',w,old,v)
            else: raise Unk('set high')
    def ea(s,x,op):
        m=op.mem
        if m.base==X86_REG_RIP: return s.glob(x.address+x.size+m.disp-B)
        t=m.disp&M64
        if m.segment: t=add(t,N('gs',))
        if m.base: t=add(t,s.get(x.reg_name(m.base)))
        if m.index: t=add(t,s.get(x.reg_name(m.index)),m.scale)
        return t
    def glob(s,r):
        sec=secof(s.k,r)
        if sec=='.data': return N('g',r if s.k=='o' else GM.get(r,('?',r)))
        if sec=='.text':
            c=r if s.k=='o' else CALLMAP.get(r)
            return N('fn',c if c is not None else ('n',r))
        sg=loc_sig(s.k,r)
        return N('rd',sg) if sg else N('rdp',s.k,r)
    def load(s,addr,n):
        c,pp=parts(addr); mm=s.mem.get(pp)
        if mm:
            bs=[mm.get((c+i)&M64) for i in range(n)]
            if all(b is not None for b in bs):
                t0,i0=bs[0]
                if all(b[0]==t0 and b[1]==i0+i for i,b in enumerate(bs)):
                    return tr(n*8,t0 if i0==0 else (t0>>(8*i0) if isinstance(t0,int) else opx('shr',64,t0,8*i0)))
                return N('cat',tuple(bs))
            if any(b is not None for b in bs): return N('cat',tuple(b if b else N('ldb',s.cn(add(addr,i))) for i,b in enumerate(bs)))
        return N('ld',s.cn(addr),n)
    def cn(s,addr):
        c,pp=parts(addr)
        if any(a==N('S',s.k) for a,_ in pp):
            if isS(s.k,pp) and 0<c<0x1000: return N('argS',c)
            return N('uninit',s.k,addr)
        return addr
    def store(s,addr,n,v,where,ev=True):
        c,pp=parts(addr); mm=s.mem.setdefault(pp,{}); v=tr(n*8,v)
        for i in range(n): mm[(c+i)&M64]=(v,i)
        if ev and not any(a==N('S',s.k) for a,_ in pp): s.seg.append((addr,n,v,where))
    def half(s,v,i): return v[1+i] if v[0]=='pair' else N('half',i,v)
    def rd16(s,x,op):
        if op.type==X86_OP_REG: return s.x[x.reg_name(op.reg)]
        a=s.ea(x,op); return N('pair',s.load(a,8),s.load(add(a,8),8))
    def src(s,x,op):
        if op.type==X86_OP_REG: return s.get(x.reg_name(op.reg))
        if op.type==X86_OP_IMM: return op.imm&((1<<(8*op.size))-1)
        return s.load(s.ea(x,op),op.size)
    def dst(s,x,op,v):
        if op.type==X86_OP_REG: s.set(x.reg_name(op.reg),v)
        else: s.store(s.ea(x,op),op.size,v,x.address-B)
    def cc(s,c,where):
        if s.fl is None: raise Unk('flags undefined')
        k,w,a,b,r=s.fl
        def C(kind,aa,bb): return cond(s.dz,kind,w,aa,bb,where,s.bias)
        if c in('e','ne'):
            v=C('EQ',a,b) if k in('cmp','sub') else C('EQ',r,0)
            return v^(c=='ne')
        if c in('b','ae'): return s.cf(where)^(c=='ae')
        if c in('be','a'):
            v=(not C('ULT',b,a)) if k in('cmp','sub') else (s.cf(where) or C('EQ',r,0))
            return v^(c=='a')
        if c in('l','ge'):
            if k in('cmp','sub'): v=C('SLT',a,b)
            elif k=='logic': v=C('SLT',r,0)
            else: raise Unk('l '+k)
            return v^(c=='ge')
        if c in('le','g'):
            if k in('cmp','sub'): v=not C('SLT',b,a)
            elif k=='logic': v=not C('SLT',0,r)
            else: raise Unk('le '+k)
            return v^(c=='g')
        if c in('s','ns'): return C('SLT',r,0)^(c=='ns')
        raise Unk('cc '+c)
    def cf(s,where):
        if s.fl is None: raise Unk('flags undefined')
        k,w,a,b,r=s.fl
        def C(kind,aa,bb): return cond(s.dz,kind,w,aa,bb,where,s.bias)
        if k in('cmp','sub'): return C('ULT',a,b)
        if k=='sbb':
            if not b[1]: return C('ULT',a,b[0])
            return C('ULT',a,b[0]) or C('EQ',a,b[0])
        if k=='add':
            if isinstance(a,int): a,b=b,a
            if isinstance(b,int):
                return False if b==0 else not C('ULT',a,(-b)&((1<<w)-1))
            return C('ULT',r,a if tid(a)<tid(b) else b)
        if k=='logic': return False
        if k=='bt': return s.dz.dec(('BT',a,b),where,s.bias)
        raise Unk('cf '+str(k))
    def run(s,start,maxseg=None):
        i=IDX[s.k][start]; x=None
        try:
            while True:
                x=D[s.k][i]; s.n+=1
                if s.n>s.maxn: s.end='MAXN'; return
                s.vis.add(x.address-B)
                t=s.step(x)
                if t=='END': return
                if t is None: i+=1
                else: s.edges.add((x.address-B,t)); i=IDX[s.k][t]
                if i>=len(D[s.k]): s.end='OFF'; return
        except Unk as e:
            s.end='UNK %s @%x %s %s'%(e,x.address-B,x.mnemonic,x.op_str)
    def flush(s,ev): s.ev.append((tuple(s.seg),ev)); s.seg=[]
    def step(s,x):
        m=x.mnemonic; o=x.operands; w=x.address-B
        if m=='nop': return
        if m.startswith('lock '):
            m=m[5:]; a=s.ea(x,o[0]); v=tuple(s.src(x,q) for q in o[1:])
            s.flush(('atomic',m,a,v,w))
            if m=='xadd': s.set(x.reg_name(o[1].reg),N('xa',len(s.ev)))
            s.fl=None; return
        if m in('mov','movabs'): s.dst(x,o[0],s.src(x,o[1]) if o[1].type!=X86_OP_IMM else o[1].imm&M64); return
        if m=='movzx': s.set(x.reg_name(o[0].reg),s.src(x,o[1])); return
        if m=='movsxd':
            if o[1].type==X86_OP_MEM:
                a=s.ea(x,o[1]); c,pp=parts(a)
                ra=[p for p in pp if p[0][0] in('rd','rdp')]
                if ra:
                    ot=[p for p in pp if p not in ra]
                    k=c//4 if not ot else s.dz.choose(('JT',ot[0][0]),5)
                    s.jt=k; s.set(x.reg_name(o[0].reg),N('jt',k)); return
            s.set(x.reg_name(o[0].reg),sx(32,s.src(x,o[1]))); return
        if m=='lea': s.set(x.reg_name(o[0].reg),tr(o[0].size*8,s.ea(x,o[1]))); return
        if m=='push':
            s.r['sp']=sub(s.r['sp'],8); s.store(s.r['sp'],8,s.get(x.reg_name(o[0].reg)),w); return
        if m=='pop': return
        if m in('add','sub','cmp','and','or','xor','test','adc','sbb'):
            W=o[0].size*8
            same=o[0].type==X86_OP_REG and o[1].type==X86_OP_REG and o[0].reg==o[1].reg
            if m=='xor' and same:
                s.set(x.reg_name(o[0].reg),0); s.fl=('logic',64,0,0,0); return
            if m=='sbb' and same:
                c=s.cf(w); r=((1<<W)-1) if c else 0
                s.set(x.reg_name(o[0].reg),r); s.fl=('sbb',W,0,(0,c),r); return
            a=s.src(x,o[0]); b=s.src(x,o[1])
            if o[1].type==X86_OP_IMM: b=o[1].imm&((1<<W)-1)
            if m=='add': r=tr(W,add(a,b)); s.fl=('add',W,a,b,r)
            elif m in('sub','cmp'): r=tr(W,sub(a,b)); s.fl=(m,W,a,b,r)
            elif m=='adc': c=s.cf(w); r=tr(W,add(add(a,b),int(c))); s.fl=('adc',W,a,b,r)
            elif m=='sbb': c=s.cf(w); r=tr(W,sub(sub(a,b),int(c))); s.fl=('sbb',W,a,(b,c),r)
            else: r=bit('and' if m=='test' else m,W,a,b); s.fl=('logic',W,a,b,r)
            if m not in('cmp','test'): s.dst(x,o[0],r)
            return
        if m in('inc','dec'):
            W=o[0].size*8; a=s.src(x,o[0]); r=tr(W,add(a,1 if m=='inc' else M64)); s.fl=('logic',W,r,r,r); s.dst(x,o[0],r); return
        if m=='neg':
            W=o[0].size*8; a=s.src(x,o[0]); r=tr(W,sub(0,a)); s.fl=('sub',W,0,a,r); s.dst(x,o[0],r); return
        if m=='not':
            W=o[0].size*8; a=s.src(x,o[0]); s.dst(x,o[0],tr(W,sub(M64,a))); return
        if m in('shl','shr','sar','rol'):
            W=o[0].size*8; a=s.src(x,o[0]); c=s.src(x,o[1]) if len(o)>1 else 1
            if isinstance(c,int):
                c&=63 if W==64 else 31
                if m=='shl': r=tr(W,mulc(a,1<<c))
                elif isinstance(a,int) and m=='shr': r=a>>c
                elif c==0: r=a
                elif m=='shr' and width(a)<=c: r=0
                else: r=opx(m,W,a,c)
            else: r=opx(m,W,a,tr(6 if W==64 else 5,c))
            s.fl=('sh',W,a,c,r); s.dst(x,o[0],r); return
        if m=='imul':
            W=o[0].size*8
            if len(o)==1:
                a=s.r['ax'];b=s.src(x,o[0]); s.r['ax']=mul(64,a,b)
                if isinstance(a,int) or (not isinstance(b,int) and tid(a)>tid(b)): a,b=b,a
                s.r['dx']=opx('imulhi',64,a,b); s.fl=None; return
            if len(o)==3: r=mul(W,s.src(x,o[1]),o[2].imm&M64)
            else: r=mul(W,s.src(x,o[0]),s.src(x,o[1]))
            s.set(x.reg_name(o[0].reg),r); s.fl=None; return
        if m=='mul':
            a=s.r['ax'];b=s.src(x,o[0]); s.r['ax']=mul(64,a,b)
            if isinstance(a,int) and isinstance(b,int): s.r['dx']=(a*b)>>64
            else:
                if isinstance(a,int) or (not isinstance(b,int) and tid(a)>tid(b)): a,b=b,a
                s.r['dx']=opx('mulhi',64,a,b)
            s.fl=None; return
        if m=='div':
            W=o[0].size*8; b=s.src(x,o[0]); a=tr(W,s.r['ax'])
            if tr(W,s.r['dx'])!=0: raise Unk('div hi')
            if isinstance(a,int) and isinstance(b,int) and b: q,r=a//b,a%b
            else: q,r=opx('udiv',W,a,b),opx('urem',W,a,b)
            s.r['ax']=q; s.r['dx']=r; s.fl=None; return
        if m=='cqo': s.r['dx']=N('cqo',s.r['ax']); return
        if m=='idiv':
            b=s.src(x,o[0]); a=s.r['ax']
            if s.r['dx']!=N('cqo',a): raise Unk('idiv')
            s.r['ax']=opx('sdiv',64,a,b); s.r['dx']=opx('srem',64,a,b); s.fl=None; return
        if m.startswith('cmov'):
            if s.cc(m[4:],w): s.set(x.reg_name(o[0].reg),s.src(x,o[1]))
            elif o[0].size==4: s.set(x.reg_name(o[0].reg),s.src(x,o[0]))
            return
        if m.startswith('set'): s.dst(x,o[0],int(s.cc(m[3:],w))); return
        if m=='bt': s.fl=('bt',o[0].size*8,s.src(x,o[0]),s.src(x,o[1]),None); return
        if m in('bsr','tzcnt'): s.set(x.reg_name(o[0].reg),opx(m,o[0].size*8,s.src(x,o[1]))); s.fl=None; return
        if m=='jmp': return o[0].imm-B if o[0].type==X86_OP_IMM else JT[s.k][s.jt]
        if m[0]=='j':
            if s.cc(m[1:],w): return o[0].imm-B
            s.edges.add((w,w+x.size)); return
        if m=='call':
            if o[0].type==X86_OP_IMM:
                t=o[0].imm-B; t=('f',t if s.k=='o' else CALLMAP.get(t,('n',t)))
            else: t=('ind',s.src(x,o[0]))
            args=[s.r[a] for a in ARGS]; sp=s.r['sp']; st=[]
            mm=s.mem.get(parts(sp)[1],{}); c=parts(sp)[0]
            for i in range(3):
                st.append(s.load(add(sp,0x20+8*i),8) if (c+0x20+8*i)&M64 in mm else None)
            snaps=tuple(s.snap(a) if a is not None else None for a in args+st)
            s.flush(('call',t,tuple(args),tuple(st),snaps,w)); n=len(s.ev)
            for a in args+st:
                if a is None: continue
                c,pp=parts(a)
                if isS(s.k,pp):
                    off=(c-parts(s.r['bp'])[0])&M64
                    for q in range(0,HV[s.k].get(off,0),8): s.store(add(a,q),8,N('out',n,q),w,False)
            for f in ('cx','dx','r8','r9','r10','r11'): s.r[f]=N('junk',s.k,n,f)
            s.r['ax']=N('ret',n); s.r['dx']=N('ret2',n)
            for q in range(6): s.x['xmm%d'%q]=N('pair',N('rx',n,q,0),N('rx',n,q,1))
            s.fl=None; return
        if m=='ud2': s.flush(('ud2',)); s.end='UD2'; return 'END'
        if m=='ret': s.flush(N('ret',)); s.end='RET'; return 'END'
        if m in('movdqa','movdqu','movups','movaps'):
            if o[0].type==X86_OP_REG: s.x[x.reg_name(o[0].reg)]=s.rd16(x,o[1])
            else:
                v=s.x[x.reg_name(o[1].reg)]; a=s.ea(x,o[0])
                s.store(a,8,s.half(v,0),w); s.store(add(a,8),8,s.half(v,1),w)
            return
        isx=lambda q: q.type==X86_OP_REG and x.reg_name(q.reg).startswith('xmm')
        if m in('movd','movq'):
            if isx(o[0]): s.x[x.reg_name(o[0].reg)]=N('pair',s.half(s.x[x.reg_name(o[1].reg)],0) if isx(o[1]) else s.src(x,o[1]),0)
            else: s.dst(x,o[0],s.half(s.x[x.reg_name(o[1].reg)],0))
            return
        if o and isx(o[0]):
            d=x.reg_name(o[0].reg)
            if m=='pxor' and isx(o[1]) and o[1].reg==o[0].reg: s.x[d]=N('pair',0,0); return
            if m in('pcmpeqd','pcmpeqb') and isx(o[1]) and o[1].reg==o[0].reg: s.x[d]=N('pair',M64,M64); return
            a=[s.x[d]]+[q.imm if q.type==X86_OP_IMM else s.rd16(x,q) for q in o[1:]]
            if m=='punpcklqdq': s.x[d]=N('pair',s.half(a[0],0),s.half(a[1],0)); return
            if m=='punpckhqdq': s.x[d]=N('pair',s.half(a[0],1),s.half(a[1],1)); return
            if m in('pshufd','pshuflw'): a=a[1:]
            s.x[d]=N('v',m,*a); return
        if m=='pmovmskb':
            s.set(x.reg_name(o[0].reg),N('w',16,s.x[x.reg_name(o[1].reg)])); return
        raise Unk('mn '+m)
    def snap(s,a,depth=0):
        c,pp=parts(a)
        if not isS(s.k,pp): return None
        mm=s.mem.get(pp,{}); out={}
        for q in range(0,0xc0 if depth==0 else 0x18,8):
            if (c+q)&M64 in mm:
                v=s.load(add(a,q),8)
                pv=() if isinstance(v,int) or v[0]=='cat' else parts(v)[1]
                if isS(s.k,pv) and depth<1: v=('SP',s.snap(v,depth+1))
                out[q]=v
        return tuple(sorted(out.items(),key=lambda p:p[0]))
HV={'o':{0x20:0x20,0x100:0x18},'n':{0x40:0x20,0x100:0x18}}
def jt(k):
    for i,x in enumerate(D[k]):
        if x.mnemonic=='jmp' and x.operands[0].type==X86_OP_REG:
            l=[y for y in D[k][i-6:i] if y.mnemonic=='lea'][-1]
            base=l.address+l.size+l.operands[1].mem.disp-B
            return [(base+struct.unpack('<i',I[k].code(base+4*j,4))[0])&0xffffffff for j in range(5)]
JT={k:jt(k) for k in D}
if __name__=='__main__':
    print('data',len(DATA_O),len(DATA_N),collections.Counter(a-b for a,b in zip(DATA_O,DATA_N)))
    print({k:[hex(a) for a in v] for k,v in JT.items()})
    for seed in range(6):
        dz=Decider(seed); m=M('o',dz); m.run(F['o'][0])
        m2=M('n',dz); m2.run(F['n'][0])
        print(seed,m.end,m.n,len(m.ev),'|',m2.end,m2.n,len(m2.ev))
