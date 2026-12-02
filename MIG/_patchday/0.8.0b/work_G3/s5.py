from h import *
def win(img,P,f,a,b):
    for i in insns(img,f,int(P[f]['size'])):
        x=i.address-0x140000000
        if a<=x<=b: print('   %x: %-6s %s'%(x,i.mnemonic,i.op_str))
print('OLD'); win(O,PO,0x27584d0,0x275eb80,0x275ecd2)
print('NEW'); win(N,PN,0x2c27850,0x2c2f560,0x2c2f6a0)
