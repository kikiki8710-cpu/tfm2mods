# -*- coding: utf-8 -*-
"""창작마당 설명(description.bbcode.txt)을 0.8.0 정식 기준으로 고친다 (2026-12-10 · 한 번 쓰는 스크립트).
근거 = mods_report\\_0.8.0_릴리스_문구.md §3-2 + GitHub game-0.8.0 노트. 줄마다 정확히 한 번 맞아야 한다(아니면 멈춤)."""
import io, os

W = os.path.join('F:' + os.sep, 'claude', 'tfm2mods', 'workshop')
B074, B080 = '[b]0.7.4[/b]', '[b]0.8.0[/b]'
ALL_B = ['tfm2_level_cap', 'tfm2_champion_exclude', 'tfm2_champ_pos_lock', 'banpick_view_plus', 'tfm2_comptest_unlock',
         'tfm2_elemental_serpen', 'tfm2_transfer_fix', 'tfm2_inhibitor', 'tfm2_detail_tactics', 'daram2_view_plus',
         'tfm2_cannon_minion', 'tfm2_vr', 'tfm2_battle_lab']
COUNT_B = {'tfm2_vr': 2, 'tfm2_battle_lab': 2}

REP = {
    'tfm2_custom_playoffs': [('Built for game version 0.7.4.', 'Built for game version 0.8.0.')],
    'tfm2_summoner_spells': [
        ('Every player carries two of seven spells - Flash, Ghost, Heal, Barrier, Ignite, Exhaust and Cleanse - ',
         'Every player carries two of eight spells - Flash, Ghost, Heal, Barrier, Ignite, Exhaust, Cleanse and Teleport - '),
        ('Knock-ups and forced movement cannot be cleansed. Cooldown 70 s.\n',
         'Knock-ups and forced movement cannot be cleansed. Cooldown 70 s.\n'
         '[*][b]Teleport[/b] - 3 s channel, then appears next to an ally or minion. Used to return to lane, and to join fights and objective fights when walking there would be too late. Cooldown 60 s.\n'),
        ('Built for game version 0.7.4.', 'Built for game version 0.8.0.'),
    ],
    'tfm2_detail_tactics': [
        ('[*][i]Lane Opportunity Enemy Limit[/i] shows "Not supported in this version": the game no longer has that decision.\n',
         '[*]Tactics the current game version does not support are hidden from the window (0.8.0: [i]Lane Opportunity Enemy Limit[/i] and [i]Enemy Base Allies Radius[/i]); they come back on their own if a later version supports them.\n'),
        ('[*]Game 0.7.4 did not change the decisions these tactics adjust; the mod only reconnects decision points that moved. For 0.7.4, the hooked decision points were checked to behave exactly like the game at Default, and the window was checked on screen in Korean and English. The in-match effect of Low/High has not been re-measured on 0.7.4 yet.\n',
         '[*]Re-connected to the 0.8.0 AI decision points. At Default, the hooked decisions were checked to match the game. The in-match effect of Low/High has not been re-measured on 0.8.0 yet.\n'),
        ('[*]Settings live in each save. Reset All followed by OK returns your team to the original tactics.\n',
         '[*]Settings live in each save. Reset All followed by OK returns your team to the original tactics.\n'
         '[*]By default the tactics apply to your team only. Set [b]모든 팀 = 켬[/b] under [b][적용 범위][/b] in detail_tactics_values.cfg to apply them to every team. The mod writes this section into a new values file; if you keep an older file, add it yourself.\n'),
    ],
    'daram2_view_plus': [
        ('not every screen was re-checked in them on 0.7.4.', 'not every screen was re-checked in them on 0.8.0.'),
        ('per role or overall.\n',
         'per role or overall.\n'
         '[*]Game 0.8.0 rates champions per lane, so applying custom tiers writes the same tier to all five lanes (per-lane values set in the game are overwritten for those champions). The Custom Tiers buttons sit in the filter row.\n'),
    ],
    'tfm2_transfer_fix': [
        ('changes nothing if it does not match (the log tfm2_transfer_fix.txt then shows "selfcheck FAIL" instead of PASS).\n',
         'changes nothing if it does not match (the log tfm2_transfer_fix.txt then shows "selfcheck FAIL" instead of PASS).\n'
         '[*]On 0.8.0 the AI also uses the same price function for the new loan and trade offers, so the fix affects those too.\n'),
    ],
}


def main():
    for it in sorted(set(ALL_B) | set(REP)):
        p = os.path.join(W, it, 'description.bbcode.txt')
        raw = open(p, 'rb').read()
        assert not raw.startswith(bytes([0xEF, 0xBB, 0xBF])) and b'\r' not in raw, p
        t = raw.decode('utf-8')
        if it in ALL_B:
            n = t.count(B074)
            assert n == COUNT_B.get(it, 1), (it, n)
            t = t.replace(B074, B080)
        for a, b in REP.get(it, []):
            assert t.count(a) == 1, (it, a[:60], t.count(a))
            t = t.replace(a, b)
        assert '0.7.4' not in t, (it, t[t.find('0.7.4') - 80:t.find('0.7.4') + 20])
        assert len(t) <= 7700, (it, len(t))
        assert not any(ord(c) < 32 and c not in '\n\t' for c in t), it
        open(p, 'wb').write(t.encode('utf-8'))
        print('%-24s %5d -> %5d' % (it, len(raw.decode('utf-8')), len(t)))


main()
