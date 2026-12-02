import sys; sys.path.insert(0,'.'); from h import *
print('scene', prof(0x988490,0xe3d6e0)); print(cand(0x988490))
for o in (0x2287ae0,0x2d70330,0x2095050):
    print(hex(o), 'cand', cand(o))
    for n in (0x260d6d0,0x307bd20,0x2813c60):
        print('   vs %x'%n, prof(o,n))
print(strs(O,0x2d70330,IO[0x2d70330]['size'])[:20])
print(strs(N,0x260d6d0,IN[0x260d6d0]['size'])[:20])
print(strs(O,0x2287ae0,IO[0x2287ae0]['size'])[:20])
print(strs(N,0x307bd20,IN[0x307bd20]['size'])[:30])
