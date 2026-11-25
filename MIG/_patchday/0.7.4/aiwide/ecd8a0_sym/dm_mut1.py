import sys
off,delta,sec=int(sys.argv[1],16),int(sys.argv[2]),sys.argv[3]
sys.argv=['x','9',sec,'x']
import dm_dis
c=bytearray(dm_dis.I['n'].code(*dm_dis.F['n'])); p=off-dm_dis.F['n'][0]
c[p]=(c[p]+delta)&0xff if delta!=999 else c[p]^1
dm_dis.D['n']=list(dm_dis.md.disasm(bytes(c),dm_dis.B+dm_dis.F['n'][0]))
from dm_sym import *
exec(open('dm_run.py',encoding='utf-8').read().split("from dm_sym import *")[1])
