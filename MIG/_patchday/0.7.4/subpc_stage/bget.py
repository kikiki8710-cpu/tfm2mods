import struct, sys, os
f=open(r'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\bundle.game_data','rb'); u=lambda: struct.unpack('<I',f.read(4))[0]
n=u(); pats=sys.argv[1:]
while True:
    b=f.read(4)
    if len(b)<4: break
    t=f.read(struct.unpack('<I',b)[0]).decode('latin1'); p=f.read(u()).decode('utf-8','replace'); dl=u()
    if any(x in p for x in pats) and t!='folder':
        d=f.read(dl); os.makedirs('van',exist_ok=True); open('van/'+p.replace('/','_')+'.'+t,'wb').write(d); print(t,p,dl)
    else: f.seek(dl,1)
