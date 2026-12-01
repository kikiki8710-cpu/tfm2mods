from pathlib import Path
from PIL import Image
import json,hashlib
r=Path(__file__).resolve().parents[1];o=r/'_cache/combat_ui';o.mkdir(exist_ok=True);idx=json.loads((r/'_cache/assets/bundle_index.json').read_text('utf-8'));entries=[]
with Path(idx['bundle']).open('rb')as f:
 for key,name in [('asset/base/setting/item_setting','item_setting.json'),('asset/base/aseprite_resources/ingame/item_icons_18x18#data','item_icons.json'),('asset/base/aseprite_resources/ingame/item_icons_18x18#sheet','item_icons.png')]:
  row=next(x for x in idx['rows']if x['key']==key);f.seek(row['offset']);data=f.read(row['length']);assert len(data)==row['length'];(o/name).write_bytes(data);entries.append({**row,'file':name,'sha256':hashlib.sha256(data).hexdigest()})
settings=json.loads((o/'item_setting.json').read_text('utf-8-sig'));rects=json.loads((o/'item_icons.json').read_text('utf-8'))['images'];sheet=Image.open(o/'item_icons.png').convert('RGBA');icons={};files=[]
(o/'items').mkdir(exist_ok=True)
for outer,setting in settings.items():
 if not isinstance(setting,dict)or'icon'not in setting:continue
 key=setting.get('key',outer);tag=setting['icon'];rect=rects[tag];x=round(rect['x']*sheet.width);y=round(rect['y']*sheet.height);w=round(rect['w']*sheet.width);h=round(rect['h']*sheet.height);assert w==h==18
 file='items/'+key+'.png';sheet.crop((x,y,x+w,y+h)).save(o/file);ident=len(files)+1;files.append(file);icons[outer]=ident;icons[key]=ident
roster=json.loads((r/'_cache/replay_v3/manifest.json').read_text('utf-8'))['roster'];names=json.loads((r/'_cache/effects/champion_names_ko.json').read_text('utf-8'))
needed=json.loads((r/'_tmp/logs/combat_ui_export_validation.json').read_text('utf-8'))['uniqueItemKeys'];missing=[key for key in needed if key not in icons];assert not missing,missing
manifest={'icons':icons,'files':files,'rosterNames':[[names.get(n,n)for n in team]for team in roster]};(o/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False),'utf-8')
(r/'_tmp/logs/combat_ui_assets_validation.json').write_text(json.dumps({'검증':'원본 아이템 아이콘 연결 통과','source':entries,'items':len(files),'replayItemKeys':len(needed),'missing':missing,'rosterNames':manifest['rosterNames']},ensure_ascii=False,indent=2),'utf-8');print(json.dumps({'검증':'통과','아이템':len(files),'경기아이템':len(needed),'누락':missing},ensure_ascii=False))
