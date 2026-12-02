from fp import *
import collections
def stackargs(img,I,f):
    L=insns(img,f,I[f]['size']); push=0; sub=0; rbpoff=None
    for i in L[:20]:
        if i.mnemonic=='push': push+=8
        elif i.mnemonic=='sub' and i.op_str.startswith('rsp,') and '0x' in i.op_str: sub=int(i.op_str.split(',')[1],0)
        elif i.mnemonic=='mov' and i.op_str.startswith('eax,') and sub==0: sub=int(i.op_str.split(',')[1],0)  # chkstk
        elif i.mnemonic=='lea' and i.op_str.startswith('rbp, [rsp'):
            m=re.search(r'0x([0-9a-f]+)',i.op_str); rbpoff=int(m.group(1),16) if m else 0
    entry_rsp=push+sub  # rsp+entry_rsp = retaddr
    c=collections.Counter()
    for i in L:
        for m in re.finditer(r'\[(rsp|rbp) \+ 0x([0-9a-f]+)\]',i.op_str):
            off=int(m.group(2),16)
            rel = off-entry_rsp if m.group(1)=='rsp' else off+rbpoff-entry_rsp if rbpoff is not None else None
            if rel is not None and rel>=0x28: c['a%d'%(5+(rel-0x28)//8)]+=1
    return push,hex(sub),rbpoff,dict(sorted(c.items()))
for nm,o,n in (('LAUNCHER',0x19a3370,0x1ff3220),('RUNNER',0x19a4aa0,0x1ff4a60),('MOBATICK',0x1c1ca30,0x1ba2ab0),('KEYRES',0x238b840,0x2f1d7a0),('RENDER',0xd24e80,0x98bcb0)):
    print(nm,'old',stackargs(O,IO,o)); print(nm,'new',stackargs(N,IN,n))
