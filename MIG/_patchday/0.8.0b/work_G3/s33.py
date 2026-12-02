from h import *
import struct
def f32(img,r): return struct.unpack('<f',rd(img,r,4))[0]
sites={'I_SNAP_H':(0x219836a,0x29248da,'imm'),'D_SNAP_W':(0x2198380,0x29248f0,'disp'),'D_ZIG_X1':(0x2199412,0x2925982,'disp'),'D_ZIG_X2':(0x2199af0,0x2926060,'disp'),'D_CUT_LO':(0x20eff68,0x286aea8,'disp'),'D_CUT_HI':(0x20eff76,0x286aeb6,'disp')}
def ins_containing(img,P,S,a):
    f=owner(S,a); 
    for i in insns(img,f,int(P[f]['size'])):
        s=i.address-0x140000000
        if s<=a<s+i.size: return f,i
for k,(o,n,kind) in sites.items():
    fo,io=ins_containing(O,PO,SO,o); fn,i_n=ins_containing(N,PN,SN,n)
    def val(img,i,a):
        if kind=='imm': return struct.unpack('<f',rd(img,a,4))[0]
        disp=struct.unpack('<i',rd(img,a,4))[0]; tgt=i.address-0x140000000+i.size+disp; return (hex(tgt),f32(img,tgt))
    print(k,'old %x(+%x) %s %s -> %s'%(fo,o-fo,io.mnemonic,io.op_str,val(O,io,o)),'| new %x(+%x) %s %s -> %s'%(fn,n-fn,i_n.mnemonic,i_n.op_str,val(N,i_n,n)), 'fieldpos', o-(io.address-0x140000000), n-(i_n.address-0x140000000))
# rdata rect refs from container A
from adiff import norm
def riprefs(img,f,P):
    out=[]
    import re
    for i in insns(img,f,int(P[f]['size'])):
        m=re.search(r'\[rip ([+-]) (0x[0-9a-f]+)\]',i.op_str)
        if m:
            t=i.address+i.size+(int(m.group(2),16)*(1 if m.group(1)=='+' else -1))-0x140000000
            out.append((i.address-0x140000000-f,t))
    return out
ro=riprefs(O,0x2197b00,PO); rn=riprefs(N,0x2924070,PN)
C={0x4270ba0:'CARD_RECT',0x4270bd0:'SNAP_RECT',0x4270be0:'NORMAL',0x4270c00:'LINE_DIR',0x4270c10:'LINE_START',0x4270c20:'LINE_ANCHOR'}
print(len(ro),len(rn))
dn=dict(rn)
for off,t in ro:
    if t in C: print(C[t],'old +%x -> %x'%(off,t),'| new same off ->',hex(dn.get(off,0)))
