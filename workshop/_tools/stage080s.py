# -*- coding: utf-8 -*-
"""0.8.0 정식 릴리스 스테이징 + GitHub zip (2026-12-10).
창작마당 업로드 폴더(workshop\\<항목>\\package\\ = 0.7.4 판)는 건드리지 않고 release\\0.8.0\\_stage080\\<항목>\\<mod_id>\\ 로 복사한 뒤
  - dll(또는 exe) = 1·2호기에서 확인한 빌드(아래 DLL 표의 SHA256 앞 16자리로 대조 — 다르면 멈춤)
  - mod.mod_info = 패키지 것(창작마당용 이름·작성자·설명) + 소스의 dependencies·version·last_updated · 설명의 0.7.4 → 0.8.0
  - SRC 의 파일만 tfm2mods 소스에서 덮어씀 · DROP 의 파일은 뺌
그다음 zip = <mod_id>-<버전>-game0.8.0.zip (zip 루트 = <mod_id>\\ · mod.workshop_id·preview.png 제외) → release\\0.8.0\\gh\\
사용: python -X utf8 stage080s.py"""
import hashlib, json, os, re, shutil, subprocess, sys, zipfile

BS = chr(92)
S = 'F:/claude/tfm2mods/'
W = S + 'workshop/'
OUT = S + 'release/0.8.0/'
ST = OUT + '_stage080/'
GH = OUT + 'gh/'
GV = '0.8.0'
DATE = '2026-12-10'

# 항목 → (dll 경로, SHA256 앞 16)
DLL = {
    'tfm2_level_cap': (None, 'f2535d50d774e564'),
    'tfm2_champion_exclude': (None, 'aaa4fb6f32424e46'),
    'tfm2_champ_pos_lock': (None, 'bc80fef57f9e8fbb'),
    'banpick_view_plus': (None, 'ff3bb44d50e91589'),
    'daram2_view_plus': (None, '2637578a034b76ee'),
    'tfm2_comptest_unlock': (None, '1abde037cfb99f9c'),
    'tfm2_elemental_serpen': (None, 'e372bb653681b4bd'),
    'tfm2_custom_playoffs': (None, '71c43f5f4d9d5da9'),
    'tfm2_transfer_fix': (None, '3c5d93bd1b41518e'),
    'tfm2_inhibitor': (None, 'de4be76eaf3ceccc'),
    'tfm2_cannon_minion': (None, 'f11763124a1ef010'),
    'tfm2_detail_tactics': (None, '220b5c5f63269956'),
    'tfm2_summoner_spells': (None, '2224bf6f8dd4446b'),
    'tfm2_vr': (S + 'tfm2_vr/bridge/target/release/tfm2_vr_bridge.dll', 'a46dda0a991d11d1'),
    'tfm2_mod_order': ('KEEP', None),
    'tfm2_battle_lab': ('LAB', None),
}
SRC = {
    'tfm2_transfer_fix': ['README.txt'],
    'tfm2_level_cap': ['README.txt'],
    'tfm2_inhibitor': ['README_en.md', 'README_ko.md'],
    'tfm2_cannon_minion': ['README_en.md', 'README_ko.md'],
    'tfm2_custom_playoffs': ['README.md', 'README_en.md'],
    'tfm2_detail_tactics': ['README.md'],
    'banpick_view_plus': ['text/bvp.i18n', 'ui/layout/banpick/layout.ui'],
    'tfm2_summoner_spells': ['spells_config.jsonc', 'effects/fx#anim.fanim', 'effects/fx#sheet.png',
                             'setting/ssp_view.data_champion', 'icons/teleport.png'],
}
# 상세 전술: 0.7.4 판 값 파일엔 [적용 범위] 절이 없다 — 빼면 dll 이 새로 만든다(1호기 0.3.2 시험도 이 상태)
DROP = {'tfm2_detail_tactics': ['detail_tactics_values.cfg']}
SKIP_ZIP = {'mod.workshop_id', 'preview.png'}
# 패키지에만 있는 안내문의 게임 버전 줄(소스 사본이 없는 것)
REPL = {'tfm2_vr': {'README.txt': [('Teamfight Manager 2 version 0.7.4', 'Teamfight Manager 2 version 0.8.0')],
                    'README_ko.txt': [('팀파이트 매니저 2 0.7.4', '팀파이트 매니저 2 0.8.0')]}}
# 이미 알려진 빌드 경로 문자열(사용자 이름 없음 · 0.7.4·0.8.0b 자산에도 같음)
PII_OK = {'tfm2_vr_viewer.exe'}
LAB = 'F:/cache/bl_dist_src/tfm2_battle_lab/'
PII = [p.encode(e) for p in ('C:' + BS + 'Users', 'C:/Users', 'jungs', 'kikiki8710', 'F:' + BS + 'claude', 'F:/claude') for e in ('utf-8', 'utf-16le')]


def sha(p): return hashlib.sha256(open(p, 'rb').read()).hexdigest()


def mid_of(it):
    return 'tfm2_vr_bridge' if it == 'tfm2_vr' else it


if os.path.exists(ST):
    sys.exit('스테이징이 이미 있다 — remove_tree_safe.ps1 로 지우고 다시: ' + ST)
os.makedirs(ST)
os.makedirs(GH, exist_ok=True)
rows = []
for it, (dll, want) in DLL.items():
    mid = mid_of(it)
    pk = W + it + '/package/'
    sub = [d for d in os.listdir(pk) if os.path.isdir(pk + d)]
    src_pk = pk if it == 'tfm2_vr' else pk + sub[0] + '/'
    dst = ST + it + '/' + mid + '/'
    rc = subprocess.run(['robocopy', src_pk.replace('/', BS), dst.replace('/', BS), '/E', '/SJ', '/SL', '/NJH', '/NJS', '/NP', '/NFL', '/NDL']).returncode
    if rc >= 8:
        sys.exit('robocopy %s rc=%d' % (it, rc))
    for rel in DROP.get(it, []):
        os.remove(dst + rel)
    pm = dst + 'mod.mod_info'
    a = json.loads(open(pm, 'rb').read().decode('utf-8'))
    if dll == 'KEEP':
        pass
    elif dll == 'LAB':
        for n in ('battle_lab.exe', 'lab_worker.exe', 'README.txt', 'README_EN.txt'):
            shutil.copyfile(LAB + n, dst + n)
        a.update(version='0.2.0', last_updated=DATE, dependencies=[{'mod_id': 'base', 'version': '>=0.8.0, <0.8.1'}])
        a['description'] = a['description'].replace('Built for game 0.7.4.', 'Built for game 0.8.0.')
    else:
        dp = dll or S + it + '/target/release/' + it + '.dll'
        h = sha(dp)
        assert h.startswith(want), (it, h[:16], want)
        shutil.copyfile(dp, dst + mid + '.dll')
        smi = (S + 'tfm2_vr/bridge/' if it == 'tfm2_vr' else S + it + '/') + 'mod.mod_info'
        b = json.loads(open(smi, 'rb').read().decode('utf-8'))
        for k in ('dependencies', 'version', 'last_updated'):
            if k in b:
                a[k] = b[k]
    if isinstance(a.get('description'), str):
        a['description'] = re.sub(r'(game|Game|version|Teamfight Manager 2) 0\.7\.4', r'\g<1> 0.8.0', a['description'])
    if dll != 'KEEP':
        open(pm, 'w', encoding='utf-8', newline='').write(json.dumps(a, ensure_ascii=False, indent=2))
    raw = open(pm, 'rb').read()
    assert raw[:1] == b'{', it
    deps = [d['version'] for d in a.get('dependencies', []) if d.get('mod_id') == 'base']
    for rel in SRC.get(it, []):
        os.makedirs(os.path.dirname(dst + rel), exist_ok=True)
        shutil.copyfile(S + it + '/' + rel, dst + rel)
    for rel, rr in REPL.get(it, {}).items():
        bom = open(dst + rel, 'rb').read(3) == bytes([0xEF, 0xBB, 0xBF])
        tx = open(dst + rel, encoding='utf-8-sig' if bom else 'utf-8', newline='').read()
        for x, y in rr:
            assert tx.count(x) == 1, (it, rel, x)
            tx = tx.replace(x, y)
        open(dst + rel, 'w', encoding='utf-8-sig' if bom else 'utf-8', newline='').write(tx)
    rows.append((it, mid, a['version'], deps[0] if deps else '-', dst))

# 연봉 재계산: 창작마당 패키지 없음 → 소스에서(dll·mod_info·README)
it = 'tfm2_salary_rework'
dst = ST + it + '/' + it + '/'
os.makedirs(dst)
dp = S + it + '/target/release/' + it + '.dll'
assert sha(dp).startswith('e77c622b0d4827fb'), sha(dp)[:16]
shutil.copyfile(dp, dst + it + '.dll')
for n in ('mod.mod_info', 'README.txt'):
    shutil.copyfile(S + it + '/' + n, dst + n)
a = json.loads(open(dst + 'mod.mod_info', 'rb').read().decode('utf-8'))
rows.append((it, it, a['version'], a['dependencies'][0]['version'], dst))

bad = 0
for it, mid, ver, dep, dst in rows:
    zp = GH + '%s-%s-game%s.zip' % (mid, ver, GV)
    if os.path.exists(zp):
        if DLL.get(it, (None,))[0] == 'KEEP':  # 변경 없는 모드 = 베타 때 zip 그대로 쓴다(내용 같은지만 확인)
            with zipfile.ZipFile(zp) as z:
                names = sorted(z.namelist())
                for n in names:
                    q = dst + n.split('/', 1)[1]
                    assert open(q, 'rb').read() == z.read(n), ('KEEP zip 내용 다름', n)
            print('%-46s 베타 zip 그대로(내용 같음 %d files) %s' % (os.path.basename(zp), len(names), sha(zp)[:16]))
            continue
        sys.exit('zip 이 이미 있다: ' + zp)
    n = 0
    notes = []
    with zipfile.ZipFile(zp, 'w', zipfile.ZIP_DEFLATED) as z:
        for r, ds, fs in os.walk(dst):
            ds.sort()
            for f in sorted(fs):
                if f in SKIP_ZIP:
                    continue
                p = os.path.join(r, f)
                b = open(p, 'rb').read()
                hit = [x for x in PII if x in b]
                if hit and f not in PII_OK:
                    print('!! PII', p, hit)
                    bad += 1
                if f.endswith(('.md', '.txt', '.mod_info', '.cfg', '.jsonc', '.json')) and re.search(rb'0\.7\.4|0\.8\.0b|beta', b):
                    notes.append(f)
                z.write(p, mid + '/' + os.path.relpath(p, dst).replace(os.sep, '/'))
                n += 1
    with zipfile.ZipFile(zp) as z:
        assert z.testzip() is None
    print('%-46s %3d files %9d B %s  deps %s  0.7.4/beta 언급: %s' % (os.path.basename(zp), n, os.path.getsize(zp), sha(zp)[:16], dep, notes))
print('PII', bad)
