# -*- coding: utf-8 -*-
"""community_reaction_mod v0.6.2 zip (2026-12-01) — 원천 = release\\0.7.4 v0.6.1 zip(엔트리 구성 유지)
dll = 소스 빌드 산출물 · mod_info·README·TFA2_gallery.html = 소스. 창작마당 폴더는 건드리지 않는다(유저 지시 12-01).
사용: python -X utf8 MIG\\_rel074_crm062.py"""
import hashlib, io, json, os, shutil, sys, time, zipfile
sys.stdout.reconfigure(encoding='utf-8')
REPO = r'F:\claude\tfm2mods\community_reaction_mod'
DST = r'F:\claude\tfm2mods\release\0.7.4\community_reaction_mod.zip'
OLD = r'F:\claude\tfm2mods\release\0.7.4\community_reaction_mod_v0.6.1.zip.bak'
M = 'community_reaction_mod/'
PII = [b'C:\\Users', b'jungs', b'kikiki8710', b'F:\\claude', 'C:\\Users'.encode('utf-16le'), 'jungs'.encode('utf-16le'), 'kikiki8710'.encode('utf-16le')]
rd = lambda *p: open(os.path.join(*p), 'rb').read()
h = lambda b: hashlib.sha256(b).hexdigest()[:12]

if not os.path.exists(OLD):
    shutil.copyfile(DST, OLD)
    print('옛 zip 보관', OLD, os.path.getsize(OLD))
zin = zipfile.ZipFile(OLD)
assert json.loads(zin.read(M + 'mod.mod_info').decode('utf-8'))['version'] == '0.6.1'
new = {M + 'community_reaction_mod.dll': rd(REPO, 'target', 'release', 'community_reaction_mod.dll'),
       M + 'mod.mod_info': rd(REPO, 'mod.mod_info'),
       M + 'README_설치안내.txt': rd(REPO, 'README_설치안내.txt'),
       M + 'TFA2_gallery.html': rd(REPO, 'TFA2_gallery.html')}
buf = io.BytesIO()
now = time.localtime()[:6]
with zipfile.ZipFile(buf, 'w', zipfile.ZIP_DEFLATED) as z:
    for zi in zin.infolist():
        d = new.pop(zi.filename, None)
        ni = zipfile.ZipInfo(zi.filename, date_time=zi.date_time if d is None else now)
        ni.compress_type, ni.external_attr = zipfile.ZIP_DEFLATED, zi.external_attr
        z.writestr(ni, zin.read(zi) if d is None else d)
assert not new, list(new)
open(DST, 'wb').write(buf.getvalue())

# ── 검증 ──
z = zipfile.ZipFile(DST)
bad = int(z.testzip() is not None) + int(z.namelist() != zin.namelist())
for zi in z.infolist():
    b = z.read(zi)
    n = sum(x in b for x in PII)
    bad += n
    print('%9d %s %s%s' % (len(b), h(b), zi.filename, '  ★PII' if n else ''))
mi = z.read(M + 'mod.mod_info')
j = json.loads(mi.decode('utf-8'))
assert mi[:1] == b'{' and j['version'] == '0.6.2', j
assert z.read(M + 'community_reaction_mod.dll') == rd(REPO, 'target', 'release', 'community_reaction_mod.dll')
print(j['version'], j['dependencies'], '· 이상', bad, '건 ·', os.path.getsize(DST), 'B', h(rd(DST)))
sys.exit(bool(bad))
