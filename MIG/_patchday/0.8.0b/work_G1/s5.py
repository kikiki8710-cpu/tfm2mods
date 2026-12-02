import sys; sys.path.insert(0,'.'); from h import *
for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
    for s in findall(img,b'pause_ui',b'.rdata'):
        refs=riprefs(img,s)
        print(nm,'pause_ui @%x'%s, rd(img,s,40), [(hex(r),hex(owner(S,r)),I[owner(S,r)]['size']) for r in refs][:12])
print(rd(N,0x48429d0,80).decode('utf-8','replace'))
