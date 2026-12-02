import sys; sys.path.insert(0,'.'); from h import *
def loc(img,t):
    p,l,ln,col=struct.unpack_from('<QQII',rd(img,t,24)); s=rd(img,p-B,l)
    return '%s:%d:%d'%(s.decode('latin1'),ln,col)
for img,ts in ((O,[0x40dda70,0x40dda88,0x40dda10,0x40dda28]),(N,[0x4687980,0x4687998,0x46879e0,0x46879f8,0x4687a40,0x4687a58])):
    for t in ts: print(hex(t), loc(img,t))
