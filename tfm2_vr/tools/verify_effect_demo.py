"""0.7.3 원본 키/프레임/시간식과 독립 네이티브 시연을 대조한다."""
from pathlib import Path
import ctypes, hashlib, json, math, re, struct
from PIL import Image, ImageDraw, ImageFont
import pefile

r=Path(__file__).resolve().parents[1]
logs=r/'_tmp/logs';shots=r/'_tmp/shots'
def read(name):return json.loads((logs/name).read_text('utf-8-sig'))
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def f(value):return struct.unpack('<f',struct.pack('<f',value))[0]
crt=ctypes.CDLL('ucrtbase')
for name in ['fmodf','sinf','cosf','sqrtf']:
 fn=getattr(crt,name);fn.restype=ctypes.c_float;fn.argtypes=[ctypes.c_float]*(2 if name=='fmodf'else 1)
data=read('effect_demo_native_capture.json')
assert data['원본셀RGBA완전일치수']==15 and data['animationFrames']==60
source=json.loads((r/'_cache/assets/manifest.json').read_text('utf-8'))['sprites']
source.update(json.loads((r/'_cache/effects/manifest.json').read_text('utf-8'))['sprites'])
expected={'projectile':('champions/gambler','skill2_effect'),'ground':('skill_effect/pyromancer_skill2_effect','skill2_loop'),'skill':('champions/gambler','skill2')}
durations={};original=[]
for a in data['selected']:
 kind=a['kind'];assert (a['key'],a['tag'])==expected[kind]
 sprite=source[a['key']];frames=sprite['anims'][a['tag']]['frames'];assert len(frames)==len(a['frames'])==5
 path=r/'_cache'/sprite['sheet'].removeprefix('/cache/').replace('%23','#')
 sheet=Image.open(path).convert('RGBA');cell_hashes=[]
 for frame,actual in zip(frames,a['frames']):
  d=frame['data'];norm=d['w']<1 and d['h']<1
  x,y,w,h=[round(d[k]*(sheet.size[axis]if norm else 1))for k,axis in [('x',0),('y',1),('w',0),('h',1)]]
  assert [w,h]==[actual['width'],actual['height']] and frame['duration']==actual['duration']
  cell_hashes.append(hashlib.sha256(sheet.crop((x,y,x+w,y+h)).tobytes()).hexdigest())
 durations[kind]=[f(x['duration'])for x in frames]
 original.append({'kind':kind,'key':a['key'],'tag':a['tag'],'sheetSHA256':sha(path),'cellRGBA_SHA256':cell_hashes,'durations':durations[kind]})

def total(kind):
 value=f(-0.0)
 for duration in durations[kind]:value=f(value+duration)
 return value
def frame_at(kind,cursor,repeat):
 cursor=crt.fmodf(cursor,total(kind))if repeat else cursor
 for index,duration in enumerate(durations[kind]):
  if duration>cursor:return index
  cursor=f(cursor-duration)
 return len(durations[kind])-1

checked=0;max_error=0
for row in data['flat']:
 c=row['commands'];age=f(c['age'])
 assert abs(c['radius']-f(100*f(min(f(age/f(.15)),1))))<1e-4
 expected_commands=[('projectile',frame_at('projectile',age,True),[-280.,0.]),('skill',frame_at('skill',age,False),[280.,0.])]
 if age>=f(.15):
  period=f(f(1.2)*total('ground'))
  for index in range(5):
   elapsed=f(f(f(index*period)/f(5))+f(age+f(-.15)))
   cursor=crt.fmodf(elapsed,period)
   if cursor>=total('ground'):continue
   cycle=int(f(elapsed/period));seed=((cycle*31+index)*0x6d13)&0xffffffff
   angle=f(f(((seed+0x79b1)&65535)/f(65535))*f(math.tau))
   distance=f(f(crt.sqrtf(f(((seed+0xf362)&65535)/f(65535)))*f(100))*f(.85))
   xy=[f(crt.sinf(angle)*distance),f(crt.cosf(angle)*distance)]
   expected_commands.append(('ground',frame_at('ground',cursor,False),xy))
 assert len(expected_commands)==len(c['sprites'])
 for actual,(kind,index,xy)in zip(c['sprites'],expected_commands):
  assert actual['kind']==kind and actual['frame']==index
  error=max(abs(a-b)for a,b in zip(actual['center'],xy));max_error=max(max_error,error);assert error<1e-4
  checked+=1
 assert Image.open(shots/f'effect_demo_flat_{row["index"]:02}.png').size==(1800,1000)

exe=Path('C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe')
assert sha(exe)=='629609b59ba96a918fbad40ba7bc5694a31a28f8e9fccf3ec3e7156df4cfd846'
pe=pefile.PE(str(exe),fast_load=True)
assert struct.unpack('<Q',pe.get_data(0x429f880,8))[0]==pe.OPTIONAL_HEADER.ImageBase+0x28f5e10
instruction=pe.get_data(0x22b517d,7);assert 0x22b517d+7+struct.unpack_from('<i',instruction,3)[0]==0x429f838
gambler=(r/'ref/ida_073/game-view/src/view/projectile/gambler_skill2.rs.c').read_text('utf-8')
assert all(s in gambler for s in ['"asset/base/aseprite_resources/champions/gambler"','"skill2_effect"','fmodf(*(float *)(v30 - 4), v43)','if ( v51 > v48 )'])
helper=(r/'_tmp/analysis/effect_demo073/0x2789460.c').read_text('utf-8')
assert 'v33 = *(float *)&a9;'in helper and 'if ( v39 > v33 )'in helper
shared=(r/'_tmp/analysis/effect_keys073/02751f90_details.asm').read_text('utf-8')
assert 'movss xmm0, dword ptr [rdx + 0x170]'in shared and 'call 0x2789460'in shared
frozen=read('effect_demo_frozen_controls.json')
assert all(sha(r/'native/src/viewer'/name)==digest for name,digest in frozen.items())
assert sha(r/'native/target/release/tfm2_vr_viewer.exe')=='d7e96989a0193f83e4f6326eed6a7d465232223274db5b2ac026ed230f8143b0'
normal=read('effect_demo_normal_baseline.json');assert normal==read('effect_demo_normal_candidate.json')
assert normal['아틀라스페이지']==686 and normal['형식']==4 and normal['프레임']==40988
candidate=sha(r/'native/target_next/release/tfm2_vr_viewer.exe');assert candidate==read('effect_demo_run_conditions.json')['SHA256']
b=(logs/'effect_demo_tests.txt').read_bytes();s=b.decode('utf-16'if b.startswith(b'\xff\xfe')else'utf-8-sig')
assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))==31

font=ImageFont.truetype('C:/Windows/Fonts/malgun.ttf',22)
small=ImageFont.truetype('C:/Windows/Fonts/malgun.ttf',17)
frames=[]
for index in range(60):
 image=Image.open(shots/f'effect_demo_3d_{index:03}.png').convert('RGB');assert image.size==(1800,1000)
 image=image.resize((1080,600),Image.Resampling.LANCZOS);draw=ImageDraw.Draw(image)
 draw.rectangle((0,0,1080,100),fill='#101b21');draw.text((22,12),'원본 규칙 통제 입력 시연 · 실제 경기 발생 시각 아님',font=font,fill='white')
 draw.text((22,54),f'커서 {index/30:.3f}초 · 도박사 기술2 투사체 / 화염술사 기술2 장판 / 도박사 기술2 동작',font=small,fill='#c6d7da')
 frames.append(image)
frames[0].save(shots/'effect_demo_3d.gif',save_all=True,append_images=frames[1:],duration=[33,33,34]*20,loop=0,optimize=False)
contact=Image.new('RGB',(1440,3*460),'#18272d');draw=ImageDraw.Draw(contact)
for index in range(9):
 im=Image.open(shots/f'effect_demo_flat_{index:02}.png').convert('RGB').resize((480,267),Image.Resampling.NEAREST)
 x=index%3*480;y=index//3*460;contact.paste(im,(x,y+80));draw.text((x+12,y+12),f'커서 {data["flat"][index]["commands"]["age"]:.3f}초',font=font,fill='white')
 draw.text((x+12,y+365),'투사체 / 장판 / 도박사 기술2',font=small,fill='#d6e6e9')
 draw.text((x+12,y+401),'원본 자산·정적 규칙 대조용 통제 입력',font=small,fill='#a9c6d0')
contact.save(shots/'effect_demo_contact.png')
result={'검증':'통제 입력3종 자산·프레임·위치·31검사·조작 동결 대조 통과','SHA256':candidate,'종류':original,'원본셀RGBA완전일치수':15,'셀비교범위':'프리멀티·mip 생성 전의 원본 RGBA와 아틀라스 셀','시각수':9,'명령대조수':checked,'위치최대오차px':max_error,'원본실행파일SHA256':sha(exe),'조작해시':frozen,'기본모드진단':'배포본과 완전히 일치 · 형식4/40988프레임/686셀','기존배포본':'UI 배치 수정본 유지','실기기':'미검증','한계':data['한계'],'실제경기연결':'원본 발생/생성시각 입력은 미확정. 통제 입력 시연만 완료.','실행':'native/target_next/release/tfm2_vr_viewer.exe --effect-demo-compare','화면':'_tmp/shots/effect_demo_contact.png','동영상':'_tmp/shots/effect_demo_3d.gif'}
(logs/'effect_demo_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:v for k,v in result.items()if k not in ['종류','조작해시']},ensure_ascii=False))
