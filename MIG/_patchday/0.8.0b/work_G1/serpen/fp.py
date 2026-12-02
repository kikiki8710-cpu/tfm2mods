import sys,re,difflib,collections; sys.path.insert(0,r"F:/claude/tfm2mods/MIG/_patchday/0.8.0b/work_G1"); from h import *
RX=re.compile(r'\[(r\w+)(?: \+ r\w+\*\d)? \+ (0x[0-9a-f]+)\]')
def key(i): return i.mnemonic+'|'+re.sub(r'0x[0-9a-f]+','N',i.op_str)
def pair(o,n,want=(),show=60):
    A=insns(O,o,IO[o]['size']); Bn=insns(N,n,IN[n]['size'])
    sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in Bn],autojunk=False)
    P=collections.Counter(); IM=collections.Counter()
    for a0,b0,sz in sm.get_matching_blocks():
        for k in range(sz):
            for (ra,da),(rb,db) in zip(RX.findall(A[a0+k].op_str),RX.findall(Bn[b0+k].op_str)):
                if ra not in ('rsp','rbp','rip'): P[(int(da,16),int(db,16))]+=1
            ia=re.findall(r'(?<![\[+] )\b0x[0-9a-f]+\b',A[a0+k].op_str); ib=re.findall(r'(?<![\[+] )\b0x[0-9a-f]+\b',Bn[b0+k].op_str)
            if A[a0+k].mnemonic in('cmp','mov','imul','add','sub','lea') and len(ia)==len(ib):
                for x,y in zip(ia,ib):
                    if x!=y and int(x,16)<0x100000: IM[(int(x,16),int(y,16))]+=1
    diff=[(hex(a),hex(b),c) for (a,b),c in sorted(P.items()) if a!=b]
    print('== %x -> %x ratio %.3f pairs %d changed %d'%(o,n,sm.ratio(),len(P),len(diff)))
    print(' changed:',diff[:show])
    if want: print(' want:',[(hex(a),hex(b),c) for (a,b),c in sorted(P.items()) if a in want])
    print(' imm changed:',[(hex(a),hex(b),c) for (a,b),c in sorted(IM.items())][:40])
    return P
