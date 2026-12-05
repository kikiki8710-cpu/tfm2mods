# -*- coding: utf-8 -*-
"""0.7.4 판 릴리스 zip 만들기(2026-12-05 · 억제기 zip_074.py 를 옮김). 입력 = _tmp/cannon074/pkg/tfm2_cannon_minion (build_074.py 산출 + s 2개 + write_default_cfg.py 의 cfg).
출력: release/0.7.4/tfm2_cannon_minion.zip(덮어씀) · release/0.7.4/gh/tfm2_cannon_minion-<ver>-game0.7.4.zip(있으면 멈춤). 엔트리는 / 구분, 루트 = tfm2_cannon_minion/.
python -I tools/zip_074.py"""
import hashlib, json, os, sys, zipfile
sys.stdout.reconfigure(encoding='utf-8', errors='replace')
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
root = os.path.join(REPO, '_tmp', 'cannon074', 'pkg')
rel = os.path.join(REPO, 'release', '0.7.4')
ver = json.loads(open(os.path.join(root, 'tfm2_cannon_minion', 'mod.mod_info'), encoding='utf-8').read())['version']
outs = [os.path.join(rel, 'tfm2_cannon_minion.zip'), os.path.join(rel, 'gh', 'tfm2_cannon_minion-%s-game0.7.4.zip' % ver)]
os.makedirs(os.path.join(rel, 'gh'), exist_ok=True)
if os.path.exists(outs[1]):
    raise SystemExit('exists ' + outs[1])
files = []
for dp, dn, fn in os.walk(root):
    for f in fn:
        p = os.path.join(dp, f)
        files.append((p, os.path.relpath(p, root).replace(os.sep, '/')))
files.sort(key=lambda x: x[1])
for p, a in files:
    b = open(p, 'rb').read()
    for bad in (b'jungs', b'Users' + bytes([92]), b'kikiki'):
        if bad in b:
            raise SystemExit('개인 문자열? %s %r' % (a, bad))
mi = open(os.path.join(root, 'tfm2_cannon_minion', 'mod.mod_info'), 'rb').read()
assert mi[:1] == b'{', 'mod_info BOM'
for o in outs:
    with zipfile.ZipFile(o + '.new', 'w', zipfile.ZIP_DEFLATED) as z:
        for p, a in files:
            z.write(p, a)
    os.replace(o + '.new', o)
    with zipfile.ZipFile(o) as z:
        t = z.testzip()
        ok = all(hashlib.sha256(z.read(a)).digest() == hashlib.sha256(open(p, 'rb').read()).digest() for p, a in files)
        n = len(z.namelist())
    print(o, os.path.getsize(o), 'entries', n, 'testzip', t, 'hash_ok', ok, 'sha256', hashlib.sha256(open(o, 'rb').read()).hexdigest().upper()[:16])
for p, a in files:
    print(' ', a, os.path.getsize(p))
