import sys,io,re,struct
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
S=[('I_SNAP_H',0x29248da,0x253b6ea,'imm'),('D_SNAP_W',0x29248f0,0x253b700,4),('D_ZIG_X1',0x2925982,0x253c792,4),('D_ZIG_X2',0x2926060,0x253ce70,4),('D_CUT_LO',0x286aea8,0x2449aa8,5),('D_CUT_HI',0x286aeb6,0x2449ab6,5)]
for n,o,nw,k in S:
    io_=insns(O,o,15)[0]; in_=insns(N,nw,15)[0]
    def tgt(img,i,a):
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m: t=a+i.size+int(m.group(1),16); return t, struct.unpack('<f',rd(img,t,4))[0]
        return None, None
    print(n,'o',io_.mnemonic,io_.op_str,tgt(O,io_,o),'| n',in_.mnemonic,in_.op_str,tgt(N,in_,nw), 'owner',hex(owner(SO,o)),hex(owner(SN,nw)), hex(o-owner(SO,o)),hex(nw-owner(SN,nw)))
R=[('CARD_RECT',0x48ab230,0x4a0fc80,16),('SNAP_RECT',0x48ab260,0x4a0fcb0,16),('NORMAL',0x48ab270,0x4a0fcc0,8),('LINE_DIR',0x48ab290,0x4a0fce0,8),('LINE_START',0x48ab2a0,0x4a0fcf0,8),('LINE_ANCHOR',0x48ab2b0,0x4a0fd00,8)]
for n,o,nw,k in R:
    print(n, struct.unpack('<%df'%(k//4),rd(O,o,k)), struct.unpack('<%df'%(k//4),rd(N,nw,k)))
# rip refs in container A old/new at same rel offsets
def riprefs(img,f,P):
    out={}
    for i in insns(img,f,int(P[f]['size'])):
        m=re.search(r'\[rip \+ (0x[0-9a-f]+)\]',i.op_str)
        if m: out[i.address-0x140000000-f]=i.address-0x140000000+i.size+int(m.group(1),16)
    return out
a=riprefs(O,0x2924070,PO); b=riprefs(N,0x253ae80,PN)
print('ripref count',len(a),len(b),'same rel set',set(a)==set(b))
om={o:nw for n,o,nw,k in R}
bad=[(hex(r),hex(a[r]),hex(b.get(r,0))) for r in a if a[r] in om and b.get(r)!=om[a[r]]]
print('rect refs mismatch',bad, 'hits',sum(1 for r in a if a[r] in om))
