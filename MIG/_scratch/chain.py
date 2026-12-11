import sys; sys.path.insert(0,'C:/tfm2mods/MIG/_scratch'); from va import *
VS=['0.6.0','0.6.1','0.6.2','0.6.3']
def trace(v0,site,want=None):
    f=owner(v0,site); i0=VS.index(v0)
    print('== %s site %x fn %x'%(v0,site,f))
    cur=[site]; 
    for a,b in zip(VS[i0:],VS[i0+1:]):
        g=gm(a,b,f)
        if g is None: print('  %s->%s: no gm'%(a,b)); return
        P,r,L=align(a,f,b,g,sites=True)
        A=fins(a,f); B=fins(b,g)
        # site mapping via instr index
        sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in B],autojunk=False)
        amap={}
        for a0,b0,sz in sm.get_matching_blocks():
            for k in range(sz): amap[A[a0+k].address-0x140000000]=B[b0+k]
        nxt=[]
        for s in cur:
            # 사이트 주변 ±6 명령
            idx=[j for j,i in enumerate(A) if i.address-0x140000000==s]
            if not idx: print('  site %x not insn start'%s); continue
            j=idx[0]
            for i in A[max(0,j-3):j+6]:
                m=amap.get(i.address-0x140000000)
                print('   %s %x: %-6s %-40s | %s'%(a,i.address-0x140000000,i.mnemonic,i.op_str,('%x: %s %s'%(m.address-0x140000000,m.mnemonic,m.op_str)) if m else '---'))
            m=amap.get(s)
            if m: nxt.append(m.address-0x140000000)
        print('  %s fn %x -> %s fn %x ratio %.3f'%(a,f,b,g,r))
        f=g; cur=nxt
        if not cur: return
    print('  final %s'%[hex(x) for x in cur])
if __name__=='__main__':
    v0=sys.argv[1]
    for s in sys.argv[2:]: trace(v0,int(s,16))
