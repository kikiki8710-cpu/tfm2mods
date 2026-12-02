import sys; sys.path.insert(0,'.'); from h import *
print('LAUNCHER prof', prof(0x19a3370,0x1ff3220), 'align', round(align(0x19a3370,0x1ff3220),3))
print('head old', rd(O,0x19a3370,16).hex(), 'new', rd(N,0x1ff3220,16).hex())
print(cand(0x19a3370))
so=e8fast(O,0x19a3370); sn=e8fast(N,0x1ff3220)
print('old sites'); 
for s in so: ow=owner(SO,s); print(' %x owner %x +%x size %d -> GM %s'%(s,ow,s-ow,IO[ow]['size'],hex(GM[ow]) if ow in GM else None))
print('new sites')
for s in sn: ow=owner(SN,s); print(' %x owner %x +%x size %d'%(s,ow,s-ow,IN[ow]['size']))
for r in (0xe4b930,0xe50506,0x281a43a):
    print(hex(r), rd(N,r-5,5).hex())
