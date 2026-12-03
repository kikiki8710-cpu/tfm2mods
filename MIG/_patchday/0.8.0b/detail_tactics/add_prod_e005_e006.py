"""0.8.0b 새 전술 2개를 배포판(tfm2_detail_tactics)에 넣는다 — v0.3.1 (2026-12-03).

유저 결정(12-03): 1호기 다시보기 A/B 에서 경기 결과를 바꾼 두 후보 「둘 다 넣어」.
  E005 = NEW_B N11 lane_pressure_wait_radius (QA F010 · SET2 HIGH 11:21 패 → 19:10 승 재현)
  E006 = NEW_B N19 recall_channel_guard      (QA F018 · SET1 끔 4:17 패 → 13:7 승 재현)
저장 번호는 0.7.2 E001~E004 다음(extra_verified 끝 · 기존 저장 ID 보존). QA 의 F0xx 번호는 쓰지 않는다.
하는 일(배포판만 · 한 번만 실행 — 이미 들어 있으면 멈춘다):
 1. re/NEW_B.json 의 두 전술 → tools/targets/extra_verified_0.8.0.json 끝(E005·E006 · 한국어 이름·설명).
 2. tools/visible_extras.json 에 E005·E006 (화면 표시).
 3. tools/gen_extras.py 고정 개수 16→18 · 72→74 · 표시 33→35.
 4. src/extra_lane.rs 끝에 lane_press_reach / lane_press_reach_le, tools/verify_default_equiv.py PORT 에 같은 식 · 전술 수 104→106.
 5. tools/i18n/tactics_en.json 에 영어 이름·설명.
그다음(손으로): 유닛테스트 개수 · gen_sites → gen_lang_en → verify_default_equiv → build_local -RunTests → 매니페스트.
"""
import json, os, sys
BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
PROD = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'tfm2_detail_tactics')
P = lambda *a: os.path.join(PROD, *a)

NEW = {
    'lane_pressure_wait_radius': dict(
        audit_id='E005', name='라인 압박 감지 거리(%)',
        desc='상대 웨이브 선두가 우리 라인 대기 지점에 이 거리 안으로 들어오면 라인이 밀린다고 보고 막으러 간다(100 = 9만). 높이면 더 일찍 막으러 간다',
        en_name='Lane Push Detection Range (%)',
        en_desc='Enemy wave lead within this range of our lane wait spot counts as lane pressure and draws a defender (100 = 90000). Higher = earlier.'),
    'recall_channel_guard': dict(
        audit_id='E006', name='귀환 채널 보호',
        desc='켜면(원래) 귀환 채널 중인 라이너를 후퇴 판정·하위 플랜이 끊지 않는다(0.8.0 새 동작). 끄면 0.7.4 처럼 다른 판단이 귀환을 끊을 수 있다',
        en_name='Protect Recall Channel',
        en_desc='On (default): retreat checks and sub-plans keep a laner recall going (new in 0.8.0). Off: other decisions may cancel it, as in 0.7.4.'),
}

# 1. 원천 JSON
cands = {t['id']: t for t in json.load(open(os.path.join(HERE, 're', 'NEW_B.json'), encoding='utf-8'))['tactics']}
vp = P('tools', 'targets', 'extra_verified_0.8.0.json')
v = json.load(open(vp, encoding='utf-8'))
have = {t['id'] for t in v['tactics']} | {t.get('audit_id') for t in v['tactics']}
for tid, m in NEW.items():
    if tid in have or m['audit_id'] in have:
        sys.exit('이미 들어 있음: ' + tid)
assert len(v['tactics']) == 16, len(v['tactics'])
for tid, m in NEW.items():
    c = cands[tid]
    assert c['status'] == 'READY', tid
    sites = []
    for s in c['sites']:
        s = dict(s)
        s['window_name'] = '%s@%s' % (tid, s['rva'])
        sites.append(s)
    v['tactics'].append({'audit_id': m['audit_id'], 'id': tid, 'name': m['name'], 'desc': m['desc'],
                         'scope': c['scope'], 'default': c['default'], 'low': c['low'], 'high': c['high'],
                         'min': c['min'], 'max': c['max'], 'kind': c['kind'], 'tab': c['tab'],
                         'pos_mask': c.get('pos_mask', 31), 'sites': sites})
raw = open(vp, 'rb').read()
nl = '\r\n' if b'\r\n' in raw else '\n'
open(vp, 'w', encoding='utf-8', newline='').write(json.dumps(v, ensure_ascii=False, indent=2).replace('\n', nl) + nl)

# 2. 화면 표시
xp = P('tools', 'visible_extras.json')
x = json.load(open(xp, encoding='utf-8'))
assert len(x['audit_ids']) == 33
x['audit_ids'] += ['E005', 'E006']
raw = open(xp, 'rb').read(); nl = '\r\n' if b'\r\n' in raw else '\n'
open(xp, 'w', encoding='utf-8', newline='').write(json.dumps(x, ensure_ascii=False, indent=2).replace('\n', nl) + nl)


def sub(path, pairs):
    s = open(path, encoding='utf-8', newline='').read()
    for a, b in pairs:
        assert s.count(a) == 1, (path, a, s.count(a))
        s = s.replace(a, b)
    open(path, 'w', encoding='utf-8', newline='').write(s)


# 3. 고정 개수
sub(P('tools', 'gen_extras.py'), [
    ("assert len(verified['tactics'])==16   # 12 + 0.7.2 신설 E001~E004(후방 추가 · 기존 번호 보존)",
     "assert len(verified['tactics'])==18   # 12 + 0.7.2 신설 E001~E004 + 0.8.0b 신설 E005·E006(후방 추가 · 기존 번호 보존)"),
    ("assert len(rows)==72 and len({t['id'] for t in rows})==72", "assert len(rows)==74 and len({t['id'] for t in rows})==74"),
    ("assert len(visible)==33 and", "assert len(visible)==35 and"),
    ("assert len({p['tactic'] for p in patches})+len(unsupported)==72", "assert len({p['tactic'] for p in patches})+len(unsupported)==74"),
])

# 4. 콜백 · 등가 검사
lp = P('src', 'extra_lane.rs')
raw = open(lp, 'rb').read(); crlf = b'\r\n' in raw
txt = raw.decode('utf-8')
assert 'fn lane_press' not in txt
nl = '\r\n' if crlf else '\n'
for c in cands['lane_pressure_wait_radius']['calc']:
    txt = txt.rstrip() + nl + '// 0.8.0b 신설 E005 lane_pressure_wait_radius (NEW_B N11)' + nl + c['rust'].replace('\n', nl) + nl
open(lp, 'wb').write(txt.encode('utf-8'))
ep = P('tools', 'verify_default_equiv.py')
anchor = "    'combat_negative': lambda f, v: -n(v, 0, 1000),\n"
port = ''.join("    '%s': %s,\n" % (c['fn'], c['port'].strip().rstrip(',')) for c in cands['lane_pressure_wait_radius']['calc'])
s = open(ep, encoding='utf-8', newline='').read()
if '\r\n' in s:
    anchor = anchor.replace('\n', '\r\n'); port = port.replace('\n', '\r\n')
open(ep, 'w', encoding='utf-8', newline='').write(s)
sub(ep, [(anchor, anchor + port), ('assert len(tacs) == 104, len(tacs)', 'assert len(tacs) == 106, len(tacs)')])

# 5. 영어
# 이 파일은 indent 1 · 일부 \u 이스케이프라 통째로 다시 쓰면 서식이 바뀐다 → 마지막 전술 뒤에 글자로 끼워 넣는다
jp = P('tools', 'i18n', 'tactics_en.json')
s = open(jp, encoding='utf-8', newline='').read()
nl = '\r\n' if '\r\n' in s else '\n'
j = json.loads(s)
end = '"' + nl + '  }' + nl + ' },' + nl + ' "note"'
assert s.count(end) == 1, '끼울 자리'
add = ''
for tid, m in NEW.items():
    assert tid not in j['tactics']
    assert m['en_name'].isascii() and m['en_desc'].isascii()
    assert len(m['en_name']) <= 40 and len(m['en_desc']) <= 140, (tid, len(m['en_name']), len(m['en_desc']))
    add += ',' + nl + '  ' + json.dumps(tid) + ': {' + nl + '   "name": ' + json.dumps(m['en_name']) + ',' + nl + '   "desc": ' + json.dumps(m['en_desc']) + nl + '  }'
s = s.replace(end, '"' + nl + '  }' + add + nl + ' },' + nl + ' "note"')
j2 = json.loads(s)
assert len(j2['tactics']) == len(j['tactics']) + 2
open(jp, 'w', encoding='utf-8', newline='').write(s)
print('배포판에 E005·E006 추가 완료 — 다음: 유닛테스트 개수 · gen_sites · gen_lang_en · 등가 · 빌드')
