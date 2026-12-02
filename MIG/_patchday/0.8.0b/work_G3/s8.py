from h import *
def win(img,P,f,a,b):
    for i in insns(img,f,int(P[f]['size'])):
        x=i.address-0x140000000
        if a<=x<=b: print('   %x: %-6s %s'%(x,i.mnemonic,i.op_str))
win(O,PO,0x27c6860,0x27c6c90,0x27c6d10)
# new candidates: callees of new big handler with 1 caller, size 2000..8000, containing 'call qword ptr [r9 + 0x30]'
for c in CN['callee'].get(0x2c4df70,[]):
    p=PN.get(c)
    if not p or not (1500<p['size']<9000): continue
    ins=insns(N,c,int(p['size']))
    if any(i.mnemonic=='call' and 'ptr [r9 + 0x30]' in i.op_str for i in ins):
        print('cand',hex(c),p['size'],len(CN['caller'].get(c,[])))
