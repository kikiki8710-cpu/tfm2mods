import sys; sys.path.insert(0,'.'); from h import *
for o in (0x2287ae0,0x2d70330,0x2095050):
    print(hex(o), IO[o]['size'], 'callers', [hex(c) for c in callers(CO,o)], '->GM', [hex(GM.get(c,0)) for c in callers(CO,o)])
    print('  strs', strs(O,o,IO[o]['size'])[:12])
for n in (0x260d6d0,0x307bd20,0x2813c60):
    print(hex(n), IN[n]['size'], 'callers', [hex(c) for c in callers(CN,n)])
    print('  strs', strs(N,n,IN[n]['size'])[:12])
    print('  head', rd(N,n,16).hex())
for o in (0x2287ae0,0x2d70330,0x2095050): print(hex(o),'head', rd(O,o,16).hex())
