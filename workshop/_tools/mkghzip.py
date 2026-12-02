# -*- coding: utf-8 -*-
"""GitHub 릴리스용 zip = 창작마당에 올린 업로드 폴더 그대로 (2026-11-27).
zip 루트 = <mod_id>\ 한 겹 · mod.workshop_id·preview.png 제외 · 이름 = <mod_id>-<버전>-game<게임버전>.zip
사용: python -X utf8 mkghzip.py <출력 폴더> <게임버전> [항목...]"""
import hashlib, json, os, sys, zipfile

W = os.path.join('F:' + os.sep, 'claude', 'tfm2mods', 'workshop')
OUT, GV = sys.argv[1], sys.argv[2]
ITEMS = ['tfm2_level_cap', 'tfm2_elemental_serpen', 'tfm2_inhibitor', 'tfm2_champ_pos_lock', 'tfm2_detail_tactics', 'tfm2_transfer_fix',
         'tfm2_champion_exclude', 'tfm2_comptest_unlock', 'banpick_view_plus', 'daram2_view_plus', 'tfm2_mod_order', 'tfm2_vr', 'tfm2_battle_lab',
         'tfm2_summoner_spells', 'tfm2_custom_playoffs']
if len(sys.argv) > 3:  # 일부만: mkghzip.py <출력> <게임버전> <항목>...
    ITEMS = sys.argv[3:]
SKIP = {'mod.workshop_id', 'preview.png'}
BS = chr(92)
PII = [p.encode(e) for p in ('C:' + BS + 'Users', 'C:/Users', 'jungs', 'kikiki8710') for e in ('utf-8', 'utf-16le')]
os.makedirs(OUT, exist_ok=True)
bad = 0
for it in ITEMS:
    pk = os.path.join(W, it, 'package')
    sub = [d for d in os.listdir(pk) if os.path.isdir(os.path.join(pk, d))]
    src = os.path.join(pk, sub[0]) if len(sub) == 1 and it != 'tfm2_vr' else pk
    mi = json.load(open(os.path.join(src, 'mod.mod_info'), 'rb'))
    mid, ver = mi.get('mod_id') or os.path.basename(src), mi['version']  # mod_id 없으면 폴더 이름(게임과 같음)
    zp = os.path.join(OUT, '%s-%s-game%s.zip' % (mid, ver, GV))
    n = 0
    with zipfile.ZipFile(zp, 'w', zipfile.ZIP_DEFLATED) as z:
        for r, ds, fs in os.walk(src):
            for f in sorted(fs):
                if f in SKIP:
                    continue
                p = os.path.join(r, f)
                b = open(p, 'rb').read()
                hit = [x for x in PII if x in b]
                if hit:
                    print('!! PII', p, hit)
                    bad += 1
                z.write(p, mid + '/' + os.path.relpath(p, src).replace(os.sep, '/'))
                n += 1
    print('%-48s %3d files %9d B  %s' % (os.path.basename(zp), n, os.path.getsize(zp), hashlib.sha256(open(zp, 'rb').read()).hexdigest()[:12]))
print('PII', bad)
sys.exit(bool(bad))
