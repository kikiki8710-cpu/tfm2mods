import sys,collections;sys.path.insert(0,'.')
from pd import *
fns=[('CSEND',0x27f7ad0,0x23d20d0),('RUN',0x280db30,0x23e8420),('ARRIVE',0x2821550,0x23ffbf0),('RPLY2',0x2820ce0,0x23ff380),('REFRESH',0x27f0dd0,0x23cb400),('CGATE',0x27fb880,0x23d5fb0),('TAKEOW',0x27fdb90,0x23d81c0),('COLLECT',0x280f820,0x23ea110),('RESULT',0x307a1a0,0x36a77f0),('CTX_CLONE',0x349ac30,0x3603220),('ORACLE',0x1feba80,0x15af8d0),('SREG',0x2cb2c10,0x317c210),('WARN',0x27e1370,0x23bb990),('HPUSH',0x19c12a0,0x1b2f3e0),('CTX_DROP',0x27526d0,0x23760c0)]
for n,o,nn in fns:
    r,p,s=posdiff(o,nn)
    d=sorted([(k,v) for k,v in p.items() if k[0] not in ('rbp','rsp')],key=lambda t:int(t[0][1],16))
    print('=====',n,'ratio %.3f'%r,'sz',IO[o]['size'],IN[nn]['size'])
    for k,v in d: print('  DIFF',k,v)
