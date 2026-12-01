# -*- coding: utf-8 -*-
"""v4 재생 자료에 투사체의 실제 종류(내부 이름)·생성 틱·이동 종류를 합쳐 replay_v5 를 만든다 (0.7.3, key 0).

입력: _cache/replay_v4/classified.ndjson, _cache/effect_read/key0_probe.ndjson (읽기 전용 재생기 기록)
출력: _cache/replay_v5/classified.ndjson + _cache/effects/kind_art.json
기존 v4 의 값은 하나도 바꾸지 않는다(끝에 SHA 로 확인).
"""
import hashlib
import itertools
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
V4 = ROOT / '_cache/replay_v4/classified.ndjson'
PROBE = ROOT / '_cache/effect_read/key0_probe.ndjson'
OUT = ROOT / '_cache/replay_v5'
OUT.mkdir(exist_ok=True)
REG = json.loads((ROOT / '_tmp/logs/view_registry_22a64e0_073.json').read_text('utf-8'))
PROJ_START = 0x22b49c0  # 투사체 표가 시작되는 등록 코드 위치(첫 항목 swordman_skill)

VT = {'0x4299fc8': 'animated', '0x429a0b8': 'sprite', '0x429a130': 'three_phase', '0x429f978': 'trail_sprite',
      '0x429fa68': 'trail_animated', '0x429f9f0': 'gunner_skill2', '0x429f8b0': 'icemage_skill2',
      '0x42a0580': 'gambler_skill2', '0x42a05f8': 'gambler_ult'}
EFFECT_VT = '0x4299ee8'  # AnimationEffectViewSystem
# 전용 코드(등록 객체 크기 0)의 그림: 그리기 함수가 만드는 문자열에서 읽은 것(closure_strings.py)
CUSTOM = {'gambler_ult': ('champions/gambler', 'ult_coin_animation', '0x216bd60'),
          'gambler_skill2_range': ('champions/gambler', 'skill2_effect', '0x2d24b40')}


def short(key):
    for p in ('asset/base/aseprite_resources/', 'asset/base/'):
        if key.startswith(p):
            return key[len(p):]
    return key


def art_of(e):
    for c in (e.get('closures') or {}).values():
        return c['strings']
    return [x['s'] for x in e['data'] if 's' in x] if isinstance(e['data'], list) else []


names = Counter()


def probe_frames():
    with PROBE.open(encoding='utf-8') as f:
        for line in f:
            if line.startswith('{"type":"rawProjectileProbe"'):
                yield json.loads(line)


def v4_lines():
    with V4.open(encoding='utf-8') as f:
        yield from f


kinds = []
kind_index = {}
digest4, digest5 = hashlib.sha256(), hashlib.sha256()
probes = probe_frames()
rows = 0
last = {}
with (OUT / 'classified.ndjson').open('w', encoding='utf-8', newline='\n') as out:
    for line in v4_lines():
        d = json.loads(line)
        if d['type'] == 'header':
            d['version'] = 5
            out.write(json.dumps(d, ensure_ascii=False, separators=(',', ':')) + '\n')
            continue
        if d['type'] != 'frame':
            out.write(line if line.endswith('\n') else line + '\n')
            continue
        p = next(probes)
        assert p['tick'] == d['tick'] and p['count'] == len(d['projectiles']) == d['projectileCount'], d['tick']
        pk = []
        for raw, row in zip(p['records'], d['projectiles']):
            assert raw['handle'] == row[0], (d['tick'], raw['handle'], row)
            k = raw['kindKey']
            if k not in kind_index:
                kind_index[k] = len(kinds)
                kinds.append(k)
            names[k] += 1
            pk.append([raw['internalId'], kind_index[k], raw['spawnTick'], raw['motionTag']])
            rows += 1
        digest4.update(json.dumps(d, sort_keys=True, separators=(',', ':')).encode())
        d['pk'] = pk
        out.write(json.dumps(d, ensure_ascii=False, separators=(',', ':')) + '\n')
        e = {k: v for k, v in d.items() if k != 'pk'}
        digest5.update(json.dumps(e, sort_keys=True, separators=(',', ':')).encode())
assert digest4.hexdigest() == digest5.hexdigest()

table = {}
for k in kinds:
    item = {'index': kind_index[k], 'rows': names[k], 'system': None, 'key': None, 'tags': [], 'evidence': None, 'hit': None}
    for e in REG['entries']:
        if e['name'] != k:
            continue
        pc = int(e['pc'], 16)
        a = art_of(e)
        if e['vtable'] == EFFECT_VT and len(a) >= 2 and item['hit'] is None:
            item['hit'] = {'key': short(a[0]), 'tag': a[1], 'evidence': f"AnimationEffectViewSystem 등록 {e['pc']}"}
        elif pc >= PROJ_START and e['vtable'] in VT and item['system'] is None:
            item['system'] = VT[e['vtable']]
            item['evidence'] = f"등록 {e['pc']} vtable {e['vtable']}"
            if a:
                item['key'] = short(a[0])
                item['tags'] = a[1:] or ['idle']
            elif k in CUSTOM:
                item['key'], tag, fn = CUSTOM[k]
                item['tags'] = [tag]
                item['evidence'] += f' 그리기 {fn}'
    table[k] = item
(ROOT / '_cache/effects/kind_art.json').write_text(json.dumps({'gameVersion': '0.7.3', 'kinds': kinds, 'table': table}, ensure_ascii=False, indent=1), 'utf-8')
print('행', rows, '종류', len(kinds), 'v4 값 그대로 SHA', digest5.hexdigest()[:16])
for k, v in table.items():
    print(repr(k), v['system'], v['key'], v['tags'], '| hit', v['hit'] and (v['hit']['key'], v['hit']['tag']))
