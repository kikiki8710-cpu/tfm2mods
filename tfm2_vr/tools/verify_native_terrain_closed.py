"""실제 캐시·원본 픽셀·렌더 결과를 함께 검사한다."""
from pathlib import Path
from collections import deque
import gzip,json,hashlib
import numpy as np
from PIL import Image,ImageDraw,ImageFont
r=Path(__file__).resolve().parents[1];cache=r/'_cache/terrain_closed'
d=json.loads(gzip.decompress((cache/'geometry.json.gz').read_bytes()));build=json.loads((r/'_tmp/logs/native_terrain_closed_build.json').read_text('utf-8'))
capture=json.loads((r/'_tmp/logs/native_terrain_closed_capture.json').read_text('utf-8'))
assert capture['bush']['restoreChangedBytes']==0 and capture['bush']['materialChangedPixels']>0
assert len(capture['views'])==4 and len({v['terrainHash']for v in capture['views']})==1
results={}
for kind in ['wall','bush']:
 mask=np.array(Image.open(cache/f'{kind}_footprint.png'))>0;coverage=np.zeros((1280,1280),np.uint16)
 top=d['meshes'][kind+'Top']
 for off in range(0,len(top['position']),18):
  v=np.array(top['position'][off:off+18]).reshape(6,3);xs=np.rint(v[:,0]/d['pixelScale']+640).astype(int);ys=np.rint(v[:,2]/d['pixelScale']+640).astype(int)
  assert np.ptp(v[:,1])==0 and np.isclose(v[0,1],[.035,.06]).any()
  coverage[ys.min():ys.max(),xs.min():xs.max()]+=1
  uv=np.array(top['uv'][off//3*2:off//3*2+12]).reshape(6,2)
  assert np.allclose(uv[:,0],xs/1280)and np.allclose(uv[:,1],ys/1280)
 assert np.array_equal(coverage>0,mask)and coverage.max()==1
 assert np.array(Image.open(cache/f'{kind}_top.png'))[:,:,3].min()==255
 assert build['terrain'][kind]['openUnitEdges']==0
 assert len(d['meshes'][kind+'Bottom']['position'])==len(top['position'])
 results[kind]={'pieces':build['terrain'][kind]['pieces'],'coveredOriginalOuterSilhouettePixels':int(mask.sum()),'missingPixels':int(np.count_nonzero(mask&(coverage==0))),'overlappingPixels':int(np.count_nonzero(coverage>1)),'transparentTopPixels':0,'openUnitEdges':0,'topUVOrigin':'D3D 위 원점','originalAlphaHolesFilled':build['terrain'][kind]['enclosedAlphaHolesFilledPixels'],'sharedContactUnitEdges':build['terrain'][kind]['sharedContactUnitEdges']}
font=ImageFont.truetype('C:/Windows/Fonts/malgun.ttf',30)
for name in ['front','left60','right60','top']:
 before=Image.open(r/f'_tmp/shots/native_terrain_before_{name}.png').convert('RGB');after=Image.open(r/f'_tmp/shots/native_terrain_after_{name}.png').convert('RGB')
 assert np.count_nonzero(np.array(before)!=np.array(after))>1000
 canvas=Image.new('RGB',(before.width*2,before.height+50),(15,25,29));canvas.paste(before,(0,50));canvas.paste(after,(before.width,50));draw=ImageDraw.Draw(canvas);draw.text((20,5),'수정 전',font=font,fill='white');draw.text((before.width+20,5),'수정 후',font=font,fill='white');canvas.save(r/f'_tmp/shots/native_terrain_{name}_compare.png')
result={'검증':'윗면 범위·중복·UV·불투명 알파·닫힘 및 네 시점 검사 통과','지형':results,'capture':capture,'조작':'변경 없음','실기기':'미검증','원본캐시':'terrain 보존, terrain_closed 별도 생성','SHA256':hashlib.sha256((r/'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest()}
(r/'_tmp/logs/native_terrain_closed_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({'검증':result['검증'],'지형':results,'SHA256':result['SHA256']},ensure_ascii=False))
