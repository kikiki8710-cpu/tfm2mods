from h import *
def win(img,P,f,a,b):
    for i in insns(img,f,int(P[f]['size'])):
        x=i.address-0x140000000
        if a<=x<=b: print('   %x: %-6s %s'%(x,i.mnemonic,i.op_str))
win(N,PN,0x2c27850,0x2c2f120,0x2c2f240)
