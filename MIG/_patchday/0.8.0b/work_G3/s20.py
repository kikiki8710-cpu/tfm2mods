from h import *
from util import *
import struct,collections,re
def disp_users(img,S,val,lim=10):
    t,va=text(img); b=struct.pack('<I',val); c=collections.Counter(); ex={}
    for m in re.finditer(re.escape(b),t):
        a=va+m.start(); o=owner(S,a); c[o]+=1; ex.setdefault(o,a)
    return c,ex
for side,img,S,vals in (('o',O,SO,[0x17938,0x17958,0x17940,0x17948,0x17950]),('n',N,SN,[0x19270,0x19290,0x19278,0x19280,0x19288])):
    for v in vals:
        c,ex=disp_users(img,S,v)
        print(side,hex(v),sum(c.values()),[(hex(o or 0),n,hex(ex[o])) for o,n in c.most_common(6)])
