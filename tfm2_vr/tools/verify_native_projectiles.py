from pathlib import Path
from PIL import Image
import json,hashlib,math,re
r=Path(__file__).resolve().parent.parent
def load(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
def text(n):
 b=(r/'_tmp/logs'/n).read_bytes();return b.decode('utf-16'if b[:2]in(b'\xff\xfe',b'\xfe\xff')else'utf-8-sig')
export=load('projectile_export_validation.json');capture=load('native_projectile_capture.json');v1=load('native_projectile_v1_data.json');v2=load('native_projectile_v2_data.json');desktop=load('native_viewer_desktop.json')
assert export['검증']==capture['검증']=='통과' and export['구신모든틱9열쿨다운점수일치']
assert v1['형식']==1 and v1['최대투사체']==0 and v2['형식']==2 and v2['최대투사체']==15 and v1['시점']==v2['시점']
assert capture['최대동시']==15
for shot in capture['reports']:
 assert len(shot['sourceRows'])==len(shot['flights'])==shot['renderedCount']
 for flight,row in zip(shot['flights'],shot['sourceRows']):
  assert flight['handle']==row[0] and flight['casterHandle']==row[3]+1 and flight['visual']=='추정' and flight['heightM']==.035
  if float(shot['time']).is_integer():assert max(abs(flight['position'][j]-row[j+1])for j in range(2))<1e-6
 for suffix in ['', '_without']:
  with Image.open(r/f"_tmp/shots/native_projectile_{shot['name']}{suffix}.png")as im:assert im.size==(1600,1100);im.verify()
assert all(s['changedPixels']>0 for s in capture['reports'])
assert any(f['fallbackGlow'] for s in capture['reports'] for f in s['flights'])
assert desktop['frames']>100 and desktop['resizeValidated'] and desktop['controlsValidated']
tests=text('native_projectile_tests.txt');assert re.findall(r'test result: ok\. (\d+) passed; 0 failed',tests)==['4','18']
assert 'Finished `release`' in text('native_projectile_build.txt')
exe=r/'native/target_next/release/tfm2_vr_viewer.exe'
result={'검증':'통과','SHA256':hashlib.sha256(exe.read_bytes()).hexdigest(),'순수검사':22,'v1호환':True,'최대투사체':15,'상태SHA256':export['전체기존상태SHA256'],'캡처':[{'name':a['name'],'time':a['time'],'count':a['renderedCount'],'changedPixels':a['changedPixels']}for a in capture['reports']],'일반창프레임':desktop['frames'],'그림과높이':'공식 API는 종류 미제공 · 시전자 자산 태그로 추정, 없으면 팀빛 · 높이0.035m 추정','실기기':'이번 투사체 수정본 미검증'}
(r/'_tmp/logs/native_projectile_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding='utf-8');print(json.dumps(result,ensure_ascii=False))
