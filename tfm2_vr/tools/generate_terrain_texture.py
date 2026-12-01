"""승인된 OpenAI Image API만 호출한다. 키는 실행 중 메모리에서만 읽고 보관한다."""
from pathlib import Path
import urllib.request,urllib.error,json,uuid,base64,hashlib,time,datetime,re,sys

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'_cache/generated'
LOG=ROOT/'_tmp/logs/image_api.ndjson'
KEY_PATH=Path('F:/claude/tfm2mods/sylas/.openai_key')
ENDPOINT='https://api.openai.com/v1/images/edits'
MODEL='gpt-image-2'
PROMPT='''용도: 픽셀 도트 게임의 실제 3D 돌담 옆면에 반복해서 붙이는 불투명 재질 텍스처 한 장.
입력 그림은 원본 게임 돌담에서 필요한 옆면만 잘라 낸 참고 이미지다. 이 이미지의 어둡고 채도가 낮은 청록색 회색 석재 팔레트와 작은 도트 결을 따른다.
정확히 정면에서 본 불규칙한 작은 사각 돌벽 표면만 캔버스 전체를 채운다. 위에서 본 윗면, 벽 전체의 외곽 실루엣, 원근, 입체 미리보기, 바닥, 하늘, 캐릭터, 장식, 글자, 로고, 여백을 넣지 않는다.
좌우와 상하가 반복되어도 경계가 드러나지 않는 질감. 미세한 그라데이션이나 사진 질감 없이 단단한 색 면과 한 픽셀 어두운 이음매, 작은 이끼색 흔적만 쓴다.
결과는 64x64 도트로 그린 타일을 정수 배율로 확대한 것처럼 보이게 한다. 큰 벽돌 한두 개가 아니라 작고 균형 잡힌 석재 5~7줄이 보이게 한다. 전체 밝기는 참고보다 밝아지지 않게 유지한다. 원본 옆면 색을 기준으로 하며 이미 그려진 윗면은 복제하지 않는다.'''

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs):return None

def main():
    OUT.mkdir(parents=True,exist_ok=True)
    target=OUT/'wall_side_v1.png'
    if target.exists():print('이미 생성된 결과를 보존합니다. 추가 호출 없음.');return
    reference=ROOT/'_cache/terrain/wall_front_reference.png'
    history=[json.loads(line) for line in LOG.read_text(encoding='utf-8').splitlines() if line.strip()] if LOG.exists() else []
    if sum(r.get('images',0) for r in history if r.get('event')=='image_response')>=100:raise RuntimeError('100장 상한입니다. outbox로 추가 승인을 받아야 합니다.')
    prompt_hash=hashlib.sha256(PROMPT.encode()).hexdigest()
    if sum(r.get('event')=='image_request' and r.get('promptHash')==prompt_hash for r in history)>=2:raise RuntimeError('같은 요청 최대2회 제한입니다.')
    prompt_file=OUT/'wall_side_v1_prompt.txt';prompt_file.write_text(PROMPT,encoding='utf-8')
    metadata={'model':MODEL,'size':'1024x1024','quality':'medium','n':1,'references':[reference.relative_to(ROOT).as_posix()],'promptFile':prompt_file.relative_to(ROOT).as_posix(),'promptHash':prompt_hash,'endpoint':ENDPOINT}
    def log(event,**extra):
        with LOG.open('a',encoding='utf-8') as f:f.write(json.dumps({'time':datetime.datetime.now(datetime.timezone.utc).isoformat(),'event':event,**metadata,**extra},ensure_ascii=False)+'\n')
    boundary='----TFM2VR'+uuid.uuid4().hex;parts=[]
    fields={'model':MODEL,'prompt':PROMPT,'n':'1','size':'1024x1024','quality':'medium','output_format':'png'}
    for name,value in fields.items():parts.append(f'--{boundary}\r\nContent-Disposition: form-data; name="{name}"\r\n\r\n{value}\r\n'.encode())
    parts.extend([f'--{boundary}\r\nContent-Disposition: form-data; name="image[]"; filename="wall_front_reference.png"\r\nContent-Type: image/png\r\n\r\n'.encode(),reference.read_bytes(),b'\r\n',f'--{boundary}--\r\n'.encode()])
    body=b''.join(parts)
    # 이 지점 전에는 키 파일을 읽지 않는다. 환경변수·명령줄·출력·파일에 키를 복제하지 않는다.
    key=KEY_PATH.read_text(encoding='utf-8-sig').strip()
    def safe(text):return re.sub(r'sk-[A-Za-z0-9_-]{8,}','[비밀값 가림]',str(text).replace(key,'[비밀값 가림]'))
    started=time.monotonic();log('image_request')
    try:
        request=urllib.request.Request(ENDPOINT,data=body,headers={'Authorization':'Bearer '+key,'Content-Type':'multipart/form-data; boundary='+boundary})
        opener=urllib.request.build_opener(NoRedirect())
        with opener.open(request,timeout=300) as response:data=json.load(response)
        images=data.get('data') or []
        if len(images)!=1 or not images[0].get('b64_json'):raise RuntimeError('이미지 데이터가 응답에 없습니다.')
        raw=base64.b64decode(images[0]['b64_json'])
        if not raw.startswith(bytes.fromhex('89504e470d0a1a0a')):raise RuntimeError('PNG 응답이 아닙니다.')
        target.write_bytes(raw)
        log('image_response',images=1,usage=data.get('usage'),output=target.relative_to(ROOT).as_posix(),durationSeconds=round(time.monotonic()-started,2))
        print(json.dumps({'상태':'생성 완료','출력':target.relative_to(ROOT).as_posix(),'모델':MODEL,'장수':1,'usage':data.get('usage')},ensure_ascii=False))
    except urllib.error.HTTPError as e:
        message=safe(e.read(2000).decode('utf-8','replace'));log('image_error',status=e.code,message=message,durationSeconds=round(time.monotonic()-started,2));print('이미지 API 오류: '+str(e.code)+' '+message);sys.exit(1)
    except Exception as e:
        message=safe(e);log('image_error',message=message,durationSeconds=round(time.monotonic()-started,2));print('이미지 생성 실패: '+message);sys.exit(1)
    finally:key=None

if __name__=='__main__':main()
