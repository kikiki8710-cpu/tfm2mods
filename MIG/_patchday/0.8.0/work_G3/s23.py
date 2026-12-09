import sys,io,re,struct
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
d,secs=N
def f2r(off):
    for name,va,vs,ro in secs:
        if ro<=off<ro+vs: return va+off-ro,name
for off in (0x4b421a7,0x4b31658,0x482e372):
    m=d.find(b'champion_tiers',off-10)
    r,sn=f2r(m); print(hex(m),hex(r),sn)
    # find &str (ptr,len=14) to r
    p=struct.pack('<QQ',0x140000000+r,14)
    i=d.find(p); hits=[]
    while i>=0: hits.append(f2r(i)); i=d.find(p,i+1)
    print('  strref',[(hex(a),s) for a,s in hits][:5])
    m2=d.find(b'champion_line_tiers',off-10); r2,_=f2r(m2)
    p=struct.pack('<QQ',0x140000000+r2,19); i=d.find(p); hits=[]
    while i>=0: hits.append(f2r(i)); i=d.find(p,i+1)
    print('  line strref',hex(r2),[(hex(a),s) for a,s in hits][:5])
    # lea refs in code to r / r2
    t,va=text(N)
    for tgt in (r,r2):
        c=collections.Counter()
        for mm in re.finditer(rb'\x48\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]|\x4c\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]',t):
            pass
        break
