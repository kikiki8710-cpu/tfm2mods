from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,hashlib,statistics,re
r=Path(__file__).resolve().parents[1]
def load(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
capture=load('native_bullet_art_capture.json');classification=load('projectile_cooldown_classification.json');audit=load('projectile_art_champions_audit.json');perf=load('native_perf_bullet_art.json')
assert classification['frames']==40988 and len(audit['champions'])==72
expected={'soldier_attack':'sprite/bullet','gunner_attack':'sprite/gunner_bullet','archer_attack':'sprite/arrow'}
for c in capture['cases']:
 f=c['flight'];assert c['visibleProjectilePixels']>0
 if c['label']in expected:assert f['sourceKey']==expected[c['label']]and f['category']==1
 elif c['label']=='soldier_ult':assert f['tag']=='ult_projectile'and f['category']==4
 else:assert f['fallbackGlow']and f['sourceKey']is None and f['category']==0
assert len(capture['cases'])==5
assert perf['elapsed']>=25 and perf['frames']>=2900 and perf['pair']and perf['MSAA']==4
assert perf['renderSize']==[2285,2464]and not perf['syncHud']and perf['projectiles']
assert all(p['sizes']['runtimeChunkDecodes']==p['sizes']['cpuMipBuildsSinceSceneStart']==0 and p['atlasUploads']==1 for p in perf['profile'])
font=ImageFont.truetype('C:/Windows/Fonts/malgun.ttf',26)
images=[Image.open(r/f'_tmp/shots/native_bullet_{name}_only.png').convert('RGB')for name in ['soldier_attack','soldier_ult']]
canvas=Image.new('RGB',(1600,650),(15,25,29));draw=ImageDraw.Draw(canvas)
for i,(im,title)in enumerate(zip(images,['소총수 일반 · sprite/bullet','소총수 궁극기 · ult_projectile'])):
 # 같은 카메라 거리와 원본 크기. 표시용 캔버스만 같은 비율로 축소한다.
 im=im.resize((800,600),Image.Resampling.NEAREST);canvas.paste(im,(i*800,50));draw.text((i*800+15,8),title,font=font,fill='white')
canvas.save(r/'_tmp/shots/native_bullet_soldier_attack_ult_compare.png')
ss=perf['samples'];summary={'elapsed':perf['elapsed'],'frames':perf['frames'],'cpuMeanMs':statistics.mean(s['cpu_mean_ms']for s in ss),'cpuIntervalP95MaxMs':max(s['cpu_p95_ms']for s in ss),'gpuDrawMeanMs':statistics.mean(s['gpu_mean_ms']for s in ss if s['gpu_mean_ms']is not None),'cpuOverBudgetFrames':perf['cpuOver8_33ms']}
result={'검증':'원본 그림 연결·5사례 렌더·전체 상태 불변·단축 성능 검사 완료','전체상태투사체SHA256':classification['기존전체상태투사체SHA256'],'그림검사':capture,'전체챔피언수':72,'종전스킬궁대체챔피언수':8,'종류판정':'공식 쿨다운 근거의 추정, 미확정은 팀색 빛','performance':summary,'실기기':'미검증','조작':'변경 없음','SHA256':hashlib.sha256((r/'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest()}
conditions=load('native_bullet_art_perf_conditions.json');assert result['SHA256']==conditions['SHA256']
(r/'_tmp/logs/native_bullet_art_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8');print(json.dumps({'검증':result['검증'],'performance':summary,'SHA256':result['SHA256']},ensure_ascii=False))
s=(r/'_tmp/promote_native_closed_terrain.ps1').read_text('utf-8-sig').replace('native_terrain_closed_final.json','native_bullet_art_final.json').replace('native_viewer_before_closed_terrain.exe','native_viewer_before_bullet_art.exe').replace('native_terrain_closed_promotion.json','native_bullet_art_promotion.json')
s,n=re.subn(r"if\(\$oldHash -ne '[a-f0-9]{64}'\)","if($oldHash -ne 'd3b8e287355334c05c34322a03a4228c2a4a29716c48145d4e8dcd150364bcb7')",s);assert n==1
s=s.replace('예상 성능 수정본','예상 지형 수정본');(r/'_tmp/promote_native_bullet_art.ps1').write_text(s,'utf-8-sig')
