"""원본 0.7.3 맵의 알파 발자국으로 고정된 3D 지형을 만든다. 높이는 추정값이다."""
from pathlib import Path
from PIL import Image,ImageFilter
from collections import Counter,deque
import json,gzip,math

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/'_cache/assets/ingame/5v5'
OUT=ROOT/'_cache/terrain'
OUT.mkdir(parents=True,exist_ok=True)
SIZE=1280
STEP=4
N=SIZE//STEP
PIXEL=2.4/SIZE

def mesh(): return {'position':[],'uv':[],'color':[],'shade':[]}
def quad(m,vertices,uvs=None,color=(1,1,1),shade=1):
    for i in (0,1,2,0,2,3):
        m['position'].extend(vertices[i]);m['uv'].extend((uvs or [(0,0)]*4)[i]);m['color'].extend(color);m['shade'].extend((shade,shade,shade))

def sample(image,x,y):
    r,g,b,a=image.getpixel((min(SIZE-1,max(0,int(x))),min(SIZE-1,max(0,int(y)))))
    if a<32:
        for radius in range(1,9):
            candidates=[image.getpixel((min(SIZE-1,max(0,int(x)+dx)),min(SIZE-1,max(0,int(y)+dy)))) for dx,dy in ((radius,0),(-radius,0),(0,radius),(0,-radius))]
            opaque=[c for c in candidates if c[3]>32]
            if opaque:r,g,b,a=opaque[0];break
    return (r/255,g/255,b/255)

def linear(v): return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4

def shapes(heights,top_image,side_tile):
    top=mesh();side=mesh();seen=set()
    # 같은 높이의 윗면을 병합한다. 전체 맵 UV를 유지하므로 논리 타일 경계가 없다.
    for y in range(N):
        for x in range(N):
            h=heights[y][x]
            if not h or (x,y) in seen: continue
            w=1
            while x+w<N and heights[y][x+w]==h and (x+w,y) not in seen:w+=1
            d=1
            while y+d<N and all(heights[y+d][xx]==h and (xx,y+d) not in seen for xx in range(x,x+w)):d+=1
            for yy in range(y,y+d):
                for xx in range(x,x+w):seen.add((xx,yy))
            x0=(x*STEP-640)*PIXEL;x1=((x+w)*STEP-640)*PIXEL
            z0=(y*STEP-640)*PIXEL;z1=((y+d)*STEP-640)*PIXEL
            quad(top,[(x0,h,z0),(x0,h,z1),(x1,h,z1),(x1,h,z0)],[(x/N,1-y/N),(x/N,1-(y+d)/N),((x+w)/N,1-(y+d)/N),((x+w)/N,1-y/N)])
    # 외곽과 높이 단차에만 실제 옆면을 만든다. 타일 사이 내부 벽은 만들지 않는다.
    for y in range(N):
        for x in range(N):
            h=heights[y][x]
            if not h:continue
            x0=(x*STEP-640)*PIXEL;x1=((x+1)*STEP-640)*PIXEL
            z0=(y*STEP-640)*PIXEL;z1=((y+1)*STEP-640)*PIXEL
            faces=[(-1,0,[(x0,0,z1),(x0,h,z1),(x0,h,z0),(x0,0,z0)],.76),
                   (1,0,[(x1,0,z0),(x1,h,z0),(x1,h,z1),(x1,0,z1)],.91),
                   (0,-1,[(x0,0,z0),(x0,h,z0),(x1,h,z0),(x1,0,z0)],.83),
                   (0,1,[(x1,0,z1),(x1,h,z1),(x0,h,z1),(x0,0,z1)],.67)]
            for dx,dy,verts,shade in faces:
                nx,ny=x+dx,y+dy;low=heights[ny][nx] if 0<=nx<N and 0<=ny<N else 0
                if low>=h:continue
                verts=[(vx,low if vy==0 else vy,vz) for vx,vy,vz in verts]
                c=sample(top_image,x*STEP+2,y*STEP+2)
                # 원본 앞면의 석재 색을 옆면에 사용한다. 후속 생성 텍스처는 별도 UV로 넣는다.
                uvs=[(((vz if dx else vx)/PIXEL+640)/32,vy/.06) for vx,vy,vz in verts]
                quad(side,verts,uvs,tuple(linear(v)*shade for v in c),shade)
    return top,side

wall=Image.open(SRC/'wall_5v5.png').convert('RGBA')
front=Image.open(SRC/'wall_5v5_front.png').convert('RGBA')
combined=Image.alpha_composite(wall,front)
bush=Image.open(SRC/'bush_5v5.png').convert('RGBA')
top_image=combined.copy()
# 원본 32픽셀 석재의 아래쪽 앞면을 윗면에서 제거한다. 윗부분 석재만 nearest로 확장.
for ty in range(160,1120,32):
    for tx in range(160,1120,32):
        tile=combined.crop((tx,ty,tx+32,ty+32));cap=tile.crop((0,0,32,16)).resize((32,32),Image.Resampling.NEAREST)
        colors=[p for p in cap.getdata() if p[3]>32]
        if not colors:continue
        fallback=Counter(colors).most_common(1)[0][0]
        for yy in range(32):
            for xx in range(32):
                if tile.getpixel((xx,yy))[3]>32:
                    c=cap.getpixel((xx,yy));top_image.putpixel((tx+xx,ty+yy),(c if c[3]>32 else fallback))
top_image.save(OUT/'wall_top.png')
tile=combined.crop((480,288,512,320));tile.crop((0,0,32,16)).save(OUT/'wall_cap_reference.png');tile.crop((0,16,32,32)).save(OUT/'wall_front_reference.png')
bush.save(OUT/'bush_top.png')

# 가장자리의 갈색 가지를 연결해 나무의 원래 앵커를 찾는다. 픽셀·키를 외부로 보내지 않는다.
brown=Image.new('L',(SIZE,SIZE))
for y in range(160,1120):
    for x in list(range(0,160))+list(range(1120,1280)):
        r,g,b,a=wall.getpixel((x,y))
        if a>100 and r>g*1.04 and g>b*1.04 and r>22:brown.putpixel((x,y),255)
expanded=brown.filter(ImageFilter.MaxFilter(5));visited=set();trees=[]
for y in range(160,1120):
    for x in list(range(0,160))+list(range(1120,1280)):
        if (x,y) in visited or not expanded.getpixel((x,y)):continue
        queue=deque([(x,y)]);visited.add((x,y));points=[]
        while queue:
            px,py=queue.popleft();points.append((px,py))
            for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
                nx,ny=px+dx,py+dy
                if 0<=nx<SIZE and 160<=ny<1120 and (nx,ny) not in visited and expanded.getpixel((nx,ny)):
                    visited.add((nx,ny));queue.append((nx,ny))
        xs=[p[0] for p in points];ys=[p[1] for p in points]
        if len(points)>250 and max(ys)-min(ys)>40:
            bottom=[px for px,py in points if py>=max(ys)-10]
            trees.append({'x':sum(bottom)/len(bottom),'y':max(ys)-4,'height':max(.15,min(.26,(max(ys)-min(ys))*PIXEL)),'seed':len(trees)})

heights=[[0]*N for _ in range(N)];bush_heights=[[0]*N for _ in range(N)]
wall_alpha=combined.getchannel('A');bush_alpha=bush.getchannel('A')
for y in range(N):
    for x in range(N):
        px,py=x*STEP,y*STEP
        wa=wall_alpha.crop((px,py,px+STEP,py+STEP));ba=bush_alpha.crop((px,py,px+STEP,py+STEP))
        coverage=sum(1 for a in wa.getdata() if a>32)/(STEP*STEP)
        if coverage>=.25:
            edge=px<160 or px>=1120
            rock_count=sum(1 for r,g,b,a in combined.crop((px,py,px+STEP,py+STEP)).getdata() if a>32 and b>=r and b>=g*.95 and g>=r*1.04)
            if not edge or rock_count>=STEP*STEP*.25:heights[y][x]=.035 if edge else .06
        if sum(1 for a in ba.getdata() if a>32)>=STEP*STEP*.25:bush_heights[y][x]=.035
wall_top,wall_side=shapes(heights,top_image,tile)
bush_top,bush_side=shapes(bush_heights,bush,tile)
def verify_footprint(top,heightmap):
    covered=set();overlap=0
    for i in range(0,len(top['position']),18):
        vertices=[top['position'][j:j+3] for j in range(i,i+18,3)]
        xs=[round((v[0]/PIXEL+640)/STEP) for v in vertices];ys=[round((v[2]/PIXEL+640)/STEP) for v in vertices]
        for y in range(min(ys),max(ys)):
            for x in range(min(xs),max(xs)):
                if (x,y) in covered:overlap+=1
                covered.add((x,y))
    expected={(x,y) for y in range(N) for x in range(N) if heightmap[y][x]}
    if covered!=expected or overlap:raise RuntimeError('윗면 발자국 누락 또는 겹침')
    return {'occupiedCells':len(expected),'coveredCells':len(covered),'missingCells':len(expected-covered),'overlapCells':overlap}
coverage={'wall':verify_footprint(wall_top,heights),'bush':verify_footprint(bush_top,bush_heights)}
rocks=[]
for py in range(176,1120,32):
    for px in [96,128,1152,1184]:
        block=wall.crop((px-12,py-12,px+12,py+12));opaque=[c for c in block.getdata() if c[3]>100 and c[2]>=c[0]]
        if len(opaque)>130:
            mean=tuple(sum(c[i] for c in opaque)/len(opaque)/255 for i in range(3));seed=(px*31+py*17)%97
            rocks.append({'x':px,'y':py,'radius':(.022+seed%5*.002),'height':.035+(seed%7)*.011,'color':mean,'seed':seed})
data={'version':2,'pixelScale':PIXEL,'stepPixels':STEP,'heights':{'wall':.06,'bush':.035,'edgeBase':.035},'meshes':{'wallTop':wall_top,'wallSide':wall_side,'bushTop':bush_top,'bushSide':bush_side},'trees':trees,'rocks':rocks}
with gzip.open(OUT/'geometry.json.gz','wt',encoding='utf-8') as f:json.dump(data,f,separators=(',',':'))
manifest={'version':2,'geometry':'/cache/terrain/geometry.json','wallTop':'/cache/terrain/wall_top.png','bushTop':'/cache/terrain/bush_top.png','trees':len(trees),'rocks':len(rocks),'heights':data['heights'],'note':'높이·앞면 분리·나무/바위 형태는 원본 알파/색과 앵커에서 추정한 3D 메시.'}
if (ROOT/'_cache/generated/wall_side_v1_tile.png').exists():manifest['wallSide']='/cache/generated/wall_side_v1_tile.png'
(OUT/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False),encoding='utf-8')
report={'검증':'생성 완료','stepPixels':STEP,'treeCount':len(trees),'rockCount':len(rocks),'vertices':{k:len(v['position'])//3 for k,v in data['meshes'].items()},'sourceAlphaCells':sum(bool(v) for row in heights for v in row),'bushAlphaCells':sum(bool(v) for row in bush_heights for v in row),'footprintCoverage':coverage,'heightEstimate':data['heights']}
(ROOT/'_tmp/logs/terrain_build.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(report,ensure_ascii=False))
