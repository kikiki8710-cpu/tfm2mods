from pathlib import Path
from PIL import Image
import json,numpy as np,statistics
r=Path(__file__).resolve().parent.parent
report=json.loads((r/'_tmp/logs/native_quality_capture.json').read_text('utf-8'))
metrics={}
for mode in ['before','after']:
 frames=[]
 for i in range(9):
  im=Image.open(r/f'_tmp/shots/native_quality_{mode}_{i:02}.png').convert('RGB')
  if im.size!=(1632,1760):im=im.resize((1632,1760),Image.Resampling.BILINEAR)
  im.save(r/f'_tmp/shots/native_quality_{mode}_display_{i:02}.png')
  frames.append(np.array(im,dtype=np.float32)[760:1510,80:1552])
 stack=np.stack(frames);first=np.diff(stack,axis=0);second=np.diff(stack,n=2,axis=0)
 metrics[mode]={'인접프레임평균RGB차_0to255':float(np.abs(first).mean()),'인접프레임RGB차p95':float(np.percentile(np.abs(first),95)),'시간2차차분평균_깜박임지표':float(np.abs(second).mean()),'픽셀변화10초과비율':float((np.abs(first).max(axis=3)>10).mean())}
metrics['2차차분감소율']=1-metrics['after']['시간2차차분평균_깜박임지표']/metrics['before']['시간2차차분평균_깜박임지표']
metrics['해석']='같은 경기 일시정지, 시선 회전 없이 머리 좌우1.5mm씩9프레임. 동일1632x1760로 선형축소 후 ROI x80..1552/y760..1510. 진짜 시차/가림도 포함하므로 순수깜박임 측정이나 실기기 압축 영상 측정은 아님.'
for key in ['twoEyeCpuMs','twoEyeGpuMs']:
 values=report[key];assert values
 metrics[key]={'평균':statistics.mean(values),'p95':float(np.percentile(values,95)),'표본':len(values)}
report['측정']=metrics
(r/'_tmp/logs/native_quality_metrics.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(metrics,ensure_ascii=False))
