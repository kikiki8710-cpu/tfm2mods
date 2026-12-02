# -*- coding: utf-8 -*-
"""0.8.0(베타) GitHub 릴리스 스테이징 (2026-12-03).
창작마당 업로드 폴더(workshop\\<항목>\\package\\<mod>\\ = 0.7.4 판)는 건드리지 않고 release\\0.8.0\\_stage\\<항목>\\package\\ 로 복사한 뒤
  - dll = tfm2mods\\<mod>\\target\\release\\<mod>.dll (메인 PC 배포본과 같은 산출물)
  - mod.mod_info = 패키지 것(창작마당용 이름·작성자·설명 유지) + 소스의 dependencies·version·last_updated · 설명의 「for game 0.7.4」→0.8.0
  - TAKE_SRC 의 파일만 tfm2mods 소스에서 덮어씀(유저 cfg·i18n 은 패키지 그대로)
그다음 mkghzip 와 같은 규칙으로 zip 을 만든다(W 만 스테이징으로).
사용: python -X utf8 stage080.py"""
import hashlib, json, os, shutil, subprocess, sys
S = os.path.join('F:' + os.sep, 'claude', 'tfm2mods')
W = os.path.join(S, 'workshop')
OUT = os.path.join(S, 'release', '0.8.0')
ST = os.path.join(OUT, '_stage')
GV = '0.8.0'
ITEMS = ['tfm2_level_cap', 'tfm2_elemental_serpen', 'tfm2_inhibitor', 'tfm2_champ_pos_lock', 'tfm2_transfer_fix',
         'tfm2_champion_exclude', 'tfm2_comptest_unlock', 'banpick_view_plus', 'tfm2_mod_order', 'tfm2_summoner_spells', 'tfm2_custom_playoffs']
NOCHANGE = {'tfm2_mod_order'}  # 순수 stable · 마이그 대상 아님 → 패키지 그대로
TAKE_SRC = {'tfm2_inhibitor': ['README_en.md', 'README_ko.md'], 'tfm2_transfer_fix': ['README.txt'],
            'banpick_view_plus': [os.path.join('ui', 'layout', 'banpick', 'layout.ui')]}
if os.path.exists(ST):
    sys.exit('스테이징이 이미 있다 — 지우고 다시: ' + ST)
os.makedirs(ST)
def sha(p): return hashlib.sha256(open(p, 'rb').read()).hexdigest()
for it in ITEMS:
    pk = os.path.join(W, it, 'package')
    sub = [d for d in os.listdir(pk) if os.path.isdir(os.path.join(pk, d))][0]
    dst = os.path.join(ST, it, 'package', sub)
    rc = subprocess.run(['robocopy', os.path.join(pk, sub), dst, '/E', '/SJ', '/SL', '/NJH', '/NJS', '/NP', '/NFL', '/NDL']).returncode
    if rc >= 8:
        sys.exit('robocopy %s rc=%d' % (it, rc))
    if it in NOCHANGE:
        print('%-24s 패키지 그대로' % it); continue
    dll = os.path.join(S, it, 'target', 'release', it + '.dll')
    shutil.copyfile(dll, os.path.join(dst, it + '.dll'))
    pm = os.path.join(dst, 'mod.mod_info')
    a = json.loads(open(pm, 'rb').read().decode('utf-8'))
    b = json.loads(open(os.path.join(S, it, 'mod.mod_info'), 'rb').read().decode('utf-8'))
    for k in ('dependencies', 'version', 'last_updated'):
        if k in b:
            a[k] = b[k]
    if isinstance(a.get('description'), str):
        a['description'] = a['description'].replace('for game 0.7.4', 'for game 0.8.0')
    open(pm, 'w', encoding='utf-8', newline='').write(json.dumps(a, ensure_ascii=False, indent=2))
    raw = open(pm, 'rb').read(); assert raw[:1] == b'{'
    for rel in TAKE_SRC.get(it, []):
        shutil.copyfile(os.path.join(S, it, rel), os.path.join(dst, rel))
    print('%-24s v%-7s dll %s  deps %s  src+%s' % (it, a['version'], sha(dll)[:12], a['dependencies'][0]['version'], TAKE_SRC.get(it, [])))
print('stage', ST)
