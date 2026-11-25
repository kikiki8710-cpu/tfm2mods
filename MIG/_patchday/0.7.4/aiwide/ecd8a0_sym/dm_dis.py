import sys,collections,json,struct
sys.path.insert(0,'F:/claude/tfm2mods/MIG')
import aidiff as A
from capstone import Cs,CS_ARCH_X86,CS_MODE_64
from capstone.x86 import *
md=Cs(CS_ARCH_X86,CS_MODE_64); md.detail=True
B=0x140000000
I={'o':A.Img('F:/claude/tfm2/tfm2_0.7.3/TeamfightManager2.exe'),'n':A.Img('F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe')}
F={'o':(0xecd8a0,17709),'n':(0xec9170,17640)}
D={k:list(md.disasm(I[k].code(*F[k]),B+F[k][0])) for k in F}
def main():
    for k in 'on':
        with open('dm_%s.asm'%k,'w') as f:
            for x in D[k]: f.write('%x  %s %s\n'%(x.address-B,x.mnemonic,x.op_str))
    c=collections.Counter(x.mnemonic for x in D['o']); c2=collections.Counter(x.mnemonic for x in D['n'])
    print(sorted((m,c[m],c2[m]) for m in set(c)|set(c2)))
    for k in 'on':
        L=collections.Counter()
        for x in D[k]:
            if x.mnemonic=='lea':
                m=x.operands[1].mem
                if m.base in(X86_REG_RBP,X86_REG_RSP) : L[x.op_str.split(',',1)[1].strip()]+=1
            if x.mnemonic=='mov' and x.op_str.endswith(', rbp'): L['mov rbp']+=1
        print(k,sorted(L.items()))
        C=collections.Counter(x.op_str for x in D[k] if x.mnemonic=='call'); print(k,C)
    print(I['o'].secs[:8],I['n'].secs[:8])
if __name__=='__main__': main()
