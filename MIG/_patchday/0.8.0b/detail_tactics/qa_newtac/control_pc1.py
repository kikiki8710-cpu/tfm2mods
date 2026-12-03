"""1호기 mig080b 의 QA 상세전술 폴더에 A/B 제어 파일을 한 회차분 쓴다(게임이 다음 다시보기 시작 때 읽음).

사용: python -X utf8 control_pc1.py <label>        (cases.json 의 label)
      python -X utf8 control_pc1.py --clear         (제어 파일 지우기)
"""
import json, os, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
BS = chr(92)
KEY = os.path.join(os.path.expanduser('~'), '.ssh', 'subpc_ed25519')
HOST = 'owner@192.168.11.59'
REMOTE_DIR = 'C:/tfm2_stage/mig080b/game/mods/tfm2_detail_tactics'
NAME = 'detail_tactics_replay_ab.json'
if sys.argv[1] == '--clear':
    r = subprocess.run(['ssh', '-i', KEY, HOST, 'powershell -NoProfile -Command "Remove-Item -LiteralPath \'%s/%s\' -ErrorAction SilentlyContinue; \'cleared\'"' % (REMOTE_DIR, NAME)], capture_output=True, text=True)
    print(r.stdout.strip(), r.stderr.strip()); sys.exit(r.returncode)
cases = json.load(open(os.path.join(HERE, 'cases.json'), encoding='utf-8'))
# (12-03 실행 세션) 시험 중 추가 회차(양성 대조·재반복 등)는 extra_cases.json 에서도 찾는다
if os.path.exists(os.path.join(HERE, 'extra_cases.json')):
    cases += json.load(open(os.path.join(HERE, 'extra_cases.json'), encoding='utf-8'))
c = next(r for r in cases if r['label'] == sys.argv[1])
tmp = os.path.join(tempfile.gettempdir(), NAME)
open(tmp, 'w', encoding='utf-8', newline='\n').write(json.dumps({'label': c['label'], 'state_text': c['state_text']}, ensure_ascii=False) + '\n')
# (12-03 QA 실행 세션) 로컬 절대 경로(C:\...)를 scp 가 「unexpected filename」으로 거절 → 임시 폴더를 cwd 로 두고 파일 이름만 넘김
r = subprocess.run(['scp', '-i', KEY, NAME, '%s:%s/%s' % (HOST, REMOTE_DIR, NAME)], capture_output=True, text=True, cwd=tempfile.gettempdir())
print(c['label'], c.get('id', 'baseline'), c.get('level', ''), 'scp rc', r.returncode, r.stderr.strip()[:200])
sys.exit(r.returncode)
