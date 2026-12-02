import sys; sys.path.insert(0,'.'); from h import *
import difflib
def norm(x): return x.mnemonic+' '+re.sub(r'0x[0-9a-f]+','N',x.op_str)
def amap(o_ow,n_ow,site):
    A=insns(O,o_ow,IO[o_ow]['size']); Bn=insns(N,n_ow,IN[n_ow]['size'])
    sm=difflib.SequenceMatcher(None,[norm(x) for x in A],[norm(x) for x in Bn],autojunk=False)
    idx=[i for i,x in enumerate(A) if x.address-B<=site<x.address-B+x.size][0]
    within=site-(A[idx].address-B)
    for tag,i1,i2,j1,j2 in sm.get_opcodes():
        if i1<=idx<i2:
            if tag=='equal' or (tag=='replace' and i2-i1==j2-j1):
                y=Bn[j1+idx-i1]; return tag, hex(y.address-B+within), '%s %s -> %s %s'%(A[idx].mnemonic,A[idx].op_str,y.mnemonic,y.op_str), round(sm.ratio(),3)
            return tag,None,None,round(sm.ratio(),3)
