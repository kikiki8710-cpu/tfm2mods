from pathlib import Path
import json,statistics
r=Path(__file__).resolve().parent.parent
def load(n):return json.loads((r/'_tmp/logs'/n).read_text('utf-8-sig'))
b=load('native_perf_before600.json');a=load('native_perf_after600.json');pixel=load('native_hud_pipeline_validation.json');conditions=load('native_perf_long_conditions.json')
assert 525<=b['elapsed']<600 and a['elapsed']>=600
assert b['syncHud'] and not a['syncHud'] and b['pair'] and a['pair']
assert b['renderSize']==a['renderSize']==[2285,2464] and b['MSAA']==a['MSAA']==4
assert b['renderScale']==a['renderScale'] and abs(a['renderScale']-1.4)<1e-6 and b['projectiles'] and a['projectiles']
common=min(b['elapsed'],a['elapsed'])
def summarize(d):
 ps=[p for p in d['profile']if 30<=p['elapsed']<=common and p['frames']>100]
 ss=[s for s in d['samples']if 30<=s['elapsed_seconds']<=common]
 means=[sum(p['phases'][i]['ms']['mean']*p['frames']for p in ps)/sum(p['frames']for p in ps)for i in range(20)]
 assert all(p['sizes']['runtimeChunkDecodes']==p['sizes']['cpuMipBuildsSinceSceneStart']==0 and p['atlasUploads']==1 for p in ps)
 assert len({p['batchSorts']for p in ps})==1
 assert len({p['sizes']['rowsCapacity']for p in ps})==len({p['sizes']['projectileCapacity']for p in ps})==1
 return {'실제재생초':d['elapsed'],'실제프레임':d['frames'],'공통비교구간초':[30,common],'CPU평균ms':statistics.mean(s['cpu_mean_ms']for s in ss),'CPU5초구간p95최대ms':max(s['cpu_p95_ms']for s in ss),'GPUdraw평균ms':statistics.mean(s['gpu_mean_ms']for s in ss if s['gpu_mean_ms']is not None),'HUD메인평균ms':means[10],'Scene평균ms':means[5],'투사체평균ms':means[2],'HUD그리기평균ms':means[6],'HUD팩평균ms':means[7],'HUD전송평균ms':means[8],'warmPrivate순변화B':ss[-1]['private_bytes']-ss[0]['private_bytes'],'warmPrivate범위B':[min(s['private_bytes']for s in ss),max(s['private_bytes']for s in ss)],'8_33ms초과전체기록':d['cpuOver8_33ms'],'runtimeChunkDecodes':0,'cpuMipBuilds':0,'atlasUploads':1,'batchSorts':ps[-1]['batchSorts'],'마지막고정용량':d['sizes'],'보관진단구간수':len(d['profile']),'전체수정본warmPrivate순변화':d['warmPrivateIncreaseBytes']}
before=summarize(b);after=summarize(a)
assert after['CPU평균ms']<before['CPU평균ms']*.8 and after['HUD메인평균ms']<before['HUD메인평균ms']*.1
assert after['CPU5초구간p95최대ms']<1000/120 and all(c['changedBytes']==0 for c in pixel['cases'])
result={'검증':'통과','기준검사종료':'Claude가 사용자 종료 요청 중 검사창을 혼동해 닫음 · 크래시 아님 · 기준은600초미완주','비교':'공통30초 이후~530.59초 구간 · 수정본은별도로600초완주','전':before,'후':after,'원인':'2048x640 HUD의 동기GDI그리기/복사·프리멀티팩/전체전송이 재생중주기CPU스파이크를만듦. 투사체제거대조에서도재현. GPUdraw비용과구분.','수정':'전용HUD준비스레드/최신요청합침/유한버퍼/표시값key/변경rect전송·mip유지','동기비동기GPU픽셀차':0,'고정검사실행파일SHA256':conditions['SHA256'],'메모리한계':'PrivateBytes소폭증가는있고진단보고이력은최대256구간까지의도적으로보관.세부증가원인을모두확정하지않았으나장면/투사체버퍼용량은고정.','GPU측정주의':'새수치는각눈draw+resolve만.이전수치는CPU준비/이미지대기가섞일수있어직접대등비교불가.','실기기':'수정본OpenXR세션/120fps는사용자확인전미검증','조작':'변경없음'}
for name,d,summary in [('전',b,before),('후',a,after)]:
 ss=[s for s in d['samples']if 30<=s['elapsed_seconds']<=common]
 summary['CPU5초구간p95중앙값ms']=statistics.median(s['cpu_p95_ms']for s in ss)
 summary['CPU8_33ms초과전체비율']=d['cpuOver8_33ms']/d['frames']
 summary['CPU최대ms']=max(p['phases'][19]['ms']['max']for p in d['profile'])
result['잔여꼬리']='수정본405초구간에CPU draw/resolve/Flush제출p95 7.71ms/최대75.10ms가관측됨. HUD가원인인주기지연은줄었지만이산발적제출지연원인은미확정. 같은구간GPUdraw평균은0.656ms로유지됨.'
result['검증']='재생 비교 완료 · HUD주기회귀개선 · 잔여제출꼬리원인미확정'
result['SHA256']=__import__('hashlib').sha256((r/'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest()
(r/'_tmp/logs/native_perf_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8');print(json.dumps(result,ensure_ascii=False))
