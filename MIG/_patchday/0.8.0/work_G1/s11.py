import sys;sys.path.insert(0,'.')
from pd import *
pairs=[('MOBATICK',0x1ba2ab0,0x1c0da30),('SERPEN',0x1b63c70,0x1bc94f0),('DMGB',0x1b66ac0,0x1bcbc90),('DMGA',0x1ca5de0,0x1f41cc0),('RENDER_STEP',0x98bcb0,0xd2f130),('LAUNCHER',0x1ff3220,0x15b71b0),('RUNNER_CTOR',0x1ff4a60,0x15b8a00),('KEYRES',0x2f1d7a0,0x26bb670)]
for n,o,nn in pairs:
    r,p,s=posdiff(o,nn)
    print('=====',n,'ratio %.3f'%r)
    for k,v in sorted(p.items(),key=lambda t:(t[0][0],int(t[0][1],16))): print('  DIFF',k,v)
    ss=sorted(s.items(),key=lambda t:(t[0][0],int(t[0][1],16)))
    print('  same(non-rsp/rbp):', [(a,b,c) for (a,b),c in ss if a not in ('rsp','rbp')][:120])
