from h import *
import collections
ins=insns(O,0x27741e0,int(PO[0x27741e0]['size']))
T={0x21e78a0:'CLONE',0x2728a40:'RESP',0xbafe90:'INSERT',0x352620:'DROPMAP',0x364880:'DROPPLAN',0x27eb9c0:'SAN',0x2277890:'SEND',0x26ac240:'DROP',0x27d07f0:'BUILD'}
for k,i in enumerate(ins):
    if i.mnemonic=='call' and i.op_str.startswith('0x'):
        t=int(i.op_str,16)-0x140000000
        if t in T and T[t] in('CLONE','RESP','INSERT','DROPMAP','DROPPLAN'):
            pre=[j for j in ins[max(0,k-6):k] if 'r8d' in j.op_str or 'rcx' in j.op_str]
            print('%x %s'%(i.address-0x140000000,T[t]), ' | '.join('%s %s'%(j.mnemonic,j.op_str) for j in pre))
print('old BH r8d imm counts', collections.Counter(i.op_str for i in ins if i.op_str.startswith('r8d, 0x1f8') or i.op_str.startswith('r8d, 0x210')))
