from pathlib import Path
from PIL import Image
import hashlib,json
root=Path(__file__).resolve().parent.parent
def read(p):
 b=p.read_bytes()
 return b.decode('utf-16' if b[:2] in (b'\xff\xfe',b'\xfe\xff') else 'utf-8-sig')
probe=read(root/'_tmp/logs/native_probe_run.txt')
offscreen=read(root/'_tmp/logs/native_offscreen_run.txt')
tests=read(root/'_tmp/logs/native_tests.txt')
assert '런타임 이름=Oculus 버전=1.208.0' in probe
assert 'xrCreateSession' not in probe and 'xrCreateSwapchain' not in probe
assert 'probe 완료' in probe and '프로그램 정상 종료' in probe
assert '4 passed; 0 failed' in tests
assert 'HRESULT=0x00000000' in offscreen and '프로그램 정상 종료' in offscreen
image=Image.open(root/'_tmp/shots/native_cube_offscreen.png').convert('RGB')
assert image.size==(1280,900)
colors={'빨강':0,'초록':0,'파랑':0,'하늘':0}
for r,g,b in image.get_flattened_data():
 if r>170 and g<80 and b<80:colors['빨강']+=1
 if g>100 and r<80 and b<130:colors['초록']+=1
 if b>150 and r<80 and g<130:colors['파랑']+=1
 if (r,g,b)==(186,219,240):colors['하늘']+=1
assert min(colors.values())>500
exe=root/'native/target/release/tfm2_vr_cube.exe'
report={'검증':'통과','실행파일':str(exe),'SHA256':hashlib.sha256(exe.read_bytes()).hexdigest(),'그림':str(root/'_tmp/shots/native_cube_offscreen.png'),'크기':image.size,'색상별픽셀':colors,'순수단위검사':4,'probe':'Oculus 1.208.0, D3D11 확장 지원, 세션 생성 없음','오프스크린':'D3D11 typeless 텍스처+명시적 UNORM RTV, XR와 동일한 셰이더/정점/렌더 함수','실행한모드':['--offscreen','--probe'],'실기기':'미검증, --session 실행하지 않음'}
(root/'_tmp/logs/native_validation.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(report,ensure_ascii=False))
