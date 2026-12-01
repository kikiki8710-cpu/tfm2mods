"""공식 프레임→표시값·자산·실제 화면·장단기 성능 근거를 함께 확인한다."""
from pathlib import Path
from PIL import Image
import json,gzip,hashlib,statistics,re
r=Path(__file__).resolve().parents[1]
def load(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
capture=load('native_combat_ui_capture.json');export=load('combat_ui_export_validation.json');assets=load('combat_ui_assets_validation.json');pixel=load('native_hud_pipeline_validation.json')
manifest=json.loads((r/'_cache/replay_v4/manifest.json').read_text('utf-8'));resource=json.loads((r/'_cache/combat_ui/manifest.json').read_text('utf-8'))
assert export['frames']==40988 and export['기존9열players점수SHA256']=='b5eb4a5149ea39dc3555b957ebe4d84054e6a4004982f2260bdd786aff05bb9c'and export['전체상태투사체SHA256']=='a77333992009f6bbfb0a6a73c2703c4350123807de1b5dd8bd53ff472112863a'
assert export['goldCheck']['killDifferenceEqualsScore']==40988 and not assets['missing']
assert len(capture['views'])==9 and len(capture['toggles'])==6
assert capture['cc']['near']['labelInstances']>0 and capture['cc']['far']['labelInstances']==0
assert capture['shield']['shield']>0 and capture['objective']['audit']['content']['feed'][0]['tick']>0
assert all(c['changedBytes']==0 for c in pixel['cases'])
def seconds(t):return min(65535,(t+59)//60)
chunks={};angles=[];checked_cards=0
for view in capture['views']:
 tick=view['tick'];index=tick//600
 if index not in chunks:chunks[index]=json.loads(gzip.decompress((r/f'_cache/replay_v4/chunks/{index:04}.json.gz').read_bytes()))
 frame=chunks[index][tick%600];ui=frame['ui'];content=view['audit']['content'];assert content['kill_diff']==ui['scoreDiff'][0]==frame['kills'][0]-frame['kills'][1]
 gold=[sum(p[5]for p in ui['players']if p[2]==team)for team in [0,1]];assert content['gold_diff']==gold[0]-gold[1]
 entities={e[0]:e for e in frame['entities']}
 for p in ui['players']:
  card=content['players'][p[2]][p[3]];assert [card[k]for k in ['level','alive','respawn','k','d','a']]==[p[4],bool(p[6]),seconds(p[7]),p[8],p[9],p[10]]
  assert card['cooldowns']==[seconds(v)for v in p[13:16]]
  keys=manifest['itemSets'][str(p[11])];icons=[resource['icons'].get(k,0)for k in keys[:6]];assert card['items']==icons+[0]*(6-len(icons))
  e=entities.get(p[1]);hp=e[3]if e else 0;shield=e[8]if e else 0;maximum=max(1,e[4]+shield if e else 1)
  assert abs(card['hp']-int(hp/maximum*1000))<=1 and abs(card['shield']-int(shield/maximum*1000))<=1;checked_cards+=1
 towers=[sum(e[6]!=0 and e[3]>0 and e[5]==team and manifest['catalog'][str(e[0])]['kind']=='tower'for e in frame['entities'])for team in [0,1]];assert content['towers']==towers
 angles+=view['audit']['nominalPanelFontDegrees'];assert all(a>=1 for a in angles)
 assert view['audit']['dotInstances']==sum(e[6]!=0 and e[3]>0 for e in frame['entities'])
 path=r/f'_tmp/shots/native_combat_t{tick}_{view["view"]}.png';im=Image.open(path);assert im.size==(1800,1200)
for name in ['native_combat_hud_t1800','native_combat_hud_t24600','native_combat_hud_t39600','native_combat_panel_team0','native_combat_panel_team1','native_combat_minimap_close','native_combat_overhead_cc','native_combat_shield','native_combat_objective_event']:
 assert Image.open(r/f'_tmp/shots/{name}.png').size==(1800,1200)
def perf_summary(d):
 samples=[s for s in d['samples']if s['elapsed_seconds']>=5];profiles=d['profile']
 assert d['pair']and d['projectiles']and not d['syncHud']and d['MSAA']==4 and d['renderSize']==[2285,2464]
 assert all(p['sizes']['runtimeChunkDecodes']==p['sizes']['cpuMipBuildsSinceSceneStart']==0 and p['atlasUploads']==1 for p in profiles)
 assert len({p['batchSorts']for p in profiles})==1
 return {'elapsed':d['elapsed'],'frames':d['frames'],'averageFPS':d['frames']/d['elapsed'],'CPUmeanMs':statistics.mean(s['cpu_mean_ms']for s in samples),'CPUintervalP95MaxMs':max(s['cpu_p95_ms']for s in samples),'GPUdrawMeanMs':statistics.mean(s['gpu_mean_ms']for s in samples if s['gpu_mean_ms']is not None),'CPUover8_33ms':d['cpuOver8_33ms'],'CPUoverBudgetFraction':d['cpuOver8_33ms']/d['frames'],'warmPrivateIncreaseBytes':d['warmPrivateIncreaseBytes'],'warmPrivateRangeBytes':[min(s['private_bytes']for s in d['samples']if s['elapsed_seconds']>=30),max(s['private_bytes']for s in d['samples']if s['elapsed_seconds']>=30)]if d['elapsed']>30 else None,'GPU범위':'draw+resolve만'}
long=load('native_perf_combat_ui600.json');short=load('native_perf_combat_ui25.json');long_summary=perf_summary(long);short_summary=perf_summary(short)
assert long['elapsed']>=600 and long_summary['averageFPS']>=119 and short['elapsed']>=25 and short_summary['averageFPS']>=119
assert short['sizes']['combatInstancesAndCapacity']
for p in short['profile']:
 assert all(size<=capacity for size,capacity in p['sizes']['combatInstancesAndCapacity'])
assert len({tuple(v[1]for v in p['sizes']['combatInstancesAndCapacity'])for p in short['profile']})==1
sha=hashlib.sha256((r/'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest();assert sha==load('native_perf_combat_ui25_conditions.json')['SHA256']
long_sha=load('native_perf_combat_ui600_conditions.json')['SHA256'];assert hashlib.sha256((r/'_tmp/native_viewer_combat_ui_soak.exe').read_bytes()).hexdigest()==long_sha
result={'검증':'공식 수치90선수카드·9시점·실제CC/보호막/목표·6토글·장단기 검사 완료','카드대조수':checked_cards,'패널기준글자최소각도':min(angles),'기존상태해시':export['기존9열players점수SHA256'],'투사체포함해시':export['전체상태투사체SHA256'],'장기600초':long_summary,'최종25초':short_summary,'장기실행파일SHA256':long_sha,'장기후변경':'이동기 불가 표기/CC글자폭, 원본킬tick과관측프레임의경계, UI고정용량진단만 보완. 최종본25초와캡처/순수검사재확인.','UI고정용량':short['sizes']['combatInstancesAndCapacity'],'HUD3사례GPU픽셀차':0,'GPU한계':'draw/resolve 계측이며 HUD GPU mip·합성기 전체 GPU시간과 같지 않음.','실기기':'수정본 OpenXR120fps 사용자 확인 전 미검증','조작':'변경 없음','목표사건':'실제 존재→부재 전환의 파생 판정. 처치자/보상 만들지 않음.','SHA256':sha}
(r/'_tmp/logs/native_combat_ui_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8');print(json.dumps(result,ensure_ascii=False))
s=(r/'_tmp/promote_native_bullet_art.ps1').read_text('utf-8-sig').replace('native_bullet_art_final.json','native_combat_ui_final.json').replace('native_viewer_before_bullet_art.exe','native_viewer_before_combat_ui.exe').replace('native_bullet_art_promotion.json','native_combat_ui_promotion.json')
s,n=re.subn(r"if\(\$oldHash -ne '[a-f0-9]{64}'\)","if($oldHash -ne 'c57b4e223140bb80369efd1baba406439b4f47e50c4e5d5ece74e9a21682362d')",s);assert n==1;s=s.replace('예상 지형 수정본','예상 투사체 그림 수정본')
settings='''
# 새 실행 파일 반영 뒤 설정만 원자적으로 추가한다. 기존 품질값은 그대로 읽어 보존한다.
$configPath=Join-Path $taskRoot 'viewer.toml'
$config=[IO.File]::ReadAllText($configPath)
foreach($key in @('ui_top','ui_kill_log','ui_player_panels','ui_overhead','ui_minimap','ui_events')){if($config -notmatch ('(?m)^\\s*'+$key+'\\s*=')){$config+="`r`n$key = true"}}
$pendingConfig=Join-Path $taskRoot '_tmp\\viewer_combat_ui_pending.toml'
[IO.File]::WriteAllText($pendingConfig,$config+"`r`n",(New-Object Text.UTF8Encoding($false)))
[IO.File]::Replace($pendingConfig,$configPath,(Join-Path $taskRoot '_tmp\\viewer_before_combat_ui.toml'))
Write-Output '전투 UI 토글6개 원자 반영 완료 · 기존 품질값 보존'
'''
(r/'_tmp/promote_native_combat_ui.ps1').write_text(s+settings,'utf-8-sig')
