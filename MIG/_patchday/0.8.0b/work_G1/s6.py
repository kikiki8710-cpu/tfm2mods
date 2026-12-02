import sys; sys.path.insert(0,'.'); from h import *
for nm,o in (('SERPEN',0x1be5aa0),('DMGA',0x1be1110),('MOBATICK',0x1c1ca30),('SPAWN0',0xb85330),('SPAWN1',0xb84490)):
    print('==',nm,hex(o),IO[o]['size'],'callers',len(callers(CO,o)),[hex(c) for c in callers(CO,o)][:6],'->',[hex(GM.get(c,0)) for c in callers(CO,o)][:6])
    print('  head', rd(O,o,16).hex())
    c=cand(o,8); print('  cand',c)
    for x in c[1][:4]:
        n=int(x[0],16); p=prof(o,n); print('   ',x[0],p, 'head', rd(N,n,12).hex())
