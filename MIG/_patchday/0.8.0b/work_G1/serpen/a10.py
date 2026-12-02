from fp import *
for nm,o in (('worldinit',0x1bb7920),('seedctor',0x19b2bf0)):
    g=GM.get(o); c=cand(o,4); print(nm,hex(o),IO.get(o,{}).get('size'),'GM',hex(g) if g else None,c)
