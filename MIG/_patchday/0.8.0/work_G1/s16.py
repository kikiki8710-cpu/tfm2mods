import sys,re,struct;sys.path.insert(0,'.')
from h import *
P=load('F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe')
def scan(img,lenoff,label):
    s=sec(img,b'.text'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    d=struct.pack('<I',lenoff); p=struct.pack('<I',lenoff-8)
    hits=[]
    for m in re.finditer(rb'[\x48-\x4f][\x39\x3b][\x80-\xbf]'+re.escape(d),blob):
        a=va+m.start(); w=blob[m.start():m.start()+48]
        if p in w or p in blob[m.start()-24:m.start()]:
            lk = b'\xf0' in w
            hits.append((hex(a),lk))
    print(label,hex(lenoff),len(hits),hits[:8])
scan(P,0xcd8,'074 ui_kit len(game)')
scan(P,0xc70,'074 drive len')
for off in range(0xd00,0xe80,8): pass
import collections
# in 0.8.0b/0.8.0, scan all len offsets in window with arc pattern
for nm,img in [('074',P),('080b',O),('080',N)]:
    s=sec(img,b'.text'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    c=collections.Counter()
    for m in re.finditer(rb'[\x48-\x4f][\x39\x3b][\x80-\xbf](..)\x00\x00',blob,re.S):
        L=struct.unpack('<H',m.group(1))[0]
        if not (0xb00<=L<=0xf00): continue
        w=blob[m.start():m.start()+40]
        if struct.pack('<I',L-8) in w and b'\xf0' in w: c[hex(L)]+=1
    print(nm,sorted(c.items()))
