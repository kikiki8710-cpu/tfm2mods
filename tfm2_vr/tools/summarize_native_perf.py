from pathlib import Path
import json,sys,statistics
r=Path(__file__).resolve().parent.parent
for label in sys.argv[1:]:
 d=json.loads((r/f'_tmp/logs/native_perf_{label}.json').read_text('utf-8'));samples=[s for s in d['samples']if s['elapsed_seconds']>=10];profiles=[p for p in d['profile']if p['elapsed']>=10 and p['frames']>100]
 phase=[]
 for i in range(20):
  phase.append({'구간':profiles[0]['phases'][i]['구간'],'평균':statistics.mean(p['phases'][i]['ms']['mean']for p in profiles),'구간p95최대':max(p['phases'][i]['ms']['p95']for p in profiles),'최대':max(p['phases'][i]['ms']['max']for p in profiles)})
 out={'이름':label,'초':d['elapsed'],'프레임':d['frames'],'fps평균':statistics.mean(s['fps']for s in samples),'CPU평균':statistics.mean(s['cpu_mean_ms']for s in samples),'CPU구간p95최대':max(s['cpu_p95_ms']for s in samples),'GPUdraw평균':statistics.mean(s['gpu_mean_ms']for s in samples if s['gpu_mean_ms']is not None),'8_33ms초과':d['cpuOver8_33ms'],'hud갱신CPU평균':statistics.mean(p['HUD갱신CPU']['mean']for p in profiles),'hud없는CPU평균':statistics.mean(p['HUD없음CPU']['mean']for p in profiles),'warmPrivate증가':d['warmPrivateIncreaseBytes'],'atlasUploads':d['atlasUploads'],'크기':d['renderSize'],'마지막목록':d['sizes'],'구간':phase}
 (r/f'_tmp/logs/native_perf_{label}_summary.json').write_text(json.dumps(out,ensure_ascii=False,indent=2),'utf-8');print(json.dumps(out,ensure_ascii=False))
