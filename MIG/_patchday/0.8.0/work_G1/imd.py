import sys,collections,difflib,re;sys.path.insert(0,'.')
from h import *
def norm(x): return x.mnemonic+' '+re.sub(r'0x[0-9a-f]+','N',x.op_str)
def imms(x):
    s=re.sub(r'\[[^\]]*\]','',x.op_str)
    return [int(v,16) for v in re.findall(r'(?<![\w])0x[0-9a-f]+',s)]
def immdiff(o,n):
    A=insns(O,o,IO[o]['size']); Bn=insns(N,n,IN[n]['size'])
    sm=difflib.SequenceMatcher(None,[norm(x) for x in A],[norm(x) for x in Bn],autojunk=False)
    p=collections.Counter()
    for tag,i1,i2,j1,j2 in sm.get_opcodes():
        if tag not in('equal','replace') or i2-i1!=j2-j1: continue
        for k in range(i2-i1):
            x=A[i1+k]; y=Bn[j1+k]
            if x.mnemonic!=y.mnemonic or x.mnemonic in('call','jmp') or x.mnemonic.startswith('j'): continue
            a=imms(x); b=imms(y)
            if len(a)==len(b):
                for u,v in zip(a,b):
                    if u!=v and not (u>0x140000000 or v>0x140000000): p[(x.mnemonic,hex(u),hex(v))]+=1
    return p
if __name__=='__main__':
    fns=[('CSEND',0x27f7ad0,0x23d20d0),('RUN',0x280db30,0x23e8420),('ARRIVE',0x2821550,0x23ffbf0),('RPLY2',0x2820ce0,0x23ff380),('REFRESH',0x27f0dd0,0x23cb400),('CGATE',0x27fb880,0x23d5fb0),('TAKEOW',0x27fdb90,0x23d81c0),('COLLECT',0x280f820,0x23ea110),('RESULT',0x307a1a0,0x36a77f0),('CTX_CLONE',0x349ac30,0x3603220),('ORACLE',0x1feba80,0x15af8d0),('SREG',0x2cb2c10,0x317c210),('LIVEB',0x307bd20,0x36a9260),('RPLY3',0x2813c60,0x23ee550),('CTX_DROP',0x27526d0,0x23760c0),('DRIVE',0xeab780,0xc2a020),
         ('MOBATICK',0x1ba2ab0,0x1c0da30),('SERPEN',0x1b63c70,0x1bc94f0),('DMGB',0x1b66ac0,0x1bcbc90),('DMGA',0x1ca5de0,0x1f41cc0),('RENDER',0x98bcb0,0xd2f130),('LAUNCHER',0x1ff3220,0x15b71b0),('RUNNER_CTOR',0x1ff4a60,0x15b8a00),('KEYRES',0x2f1d7a0,0x26bb670)]
    for nm,o,n in fns:
        p=immdiff(o,n)
        print(nm, dict(sorted(p.items(),key=lambda t:-t[1])[:40]))
