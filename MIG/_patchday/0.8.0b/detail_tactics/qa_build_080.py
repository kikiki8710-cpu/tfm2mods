"""0.8.0b 새 전술 후보 시험 빌드 준비 — 배포판(tfm2_detail_tactics v0.3.0)은 건드리지 않고 QA 복사본에만 후보를 붙인다 (2026-12-03).

유저 지시(12-03): 「새 전술 후보는 테스트할 준비 해봐」 → 「그럼 그렇게」.
입력 = re/NEW_A.json · re/NEW_B.json (NEWBRIEF 형식 · status READY 인 후보만).
하는 일(QA = F:\\claude\\tfm2mods\\_qa_dt080_newtac):
 1. 배포판의 src/*.rs · tools/*.py · tools/targets/*_0.8.0.json 을 QA 로 다시 복사(배포판 수정을 따라감).
 2. QA gen_extras.py 의 고정 개수(verified 16 · rows 72) 를 후보 수만큼 늘린다 · QA micro.rs CAP 256 → 320.
 3. READY 후보를 QA extra_verified_0.8.0.json 끝에 붙인다(audit_id F001~ · 기존 저장 번호 보존 = 0.7.2 E001~E004 와 같은 방식 · 화면 표시 안 함).
 4. 후보 calc 의 rust 를 QA src/<file> 끝에, port 를 QA verify_default_equiv.py PORT 표에 넣는다.
 5. QA mod_info version 을 0.3.0-qa<N> 으로.
그다음(손으로): QA 에서 gen_sites --exe 0.8.0b --ver 0.8.0 → verify_default_equiv → build_local.ps1(cargo --features replay_ab 로).
사용: python -X utf8 qa_build_080.py [--only N1,N4 ...] [--qa 1]
"""
import argparse, glob, json, os, re, shutil, sys
BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
PROD = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'tfm2_detail_tactics')
QA = os.path.join('F:' + BS, 'claude', 'tfm2mods', '_qa_dt080_newtac')
ap = argparse.ArgumentParser()
ap.add_argument('--only', default='')
ap.add_argument('--qa', default='1')
a = ap.parse_args()
only = {x.strip() for x in a.only.split(',') if x.strip()}


def cp(rel):
    src = os.path.join(PROD, rel); dst = os.path.join(QA, rel)
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copyfile(src, dst)


# 1. 배포판 따라가기
for p in glob.glob(os.path.join(PROD, 'src', '*.rs')):
    cp(os.path.relpath(p, PROD))
for p in glob.glob(os.path.join(PROD, 'tools', '*.py')):
    cp(os.path.relpath(p, PROD))
for p in glob.glob(os.path.join(PROD, 'tools', 'targets', '*_0.8.0.json')):
    cp(os.path.relpath(p, PROD))
for f in ('Cargo.toml', 'mod.mod_info', 'build_local.ps1', 'package_local.ps1'):
    cp(f)

# 후보 모으기
cands = []
for g in ('NEW_A', 'NEW_B'):
    p = os.path.join(HERE, 're', g + '.json')
    if not os.path.exists(p):
        print('없음', p); continue
    for t in json.load(open(p, encoding='utf-8'))['tactics']:
        t['_group'] = g
        cands.append(t)
ready = [t for t in cands if t.get('status') == 'READY' and (not only or t.get('cand') in only or t['id'] in only)]
print('후보', len(cands), 'READY', len(ready), [t['id'] for t in ready])
if not ready:
    sys.exit('READY 후보 없음')

# 3. extra_verified 에 붙이기
vp = os.path.join(QA, 'tools', 'targets', 'extra_verified_0.8.0.json')
v = json.load(open(vp, encoding='utf-8'))
base_n = len(v['tactics'])
ids = {t['id'] for t in v['tactics']}
for i, t in enumerate(ready, 1):
    assert t['id'] not in ids, t['id']
    aud = 'F%03d' % i
    sites = []
    for s in t['sites']:
        s = {k: x for k, x in s.items() if k not in ('dynamic_asm',)}
        s['window_name'] = '%s@%s' % (t['id'], s['rva'])
        sites.append(s)
    nt = {'audit_id': aud, 'id': t['id'], 'name': t.get('name') or ('[시험] ' + t['id']), 'desc': t.get('desc') or t.get('meaning', ''),
          'scope': t['scope'], 'default': t['default'], 'low': t['low'], 'high': t['high'], 'min': t['min'], 'max': t['max'],
          'kind': t.get('kind', 'Value'), 'tab': t['tab'], 'pos_mask': t.get('pos_mask', 31), 'sites': sites}
    v['tactics'].append(nt)
json.dump(v, open(vp, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=2)
n_new = len(ready)

# 2. 고정 개수·CAP
gp = os.path.join(QA, 'tools', 'gen_extras.py')
s = open(gp, encoding='utf-8').read()
s = s.replace("assert len(verified['tactics'])==16", "assert len(verified['tactics'])==%d" % (base_n + n_new))
s = s.replace("assert len(rows)==72 and len({t['id'] for t in rows})==72", "assert len(rows)==%d and len({t['id'] for t in rows})==%d" % (72 + n_new, 72 + n_new))
s = s.replace("assert len({p['tactic'] for p in patches})+len(unsupported)==72", "assert len({p['tactic'] for p in patches})+len(unsupported)==%d" % (72 + n_new))
open(gp, 'w', encoding='utf-8', newline='').write(s)
mp = os.path.join(QA, 'src', 'micro.rs')
s = open(mp, encoding='utf-8', newline='').read()
s = s.replace('pub(crate) const CAP:usize=256;', 'pub(crate) const CAP:usize=320; // QA: 새 전술 후보 창')
open(mp, 'w', encoding='utf-8', newline='').write(s)

# 4. 콜백
port_lines = []
allsrc = ''.join(open(p, encoding='utf-8').read() for p in glob.glob(os.path.join(QA, 'src', '*.rs')))
seen_fn = set()
for t in ready:
    for c in t.get('calc') or []:
        if ('fn %s(' % c['fn']) in allsrc or c['fn'] in seen_fn:
            print('기존 콜백 재사용', c['fn'])   # NEW_A: same_lane_retry · finish_reach_lt/le 는 배포판에 이미 있음
            continue
        seen_fn.add(c['fn'])
        fp = os.path.join(QA, 'src', c['file'])
        raw = open(fp, 'rb').read(); crlf = b'\r\n' in raw
        txt = raw.decode('utf-8')
        assert ('fn %s(' % c['fn']) not in txt, ('콜백 이름 겹침', c['fn'])
        nl = '\r\n' if crlf else '\n'
        txt = txt.rstrip() + nl + '// QA 0.8.0b 새 전술 후보 ' + t['id'] + nl + c['rust'] + nl
        open(fp, 'wb').write(txt.encode('utf-8'))
        pt = c['port'].strip().rstrip(',')
        if re.match(r"^'[A-Za-z0-9_]+'\s*:", pt):   # NEW_A 는 port 에 「'이름': lambda …」 꼴로 적었다
            port_lines.append('    %s,\n' % pt)
        else:
            port_lines.append("    '%s': %s,\n" % (c['fn'], pt))
ep = os.path.join(QA, 'tools', 'verify_default_equiv.py')
s = open(ep, encoding='utf-8', newline='').read()
anchor = "    'combat_negative': lambda f, v: -n(v, 0, 1000),\n"
assert anchor in s
s = s.replace(anchor, anchor + '    # QA 0.8.0b 새 전술 후보\n' + ''.join(port_lines), 1)
assert 'assert len(tacs) == 104, len(tacs)' in s
s = s.replace('assert len(tacs) == 104, len(tacs)', 'assert len(tacs) == %d, len(tacs)' % (104 + n_new))
open(ep, 'w', encoding='utf-8', newline='').write(s)

# 5. 버전
ip = os.path.join(QA, 'mod.mod_info')
s = open(ip, encoding='utf-8', newline='').read()
s = re.sub(r'"version": "0\.3\.0"', '"version": "0.3.0-qa%s"' % a.qa, s, count=1)
open(ip, 'w', encoding='utf-8', newline='').write(s)
print('QA 준비 완료 · 새 전술', n_new, '· 창', sum(len(t['sites']) for t in ready), '→', QA)
