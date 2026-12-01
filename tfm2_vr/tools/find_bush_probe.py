from pathlib import Path
from PIL import Image
import json
root=Path(__file__).resolve().parents[1]
image=Image.open(root/'_cache/assets/ingame/5v5/bush_5v5.png').convert('RGBA')
catalog={}
with (root/'_cache/replay/match.ndjson').open(encoding='utf-8') as f:
    for line in f:
        r=json.loads(line)
        if r['type']=='entity':catalog[r['id']]=r
        if r['type']!='frame' or r['tick']<2000:continue
        for row in r['entities']:
            meta=catalog[row[0]]
            if meta['kind']!='champion':continue
            x,y=round(row[1]/1000+160),round(row[2]/1000+160)
            if image.getpixel((x,y))[3]>150:
                probe={'tick':r['tick'],'id':row[0],'name':meta['name'],'pixel':[x,y],'position':[row[1],row[2]],'hp':row[3]}
                (root/'_tmp/logs/terrain_bush_probe.json').write_text(json.dumps(probe,ensure_ascii=False,indent=2),encoding='utf-8')
                print(json.dumps(probe,ensure_ascii=False));raise SystemExit(0)
raise SystemExit('부쉬 안 챔피언 표본 없음')
