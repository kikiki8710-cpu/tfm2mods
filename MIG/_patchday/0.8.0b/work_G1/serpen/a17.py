from fp import *
oldn=[0x1c12b60,0x1c12a20,0x1c13fd0,0x1c12f40,0x1c16f30,0x1c14930,0x1c131f0,0x1c16100,0x1c16ed0,0x1c12d20,0x1c148e0]
newn=[0x1b97770,0x1b97630,0x1b99d60,0x1b97be0,0x1b9cf40,0x1b9a6e0,0x1b98f30,0x1b9bff0,0x1b9ceb0,0x1b97930,0x1b9a690]
ok=0
for a,b in zip(oldn,newn):
    g=GM.get(a); ok+= (g==b); print(hex(a),'GM',hex(g) if g else None,'new slot',hex(b), 'size',IO[a]['size'],IN.get(b,{}).get('size'))
print('match',ok,'/',len(oldn))
for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
    for s in findall(img,b'game_core::simulation::game',b'.rdata'):
        refs=riprefs(img,s); print(nm,hex(s),rd(img,s,40),[(hex(r),hex(owner(S,r))) for r in refs][:8])
