"""네이티브용 원본 픽셀 윤곽의 닫힌 지형. 기존 브라우저 캐시는 보존한다."""
from pathlib import Path
from collections import deque,Counter
import gzip,json,hashlib
import numpy as np
from PIL import Image
R=Path(__file__).resolve().parents[1];O=R/'_cache/terrain_closed';O.mkdir(exist_ok=True)
S=1280;P=2.4/S
old=json.loads(gzip.decompress((R/'_cache/terrain/geometry.json.gz').read_bytes()))
src=R/'_cache/assets/ingame/5v5'
wall=np.array(Image.alpha_composite(Image.open(src/'wall_5v5.png').convert('RGBA'),Image.open(src/'wall_5v5_front.png').convert('RGBA')))
bush=np.array(Image.open(src/'bush_5v5.png').convert('RGBA'))

def fill_holes(mask):
 outside=~mask.copy();im=Image.fromarray(np.uint8(outside)*255)
 # 가장자리에서 연결된 투명 영역만 외부다.
 from PIL import ImageDraw
 padded=Image.new('L',(S+2,S+2),255);padded.paste(im,(1,1));ImageDraw.floodfill(padded,(0,0),128,thresh=0)
 exterior=np.array(padded)[1:-1,1:-1]==128
 return ~exterior

def components(mask):
 labels=np.zeros((S,S),np.uint16);parts=[]
 for y,x in zip(*np.where(mask)):
  if labels[y,x]:continue
  ident=len(parts)+1;q=deque([(int(x),int(y))]);labels[y,x]=ident;cells=[]
  while q:
   x,y=q.popleft();cells.append((x,y))
   for nx,ny in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
    if 0<=nx<S and 0<=ny<S and mask[ny,nx]and not labels[ny,nx]:labels[ny,nx]=ident;q.append((nx,ny))
  xs=[c[0]for c in cells];ys=[c[1]for c in cells]
  parts.append({'id':ident,'pixels':len(cells),'bbox':[min(xs),min(ys),max(xs)+1,max(ys)+1]})
 return labels,parts

def mesh():return {'position':[],'uv':[],'color':[],'shade':[]}
def quad(m,pts,uv,shade=1,ident=0):
 for i in [0,1,2,0,2,3]:
  x,y,z=pts[i];m['position'] += [(x-640)*P,y,(z-640)*P];m['uv']+=uv[i];m['color'] += [shade,shade,shade];m['shade'] += [shade]*3
  if ident:m.setdefault('region',[]).append(ident)

def build(kind,mask,labels,parts):
 top=mesh();side=mesh();bottom=mesh();seen=np.zeros_like(mask);regions=[];boundary=0
 for y in range(S):
  x=0
  while x<S:
   if not mask[y,x]or seen[y,x]:x+=1;continue
   ident=int(labels[y,x]);height=.035 if kind=='bush'or x<160 or x>=1120 else .06
   w=1
   while x+w<S and mask[y,x+w]and not seen[y,x+w]and labels[y,x+w]==ident and (.035 if kind=='bush'or x+w<160 or x+w>=1120 else .06)==height:w+=1
   h=1
   while y+h<S and np.all(mask[y+h,x:x+w])and not np.any(seen[y+h,x:x+w])and np.all(labels[y+h,x:x+w]==ident):h+=1
   seen[y:y+h,x:x+w]=True
   pts=[(x,height,y),(x,height,y+h),(x+w,height,y+h),(x+w,height,y)]
   uv=[(x/S,y/S),(x/S,(y+h)/S),((x+w)/S,(y+h)/S),((x+w)/S,y/S)]
   quad(top,pts,uv,ident=ident if kind=='bush'else 0)
   quad(bottom,[(px,0,pz)for px,_,pz in pts[::-1]],uv[::-1],.9,ident if kind=='bush'else 0)
   x+=w
 # 1픽셀 경계만 옆면. 방향별 연속 선분을 합쳐 정적 정점 수를 줄인다.
 edges={}
 for y,x in zip(*np.where(mask)):
  x=int(x);y=int(y);height=.035 if kind=='bush'or x<160 or x>=1120 else .06;ident=int(labels[y,x])
  for dx,dy in [(-1,0),(1,0),(0,-1),(0,1)]:
   nx,ny=x+dx,y+dy
   low=(.035 if kind=='bush'or nx<160 or nx>=1120 else .06)if 0<=nx<S and 0<=ny<S and mask[ny,nx]else 0
   if low>=height:continue
   boundary+=1
   fixed=x+(dx>0)if dx else y+(dy>0);along=y if dx else x
   edges.setdefault((dx,dy,fixed,height,low,ident),[]).append(along)
 for (dx,dy,fixed,height,low,ident),vals in edges.items():
  vals.sort();start=prev=vals[0]
  for v in vals[1:]+[None]:
   if v is not None and v==prev+1:prev=v;continue
   end=prev+1
   pts=[(fixed,low,start),(fixed,height,start),(fixed,height,end),(fixed,low,end)]if dx else[(start,low,fixed),(start,height,fixed),(end,height,fixed),(end,low,fixed)]
   # 원본 앞면/잎 무늬를 높이 방향으로 이어 붙인다. 검은 테두리 대신 내부 무늬 사용.
   uv=[(start/32,1),(start/32,0),(end/32,0),(end/32,1)]
   shade=.92 if dx<0 else 1.0 if dx>0 else .96 if dy<0 else .90
   quad(side,pts,uv,shade,ident if kind=='bush'else 0)
   if v is not None:start=prev=v
 # 실제 생성 쿼드의 모서리를 1픽셀 및 높이 단위로 분해해 닫힘을 검사한다.
 edges3=Counter()
 for m in [top,side,bottom]:
  for off in range(0,len(m['position']),18):
   a=np.array(m['position'][off:off+18]).reshape(6,3)[[0,1,2,5]]
   a=np.rint(np.column_stack((a[:,0]/P+640,a[:,1]*1000,a[:,2]/P+640))).astype(int)
   for v,w in zip(a,np.roll(a,-1,axis=0)):
    axis=np.flatnonzero(v!=w);assert len(axis)==1
    axis=int(axis[0]);lo=min(v[axis],w[axis]);hi=max(v[axis],w[axis]);stride=5 if axis==1 else 1
    for t in range(lo,hi,stride):
     b=v.copy();c=v.copy();b[axis]=t;c[axis]=min(t+stride,hi)
     edges3[tuple(sorted((tuple(b),tuple(c))))]+=1
 open_edges=sum(count==1 for count in edges3.values());overlap_edges=sum(count>2 for count in edges3.values())
 # 점/선으로 닿는 독립 알파 조각은 경계를 공유할 수 있으나 열린 모서리는 없다.
 assert open_edges==0,(kind,open_edges)
 assert np.array_equal(seen,mask)
 return (top,side,bottom),{'pieces':len(parts),'pixels':int(mask.sum()),'topCoveredPixels':int(seen.sum()),'missingTopPixels':0,'openUnitEdges':open_edges,'sharedContactUnitEdges':overlap_edges,'boundaryPixels':boundary,'vertices':{k:len(m['position'])//3 for k,m in zip(['top','side','bottom'],[top,side,bottom])}}

# 벽 외곽의 나무 가지는 기존 별도 메시다. 외곽 석재는 기존 분류 셀 안의 원본 알파만 쓴다.
old_wall=np.zeros((S,S),bool)
for off in range(0,len(old['meshes']['wallTop']['position']),18):
 v=np.array(old['meshes']['wallTop']['position'][off:off+18]).reshape(-1,3)
 x=np.rint(v[:,0]/P+640).astype(int);y=np.rint(v[:,2]/P+640).astype(int);old_wall[y.min():y.max(),x.min():x.max()]=True
wall_mask=wall[:,:,3]>32;wall_mask[:,:160]&=old_wall[:,:160];wall_mask[:,1120:]&=old_wall[:,1120:]
source_masks={'wall':wall_mask,'bush':bush[:,:,3]>32};meshes={};audit={};bush_runs=[]
for kind,rawmask in source_masks.items():
 mask=fill_holes(rawmask);labels,parts=components(mask)
 if kind=='bush':
  assert len(parts)<256
  for y in range(S):
   x=0
   while x<S:
    ident=int(labels[y,x]);end=x+1
    while end<S and labels[y,end]==ident:end+=1
    if ident:bush_runs.append([y,x,end,ident])
    x=end
 ms,info=build(kind,mask,labels,parts)
 info.update({'parts':parts,'enclosedAlphaHolesFilledPixels':int((mask&~rawmask).sum()),'outsideOriginalOuterSilhouettePixels':0,'sourceMaskSHA256':hashlib.sha256(np.packbits(rawmask).tobytes()).hexdigest()});audit[kind]=info
 for name,m in zip(['Top','Side','Bottom'],ms):meshes[kind+name]=m
 # 윗면 무늬는 기존 원본 cap을 유지하고 없는 픽셀은 같은 지형의 원본 무늬를 반복한다.
 image=np.array(Image.open(R/f'_cache/terrain/{kind}_top.png').convert('RGBA'))
 if kind=='wall':tile=np.array(Image.open(R/'_cache/terrain/wall_cap_reference.png').convert('RGBA'))
 else:
  # 투명 여백이 가장 적은 원본16px 잎 무늬를 옆면에 반복한다.
  counts=(bush[:,:,3]>32).reshape(80,16,80,16).sum(axis=(1,3));ty,tx=np.unravel_index(np.argmax(counts),counts.shape)
  tile=bush[ty*16:(ty+1)*16,tx*16:(tx+1)*16].copy()
 valid=tile[:,:,3]>32
 if not np.any(valid):
  yy,xx=np.argwhere(rawmask)[len(np.argwhere(rawmask))//2];tile=(wall if kind=='wall'else bush)[yy:yy+16,xx:xx+16].copy();valid=tile[:,:,3]>32
 colors=tile[valid,:3];fallback=np.median(colors,axis=0).astype(np.uint8)
 tile[tile[:,:,3]<=32,:3]=fallback;tile[:,:,3]=255
 yy,xx=np.indices((S,S));repeat=tile[yy%tile.shape[0],xx%tile.shape[1]]
 image[image[:,:,3]<=32]=repeat[image[:,:,3]<=32];image[:,:,3]=255
 Image.fromarray(image).save(O/f'{kind}_top.png')
 if kind=='bush':Image.fromarray(tile).save(O/'bush_side.png')
 Image.fromarray(np.uint8(mask)*255).save(O/f'{kind}_footprint.png')
data={'version':3,'pixelScale':P,'stepPixels':1,'meshes':meshes,'rocks':old['rocks'],'trees':old['trees'],'bushRuns':bush_runs,'bushRegionCount':audit['bush']['pieces']}
with gzip.open(O/'geometry.json.gz','wt',encoding='utf-8')as f:json.dump(data,f,separators=(',',':'))
(O/'manifest.json').write_text(json.dumps({'version':3,'wallTop':'/cache/terrain_closed/wall_top.png','bushTop':'/cache/terrain_closed/bush_top.png','bushSide':'/cache/terrain_closed/bush_side.png'},ensure_ascii=False),'utf-8')
(R/'_tmp/logs/native_terrain_closed_build.json').write_text(json.dumps({'검증':'닫힌 지형 생성·모서리 검사 통과','정의':'원본 alpha>32 외곽 윤곽을1픽셀로 사용. 내부 투명 구멍은 같은 지형 원본 무늬로 채움. 외곽 나무/바위 분류는 기존 추정 유지.','terrain':audit},ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:{a:b for a,b in v.items()if a!='parts'}for k,v in audit.items()},ensure_ascii=False))
