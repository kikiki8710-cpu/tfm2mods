# -*- coding: utf-8 -*-
"""tfm2_detail_tactics 0.3.3 (게임 0.8.0) 릴리스 패키지 + zip (2026-12-10).
변경 = 시작 중 약 40초 「응답 없음」 수정(설치 때 스레드 목록을 시스템 전체 Toolhelp 대신 NtGetNextThread 로 · platform.rs).
0.3.2 정식 릴리스 스테이징(release/0.8.0/_stage080/tfm2_detail_tactics/) = 창작마당 업로드 폴더를 복사해
dll 을 바꾸고 mod.mod_info 는 version(+last_updated 있으면)만 바꾼다. 스테이징 안에 남아 있던 옛 GitHub zip 은 빼고 복사한다.
  -> release/0.8.0/_stage_dt033/tfm2_detail_tactics/tfm2_detail_tactics/   (창작마당 업로드 폴더)
  -> release/0.8.0/gh/tfm2_detail_tactics-0.3.3-game0.8.0.zip              (GitHub 자산)
  -> release/0.8.0/tfm2_detail_tactics.zip                                 (로컬 정본 = 드라이브 latest · 옛 판은 _v0.3.2.zip.bak)
zip 은 0.3.2 zip 과 같은 엔트리(README.md · mod.mod_info · dll) · mod.workshop_id·preview.png 제외.
사용: python -X utf8 tools/rel_033.py"""
import hashlib, json, os, shutil, subprocess, sys, zipfile

BS = chr(92)
S = 'F:/claude/tfm2mods/'
MID = 'tfm2_detail_tactics'
M = S + MID + '/'
OUT = S + 'release/0.8.0/'
OLD_ST = OUT + '_stage080/' + MID + '/'
ST = OUT + '_stage_dt033/' + MID + '/'
PK = ST + MID + '/'
OLD_ZIP = OUT + MID + '.zip'
GH = OUT + 'gh/' + MID + '-0.3.3-game0.8.0.zip'
VER, DATE = '0.3.3', '2026-12-10'
DLL = M + 'target/release/' + MID + '.dll'
DLL_SHA = '71524616cb1c5bf8'


def sha(p):
    return hashlib.sha256(open(p, 'rb').read()).hexdigest()


assert sha(DLL).startswith(DLL_SHA), sha(DLL)[:16]
if os.path.exists(ST):
    sys.exit('스테이징이 이미 있다 — remove_tree_safe.ps1 로 지우고 다시: ' + ST)
rc = subprocess.run(['robocopy', OLD_ST.replace('/', BS), ST.replace('/', BS), '/E', '/SJ', '/SL', '/XF', '*.zip',
                     '/NJH', '/NJS', '/NP', '/NFL', '/NDL']).returncode
if rc >= 8:
    sys.exit('robocopy rc=%d' % rc)
shutil.copyfile(DLL, PK + MID + '.dll')
shutil.copyfile(M + 'README.md', PK + 'README.md')  # 머리 = 0.3.3 + 변경 한 줄
assert open(PK + 'README.md', encoding='utf-8').readline().strip() == '# 상세전술 0.3.3'
pm = PK + 'mod.mod_info'
a = json.loads(open(pm, 'rb').read().decode('utf-8'))
assert a['version'] == '0.3.2', a['version']
a['version'] = VER
if 'last_updated' in a:
    a['last_updated'] = DATE
open(pm, 'w', encoding='utf-8', newline='').write(json.dumps(a, ensure_ascii=False, indent=2))
raw = open(pm, 'rb').read()
assert raw[:1] == b'{'
src = json.loads(open(M + 'mod.mod_info', 'rb').read().decode('utf-8'))
assert a['dependencies'] == src['dependencies'], (a['dependencies'], src['dependencies'])
assert src['version'] == VER, src['version']

with zipfile.ZipFile(OLD_ZIP) as z:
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
    assert sha(DLL) == hashlib.sha256(z.read(MID + '/' + MID + '.dll')).hexdigest()
    mi = z.read(MID + '/mod.mod_info')
    assert mi[:1] == b'{' and json.loads(mi)['version'] == VER
    pii = [n for n in z.namelist() for p in (b'jungs', b'kikiki8710', b'C:' + BS.encode() + b'Users', b'F:' + BS.encode() + b'claude') if p in z.read(n)]
    assert not pii, pii
os.replace(tmp, GH)
bak = OUT + MID + '_v0.3.2.zip.bak'
if not os.path.exists(bak):
    shutil.copyfile(OLD_ZIP, bak)
shutil.copyfile(GH, OLD_ZIP)
print('entries', len(names), names)
print('gh  ', GH, os.path.getsize(GH), sha(GH))
print('rel ', OLD_ZIP, os.path.getsize(OLD_ZIP), sha(OLD_ZIP))
print('bak ', bak, sha(bak)[:16])
print('dll ', sha(DLL))
print('stage', sorted(os.listdir(PK)))
print('mod_info', json.dumps({k: a.get(k) for k in ('name', 'author', 'version', 'last_updated', 'dependencies')}, ensure_ascii=False))
