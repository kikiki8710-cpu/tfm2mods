# -*- coding: utf-8 -*-
"""tfm2_champ_pos_lock 0.7.13 (게임 0.8.0) 릴리스 패키지 + zip (2026-12-10 · 유저 「이걸로 릴리스」).
0.7.12 정식 스테이징(release/0.8.0/_stage080/tfm2_champ_pos_lock/) = 창작마당 업로드 폴더를 복사해
dll(메인 PC 배포본 = tfm2mods fb543aa 빌드) · text/poslock.i18n(소스 assets) 을 바꾸고 mod.mod_info 는 version·last_updated 만 바꾼다.
  -> release/0.8.0/_stage0713/tfm2_champ_pos_lock/tfm2_champ_pos_lock/   (창작마당 업로드 폴더)
  -> release/0.8.0/gh/tfm2_champ_pos_lock-0.7.13-game0.8.0.zip          (GitHub 자산)
  -> release/0.8.0/tfm2_champ_pos_lock.zip                              (로컬 정본 = 드라이브 latest · 옛 판은 _v0.7.12.zip.bak)
zip 은 0.7.12 zip 과 같은 엔트리 순서 · mod.workshop_id·preview.png 제외.
사용: python -X utf8 tfm2_champ_pos_lock/tools/rel_0713.py (사본: release/0.8.0/mk_pl0713.py — release 폴더는 git 밖)"""
import hashlib, json, os, shutil, subprocess, sys, zipfile

BS = chr(92)
S = 'F:/claude/tfm2mods/'
M = S + 'tfm2_champ_pos_lock/'
OUT = S + 'release/0.8.0/'
OLD_ST = OUT + '_stage080/tfm2_champ_pos_lock/'
ST = OUT + '_stage0713/tfm2_champ_pos_lock/'
PK = ST + 'tfm2_champ_pos_lock/'
OLD_GH = OUT + 'gh/tfm2_champ_pos_lock-0.7.12-game0.8.0.zip'
REL = OUT + 'tfm2_champ_pos_lock.zip'
GH = OUT + 'gh/tfm2_champ_pos_lock-0.7.13-game0.8.0.zip'
VER, DATE = '0.7.13', '2026-12-10'
DEP = 'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/tfm2_champ_pos_lock/'
DLL = DEP + 'tfm2_champ_pos_lock.dll'
DLL_SHA = 'ee07957880944c2d'
I18N = M + 'assets/text/poslock.i18n'


def sha(p):
    return hashlib.sha256(open(p, 'rb').read()).hexdigest()


assert sha(DLL).startswith(DLL_SHA), sha(DLL)[:16]
assert sha(M + 'target/release/tfm2_champ_pos_lock.dll') == sha(DLL), '산출물 != 배포본'
assert sha(I18N) == sha(DEP + 'text/poslock.i18n'), 'i18n 소스 != 배포본'
assert sha(REL) == sha(OLD_GH), '로컬 정본 zip 이 0.7.12 GitHub 자산과 다르다'
if os.path.exists(ST):
    sys.exit('스테이징이 이미 있다 — remove_tree_safe.ps1 로 지우고 다시: ' + ST)
rc = subprocess.run(['robocopy', OLD_ST.replace('/', BS), ST.replace('/', BS), '/E', '/SJ', '/SL', '/NJH', '/NJS', '/NP', '/NFL', '/NDL']).returncode
if rc >= 8:
    sys.exit('robocopy rc=%d' % rc)
shutil.copyfile(DLL, PK + 'tfm2_champ_pos_lock.dll')
shutil.copyfile(I18N, PK + 'text/poslock.i18n')
pm = PK + 'mod.mod_info'
a = json.loads(open(pm, 'rb').read().decode('utf-8'))
assert a['version'] == '0.7.12', a['version']
a['version'] = VER
a['last_updated'] = DATE
open(pm, 'w', encoding='utf-8', newline='').write(json.dumps(a, ensure_ascii=False, indent=2))
assert open(pm, 'rb').read()[:1] == b'{'
src_deps = json.loads(open(M + 'mod.mod_info', 'rb').read().decode('utf-8'))['dependencies']
assert a['dependencies'] == src_deps, (a['dependencies'], src_deps)
assert 'debug=0' in open(PK + 'tfm2_champ_pos_lock.cfg', encoding='utf-8').read()

with zipfile.ZipFile(OLD_GH) as z:
    names = [i.filename for i in z.infolist() if not i.is_dir()]
on_disk = sorted(os.path.relpath(os.path.join(r, f), ST).replace(BS, '/') for r, _, fs in os.walk(ST) for f in fs)
want = sorted(n for n in on_disk if os.path.basename(n) not in ('mod.workshop_id', 'preview.png'))
assert sorted(names) == want, (set(names) ^ set(want))
tmp = GH + '.tmp'
with zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED) as z:
    for n in names:
        z.write(ST + n, n)
with zipfile.ZipFile(tmp) as z:
    assert z.testzip() is None
    assert sha(DLL) == hashlib.sha256(z.read('tfm2_champ_pos_lock/tfm2_champ_pos_lock.dll')).hexdigest()
    assert sha(I18N) == hashlib.sha256(z.read('tfm2_champ_pos_lock/text/poslock.i18n')).hexdigest()
    mi = z.read('tfm2_champ_pos_lock/mod.mod_info')
    assert mi[:1] == b'{' and json.loads(mi)['version'] == VER
    pii = [n for n in z.namelist() for p in (b'jungs', b'kikiki8710', b'ghost_probe', b'C:' + BS.encode() + b'Users', b'F:' + BS.encode() + b'claude') if p in z.read(n)]
    assert not pii, pii
os.replace(tmp, GH)
bak = OUT + 'tfm2_champ_pos_lock_v0.7.12.zip.bak'
if not os.path.exists(bak):
    shutil.copyfile(REL, bak)
shutil.copyfile(GH, REL)
print('entries', len(names))
print('gh  ', GH, os.path.getsize(GH), sha(GH))
print('rel ', REL, os.path.getsize(REL), sha(REL))
print('bak ', bak, sha(bak)[:16])
print('dll ', sha(DLL))
print('mod_info', json.dumps({k: a[k] for k in ('name', 'author', 'version', 'last_updated', 'dependencies')}, ensure_ascii=False))
