from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,re,hashlib,statistics
r=Path(__file__).resolve().parents[1]
def read(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
c=read('native_ui_finish_capture.json');h=read('native_ui_finish_hud_validation.json')
assert len(c['views'])==9 and len(c['transformations'])==8
for v in c['views']+c['transformations']:
 a=v['audit'];assert all(x>=.1799 and y>=.0299 for x,y in a['panelClearanceMeters'])
 assert a['minimapFrontClearanceMeters']>=.0799 and min(a['nominalPanelFontDegrees'])>=1
assert h['전체캔버스비교']and all(x['changedBytes']==0 for x in h['cases'])
frozen=read('effect_demo_frozen_controls.json');assert all(hashlib.sha256((r/'native/src/viewer'/n).read_bytes()).hexdigest()==v for n,v in frozen.items())
before=Image.open(r/'_tmp/shots/native_ui_layout_t24600_front.png').convert('RGB');after=Image.open(r/'_tmp/shots/native_ui_finish_t24600_front.png').convert('RGB')
region=(700,435,1100,460)
def count(im):
 bg=im.getpixel((0,0));crop=im.crop(region);return sum(crop.getpixel((x,y))!=bg for y in range(crop.height)for x in range(crop.width))
assert count(before)==374 and count(after)==0
compare=Image.new('RGB',(1000,240),'#15232b');draw=ImageDraw.Draw(compare);font=ImageFont.truetype('C:/Windows/Fonts/malgun.ttf',22)
for i,(im,label)in enumerate([(before,'수정 전: 인접 패널 테두리374픽셀'),(after,'수정 후: 불필요한 선0픽셀')]):
 draw.text((20,10+i*120),label,font=font,fill='white');compare.paste(im.crop(region).resize((960,60),Image.Resampling.NEAREST),(20,48+i*120))
compare.save(r/'_tmp/shots/native_ui_finish_hud_bleed_compare.png')
b=(r/'_tmp/logs/ui_finish_tests.txt').read_bytes();t=b.decode('utf-16'if b.startswith(b'\xff\xfe')else'utf-8-sig');assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',t)))==31
p=read('native_perf_ui_finish25.json');samples=[s for s in p['samples']if s['elapsed_seconds']>=5]
assert p['elapsed']>=25 and p['frames']/p['elapsed']>=119
assert p['pair']and p['MSAA']==4 and p['renderSize']==[2285,2464]and not p['syncHud']
assert all(q['sizes']['runtimeChunkDecodes']==q['sizes']['cpuMipBuildsSinceSceneStart']==0 and q['atlasUploads']==1 for q in p['profile'])
sha=hashlib.sha256((r/'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest();assert sha==read('native_perf_ui_finish25_conditions.json')['SHA256']
result={'검증':'후속 UI3항목·31검사·9시점/8변환·HUD3사례·25초 부하 통과','SHA256':sha,'패널':'시선 평면과 평행, 피치 포함, 외곽18cm/상판3cm 유지','미니맵크기m':[.8,.68],'미니맵앞여백m':.08,'HUD선픽셀전후':[count(before),count(after)],'HUD선원인':'HUD UV의끝320행에서인접선수패널테두리누출. 내용높이로기하/UV동시자름. 초기조작안내는유지.','성능':{'elapsed':p['elapsed'],'frames':p['frames'],'averageFPS':p['frames']/p['elapsed'],'CPUmeanMs':statistics.mean(s['cpu_mean_ms']for s in samples),'CPUintervalP95MaxMs':max(s['cpu_p95_ms']for s in samples),'GPUdrawMeanMs':statistics.mean(s['gpu_mean_ms']for s in samples if s['gpu_mean_ms']is not None),'CPUover8_33ms':p['cpuOver8_33ms']},'조작':'5파일해시유지','실기기':'미검증'}
(r/'_tmp/logs/native_ui_finish_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8');print(json.dumps(result,ensure_ascii=False))
s=(r/'_tmp/promote_native_bullet_art.ps1').read_text('utf-8-sig').replace('native_bullet_art_final.json','native_ui_finish_final.json').replace('before_bullet_art','before_ui_finish').replace('native_bullet_art_promotion.json','native_ui_finish_promotion.json').replace('예상 지형 수정본','예상 UI 배치 수정본')
s,n=re.subn(r"if\(\$oldHash -ne '[a-f0-9]{64}'\)","if($oldHash -ne 'd7e96989a0193f83e4f6326eed6a7d465232223274db5b2ac026ed230f8143b0')",s);assert n==1
(r/'_tmp/promote_native_ui_finish.ps1').write_text(s,'utf-8-sig')
