# -*- coding: utf-8 -*-
"""창작마당 0.8.0 정식 일괄 업데이트 (2026-12-10 · 유저 「창작마당 갱신해」).
올릴 폴더 = release\\0.8.0\\_stage080\\<항목>\\<mod_id>\\ (GitHub zip 과 같은 내용 + mod.workshop_id + preview.png).
설명 = _tmp\\ws080\\new_<항목>.txt (description.bbcode.txt 0.8.0판 + 지금 페이지의 [Code Mod Notice] 블록).
사용: python -I -X utf8 ws080_batch.py [--yes] [항목 ...]"""
import os, subprocess, sys

R = 'F:' + os.sep + os.path.join('claude', 'tfm2mods')
STAGE = os.path.join(R, 'release', '0.8.0', '_stage080')
DESC = os.path.join(R, '_tmp', 'ws080')
WS = os.path.join(R, 'workshop', '_tools', 'ws_headless.py')
NOTES = {
    'tfm2_level_cap': 'Updated for game 0.8.0.',
    'tfm2_champion_exclude': 'Updated for game 0.8.0.',
    'tfm2_comptest_unlock': 'Updated for game 0.8.0. Per-slot item assignment (comptest_items.cfg) does not work on 0.8.0; everything else does.',
    'tfm2_elemental_serpen': 'Updated for game 0.8.0. The Elder Serpen appears after a team reaches elder_stacks serpens (default 4); the old elder_after line is no longer read.',
    'tfm2_champ_pos_lock': 'Updated for game 0.8.0 (works with the new "confirm pick" option). Since 0.7.4: the AI no longer bans champions the other team cannot pick, and the AI\'s own picks follow the position rules.',
    'tfm2_transfer_fix': 'Updated for game 0.8.0. On 0.8.0 the fix also applies to the new loan and trade offers. Do not use together with Transfer & Salary Rework.',
    'tfm2_detail_tactics': 'Updated for game 0.8.0: decision points re-connected; 2 tactics the game no longer supports are hidden (65 -> 63). New option: "[적용 범위] 모든 팀 = 켬" in detail_tactics_values.cfg applies your tactics to every team.',
    'tfm2_inhibitor': 'Updated for game 0.8.0. Since 0.7.4: respawn timers on the minimap and under the team score; cannon minions moved to a separate mod (Cannon Minions).',
    'banpick_view_plus': 'Updated for game 0.8.0: supports the new "confirm pick" option; fixed a raw text key in the champion info panel, the header hidden behind the settings button and "Bo3" overlapping the event name.',
    'daram2_view_plus': 'Updated for game 0.8.0. Custom Tiers write the same tier to all five lanes (0.8.0 rates champions per lane) and its buttons moved to the filter row; Training suggestions read the per-lane tiers.',
    'tfm2_vr': 'Bridge updated for game 0.8.0. VR headset not re-tested on 0.8.0 yet.',
    'tfm2_custom_playoffs': 'Updated for game 0.8.0. The schedule now updates as soon as you apply a rule, and rules with fewer matches no longer leave empty "TBD vs TBD" rows; if a rule adds new matches, save and restart once.',
    'tfm2_summoner_spells': 'Updated for game 0.8.0. New spell: Teleport (returns to lane; joins fights and objective fights when walking there would be too late). Barrier now reacts to enemy casts, Cleanse fires after a 0.1 s delay, and Flash-dodge / Barrier reaction time depends on player stats.',
    'tfm2_battle_lab': 'Updated for game 0.8.0 (v0.2.0). Replays recorded on 0.8.0 without mods re-simulate to the same result as the game (checked on 25 matches). Airborne and stun are now drawn.',
    'tfm2_cannon_minion': 'Updated for game 0.8.0.',
}
go = '--yes' in sys.argv
pick = [a for a in sys.argv[1:] if not a.startswith('--')] or list(NOTES)
fail = []
for it in pick:
    sub = os.listdir(os.path.join(STAGE, it))
    assert len(sub) == 1, (it, sub)
    pkg = os.path.join(STAGE, it, sub[0])
    cmd = [sys.executable, '-I', '-X', 'utf8', WS, 'update', pkg, '--note', NOTES[it],
           '--desc', os.path.join(DESC, 'new_%s.txt' % it)] + (['--yes'] if go else [])
    print('=' * 20, it, flush=True)
    rc = subprocess.run(cmd).returncode
    print('rc', rc, flush=True)
    if rc:
        fail.append(it)
        if go:
            break
print('실패', fail)
