from h import *
ins=insns(N,0x2ca46a0,3829)
for j in ins:
    x=j.address-0x140000000
    if j.op_str.startswith('rdi,') or j.op_str.startswith('edi,') or j.mnemonic=='pop' and 'rdi' in j.op_str: print('   %x: %-6s %s'%(x,j.mnemonic,j.op_str))
print('--- 0x2ca4a00..0x2ca4a92')
for j in ins:
    x=j.address-0x140000000
    if 0x2ca4a20<=x<0x2ca4a92: print('   %x: %-6s %s'%(x,j.mnemonic,j.op_str))
