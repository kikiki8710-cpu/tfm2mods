# -*- coding: utf-8 -*-
"""community_reaction_mod v0.6.1 zip (2026-11-26) — 원천 = release\\0.7.3 zip(엔트리 4) · dll·mod_info = 워크샵 배포본 · README = 소스(사실 고침) · HTML 은 소스와 같은지 대조.
사용: python MIG\\_rel074_crm.py"""
import hashlib, io, json, os, sys, time, zipfile
sys.stdout.reconfigure(encoding='utf-8')
REPO = r'F:\claude\tfm2mods\community_reaction_mod'
W = r'C:\Program Files (x86)\Steam\steamapps\workshop\content\3009300\3738958482'
SRC, DST = r'F:\claude\tfm2mods\release\0.7.3\community_reaction_mod.zip', r'F:\claude\tfm2mods\release\0.7.4\community_reaction_mod.zip'
M = 'community_reaction_mod/'
README = M + 'README_설치안내.txt'
PII = [b'C:\\Users', b'jungs', b'kikiki8710', b'F:\\claude', 'C:\\Users'.encode('utf-16le'), 'jungs'.encode('utf-16le'), 'kikiki8710'.encode('utf-16le')]
rd = lambda *p: open(os.path.join(*p), 'rb').read()
h = lambda b: hashlib.sha256(b).hexdigest()[:12]

# ── README 고치기(소스) ──
p = os.path.join(REPO, 'README_설치안내.txt')
t = rd(p).decode('utf-8').replace('\r\n', '\n')
if 'v0.6.1' not in t:
    a, b = t.index('community_reaction_mod — 게임'), t.index('※ 작업 전에 게임을')
    head = '''community_reaction_mod v0.6.1 — 게임 0.6.0 이상 (0.7.4 확인)
=====================================================================

[중요] 설치 위치 — 아래 둘 중 한 곳에만 설치하세요
-----------------
1) 게임 mods 폴더 (창작마당을 구독하지 않은 경우)
  ...\\Steam\\steamapps\\common\\Teamfight Manager2\\mods\\community_reaction_mod
  (zip 안의 community_reaction_mod 폴더를 mods 폴더에 그대로 풀기 — 폴더 이름을 바꾸지 마세요)

2) 창작마당(워크샵) 구독 중인 경우 — 워크샵 폴더에 덮어쓰기
  ...\\Steam\\steamapps\\workshop\\content\\3009300\\3738958482
  (zip 안의 community_reaction_mod 폴더 내용물을 위 폴더에 덮어쓰기)

※ 갤러리는 설치한 폴더의 TFA2_gallery.html 을 여세요. 결과 파일(latest_match.js)이 그 폴더에 생깁니다.
'''
    t = t[:a] + head + t[b:]
    x = '※ 이 판은 게임 0.6.0 전용입니다(0.6.1 이상에서는 자동 비활성 — 새 zip을 받으세요).\n'
    assert t.count(x) == 1
    t = t.replace(x, '')
    x = '변경 사항\n---------\n1. 게임 0.6.0 대응'
    assert t.count(x) == 1
    t = t.replace(x, '''변경 사항
---------
★ v0.6.1 (2026-11-26)
   - 자동 생성된 경기 반응이 앞 세트 하이라이트만으로 나오던 문제(1세트만 나오는 증상)를 고쳤습니다.
     이제 시리즈가 실제로 끝난 뒤에 자동 생성이 시작됩니다.
   - 게임을 끄지 않고 다른 세이브(또는 이전 세이브)를 불러오면 옛 경기에 멈추던 문제를 고쳤습니다.

1. 게임 0.6.0 대응''')
    x = '갤러리 HTML과 같은 폴더(워크샵 폴더)에 생깁니다.'
    assert t.count(x) == 1
    t = t.replace(x, '갤러리 HTML과 같은 폴더(설치한 폴더)에 생깁니다.')
    x = '  community_reaction_mod.dll   본체 (0.6.0 stable)\n'
    assert t.count(x) == 1
    t = t.replace(x, '  community_reaction_mod.dll   본체 (v0.6.1 stable)\n  mod.mod_info                 모드 정보\n')
    assert not [c for c in t if ord(c) < 32 and c not in '\n\t']
    open(p, 'wb').write(t.replace('\n', '\r\n').encode('utf-8'))
    print('README 고침')

new = {M + 'community_reaction_mod.dll': rd(W, 'community_reaction_mod.dll'), M + 'mod.mod_info': rd(W, 'mod.mod_info'), README: rd(p)}
assert new[M + 'community_reaction_mod.dll'] == rd(REPO, 'target', 'release', 'community_reaction_mod.dll')
zin = zipfile.ZipFile(SRC)
assert zin.read(M + 'TFA2_gallery.html') == rd(REPO, 'TFA2_gallery.html') == rd(W, 'TFA2_gallery.html')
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
    bad += sum(x in b for x in PII)
    print('%9d %s %s' % (len(b), h(b), zi.filename))
j = json.loads(z.read(M + 'mod.mod_info').decode('utf-8'))
assert z.read(M + 'mod.mod_info')[:1] == b'{' and j['version'] == '0.6.1', j
print(j['version'], j['dependencies'], '· 이상', bad, '건 ·', os.path.getsize(DST), 'B', h(rd(DST)))
sys.exit(bool(bad))
