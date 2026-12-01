from pathlib import Path
from PIL import Image
from collections import Counter
import json
root=Path(__file__).resolve().parents[1]
folder=root/'_cache/generated'
image=Image.open(folder/'wall_side_v1.png').convert('RGB').resize((64,64),Image.Resampling.NEAREST)
reference=[]
for name in ['wall_front_reference.png','wall_cap_reference.png']:
    reference.extend(p[:3] for p in Image.open(root/'_cache/terrain'/name).convert('RGBA').getdata() if p[3]>32)
colors=[c for c,n in Counter(reference).most_common(24)]
palette=Image.new('P',(1,1));raw=[v for c in colors for v in c];palette.putpalette((raw+[0]*768)[:768])
image=image.quantize(palette=palette,dither=Image.Dither.NONE).convert('RGB')
# 반복 경계 픽셀을 같은 팔레트 색으로 맞춘다. 블러·보간 없이 이음매를 닫는다.
nearest=lambda c:min(colors,key=lambda x:sum((x[i]-c[i])**2 for i in range(3)))
for y in range(64):
    a,b=image.getpixel((0,y)),image.getpixel((63,y));c=nearest(tuple((a[i]+b[i])//2 for i in range(3)));image.putpixel((0,y),c);image.putpixel((63,y),c)
for x in range(64):
    a,b=image.getpixel((x,0)),image.getpixel((x,63));c=nearest(tuple((a[i]+b[i])//2 for i in range(3)));image.putpixel((x,0),c);image.putpixel((x,63),c)
image.save(folder/'wall_side_v1_tile.png')
report={'입력':'wall_side_v1.png','출력':'wall_side_v1_tile.png','크기':[64,64],'팔레트색':len(colors),'축소':'nearest','반복경계':'일치','용도':'3D 벽 옆면만, 윗면은 원본 캡 유지'}
(folder/'wall_side_v1_processing.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(report,ensure_ascii=False))
