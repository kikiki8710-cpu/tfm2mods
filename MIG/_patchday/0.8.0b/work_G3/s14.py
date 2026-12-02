from h import *
ins=insns(N,0x2cae940,448)
for i in ins:
    if 0x2caeab0<=i.address-0x140000000<=0x2caeaf4: print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
t=[i for i in ins if i.address-0x140000000==0x2caead8][0]
tg=int(t.op_str,16)-0x140000000
print('inner',hex(tg),tg in PN, PN.get(tg,{}).get('size'))
for i in insns(N,tg,int(PN[tg]['size'])):
    if i.mnemonic=='mov' and ('qword ptr [r' in i.op_str) and ', 0x' in i.op_str and 'rbp' not in i.op_str: print('   %x: %-6s %s'%(i.address-0x140000000,i.mnemonic,i.op_str))
print('inner callers',[hex(x) for x in CN['caller'].get(tg,[])])
