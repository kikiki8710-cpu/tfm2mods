import struct,hashlib,sys,os
P=('asset/base/ui/layout/banpick/layout','asset/base/ui/layout/banpick/blue_pick_slot','asset/base/ui/layout/banpick/red_pick_slot')
def read(p,tag):
    L={};n=0
    with open(p,'rb') as f:
        n=struct.unpack('<I',f.read(4))[0]
        for _ in range(n):
            t=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            pa=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            ln=struct.unpack('<I',f.read(4))[0]
            if t=='ui' and pa in P:
                b=f.read(ln); L.setdefault(pa,[]).append(hashlib.sha1(b).hexdigest()[:10])
                os.makedirs('ui_ext',exist_ok=True); open('ui_ext/%s_%s.ui'%(tag,pa.split('/')[-1]),'wb').write(b)
            else: f.seek(ln,1)
    return n,L
a=read('F:/claude/tfm2/tfm2_0.8.0b/bundle.game_data','b'); b=read('F:/claude/tfm2/tfm2_0.8.0/bundle.game_data','n')
print('records',a[0],b[0])
for p in P: print(p.split('/')[-1],a[1].get(p),b[1].get(p))
