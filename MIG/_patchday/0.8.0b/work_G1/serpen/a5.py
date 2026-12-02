from fp import *
T={'SERPEN':0x1b63c70,'MOBATICK':0x1ba2ab0,'SPAWN0':0x861e70,'SPAWN1':0x861130,'LAUNCHER':0x1ff3220,'RENDER_STEP':0x98bcb0,'RUNNER':0x1ff4a60,'DMGA':0x1ca5de0,'DMGB':0x1b66ac0,'KEYRES':0x2f1d7a0,'ARG_STR':0x1cf7cd0,'UILOADER':0x3bfc60,'UIPARSER':0x1f0020,'UIALLOC':0x3babbf0}
OLD={'SERPEN':0x1be5aa0,'MOBATICK':0x1c1ca30,'SPAWN0':0xb85330,'SPAWN1':0xb84490,'LAUNCHER':0x19a3370,'RENDER_STEP':0xd24e80,'RUNNER':0x19a4aa0,'DMGA':0x1be1110,'DMGB':0x19e46d0,'KEYRES':0x238b840,'ARG_STR':0x1d9e400,'UILOADER':0x3b4100,'UIPARSER':0x1fedb0,'UIALLOC':0x366b180}
for k,v in T.items():
    o=OLD[k]; print(k.ljust(12), hex(v).ljust(10), rd(N,v,20).hex(' '), '| old', rd(O,o,20).hex(' '), 'SAME12' if rd(N,v,12)==rd(O,o,12) else 'DIFF12', IN[v]['size'], IO[o]['size'])
