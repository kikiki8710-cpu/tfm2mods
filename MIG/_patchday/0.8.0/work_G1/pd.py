import sys; sys.path.insert(0,'.'); from h import *
import difflib, collections
def norm(x):
    s=re.sub(r'0x[0-9a-f]+','N',x.op_str); return x.mnemonic+' '+s
def disps(x):
    return [(mm.group(1),int(mm.group(2),16)) for mm in re.finditer(r'\[(\w+)(?: \+ \w+\*\d)? \+ (0x[0-9a-f]+)\]',x.op_str)]
def posdiff(o,n,show_same=False,regs=None):
    A=insns(O,o,IO[o]['size']); Bn=insns(N,n,IN[n]['size'])
    a=[norm(x) for x in A]; b=[norm(x) for x in Bn]
    sm=difflib.SequenceMatcher(None,a,b,autojunk=False)
    pairs=collections.Counter(); same=collections.Counter()
    for tag,i1,i2,j1,j2 in sm.get_opcodes():
        if tag not in ('equal','replace') or (i2-i1)!=(j2-j1): continue
        for k in range(i2-i1):
            x=A[i1+k]; y=Bn[j1+k]
            if x.mnemonic!=y.mnemonic: continue
            dx=disps(x); dy=disps(y)
            if len(dx)!=len(dy): continue
            for (r1,v1),(r2,v2) in zip(dx,dy):
                if r1 in ('rip',) : continue
                if regs and r1 not in regs: continue
                if v1!=v2: pairs[(r1,hex(v1),r2,hex(v2))]+=1
                else: same[(r1,hex(v1))]+=1
    return sm.ratio(), pairs, same
if __name__=='__main__':
    o=int(sys.argv[1],16); n=int(sys.argv[2],16); regs=sys.argv[3].split(',') if len(sys.argv)>3 else None
    r,p,s=posdiff(o,n,regs=regs)
    print('ratio %.3f'%r)
    for k,v in sorted(p.items(),key=lambda t:int(t[0][1],16)): print('  DIFF',k,v)
    if regs:
        for k,v in sorted(s.items(),key=lambda t:int(t[0][1],16)): print('  same',k,v)
