"""전투 실험실 배포 묶음 만들기(게임 파일·사일러스 화면 제외).
사용: python -X utf8 mkdist.py <버전>   → MODS/release/<게임버전>/tfm2_battle_lab.zip (zip 루트 = tfm2_battle_lab/)
"""
import hashlib, os, re, shutil, subprocess, sys, zipfile
R = 'F:/claude/tfm2mods/tfm2_battle_lab/'
W = 'F:/cache/bl_dist_src/'
VER = sys.argv[1] if len(sys.argv) > 1 else '0.1.0'
setup = open(R + 'app/src/setup.rs', encoding='utf-8').read()
GV = re.search(r'GAME_VER: &str = "([^"]+)"', setup).group(1)
SZ = re.search(r'EXE_SIZE: u64 = ([0-9_]+)', setup).group(1)
lab = open(R + 'lab/src/main.rs', encoding='utf-8').read()
assert re.search(r'EXPECT_SIZE: u64 = ([0-9_]+)', lab).group(1) == SZ, '앱과 계산기의 게임 크기가 다름'

# 1) 소스 사본
for d in ('app/src', 'app/ui', 'assets'):
    os.makedirs(W + d, exist_ok=True)
for n in ('app/Cargo.toml', 'app/Cargo.lock', 'app/src/main.rs', 'app/src/setup.rs', 'app/ui/index.html', 'app/ui/app.js', 'app/ui/style.css', 'assets/art.json', 'assets/names.json', 'assets/champion_names_ko.json', 'assets/champion_names_en.json', 'assets/league_names.json'):
    shutil.copyfile(R + n, W + n)
t = open(W + 'app/Cargo.toml', encoding='utf-8').read()
open(W + 'app/Cargo.toml', 'w', encoding='utf-8').write(re.sub(r'version = "[^"]+"', 'version = "%s"' % VER, t, count=1))

# 2) 사일러스 화면 떼기
p = W + 'app/ui/app.js'
s = open(p, encoding='utf-8', newline='').read().replace('\r\n', '\n')


def cut(a, b):
    global s
    i = s.index(a)
    j = s.index(b, i)
    s = s[:i] + s[j:]


def rep(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a)
    s = s.replace(a, b)


cut('// ── 사일러스 궁 구경', 'function buildSkill() {')
rep('  buildSylas(d);\n', '')
rep("(cn === 'sylas' ? '사일러스' : nm(cn))", 'nm(cn)')
rep("V.run.showcase ? (cn === 'sylas' ? '사일러스' : S.names[cn] || cn) : cn", 'S.names[cn] || cn')
rep('if (V.run.loop && SY.loop && V.t > V.run.loop[1]) V.t = V.run.loop[0]; ', '')
# 11-27 그림 없는 것 표시(구경 화면 전용 · showcase 가 없으면 안 그림) — 주석만 일반화
rep('// 실험실 사일러스 구경: 그림이 없어 못 그린 것을 글자로 (빨강 = 사일러스 시트에 없는 몸 동작 = 게임에서도 몸이 안 보임 · 노랑 = 실험실에 그림이 없을 뿐)\n', '// 구경 화면: 그림이 없어 못 그린 것을 글자로\n')
i = s.index('// 자동 캡처(개발용)')
s = s[:i].rstrip('\n') + '\n'
left = [l[:120] for l in s.split('\n') if re.search(r'sylas|사일러스|\bSY\.', l, re.I)]
assert not left, left
open(p, 'w', encoding='utf-8', newline='').write(s)

# 3) 빌드(개인 경로 제거 · 런타임 포함)
env = dict(os.environ, CARGO_TARGET_DIR='F:/cache/bl_dist_target', RUSTFLAGS='-C target-feature=+crt-static --remap-path-prefix=F:/cache/bl_dist_src=src --remap-path-prefix=%s=home' % os.path.expanduser('~').replace(os.sep, '/'))
subprocess.run([os.path.expanduser('~/.cargo/bin/cargo'), 'build', '--release'], cwd=W + 'app', env=env, check=True)

# 4) 묶기
B = W + 'tfm2_battle_lab/'
os.makedirs(B, exist_ok=True)
for n in os.listdir(B):
    if os.path.isfile(B + n):
        os.remove(B + n)
shutil.copyfile('F:/cache/bl_dist_target/release/battle_lab.exe', B + 'battle_lab.exe')
shutil.copyfile(R + 'lab_worker.exe', B + 'lab_worker.exe')
for rd in ('README.txt', 'README_EN.txt'):
    doc = open(R + 'dist/' + rd, encoding='utf-8').read().replace('{VER}', VER).replace('{GV}', GV)
    open(B + rd, 'w', encoding='utf-8-sig', newline='\r\n').write(doc)
for n in ('battle_lab.exe', 'lab_worker.exe'):
    b = open(B + n, 'rb').read()
    bad = [x for x in (b'jungs', b'F:/claude', b'F:\\claude', b'sylas', '사일러스'.encode()) if x in b]
    assert not bad, (n, bad)
out = 'F:/claude/tfm2mods/release/%s/tfm2_battle_lab.zip' % GV
tmp = out + '.tmp'
with zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED) as z:
    for n in sorted(os.listdir(B)):
        if os.path.isfile(B + n):
            z.write(B + n, 'tfm2_battle_lab/' + n)
os.replace(tmp, out)
for q in [B + 'battle_lab.exe', B + 'lab_worker.exe', out]:
    print(os.path.getsize(q), hashlib.sha256(open(q, 'rb').read()).hexdigest()[:16], q)
with zipfile.ZipFile(out) as z:
    print(z.testzip(), z.namelist())

# 5) 비번 zip(tfm2) — 공용 mkzip_pw.py(ZipCrypto, 기존 릴리스와 같은 형식). 평문 zip 은 위의 것을 그대로 두고 비번 zip 만 옮긴다.
PW = 'tfm2'
T = 'F:/cache/bl_dist_pw/'
os.makedirs(T, exist_ok=True)
subprocess.run([sys.executable, '-X', 'utf8', 'F:/claude/tfm2mods/mkzip_pw.py', W, 'tfm2_battle_lab', T, PW], check=True)
pw_name = 'tfm2_battle_lab_pw(%s).zip' % PW
os.replace(T + pw_name, os.path.dirname(out) + '/' + pw_name)
pz = os.path.dirname(out) + '/' + pw_name
print(os.path.getsize(pz), hashlib.sha256(open(pz, 'rb').read()).hexdigest()[:16], pz)
