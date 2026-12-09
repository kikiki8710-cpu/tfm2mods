import sys,io,re,struct
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
S=[('I_SNAP_H',0x29248da,0x253b6ea,'imm'),('D_SNAP_W',0x29248f0,0x253b700,4),('D_ZIG_X1',0x2925982,0x253c792,4),('D_ZIG_X2',0x2926060,0x253ce70,4),('D_CUT_LO',0x286aea8,0x2449aa8,5),('D_CUT_HI',0x286aeb6,0x2449ab6,5)]
def cont(img,S_,P,site):
    f=owner(S_,site)
    for i in insns(img,f,int(P[f]['size'])):
        a=i.address-0x140000000
        if a<=site<a+i.size: return i,a
for n,o,nw,k in S:
    i1,a1=cont(O,SO,PO,o); i2,a2=cont(N,SN,PN,nw)
    def val(img,i,a,site):
        if k=='imm': return struct.unpack('<f',rd(img,site,4))[0]
        disp=struct.unpack('<i',rd(img,site,4))[0]; t=a+i.size+disp; return hex(t),struct.unpack('<f',rd(img,t,4))[0]
    print(n,'o %s %s @+%d'%(i1.mnemonic,i1.op_str,o-a1),val(O,i1,a1,o),'| n %s %s @+%d'%(i2.mnemonic,i2.op_str,nw-a2),val(N,i2,a2,nw))
