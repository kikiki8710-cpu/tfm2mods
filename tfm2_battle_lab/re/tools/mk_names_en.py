"""영어 화면용 이름표: assets/champion_names_en.json + names.json 의 각 항목에 'en' 을 붙인다.
게임 글자 자료(text__*.i18n)의 ko·en 트리를 같은 경로끼리 짝지어 한국어 → 영어 사전을 만들고, 거기 없는 것만 손 번역(MANUAL)을 쓴다.
사용: python -X utf8 mk_names_en.py   (mk_names.py 뒤에 다시 돌릴 것 — names.json 을 새로 쓰면 en 이 지워진다)
"""
import json
A = 'F:/claude/tfm2mods/tfm2_battle_lab/assets/'
MANUAL = {'밀리는 라인 방어': 'Defend pushed lanes', '교전 유도': 'Force fights', '견제': 'Poke', '빠른 이니시': 'Fast initiate',
          '모르가드 방어': 'Morgard defense', '오브젝트 전투': 'Objective fights'}


def pair(ko, en, out):
    if isinstance(ko, dict) and isinstance(en, dict):
        for k, v in ko.items():
            if k in en:
                pair(v, en[k], out)
    elif isinstance(ko, str) and isinstance(en, str) and ko and en:
        out.setdefault(ko, en)


D = {}
for f in ('strategy', 'item', 'champion', 'ui', 'object'):
    t = json.load(open(A + 'text_src/text__%s.i18n' % f, encoding='utf-8'))
    pair(t['ko'], t['en'], D)
ch = json.load(open(A + 'text_src/text__champion.i18n', encoding='utf-8'))['en']['description']
names = {k: v['name'] for k, v in ch.items() if isinstance(v, dict) and isinstance(v.get('name'), str)}
json.dump(names, open(A + 'champion_names_en.json', 'w', encoding='utf-8'), ensure_ascii=False)
nt = json.load(open(A + 'names.json', encoding='utf-8'))
miss = []


def en(s):
    r = D.get(s) or MANUAL.get(s)
    if r is None and ' ' in s and s.split(' ')[0].isascii():   # 「Split14 Top」 같은 값 이름은 그대로
        r = s
    if r is None:
        miss.append(s)
    return r or s


for it in nt['items']:
    it['en'] = en(it['ko'])
for f, x in nt['strat'].items():
    x['en'] = en(x['name'])
    for v in x['values']:
        v['en'] = en(v['name'])
json.dump(nt, open(A + 'names.json', 'w', encoding='utf-8'), ensure_ascii=False)
print('champions', len(names), 'items', len(nt['items']), 'strat', len(nt['strat']), '못 찾음', miss)
