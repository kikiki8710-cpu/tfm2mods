"""이번 경기의 공식 쿨다운 슬롯 관측과 원본 i18n 용어를 UI에 연결한다."""
from pathlib import Path
import json,gzip
r=Path(__file__).resolve().parents[1];root=r/'_cache/combat_ui';manifest=json.loads((root/'manifest.json').read_text('utf-8'));roster=json.loads((r/'_cache/replay_v4/manifest.json').read_text('utf-8'))['roster'];text=json.loads((r/'_cache/config/text/champion.i18n').read_text('utf-8-sig'))['ko']
maximum=[[[0]*3 for _ in range(5)]for _ in range(2)]
for path in sorted((r/'_cache/replay_v4/chunks').glob('*.gz')):
 for f in json.loads(gzip.decompress(path.read_bytes())):
  for p in f['ui']['players']:
   for slot,value in enumerate(p[13:16]):maximum[p[2]][p[3]][slot]=max(maximum[p[2]][p[3]][slot],value)
masks=[[sum((1<<slot)for slot,v in enumerate(cd)if v>0)for cd in team]for team in maximum]
manifest['cooldownMasks']=masks;manifest['cooldownLabels']=[text['stat']['skill1'],text['stat']['skill2'],text['stat']['ult']]
manifest['cooldownNames']=[[ [text['skill_name'][name][key]for key in ['skill1','skill2','ult']]for name in team]for team in roster]
(root/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False),'utf-8')
(r/'_tmp/logs/ui_layout_cooldown_resources.json').write_text(json.dumps({'검증':'공식 API 슬롯 관측·원본 용어 연결 완료','maximumRemainingTicks':maximum,'masks':masks,'labels':manifest['cooldownLabels'],'names':manifest['cooldownNames'],'한계':'이번 저장 경기에서 양수 쿨다운이 관측된 슬롯만 표시한다. 관측 없음 자체가 원본 능력의 부재를 증명하지는 않는다.'},ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({'슬롯마스크':masks,'원본용어':manifest['cooldownLabels']},ensure_ascii=False))
