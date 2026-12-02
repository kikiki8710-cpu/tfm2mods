import sys; sys.path.insert(0,'.'); sys.path.insert(0,'ct'); from h import *; from pd import posdiff
for nm,o,n in (('LIVEB',0x2287ae0,0x307bd20),('RPLY3',0x2095050,0x2813c60),('ORACLE',0x199bb30,0x1feba80)):
    r,p,s=posdiff(o,n)
    print('==',nm,'ratio %.3f'%r,'sz %d/%d'%(IO[o]['size'],IN[n]['size']),'head12','same' if rd(O,o,12)==rd(N,n,12) else 'DIFF')
    for k,v in sorted(p.items(),key=lambda t:int(t[0][1],16)):
        if k[0] in ('rsp','rbp','rbx') and int(k[1],16)>0x400: continue
        print('   ',k,v)
