from fp import *
for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
    for pat in (b'[broadcast]',b'[exhibition]'):
        hits=findall(img,pat,b'.rdata'); print(nm,pat,[hex(h) for h in hits][:5])
        for h in hits[:3]:
            refs=riprefs(img,h); print('   refs',[(hex(r),hex(owner(S,r))) for r in refs][:10], rd(img,h,80).split(b'\x00')[0].decode('utf-8','replace')[:80])
