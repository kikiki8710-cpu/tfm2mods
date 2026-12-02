from h import *
import collections
ins=insns(N,0x2c4df70,int(PN[0x2c4df70]['size']))
calls=[(k,int(i.op_str,16)-0x140000000) for k,i in enumerate(ins) if i.mnemonic=='call' and i.op_str.startswith('0x')]
for idx,(k,t) in enumerate(calls):
    if t in (0x2be33b0,0x2be3560):
        prev=calls[idx-1][1]
        pre=[j for j in ins[max(0,k-6):k] if 'r8d' in j.op_str or 'rcx' in j.op_str]
        print('%x RESP?%x prev call %x(size %s, callers %d)'%(ins[k].address-0x140000000,t,prev,PN.get(prev,{}).get('size'),len(CN['caller'].get(prev,[]))),' | '.join('%s %s'%(j.mnemonic,j.op_str) for j in pre))
print('new BH r8d imm', collections.Counter(i.op_str for i in ins if i.op_str.startswith('r8d, 0x2') ).most_common(12))
for r in (0x2be33b0,0x2be3560,0x2728a40,0x2728b80):
    img,P=(N,PN) if r>0x2900000 else (O,PO)
    print(hex(r),[ (i.mnemonic,i.op_str) for i in insns(img,r,110) if i.mnemonic in ('mov','call') and ('0x' in i.op_str)][:8])
