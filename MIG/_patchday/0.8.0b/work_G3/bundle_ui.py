# 구/신 번들의 banpick ui 레코드(중복 포함) sha1 순서 목록 비교 + 전체 ui 레코드(중복 포함) 비교
import struct,hashlib,sys,collections
def read(p):
    L=[]
    with open(p,'rb') as f:
        n=struct.unpack('<I',f.read(4))[0]
        for _ in range(n):
            t=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            pa=f.read(struct.unpack('<I',f.read(4))[0]).decode('utf-8','replace')
            ln=struct.unpack('<I',f.read(4))[0]
            if t=='ui': L.append((pa,ln,hashlib.sha1(f.read(ln)).hexdigest()))
            else: f.seek(ln,1); L.append((t,pa,ln)) if False else None
    return n,L
a=read(r'F:\claude\tfm2\tfm2_0.7.4\bundle.game_data'); b=read(r'F:\claude\tfm2\tfm2_0.8.0b\bundle.game_data')
print('records',a[0],b[0],'ui',len(a[1]),len(b[1]),'identical(중복 포함 정렬)',sorted(a[1])==sorted(b[1]),'순서까지',a[1]==b[1])
for p in ('asset/base/ui/layout/banpick/layout','asset/base/ui/layout/banpick/blue_pick_slot','asset/base/ui/layout/banpick/red_pick_slot'):
    print(p,[x[1:] for x in a[1] if x[0]==p],[x[1:] for x in b[1] if x[0]==p])
