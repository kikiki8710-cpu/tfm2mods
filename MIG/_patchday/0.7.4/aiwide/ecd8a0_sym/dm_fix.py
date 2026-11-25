import re
s=open('dm_sym.py',encoding='utf-8').read()
hdr='''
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
'''
tags=['init','S','ix','pair','gs','g','fn','rd','rdp','ld','cat','ldb','argS','uninit','xa','jt','ins','junk','ret','ret2','out','rx','w','v','half','cqo','tr','lin','op']
for t in tags:
    s=re.sub(r"(?<![A-Za-z0-9_\]])\('%s',"%t, "N('%s',"%t, s)
# exceptions: membership tests like in('rd','rdp') , in('ld'...)
s=s.replace("inN(","in(").replace("in N(","in (")
s=s.replace("""s.x[d]=N('v',m)+tuple(a)""","""s.x[d]=N('v',m,*a)""")
s=s.replace("('op','sx%d'%w","N('op','sx%d'%w") if "N('op','sx%d'" not in s else s
s=s.replace("M64=(1<<64)-1\n",hdr+"M64=(1<<64)-1\n",1)
open('dm_sym.py','w',encoding='utf-8').write(s)
r=open('dm_run.py',encoding='utf-8').read()
a=r.index('def sig('); b=r.index('def segmap')
r=r[:a]+'''def pr(t,d):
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
'''+r[b:]
a=r.index('def junk('); b=r.index('argmis=')
r=r[:a]+'''MJ={}
def junk(t):
    if not isinstance(t,tuple): return False
    if isinstance(t,T) and id(t) in MJ: return MJ[id(t)]
    q=True if (t and isinstance(t[0],str) and t[0] in('junk','uninit','init')) else any(junk(x) for x in t)
    if isinstance(t,T): MJ[id(t)]=q
    return q
'''+r[b:]
r=r.replace("maxn=","maxn=")
open('dm_run.py','w',encoding='utf-8').write(r)
