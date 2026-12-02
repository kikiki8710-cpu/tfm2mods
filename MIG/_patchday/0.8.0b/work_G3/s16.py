from h import *
def win(img,P,f,a,n):
    ins=insns(img,f,int(P[f]['size'])); k=[i for i,x in enumerate(ins) if x.address-0x140000000==a][0]
    for j in ins[k:k+n]: print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
print('OLD'); win(O,PO,0x27741e0,0x2777e80,45)
print('NEW'); win(N,PN,0x2c4df70,0x2c5242c,45)
