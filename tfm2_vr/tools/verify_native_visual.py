from pathlib import Path
from PIL import Image
import json,hashlib
r=Path(__file__).resolve().parent.parent
def load(name):return json.loads((r/'_tmp/logs'/name).read_text('utf-8-sig'))
def text(name):
 b=(r/'_tmp/logs'/name).read_bytes()
 return b.decode('utf-16' if b[:2] in (b'\xff\xfe',b'\xfe\xff') else 'utf-8-sig')
v=load('native_visual_validation.json');d=load('native_viewer_desktop.json');g=load('native_viewer_geometry.json');c=load('native_replay_browser_comparison.json')
assert v['검증']==g['검증']==c['검증']=='통과' and v['원본전용']
assert all(a['max_foot_residual_px']<=.5 for a in v['동작별고정피벗'])
assert max(a['measure']['footError'] for a in v['챔피언발'])<1e-5
assert {'gunner','dual_blader'}<={a['name'] for a in v['챔피언발']}
assert max(a['maxScreenAngleDeg'] for a in v['체력바화면수평'])<.01
assert [(a['name'],a['intro'],a['adjustment'],a['opaqueRows'])for a in v['HUD']]==[('default',False,False,176),('intro',True,False,232),('adjustment',False,True,208)]
assert v['안내10초후접기'] and v['조절표시2초후접기']
assert v['맵크기m']==[2.4,2.04] and v['테이블크기m']==[2.52,2.16]
assert d['controlsValidated'] and d['resizeValidated'] and d['resizeCount']>0 and d['frames']>100
assert all(a['maxRawError']==0 and a['maxWorldError']<1e-5 for a in c['reports'])
assert g['depth']['difference']>30 and g['bush']['contribution']>20 and not g['terrainTransformChanged']
assert all(a['on']['footError']<1e-5 and a['screenHeightRatio']>1 for a in g['pitch'])
tests=text('native_visual_next_tests.txt');assert tests.count('4 passed; 0 failed')==2
assert 'Finished `release`' in text('native_visual_next_build.txt')
shots=[f'native_visual_{n}_compare.png'for n in ['wall','feet','feet_dual','health','hud','table']]
for n in shots+['native_visual_hud_default.png','native_visual_hud_intro.png','native_visual_hud_adjustment.png']:
 with Image.open(r/'_tmp/shots'/n) as im:im.verify()
exe=r/'native/target_next/release/tfm2_vr_viewer.exe'
v.update({'후보실행파일':str(exe),'SHA256':hashlib.sha256(exe.read_bytes()).hexdigest(),'순수검사':8,'일반창프레임':d['frames'],'리사이즈':d['resizeCount'],'원본상태비교':c['reports'],'전후캡처':shots,'10분검사':'이전 1차본 결과 유지, 이번 화면 수정본은 짧은 일반 창 검사 수행','실기기':'이번 화면 수정본 --session 미실행'})
(r/'_tmp/logs/native_visual_final.json').write_text(json.dumps(v,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps({k:v[k]for k in ['검증','SHA256','순수검사','일반창프레임','리사이즈','전후캡처','실기기']},ensure_ascii=False))
