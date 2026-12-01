from pathlib import Path
from PIL import Image,ImageChops
import json,hashlib,re,statistics
r=Path(__file__).resolve().parent.parent
def load(name):return json.loads((r/'_tmp/logs'/name).read_text(encoding='utf-8-sig'))
comparison=load('native_replay_browser_comparison.json');geometry=load('native_viewer_geometry.json');desktop=load('native_viewer_desktop.json');soak=load('native_viewer_soak.json');offscreen=load('native_viewer_offscreen.json');browser_pitch=load('sprite_pitch_browser.json')
assert comparison['검증']==geometry['검증']==browser_pitch['검증']=='통과'
assert [(s['tick'],s['score'],s['units']) for s in comparison['reports']]==[(1800,[0,0],67),(24600,[11,7],74),(40987,[26,7],63)]
assert max(s['maxWorldError'] for s in comparison['reports'])<1e-5
assert all(s['maxRawError']==0 for s in comparison['reports'])
assert geometry['terrainTransformChanged'] is False and geometry['stereoUsesOneHeadCenter'] is True
assert geometry['depth']['difference']>30 and geometry['depth']['depthWrite'] is True
assert geometry['bush']['contribution']>20 and geometry['bush']['depthWrite'] is False
assert all(p['screenHeightRatio']>1 and p['on']['footError']<1e-5 for p in geometry['pitch'])
assert desktop['resizeValidated'] and desktop['controlsValidated'] and desktop['resizeCount']>0 and desktop['frames']>100
assert soak['elapsed']>=600 and soak['frames']>40000 and soak['warmPrivateIncreaseBytes']<=0
assert offscreen['원본전용'] and all(p['drawCalls']<=15 for p in offscreen['reports'])
assert len(browser_pitch['reports'])==5 and browser_pitch['continuity']['maxYawStep']<0.9
warm=[s for s in soak['samples'] if s['elapsed_seconds']>=30]
left=Image.open(r/'_tmp/shots/native_viewer_stereo_left.png').convert('RGB');right=Image.open(r/'_tmp/shots/native_viewer_stereo_right.png').convert('RGB');assert left.size==right.size==(1600,1100) and ImageChops.difference(left,right).getbbox()
shots=[]
for name in ['native_viewer_front.png','native_viewer_left60.png','native_viewer_right60.png','native_viewer_top.png','native_viewer_t1800.png','native_viewer_end.png','native_depth_covered.png','native_depth_revealed.png','native_bush_visibility.png']+[f'native_pitch_e{e}_compare.png' for e in [10,30,45,60,80]]:
 p=r/'_tmp/shots'/name;im=Image.open(p);im.verify();shots.append(name)
exe=r/'native/target/release/tfm2_vr_viewer.exe'
def text(path):
 b=path.read_bytes();return b.decode('utf-16' if b[:2] in (b'\xff\xfe',b'\xfe\xff') else 'utf-8-sig')
tests=text(r/'_tmp/logs/native_viewer_tests.txt');assert '4 passed; 0 failed' in tests and '3 passed; 0 failed' in tests
build=text(r/'_tmp/logs/native_viewer_build.txt');assert 'Finished `release`' in build and 'error[' not in build
assert '--session' in text(r/'native/run_viewer.bat') and '--desktop' in text(r/'native/run_desktop.bat')
source=(r/'native/src/viewer.rs').read_text('utf-8');assert 'Arc<dyn source::FrameSource>' in source
assert all('include_bytes!' not in p.read_text('utf-8') for p in (r/'native/src/viewer').glob('*.rs'))
report={'검증':'통과','실행파일':str(exe),'SHA256':hashlib.sha256(exe.read_bytes()).hexdigest(),'원본전용':True,'한눈drawCalls':15,'동일시각비교':comparison['reports'],'기울임':geometry['pitch'],'벽가림':geometry['depth'],'부쉬':geometry['bush'],'지형변환불변':True,'양안PNG차이확인':True,'일반창':{'프레임':desktop['frames'],'리사이즈':desktop['resizeCount'],'측정':desktop['samples']},'10분재생':{'실제초':soak['elapsed'],'프레임':soak['frames'],'warmPrivate순변화B':soak['warmPrivateIncreaseBytes'],'warmPrivate범위B':[min(s['private_bytes']for s in warm),max(s['private_bytes']for s in warm)],'5초구간CPU평균중앙값ms':statistics.median(s['cpu_mean_ms']for s in warm),'5초구간GPU평균중앙값ms':statistics.median(s['gpu_mean_ms']for s in warm if s['gpu_mean_ms']is not None)},'순수단위검사':7,'확인그림':shots,'실행한뷰어모드':['--offscreen','--desktop'],'실기기':'뷰어 --session 미실행 · 표시/컨트롤러/READY복귀/120Hz 미검증'}
(r/'_tmp/logs/native_viewer_validation.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps({k:report[k]for k in ['검증','SHA256','한눈drawCalls','10분재생','실기기']},ensure_ascii=False))
