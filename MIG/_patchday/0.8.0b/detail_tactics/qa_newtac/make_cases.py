"""0.8.0b 새 전술 후보 다시보기 A/B 시험표 — cases.json (2026-12-03).

같은 다시보기(같은 seed)에서: 기본 3회(A1~A3) + 후보 전술마다 HIGH 1회·LOW 1회(토글 = 끔 1회) + 변화가 난 것 재반복(시험 중 결정).
한 회차엔 전술 하나만 바꾼다. Player 범위 = 다섯 포지션 모두 · Team 범위 = 팀 칸(6번째).
제어 줄 = `v1\n<id> l0 l1 l2 l3 l4 lteam` (0 기본 · 1 LOW(토글=끔) · 2 HIGH) — src/replay_ab.rs parse_control.
"""
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
RE = os.path.join(os.path.dirname(HERE), 're')
cands = []
for g in ('NEW_A', 'NEW_B'):
    cands += [t for t in json.load(open(os.path.join(RE, g + '.json'), encoding='utf-8'))['tactics'] if t.get('status') == 'READY']
cases = [{'label': 'Q80_A%d' % i, 'kind': 'baseline', 'state_text': 'v1\n'} for i in (1, 2, 3)]
for i, t in enumerate(cands, 1):
    levels = [2] if t.get('kind') != 'Toggle' else []
    levels += [1]
    for lv in levels:
        row = ([lv] * 5 + [0]) if t['scope'] == 'Player' else ([0] * 5 + [lv])
        tag = {1: ('OFF' if t.get('kind') == 'Toggle' else 'L'), 2: 'H'}[lv]
        cases.append({'label': 'Q80_F%03d_%s' % (i, tag), 'kind': 'candidate', 'audit_id': 'F%03d' % i, 'id': t['id'], 'scope': t['scope'],
                      'level': tag, 'value': (t['high'] if lv == 2 else (0 if t.get('kind') == 'Toggle' else t['low'])), 'default': t['default'],
                      'meaning': t.get('meaning', '')[:200],
                      'state_text': 'v1\n' + t['id'] + ' ' + ' '.join(map(str, row)) + '\n'})
json.dump(cases, open(os.path.join(HERE, 'cases.json'), 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print('시험표', len(cases), '회 = 기본 3 + 후보', len(cases) - 3, '(전술', len(cands), ')')
