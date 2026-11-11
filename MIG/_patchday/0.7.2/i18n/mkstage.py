# -*- coding: utf-8 -*-
# i18n 1호기 테스트 묶음 만들기 — 게임 폴더 구조(mods/<MOD>/...) 그대로 tar 로 묶는다.
import hashlib, io, os, sys, tarfile, zipfile
sys.stdout.reconfigure(encoding='utf-8')
R = os.path.join('F:' + os.sep, 'claude', 'tfm2mods')
OUT = os.path.join(R, 'MIG', '_patchday', '0.7.2', 'i18n', 'i18n_test.tar')
FILES = [  # (게임 쪽 상대 경로, 소스 경로)
    ('mods/tfm2_comptest_unlock/tfm2_comptest_unlock.dll', 'tfm2_comptest_unlock/target/release/tfm2_comptest_unlock.dll'),
    ('mods/banpick_view_plus/banpick_view_plus.dll', 'banpick_view_plus/target/release/banpick_view_plus.dll'),
    ('mods/banpick_view_plus/text/bvp.i18n', 'banpick_view_plus/text/bvp.i18n'),
    ('mods/training_view_plus/training_view_plus.dll', 'training_view_plus/target/release/training_view_plus.dll'),
    ('mods/training_view_plus/text/tvp.i18n', 'training_view_plus/text/tvp.i18n'),
    ('mods/facility_view_plus/facility_view_plus.dll', 'facility_view_plus/target/release/facility_view_plus.dll'),
    ('mods/custom_tier_assignment/custom_tier_assignment.dll', 'custom_tier_assignment/target/release/custom_tier_assignment.dll'),
    ('mods/Spectator_Chat/Spectator_Chat.dll', 'Spectator_Chat/target/release/Spectator_Chat.dll'),
    ('mods/tfm2_elemental_serpen/tfm2_elemental_serpen.dll', 'tfm2_elemental_serpen/target/release/tfm2_elemental_serpen.dll'),
    ('mods/tfm2_champ_pos_lock/tfm2_champ_pos_lock.dll', 'tfm2_champ_pos_lock/target/release/tfm2_champ_pos_lock.dll'),
    ('mods/tfm2_champ_pos_lock/text/poslock.i18n', 'tfm2_champ_pos_lock/assets/text/poslock.i18n'),
    ('mods/tfm2_champion_exclude/text/champion_exclude.i18n', 'tfm2_champion_exclude/assets/champion_exclude.i18n'),
]
DT_ZIP = os.path.join(R, 'tfm2_detail_tactics', 'target', 'package', 'tfm2_detail_tactics.zip')
DT_TAKE = ('tfm2_detail_tactics.dll', 'mod.mod_info', 'README.md')  # cfg 는 넣지 않는다(유저 cfg 보존)
with tarfile.open(OUT, 'w', format=tarfile.USTAR_FORMAT) as t:
    def add(arc, data):
        ti = tarfile.TarInfo(arc); ti.size = len(data); ti.mtime = int(os.path.getmtime(DT_ZIP))
        t.addfile(ti, io.BytesIO(data))
        print('%-58s %9d  %s' % (arc, len(data), hashlib.sha256(data).hexdigest()[:12]))
    for arc, src in FILES:
        add(arc, open(os.path.join(R, *src.split('/')), 'rb').read())
    z = zipfile.ZipFile(DT_ZIP)
    for zi in z.infolist():
        name = zi.filename.replace('\\', '/').split('/')[-1]
        if name in DT_TAKE:
            add('mods/tfm2_detail_tactics/' + name, z.read(zi))
print('->', OUT, os.path.getsize(OUT))
