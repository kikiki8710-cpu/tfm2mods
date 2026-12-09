import sys,io,re
sys.stdout=io.TextIOWrapper(sys.stdout.buffer,encoding='utf-8')
from util import *
from dm import peer
for o in (0x3a5c100,0x3a5d7a0,0x3a5f3c0,0x3a637a0):
    n,how=peer(o); print(info('o',o),'->',hex(n) if n else None,how)
    print(dis(O,o,12)); 
    if n: print('  NEW'); print(dis(N,n,12))
