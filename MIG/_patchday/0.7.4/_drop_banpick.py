# -*- coding: utf-8 -*-
"""통합판(daram2_view_plus)에서 banpick_view_plus 제거 (유저 2026-11-25 「그냥 통합판에서 밴픽뷰를 빼줘」). 단독판 banpick_view_plus 는 그대로."""
import json, re, sys
sys.stdout.reconfigure(encoding='utf-8')
D = r'F:\claude\tfm2mods\daram2_view_plus' + '\\'
W = r'F:\claude\tfm2mods\workshop' + '\\'


def sub(p, pairs):
    b = open(p, 'rb').read()
    crlf = b'\r\n' in b
    t = b.decode('utf-8').replace('\r\n', '\n')
    for x, y in pairs:
        assert t.count(x) == 1, (p, x[:70], t.count(x))
        t = t.replace(x, y)
    open(p, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode('utf-8'))
    print('ok', p)


sub(D + 'Cargo.toml', [
    ('daram2 View Plus 7 mods in one', 'daram2 View Plus 6 mods in one'),
    ('# The 7 original crates stay', '# banpick_view_plus is NOT included (2026-11-25, standalone only).\n# The 6 original crates stay'),
    ('banpick_view_plus = { path = "../banpick_view_plus", features = ["embedded"] }\n', ''),
])
sub(D + r'src\lib.rs', [
    ('「뷰 플러스」 7종 통합판', '「뷰 플러스」 6종 통합판(밴픽뷰 제외 · 2026-11-25 유저 지시 · 밴픽뷰는 단독판만)'),
    ('라서 7개를 한 폴더', '라서 6개를 한 폴더'),
    ('//!   banpick_view_plus · training_view_plus', '//!   training_view_plus'),
    ('(roster_view_plus.cfg·splash.cfg 등)', '(roster_view_plus.cfg 등)'),
    ('const SPECS: [Spec; 7] = [\n    Spec { id: "banpick_view_plus", init: banpick_view_plus::embedded::init, feed: None },\n', 'const SPECS: [Spec; 6] = [\n'),
    ('const LEGACY_CFG: [(&str, &str); 6] = [\n    ("banpick_view_plus", "splash.cfg"),\n', 'const LEGACY_CFG: [(&str, &str); 5] = [\n'),
    (' · banpick 원본과 같은 방식)', ')'),
    ('클라 확장(7개 모듈 순서대로)', '클라 확장(모듈 순서대로)'),
    ('(원본 7개는 on_init 을', '(원본 모듈은 on_init 을'),
    ('(설정 읽기·일러 팩 복사 등)', '(설정 읽기 등)'),
])
sub(D + 'mod.mod_info', [('"Seven daram2 View Plus screen upgrades in one mod: Ban/Pick, Training,', '"Six daram2 View Plus screen upgrades in one mod: Training,')])
json.loads(open(D + 'mod.mod_info', encoding='utf-8').read())
open(D + 'mod.override_info', 'wb').write(b'''{
  "asset/base/text/ui": {
    "remapping": "asset/daram2_view_plus/text/view_plus",
    "type": "merge"
  }
}
''')
sub(D + 'pack.py', [
    ('"""pack.py — daram2_view_plus(뷰 플러스 7종 통합판) 업로드용', '"""pack.py — daram2_view_plus(뷰 플러스 6종 통합판 · 밴픽뷰 제외 2026-11-25) 업로드용'),
    ('  ui\\\\layout\\\\banpick\\\\*.ui, asset\\\\*.png = banpick_view_plus (ui 의 `asset/banpick_view_plus/` → `asset/daram2_view_plus/`)\n', ''),
    ('  text\\\\view_plus.i18n = banpick_view_plus\\\\text\\\\bvp.i18n + training_view_plus\\\\text\\\\tvp.i18n 병합\n    (asset/base/text/ui merge 는 override_info 키가 하나뿐이라 파일 하나로 · 네임스페이스 banpick_view_plus.* / training_view_plus.* 는 그대로)\n',
     '  text\\\\view_plus.i18n = training_view_plus\\\\text\\\\tvp.i18n (네임스페이스 training_view_plus.* 그대로)\n'),
    ('④i18n 병합 ⑤ui 치환 복사 ⑥png 복사 ⑦검사', '④i18n ⑤검사'),
    ('존재) ⑧목록', '존재) ⑥목록'),
    ("BVP = os.path.join(MODS, 'banpick_view_plus')\n", ''),
    ("UI_FILES = ['layout.ui', 'blue_pick_slot.ui', 'red_pick_slot.ui']\nPNG_FILES = ['hover_ph.png', 'question_blue.png', 'question_red.png']\nUI_FROM = b'asset/banpick_view_plus/'\nUI_TO = b'asset/daram2_view_plus/'\nUI_EXPECT_REPL = 5  # 2026-11-11 기준(layout 1 · blue 2 · red 2) — 바뀌면 원본 .ui 가 바뀐 것: 확인 후 갱신\n", ''),
    ("NAMESPACES = ['banpick_view_plus', 'training_view_plus']", "NAMESPACES = ['training_view_plus']"),
    ("'text/' + I18N_NAME]\n                 + ['ui/layout/banpick/' + f for f in UI_FILES] + ['asset/' + f for f in PNG_FILES])", "'text/' + I18N_NAME])\n# 밴픽뷰 것이 다시 섞이면 실패(dll 문자열)\nBANNED = [b'banpick_view_plus']"),
    ('"""bvp + tvp → 언어 블록 합집합(언어 순서 = bvp 먼저, tvp 에만 있는 언어는 뒤에). 같은 언어·같은 네임스페이스가 양쪽에 있으면 중단."""', '"""i18n 원본들을 언어 블록 합집합으로(지금은 tvp 하나). 같은 언어·같은 네임스페이스가 겹치면 중단."""'),
    ("srcs = [os.path.join(BVP, 'text', 'bvp.i18n'), os.path.join(TVP, 'text', 'tvp.i18n')]", "srcs = [os.path.join(TVP, 'text', 'tvp.i18n')]"),
])
t = open(D + 'pack.py', encoding='utf-8').read()
a, b = t.index('    # ⑤ ui\n'), t.index('    # ⑦ 검사\n')
t = t[:a] + t[b:].replace('    # ⑦ 검사', '    # ⑤ 검사', 1).replace('    # ⑧ 목록', '    # ⑥ 목록', 1)
x = "        for t in PII:\n"
assert t.count(x) == 1
t = t.replace(x, "        for t in BANNED:\n            if t in low:\n                fail('밴픽뷰 문자열 %r 잔존: %s' % (t, f))\n" + x)
open(D + 'pack.py', 'w', encoding='utf-8', newline='\n').write(t)

# 창작마당 설명
sub(W + r'daram2_view_plus\description.bbcode.txt', [
    ('Seven screens get more information and handy bulk actions: Ban/Pick, Roster,', 'Six screens get more information and handy bulk actions: Roster,'),
    ('the Ban/Pick gear panel, Custom Tier Settings', 'Custom Tier Settings'),
    ('(Ban/Pick, Training, Facilities, Custom Tiers) hook', '(Training, Facilities, Custom Tiers) hook'),
    ('Roster, Coaching Staff, Recruitment and Ban/Pick go back', 'Roster, Coaching Staff and Recruitment go back'),
    ('(Melee, Ranged, Mage, Support, Assassin)', '(Melee, Ranged, Mage, Support, Assassin, Tank)'),
    ('[*]Finance View Plus and Statistics View Plus from the original set are not included: the game now has similar features built in.\n',
     '[*]Finance View Plus and Statistics View Plus from the original set are not included: the game now has similar features built in. Ban/Pick View Plus is a separate mod and is not included either.\n'),
])
p = W + r'daram2_view_plus\description.bbcode.txt'
t = open(p, encoding='utf-8').read()
t, n1 = re.subn(r'\[h3\]Ban/Pick\[/h3\]\n\[list\]\n.*?\[/list\]\n', '', t, count=1, flags=re.S)
t, n2 = re.subn(r'\[\*\]\[b\]Splash art is not bundled\.\[/b\][^\n]*\n', '', t, count=1)
assert n1 == n2 == 1
open(p, 'w', encoding='utf-8', newline='\n').write(t)
print('desc', len(t), [l for l in t.split('\n') if 'Ban/Pick' in l or 'illust' in l])

# 이미지 명세
p = W + r'_tools\specs\daram2_view_plus.json'
raw = open(p, encoding='utf-8').read()
j = json.loads(raw)
j['tagline'] = 'Six View Plus mods in one: Roster, Staff, Recruitment, Training, Facilities, Tiers'
j['shots'] = [s for s in j['shots'] if s['name'][:2] not in ('01', '02', '03', '04')]
for k, s in enumerate(j['shots'], 1):
    s['name'] = '%02d%s' % (k, s['name'][2:])
open(p, 'w', encoding='utf-8', newline='\n').write(json.dumps(j, ensure_ascii=False, indent=2) + '\n')
print([s['name'] for s in j['shots']], {k: v for k, v in j.items() if k != 'shots'})
