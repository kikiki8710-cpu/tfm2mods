import sys; sys.path.insert(0,'.'); from h import *
ob=rd(O,0x218aca7-10,14); print('old ctx',ob.hex())
print('old hits',[hex(x) for x in findall(O,ob)], 'new hits',[hex(x+10) for x in findall(N,ob)])
print(rd(N,0x290fd15,4).hex())
for pat in (rd(O,0x218ace7,12),rd(O,0x218b081-13,15)):
    print(pat.hex(),'old',[hex(x) for x in findall(O,pat)],'new',[hex(x) for x in findall(N,pat)])
