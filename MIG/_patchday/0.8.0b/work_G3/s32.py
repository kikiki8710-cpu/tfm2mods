from h import *
for name,f in (('IMG_COLOR',0x2a67970),('ANIM_GET',0x2622f0),('ASSET_GET',0x158fa0),('NAME_GET',0x2145b90),('SPRITE_CALC',0x214b060),('ILLUST_GET',0x2125460),('IMG_BUILD',0x1c9710),('SUBMIT',0x1c7f70)):
    V=slotvote(f)
    print(name,hex(f),[(hex(k) if isinstance(k,int) else k,v) for k,v in V.most_common(5)])
a=calls_in(O,0x20e5640,2997); b=calls_in(N,0x28604b0,2997)
print(len(a),len(b))
for (sa,ta),(sb,tb) in zip(a,b):
    if ta in (0x2a67970,0x2622f0,0x158fa0): print('CARD_DRAW +%x old %x -> new %x'%(sa-0x20e5640,ta,tb))
