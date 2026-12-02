import sys; sys.path.insert(0,'.'); sys.path.insert(0,'ct'); from h import *; from pd import posdiff
for nm,o,n in (('CSEND',0x207a8e0,0x27f7ad0),('CGATE',0x207e690,0x27fb880),('RUN',0x208f2a0,0x280db30),('REFRESH',0x2073be0,0x27f0dd0),('RPLY2',0x20a5e00,0x2820ce0),('COLLECT',0x2090e10,0x280f820),('RESULT',0x22862f0,0x307a1a0),('CTX_CLONE',0x2fa8c10,0x349ac30),('SREG',0x27d4390,0x2cb2c10),('WARN',0x2064140,0x27e1370),('HPUSH',0x1b67d10,0x19c12a0),('CTX_DROP',0x20452e0,0x27526d0),('TAKEOWN',0x207f9d0,0x27fdb90)):
    r,p,s=posdiff(o,n)
    print('==',nm,'ratio %.3f'%r, 'sz %d/%d'%(IO[o]['size'],IN[n]['size']), 'head12', 'same' if rd(O,o,12)==rd(N,n,12) else 'DIFF '+rd(N,n,12).hex())
    for k,v in sorted(p.items(),key=lambda t:int(t[0][1],16)):
        if k[0] in ('rsp','rbp') : continue
        print('   ',k,v)
