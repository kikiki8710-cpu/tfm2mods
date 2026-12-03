"""1호기 다시보기 A/B 회차 자동 진행 (12-03 1호기 QA 실행 세션).

전제: 게임이 기록 화면의 「리플레이」 창(SET 1 다시보기 버튼이 보이는 상태 · scene Main)에 있고, vd.py 데몬(로컬 5912)이 돈다.
사용: python -X utf8 run_ab.py <label> [<label> ...]
회차마다: control_pc1.py <label> → receipt applied 확인(새 run_number) → SET 1 「다시보기」 클릭 → capture 파일 생길 때까지 대기 → 라벨 폴더 가져오기.
다시보기 하나가 7분 안에 안 끝나면 멈춘다.
"""
import json, os, socket, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
KEY = os.path.join(os.path.expanduser('~'), '.ssh', 'subpc_ed25519')
HOST = 'owner@192.168.11.59'
RDIR = 'C:/tfm2_stage/mig080b/game/mods/tfm2_detail_tactics/replay_ab'
OUT = os.path.join(HERE, 'results', 'replay_ab')
SHOTS = os.path.join(HERE, 'results', 'shots')
BTN = (1394, 556)  # 리플레이 창 SET 1 「다시보기」 (원본 1920x1080 좌표)
TIMEOUT = 420

def vd(**c):
    s = socket.create_connection(('127.0.0.1', 5912), timeout=90)
    s.sendall((json.dumps(c) + chr(10)).encode()); r = s.makefile().readline().strip(); s.close(); return r

def shot(name):
    os.makedirs(SHOTS, exist_ok=True)
    return vd(op='shot', out=os.path.join(SHOTS, name + '.png'), full=os.path.join(SHOTS, '_full.png'))

def ssh(cmd):
    return subprocess.run(['ssh', '-i', KEY, '-o', 'BatchMode=yes', HOST, cmd], capture_output=True, text=True, encoding='utf-8', errors='replace').stdout

def remote_json(path):
    t = ssh('type "%s"' % path.replace('/', chr(92)))
    try:
        return json.loads(t)
    except Exception:
        return None

def captures(label):
    t = ssh('dir /b "%s"' % (RDIR + '/' + label).replace('/', chr(92)))
    return sorted(l.strip() for l in t.splitlines() if l.strip().startswith('capture-'))

def log(*a):
    line = time.strftime('%H:%M:%S') + ' ' + ' '.join(str(x) for x in a)
    print(line, flush=True)
    open(os.path.join(HERE, 'results', 'run_ab.log'), 'a', encoding='utf-8').write(line + chr(10))

def one(label):
    before = captures(label)
    prev = remote_json(RDIR + '/' + label + '/receipt.json')
    prev_run = prev.get('run_number') if prev else None
    r = subprocess.run([sys.executable, '-X', 'utf8', os.path.join(HERE, 'control_pc1.py'), label], capture_output=True, text=True)
    log('control', r.stdout.strip(), r.stderr.strip()[:200])
    if r.returncode:
        return 'control_fail'
    rec = None
    for _ in range(20):
        time.sleep(2)
        rec = remote_json(RDIR + '/' + label + '/receipt.json')
        if rec and rec.get('applied') is True and rec.get('run_number') != prev_run:
            break
        rec = None
    if not rec:
        st = remote_json(RDIR + '/control_status.json')
        log('receipt 안 옴', label, st)
        return 'no_receipt'
    log('receipt applied run', rec['run_number'], 'frame', rec['frame'], 'state', repr(rec['state_text'][-80:]) if len(rec['state_text']) < 200 else '(full)')
    vd(op='move', x=BTN[0], y=BTN[1]); time.sleep(0.8)
    vd(op='click', x=BTN[0], y=BTN[1]); time.sleep(0.5)
    vd(op='move', x=1500, y=1070)
    t0 = time.time(); shot_mid = False
    while time.time() - t0 < TIMEOUT:
        time.sleep(15)
        if not shot_mid and time.time() - t0 > 30:
            log('mid', shot(label + '_mid')); shot_mid = True
        cur = captures(label)
        new = [c for c in cur if c not in before]
        if new:
            reasons = [(remote_json(RDIR + '/' + label + '/' + c) or {}).get('reason') for c in new]
            log('capture', new, reasons, 'after %.0fs' % (time.time() - t0))
            if not any(x in ('ui_hidden', 'extension_left_game') for x in reasons):
                continue
            time.sleep(3)
            shot(label + '_end')
            os.makedirs(OUT, exist_ok=True)
            subprocess.run(['scp', '-q', '-r', '-i', KEY, '%s:%s/%s' % (HOST, RDIR, label), '.'], cwd=OUT)
            return 'ok'
    shot(label + '_timeout')
    return 'timeout'

if __name__ == '__main__':
    args = sys.argv[1:]
    if args and args[0] == '--set2':  # 리플레이 창 SET 2 「다시보기」
        BTN = (1394, 652); args = args[1:]; TIMEOUT = 600
    for lb in args:
        res = one(lb)
        log('RESULT', lb, res)
        if res != 'ok':
            log('멈춤')
            sys.exit(1)
