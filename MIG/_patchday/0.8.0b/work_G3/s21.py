from h import *
import re
f=0x2258f10
print(info('o',f),'skel',[hex(x) for x in FN['by_skel'].get(PO[f]['skel'],[])],'head',[hex(x) for x in FN['by_head'].get(PO[f]['head'],[])])
ins=insns(O,f,int(PO[f]['size']))
for k,i in enumerate(ins):
    if re.search(r'0x179(38|58|40|48|50)\]',i.op_str):
        print('-- %x'%(i.address-0x140000000))
        for j in ins[k-2:k+10]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
