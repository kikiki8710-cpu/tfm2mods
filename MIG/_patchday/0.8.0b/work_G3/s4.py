from h import *
def head(img,f,n):
    for i in insns(img,f,800)[:n]: print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
print('OLD loop head'); head(O,0x27584d0,60)
print('NEW loop head'); head(N,0x2c27850,60)
ins=insns(N,0x2c27850,int(PN[0x2c27850]['size']))
print('NEW: r12 defs / [rbx+0x...] with r9 stores')
for i in ins:
    s=i.op_str
    if (s.startswith('r12,') or s.startswith('r12d,')) and i.mnemonic in('mov','lea','xor','pop'): print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,s))
