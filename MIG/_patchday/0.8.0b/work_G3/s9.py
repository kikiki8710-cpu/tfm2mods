from h import *
ins=insns(N,0x2ca46a0,3829)
for k,i in enumerate(ins):
    if i.mnemonic=='call' and 'ptr [r9 + 0x30]' in i.op_str:
        for j in ins[k-20:k+1]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
print('prologue')
for j in ins[:40]:
    print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
print('rsi defs')
for j in ins:
    if j.op_str.startswith('rsi,') or 'rbp + 0x' in j.op_str and j.mnemonic=='mov' and ('rcx' in j.op_str or 'rdx' in j.op_str) and j.address-0x140000000<0x2ca4800: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
# callsite in big handler
ins2=insns(N,0x2c4df70,int(PN[0x2c4df70]['size']))
for k,i in enumerate(ins2):
    if i.mnemonic=='call' and i.op_str==hex(0x140000000+0x2ca46a0):
        for j in ins2[k-12:k+1]: print('  BH %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
print('BH prologue')
for j in ins2[:45]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
