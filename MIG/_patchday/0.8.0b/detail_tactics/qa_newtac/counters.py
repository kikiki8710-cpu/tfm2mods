"""상세전술 QA 로그(detail_tactics.log)의 마지막 진단 블록을 전술 단위로 묶는다 (12-03 1호기 QA 실행 세션).

사용: python -X utf8 counters.py <detail_tactics.log> [--json out.json] [--frame N]
전술 번호 = tactics.rs TACTICS 표 순서 + 1 (#1 = combat_retreat_hp).
"""
import json, os, re, sys
SRC = os.path.join('F:' + chr(92), 'claude', 'tfm2mods', '_qa_dt080_newtac', 'src')

def tactics():
    t = open(os.path.join(SRC, 'tactics.rs'), encoding='utf-8').read()
    body = t[t.index('pub static TACTICS'):]
    return [(m.group(2), m.group(3), m.group(1)) for m in re.finditer(r'\b([vt])\("([^"]+)",\s*"([^"]+)"', body)]

def patches():
    s = open(os.path.join(SRC, 'sites.rs'), encoding='utf-8').read()
    return [(m.group(1), int(m.group(2))) for m in re.finditer(r'Patch \{ name: "([^"]+)", tactic: (\d+)', s)]

def blocks(path):
    out = {}
    pat = re.compile(r'^\[(\d+)\] (\S+@0x[0-9a-f]+) calls=(\d+) mine=(\d+) applied=(\d+) subject_reject=(\d+)')
    for line in open(path, encoding='utf-8', errors='replace'):
        m = pat.match(line)
        if m:
            f = int(m.group(1))
            out.setdefault(f, {})[m.group(2)] = tuple(int(m.group(i)) for i in range(3, 7))
    return out

def main():
    a = sys.argv[1:]
    log = a[0]
    tac = tactics(); pat = patches()
    bl = blocks(log)
    if not bl:
        print('진단 블록 없음'); return
    frame = int(a[a.index('--frame') + 1]) if '--frame' in a else max(bl)
    cur = bl[frame]
    rows = []
    for i, (tid, knob, kind) in enumerate(tac):
        names = [n for n, ti in pat if ti == i]
        c = [cur.get(n, (0, 0, 0, 0)) for n in names]
        rows.append({'no': i + 1, 'id': tid, 'knob': knob, 'kind': kind, 'windows': len(names),
                     'calls': sum(x[0] for x in c), 'mine': sum(x[1] for x in c), 'applied': sum(x[2] for x in c),
                     'subject_reject': sum(x[3] for x in c),
                     'per_window': {n: dict(zip(('calls', 'mine', 'applied', 'subject_reject'), cur.get(n, (0, 0, 0, 0)))) for n in names}})
    print('frame', frame, '창', len(pat), '전술', len(tac), '블록 수', len(bl))
    for r in rows:
        flag = ''
        if r['mine'] and r['subject_reject']:
            flag = ' <-- mine>0 & reject>0'
        print('#%-3d %-34s 창%-2d calls=%-9d mine=%-8d applied=%-8d reject=%d%s' % (r['no'], r['id'], r['windows'], r['calls'], r['mine'], r['applied'], r['subject_reject'], flag))
    if '--json' in a:
        json.dump({'frame': frame, 'rows': rows}, open(a[a.index('--json') + 1], 'w', encoding='utf-8'), ensure_ascii=False, indent=1)

main()
