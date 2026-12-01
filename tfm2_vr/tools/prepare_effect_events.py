# -*- coding: utf-8 -*-
"""오라클 프레임 이벤트(host_fx, 기록 인자 1, 읽기만)에서 챔피언 행동 시작과 이름 붙은 이펙트를 뽑아 replay_v5 manifest 에 넣는다.

근거(0.7.3 key0):
- 태그 0 의 코드 16/17/18/19 = 평타/기술1/기술2/궁 시작. 공식 쿨다운 상승보다 정확히 1틱 앞(아래에서 다시 대조).
- 태그 0 코드 3, [2]=raw id = 챔피언 아닌 개체의 공격 시작(타워 → 투사체 19틱 260/260, 원거리 미니언 17틱 4934/5542, 세르펜 114틱·보스 72틱·그 밖 54틱 주기).
- 태그 13 = String 이름, [4]=대상 raw id, [6]=시전자 raw id. 태그 3 = String 이름, x, y. 핸들 = raw + 1.
"""
import json
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FX = ROOT / '_cache/fx_read/key0_fx.ndjson'
MAN = ROOT / '_cache/replay_v5/manifest.json'
REG = json.loads((ROOT / '_tmp/logs/view_registry_22a64e0_073.json').read_text('utf-8'))
PROJ_START = 0x22b49c0
EFFECT_VT = '0x4299ee8'


def words(h):
    return [int.from_bytes(bytes.fromhex(h[k:k + 16]), 'little') for k in range(0, len(h) // 16 * 16, 16)]


def short(key):
    for p in ('asset/base/aseprite_resources/', 'asset/base/'):
        if key.startswith(p):
            return key[len(p):]
    return key


frames = []
catalog = {}
for line in (ROOT / '_cache/replay_v5/classified.ndjson').open(encoding='utf-8'):
    d = json.loads(line)
    if d['type'] == 'entity':
        catalog[d['id']] = (d['kind'], d['name'])
    elif d['type'] == 'frame':
        frames.append(({e[0]: (e[1], e[2]) for e in d['entities']}, {c[0]: c for c in d['cooldowns']}))

actions, effects, names = [], [], []
index = {}
skipped = Counter()
for line in FX.open(encoding='utf-8'):
    o = json.loads(line)
    tick = o['tick']
    for tag, ident, head, payload, strings in o['ev']:
        p = words(payload)
        if tag == 0 and p[0] in (16, 17, 18, 19):
            h = p[2] + 1
            if catalog.get(h, ('', ''))[0] != 'champion':
                skipped['champion 아님'] += 1
                continue
            actions.append([tick, h, p[0] - 15])
        elif tag == 0 and p[0] == 3 and catalog.get(p[2] + 1, ('champion', ''))[0] != 'champion':
            actions.append([tick, p[2] + 1, 1])  # 챔피언 아닌 개체의 공격 시작(타워 260/260 19틱 뒤 투사체)
        elif tag in (3, 13):
            s = [x for x in strings if x[0] == 0]
            if not s:
                skipped[f'이름 없음 tag{tag}'] += 1
                continue
            name = s[0][1]
            if tag == 13:
                target, caster = p[4] + 1, p[6] + 1
                if target not in catalog or caster not in catalog:
                    skipped[f'대상/시전자 모름 {name}'] += 1
                    target, caster = (target if target in catalog else 0), (caster if caster in catalog else 0)
                pos = None
                for t in list(range(tick, max(tick - 30, -1), -1)) + [tick + 1, tick + 2, tick + 3]:
                    pos = frames[min(t, len(frames) - 1)][0].get(target)
                    if pos:
                        break
                if not pos:
                    skipped[f'위치 모름 {name}'] += 1
                    continue
                x, y = pos
            else:
                target = caster = 0
                x, y = p[3], p[4]
            if name not in index:
                index[name] = len(names)
                names.append(name)
            effects.append([tick, index[name], target, caster, x, y])

# 보스는 팔이 둘: 같은 틱 epic_attack 대상이 왼쪽이면 attack_left(1), 오른쪽이면 attack_right(2). 좌우 대응은 추정.
epic_x = {(e[0], e[3]): e[4] for e in effects if names[e[1]] == 'epic_attack'}
for a in actions:
    x = epic_x.get((a[0], a[1]))
    here = frames[a[0]][0].get(a[1])
    if x is not None and here and x >= here[0]:
        a[2] = 2

# 대조: 평타/기술/궁 코드 다음 틱(또는 그 다음)에 해당 쿨다운이 오르는가
check = defaultdict(lambda: [0, 0])
for tick, h, slot in actions:
    if catalog[h][0] != 'champion':
        continue
    ok = False
    for d in (0, 1, 2):
        if 0 < tick + d < len(frames):
            a, b = frames[tick + d - 1][1].get(h), frames[tick + d][1].get(h)
            if a and b and b[slot] > a[slot] + 2:
                ok = True
    check[slot][0] += ok
    check[slot][1] += 1
tower_ok = sum(catalog[e[3]][0] == 'tower' for e in effects if names[e[1]].endswith('tower_attack') and e[3])
tower_n = sum(names[e[1]].endswith('tower_attack') for e in effects)

art = {}
for n in names:
    art[n] = None
    for e in REG['entries']:
        if e['name'] == n and int(e['pc'], 16) < PROJ_START and e['vtable'] == EFFECT_VT:
            s = [x['s'] for x in e['data'] if 's' in x]
            tail = bytes.fromhex(e['data'][-1]['hex'])
            art[n] = {'key': short(s[0]), 'tag': s[1], 'follow': bool(tail[5]), 'evidence': f"AnimationEffectViewSystem 등록 {e['pc']}"}
            break
for i in range(1, 7):  # GamblerDice: 등록 값이 눈의 수, 그림은 gambler_dice 시트의 num1..6 (그리기 코드 문자열은 미확인 = 추정)
    if f'gambler_dice_{i}' in art:
        art[f'gambler_dice_{i}'] = {'key': 'skill_effect/gambler_dice', 'tag': f'num{i}', 'follow': True, 'evidence': '그리기 0x2a6b3c0 의 시트 skill_effect/gambler_dice(태그 rand·resu·dest…), 눈 태그는 등록 값 기준 추정', 'hold': 0.8}
(ROOT / '_cache/effects/effect_art.json').write_text(json.dumps({'gameVersion': '0.7.3', 'names': names, 'table': art}, ensure_ascii=False, indent=1), 'utf-8')
m = json.loads(MAN.read_text('utf-8'))
m['actions'] = sorted(actions)
m['effects'] = sorted(effects)
m['effectNames'] = names
MAN.write_text(json.dumps(m, ensure_ascii=False), 'utf-8')
report = {'챔피언 아닌 공격': dict(Counter(catalog[a[1]][1] for a in actions if catalog[a[1]][0] != 'champion')), '행동': {k: v for k, v in sorted(check.items())}, '이펙트수': len(effects), '이름별': dict(Counter(names[e[1]] for e in effects).most_common()),
          '타워공격 시전자=타워': [tower_ok, tower_n], '그림 없음': [n for n in names if not art[n]], '건너뜀': dict(skipped)}
(ROOT / '_tmp/logs/effect_events_v5.json').write_text(json.dumps(report, ensure_ascii=False, indent=1), 'utf-8')
print(json.dumps(report, ensure_ascii=False))
