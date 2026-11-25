from dm_dis import *
for k in 'on':
    c=collections.Counter()
    for x in D[k]:
        for op in x.operands:
            if op.type==X86_OP_MEM and op.mem.base in(X86_REG_RBP,):
                c[(op.mem.disp,op.size if x.mnemonic!='lea' else 'L', 'i' if op.mem.index else '')]+=1
            if op.type==X86_OP_MEM and op.mem.base==X86_REG_RSP:
                c[('rsp',op.mem.disp,op.size if x.mnemonic!='lea' else 'L')]+=1
    print(k); print(' '.join('%s:%s%s*%d'%(hex(a[0]) if a[0]!='rsp' else 'rsp+'+hex(a[1]),a[1] if a[0]!='rsp' else a[2],a[2] if a[0]!='rsp' else '',n) for a,n in sorted(c.items(),key=lambda t:(t[0][0]=='rsp',t[0][1] if t[0][0]=='rsp' else t[0][0]))))
