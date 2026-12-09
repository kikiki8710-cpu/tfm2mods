"""전투 실험실 계산기(lab_worker.exe) 공개용 빌드.
사용: python -X utf8 mklab.py   → 루트 lab_worker.exe 교체(옛것은 F:/claude/tfm2mods/_tmp/bl_dist_bak/ 에 남김)
- 소스 사본에서 DEFAULT_EXE(개발용 고정 실행 폴더)를 스팀 기본 경로로 바꾼다. 앱은 찾은 게임 exe 를 인자로 넘기므로
  이 기본값은 인자 없이 직접 실행할 때만 쓰인다. 원본 소스는 건드리지 않는다(개발 기본값 유지).
- 경로 제거(--remap-path-prefix) · CRT 는 0.1.2 처럼 동적 · opt-level 은 Cargo.toml(1).
- 그 다음 mkdist.py <버전> 으로 묶는다.
"""
import hashlib, os, re, shutil, subprocess, time

R = 'F:/claude/tfm2mods/tfm2_battle_lab/'
W = 'F:/cache/bl_dist_lab_src/'
T = 'F:/cache/bl_dist_lab_target'
BAK = 'F:/claude/tfm2mods/_tmp/bl_dist_bak/'
STEAM = r'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe'

if os.path.isdir(W + 'src'):
    for n in os.listdir(W + 'src'):
        os.remove(W + 'src/' + n)
os.makedirs(W + 'src', exist_ok=True)
for n in os.listdir(R + 'lab/src'):
    if os.path.isfile(R + 'lab/src/' + n):
        shutil.copyfile(R + 'lab/src/' + n, W + 'src/' + n)
for n in ('Cargo.toml', 'Cargo.lock'):
    shutil.copyfile(R + 'lab/' + n, W + n)

p = W + 'src/main.rs'
s = open(p, encoding='utf-8', newline='').read()
pat = re.compile(r'^(pub\(crate\) const DEFAULT_EXE: &str = )r"[^"]*";.*$', re.M)
assert len(pat.findall(s)) == 1, 'DEFAULT_EXE 줄이 하나가 아님'
s = pat.sub(lambda m: m.group(1) + 'r"' + STEAM + '";', s)
open(p, 'w', encoding='utf-8', newline='').write(s)

home = os.path.expanduser('~').replace(os.sep, '/')
env = dict(os.environ, CARGO_TARGET_DIR=T,
           RUSTFLAGS='--remap-path-prefix=F:/cache/bl_dist_lab_src=src --remap-path-prefix=F:\\cache\\bl_dist_lab_src=src '
                     '--remap-path-prefix=%s=home --remap-path-prefix=%s=home' % (home, home.replace('/', '\\')))
subprocess.run([os.path.expanduser('~/.cargo/bin/cargo'), 'build', '--release'], cwd=W, env=env, check=True)

out = T + '/release/battle_lab_host.exe'
b = open(out, 'rb').read()
bad = [x for x in (b'jungs', b'F:/claude', b'F:\\claude', b'F:/cache', b'F:\\cache', b'sylas', '사일러스'.encode()) if x in b]
assert not bad, bad
assert STEAM.encode() in b, '스팀 기본 경로가 안 들어감'

os.makedirs(BAK, exist_ok=True)
old = R + 'lab_worker.exe'
if os.path.isfile(old):
    shutil.copyfile(old, BAK + 'lab_worker_%s.exe' % time.strftime('%Y%m%d_%H%M%S', time.localtime(os.path.getmtime(old))))
shutil.copyfile(out, old)
for q in (out, old):
    print(os.path.getsize(q), hashlib.sha256(open(q, 'rb').read()).hexdigest()[:16], q)
