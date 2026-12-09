import sys,re,struct;sys.path.insert(0,'.')
from h import *
P=load('F:/claude/tfm2/tfm2_0.7.4/TeamfightManager2.exe')
for nm,img in [('074',P),('080b',O),('080',N)]:
    s=sec(img,b'.text'); _,va,vs,ro,rs=s; blob=img[0][ro:ro+min(vs,rs)]
    for m in re.finditer(rb'[\x48-\x4f]\x03[\x80-\xbf](....)[\x48-\x4f][\x39\x3b][\x80-\xbf](....)',blob,re.S):
        a,b=[struct.unpack('<I',g)[0] for g in m.groups()]
        if not (0x200<=a<0x4000 and 0x200<=b<0x4000): continue
        w=blob[m.start():m.start()+48]
        if b'\xf0' in w:
            print(nm,hex(va+m.start()),'played',hex(a),'len',hex(b),'ptr-cand' ,hex(b-8) if struct.pack('<I',b-8) in w else '-')
