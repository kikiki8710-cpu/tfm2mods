from pathlib import Path
from PIL import Image
import json,hashlib,re
r=Path(__file__).resolve().parent.parent
def load(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
def text(n):
 b=(r/'_tmp/logs'/n).read_bytes();return b.decode('utf-16'if b[:2]in(b'\xff\xfe',b'\xfe\xff')else'utf-8-sig')
q=load('native_quality_metrics.json');d=load('native_viewer_desktop.json');g=load('native_viewer_geometry.json');v=load('native_visual_validation.json')
assert q['검증']==g['검증']==v['검증']=='통과'
assert q['reports'][0]['resolution']==[1632,1760] and q['reports'][1]['resolution']==[2285,2464]
assert [a['samples']for a in q['reports']]==[1,4] and q['hudResolution']==[2048,640]
assert q['측정']['2차차분감소율']>0 and q['headTranslationStepMm']==1.5
assert len(q['rotations'])==4 and all(a['depth']['difference']>30 and a['maxBarAngleDeg']<.01 and all(f['footError']<1e-5 for f in a['feet'])for a in q['rotations'])
assert d['resizeValidated'] and d['controlsValidated'] and d['frames']>100
assert v['안내10초후접기'] and v['조절표시2초후접기'] and v['원본전용']
assert all(a['screenHeightRatio']>1 and a['on']['footError']<1e-5 for a in g['pitch'])
tests=text('native_quality_grab_tests.txt');counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed',tests);assert counts==['4','16']
assert 'Finished `release`'in text('native_quality_grab_build.txt')
shots=['native_quality_eye_compare.png','native_quality_detail_compare.png','native_table_yaw_compare.png']+[f'native_table_yaw_{a}.png'for a in [0,90,180,270]]
for name in shots:
 with Image.open(r/'_tmp/shots'/name)as im:im.verify()
exe=r/'native/target_next/release/tfm2_vr_viewer.exe'
result={'검증':'통과','후보':str(exe),'SHA256':hashlib.sha256(exe.read_bytes()).hexdigest(),'순수검사':sum(map(int,counts)),'일반창':{'프레임':d['frames'],'리사이즈':d['resizeCount']},'화질':q['측정'],'회전검증':q['rotations'],'전후캡처':shots,'실기기':'이번 화질·잡기 수정본 --session 미실행 · 컨트롤러/진동/120fps 미검증','10분':'이전1차본 결과 유지, 이번 수정본 미검증'}
(r/'_tmp/logs/native_quality_grab_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps({k:result[k]for k in ['검증','SHA256','순수검사','일반창','실기기']},ensure_ascii=False))
