"""수정 전 지형 조각·윗면 알파 누락을 읽기 전용으로 센다."""
from pathlib import Path
from collections import deque
import gzip,json
import numpy as np
from PIL import Image,ImageDraw
R=Path(__file__).resolve().parents[1]
d=json.loads(gzip.decompress((R/'_cache/terrain/geometry.json.gz').read_bytes()))
step=d.get('stepPixels',4) # 기존 생성기의 STEP=4.
n=1280//step
report={'정의':'4방향 연결된 기존4px 메시 발자국을 조각으로 센다. 알파0픽셀은 윗면 메시가 있어도 투명하게 보인다.','조각':{}}
for kind in ['wall','bush']:
 m=d['meshes'][kind+'Top'];mask=np.zeros((n,n),bool)
 for off in range(0,len(m['position']),18):
  v=np.array(m['position'][off:off+18]).reshape(-1,3)
  xs=np.rint((v[:,0]/d['pixelScale']+640)/step).astype(int);ys=np.rint((v[:,2]/d['pixelScale']+640)/step).astype(int)
  mask[ys.min():ys.max(),xs.min():xs.max()]=True
 source_alpha=np.array(Image.open(R/f'_cache/terrain/{kind}_top.png'))[:,:,3]
 # 기존 geometry UV는 Three.js의 아래 원점이고 D3D 셀 샘플러는 위 원점이다.
 alpha=source_alpha[::-1,:]
 seen=np.zeros_like(mask);parts=[]
 overlay=Image.open(R/f'_cache/terrain/{kind}_top.png').convert('RGBA');draw=ImageDraw.Draw(overlay)
 for y,x in zip(*np.where(mask)):
  if seen[y,x]:continue
  q=deque([(x,y)]);seen[y,x]=True;cells=[]
  while q:
   cx,cy=q.popleft();cells.append((cx,cy))
   for nx,ny in [(cx-1,cy),(cx+1,cy),(cx,cy-1),(cx,cy+1)]:
    if 0<=nx<n and 0<=ny<n and mask[ny,nx]and not seen[ny,nx]:seen[ny,nx]=True;q.append((nx,ny))
  vals=np.concatenate([alpha[cy*step:(cy+1)*step,cx*step:(cx+1)*step].flatten()for cx,cy in cells])
  missing=int(np.count_nonzero(vals==0));partial=int(np.count_nonzero((vals>0)&(vals<255)))
  xs=[c[0]for c in cells];ys=[c[1]for c in cells];box=[int(v)for v in[min(xs)*step,min(ys)*step,(max(xs)+1)*step,(max(ys)+1)*step]]
  part={'id':len(parts),'cells':len(cells),'bboxPixels':box,'투명0픽셀수':missing,'partialAlphaPixels':partial,'fullyTransparentTop':bool(np.all(vals==0))}
  parts.append(part)
  draw.rectangle(box,outline=(255,100,40,255)if missing else(70,255,120,255),width=1);draw.text((box[0],box[1]),str(part['id']),fill=(255,255,255,255))
 boundary=int(sum(1 for y,x in zip(*np.where(mask))for nx,ny in[(x-1,y),(x+1,y),(x,y-1),(x,y+1)]if not(0<=nx<n and 0<=ny<n and mask[ny,nx])))
 report['조각'][kind]={'조각수':len(parts),'윗면메시없는조각':0,'완전투명윗면조각':sum(p['fullyTransparentTop']for p in parts),'일부투명윗면조각':sum(p['투명0픽셀수']>0 for p in parts),'윗면투명0픽셀수':sum(p['투명0픽셀수']for p in parts),'바닥닫힘메시':False,'바닥열린단위모서리':boundary,'기존격자셀':int(mask.sum()),'parts':parts}
 overlay.save(R/f'_tmp/shots/native_terrain_before_{kind}_audit.png')
report['원인']='기존 geometry는 Three.js 아래 원점 UV(1-y), 네이티브 D3D는 위 원점 샘플링인데 변환 없이 사용하여 윗면 그림과 발자국의 상하가 뒤집힌다. 메시 윗면은 모든 조각에 있으나 다른 위치의 투명 알파를 읽는다. 원본 알파 자체와 STEP4 외곽 차이도 있다. 바닥 닫힘은 없고 수풀 전체에0.48/0.30 고정 알파를 적용했다.'
(R/'_tmp/logs/native_terrain_before_audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:{a:b for a,b in v.items()if a!='parts'}for k,v in report['조각'].items()},ensure_ascii=False))
