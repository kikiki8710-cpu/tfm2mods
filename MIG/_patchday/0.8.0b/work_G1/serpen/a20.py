from fp import *
L=insns(N,0xe868f0,IN[0xe868f0]['size'])
for i in L:
    if i.mnemonic=='call' or (i.mnemonic=='lea' and 'rip' in i.op_str):
        t=None
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m: t=i.address+i.size+int(m.group(1),16)-B
        elif i.op_str.startswith('0x'): t=int(i.op_str,16)-B
        extra=''
        if t and i.mnemonic=='lea':
            q=struct.unpack('<Q',rd(N,t,8))[0]-B; b=rd(N,t,30)
            extra='q=%s %r'%(hex(q) if 0<q<0x6000000 else '-', b[:30])
        print('%x %s %s -> %s %s'%(i.address-B,i.mnemonic,i.op_str,hex(t) if t else '',extra))
