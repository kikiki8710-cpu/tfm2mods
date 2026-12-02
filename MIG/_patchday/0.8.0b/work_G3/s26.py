from h import *
for name,f in (('CLONE',0x21e78a0),('DROP_PLAN',0x364880),('RESPONSE',0x2728a40),('INSERT',0xbafe90),('DROP_MAP',0x352620),('SEND',0x2277890),('BUILD',0x27d07f0),('DD_SETOPT',0x217080)):
    V=slotvote(f)
    print(name,hex(f),[(hex(k) if isinstance(k,int) else k,v) for k,v in V.most_common(6)])
