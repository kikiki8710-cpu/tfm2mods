import struct, hashlib, sys
def load(p):
    d={}
    f=open(p,'rb'); u=lambda: struct.unpack('<I',f.read(4))[0]
    n=u()
    while True:
        b=f.read(4)
        if len(b)<4: break
        t=f.read(struct.unpack('<I',b)[0]).decode('latin1'); p_=f.read(u()).decode('utf-8','replace'); dl=u(); data=f.read(dl)
        d[(t,p_)]=(dl,hashlib.md5(data).hexdigest())
    return d
a=load(r'F:\claude\tfm2\tfm2_0.7.3\bundle.game_data'); b=load(r'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data')
print(len(a),len(b))
for k in sorted(set(a)|set(b)):
    if a.get(k)!=b.get(k): print(k,a.get(k,('-',))[0],b.get(k,('-',))[0])
print('fonts',[k for k in b if 'font' in k[1]][:40])
