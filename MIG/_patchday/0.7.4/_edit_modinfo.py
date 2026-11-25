# 소스 mod.mod_info 문구(Built for game 0.7.3.→0.7.4.) + last_updated. 바이트 치환, BOM 없음 확인, 재파싱.
import os, sys, json
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2mods'
MODS = 'tfm2_level_cap tfm2_champion_exclude banpick_view_plus tfm2_comptest_unlock tfm2_elemental_serpen tfm2_champ_pos_lock training_view_plus facility_view_plus custom_tier_assignment tfm2_transfer_fix'.split()
for m in MODS:
    p = os.path.join(R, m, 'mod.mod_info')
    b = open(p, 'rb').read()
    assert b[:1] == b'{', m
    n1 = b.count(b'Built for game 0.7.3.'); n2 = b.count(b'"last_updated": "2026-11-18"')
    b2 = b.replace(b'Built for game 0.7.3.', b'Built for game 0.7.4.').replace(b'"last_updated": "2026-11-18"', b'"last_updated": "2026-11-25"')
    json.loads(b2.decode('utf-8'))
    if '--write' in sys.argv:
        open(p, 'wb').write(b2)
    print('%-26s built %d · last_updated %d · deps %s' % (m, n1, n2, json.loads(b2)['dependencies']))
