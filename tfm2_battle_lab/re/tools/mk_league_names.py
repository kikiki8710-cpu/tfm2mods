"""리플레이 목록의 리그·국제 대회 이름표: assets/league_names.json
세이브에는 리그 이름이 번역 키(#asset/base/text/ui?league.tack2)로 들어 있다(옛 세이브는 「한국 1부 리그」 같은 한국어 그대로).
게임 글 자료(text__ui.i18n)의 league.* · tournament.* 를 ko·en 으로 묶고, 옛 한국어 이름도 같은 항목으로 잇는다.
사용: python -X utf8 mk_league_names.py
"""
import json
A = 'F:/claude/tfm2mods/tfm2_battle_lab/assets/'
t = json.load(open(A + 'text_src/text__ui.i18n', encoding='utf-8'))
out = {}
for grp in ('league', 'tournament'):
    for k, ko in t['ko'][grp].items():
        en = t['en'].get(grp, {}).get(k)
        if not isinstance(ko, str) or not isinstance(en, str):
            continue
        e = {'ko': ko, 'en': en}
        out['#asset/base/text/ui?%s.%s' % (grp, k)] = e
        out[ko] = e
        if grp == 'league':
            out[ko + ' 리그'] = e  # 옛 세이브(긴 이름)
json.dump(out, open(A + 'league_names.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
print(len(out), 'entries')
