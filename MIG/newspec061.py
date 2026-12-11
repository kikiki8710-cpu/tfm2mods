# -*- coding: utf-8 -*-
r"""newspec061 — 0.6.1 기계어로 쓴 초안(draft_*.md)을 원장(specs20.json) 끝에 **새 명세로 추가**한다(2026-09-24).

addspec.py 는 0.5.8 IR 범위(ir_file/ir_from/ir_to)를 필수로 요구해 0.6.1 신규 함수에는 맞지 않는다.
이 도구는 IR 없이(ir=None) 추가하고, 시그니처는 초안의 `tcx:` 줄을 `signature.tcx_061` 로 싣는다.

    python -X utf8 MIG\newspec061.py <addr hex> <draft.md> [--dry]

초안 형식(drafts\NEWBRIEF.md):
  ## meta     — `- name:` · `- src:` · `- src_line:` · `- one_line:` · `- tcx:` 줄
  ## params   — | i | name | type | role |
  ## 변화 요약(선택) · ## logic · ## reads · ## writes · ## constants · ## calls · ## unknown  (재검토 초안과 같은 규격)
추가 뒤: mkspec3(증분) → specgate --only N.
"""
import datetime, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
SPEC = os.path.join(HERE, '_spec', 'specs20.json')


def sections(md):
    out, cur = {}, None
    for line in md.split('\n'):
        m = re.match(r'^##\s+(.+?)\s*$', line)
        if m:
            cur = m.group(1).strip(); out[cur] = []
        elif cur:
            out[cur].append(line)
    return {k: '\n'.join(v).strip() for k, v in out.items()}


def table(txt):
    rows = []
    for line in txt.split('\n'):
        if not line.startswith('|') or re.match(r'^\|\s*:?-', line):
            continue
        rows.append([c.strip() for c in line.strip().strip('|').split('|')])
    return rows[1:] if rows else []


def split_offs(off, field):
    offs = [o.strip() for o in re.split(r'\s*[/,·]\s*', off)]
    fields = [f.strip() for f in re.split(r'\s*/\s*', field)]
    if len(fields) != len(offs):
        fields = [field] * len(offs)
    return [(m.group(1), f) for o, f in zip(offs, fields) for m in [re.search(r'\+?(0x[0-9a-f]+)', o)] if m]


def bullets(txt):
    items, cur = [], None
    for line in txt.split('\n'):
        if re.match(r'^\s*[-*]\s+', line) and not line.startswith('  '):
            if cur: items.append(cur)
            cur = re.sub(r'^\s*[-*]\s+', '', line).strip()
        elif line.strip() and cur is not None:
            cur += ' ' + line.strip()
    if cur: items.append(cur)
    return items


def memrows(txt):
    out = []
    for c in table(txt):
        if len(c) < 3: continue
        for o, f in split_offs(c[1], c[2]):
            out.append({"base": c[0].replace('`', ''), "off": o, "field": f.replace('`', '')})
    return out


def build(addr, draft):
    md = io.open(draft, encoding='utf-8').read(); S = sections(md)
    meta = {}
    for line in S.get('meta', '').split('\n'):
        m = re.match(r'^\s*[-*]?\s*(name|src|src_line|one_line|tcx)\s*:\s*(.+?)\s*$', line)
        if m: meta[m.group(1)] = m.group(2).strip('` ')
    for k in ('name', 'src', 'one_line'):
        if not meta.get(k):
            raise SystemExit(u'✗ meta.%s 없음 — %s' % (k, draft))
    lg = S.get('logic', '')
    m = re.search(r'```[a-z]*\n(.*?)```', lg, re.S)
    logic = (m.group(1) if m else lg).rstrip() + ('\n' + lg[m.end():].strip() if m and lg[m.end():].strip() else '')
    logic = re.sub(r'(?m)^```\w*\s*$', '', logic).strip('\n')
    params = []
    for c in table(S.get('params', '')):
        if len(c) >= 3:
            try: ii = int(c[0])
            except Exception: ii = len(params)
            params.append({"i": ii, "name": c[1].strip('`'), "type": c[2].strip('`'), "role": (c[3] if len(c) > 3 else '')})
    consts = []
    for c in table(S.get('constants', '')):
        if len(c) < 3: continue
        try: val = int(c[0].split()[0].replace(',', ''))
        except Exception: val = c[0]
        consts.append({"value": val, "hex": c[1].split()[0] if c[1] else '', "role": c[2]})
    calls = [{"target": c[0].split()[0], "what": c[1]} for c in table(S.get('calls', '')) if len(c) >= 2 and c[0]]
    src = meta['src'].replace('/', '\\')
    stem = os.path.splitext(os.path.basename(src))[0]
    name = meta['name']
    sid = '%s__%s__%s' % (stem, re.sub(r'\W+', '_', name.split('::')[-1]).strip('_')[:40], addr)
    try: sl = int(re.sub(r'\D.*$', '', meta.get('src_line', '')) or 0) or None
    except Exception: sl = None
    try:
        from mkspec20 import layer_of
        layer = layer_of(src)
    except Exception:
        layer = u'기타'
    today = str(datetime.date.today())
    return dict(
        id=sid, name=name, sym=None, src=src, src_line=sl, layer=layer, ir=None, base_round='061', rounds=[],
        one_line=meta['one_line'],
        signature={"params": params, "returns": None, "tcx_061": meta.get('tcx') or None},
        logic=logic, reads=memrows(S.get('reads', '')), writes=memrows(S.get('writes', '')),
        constants=consts, calls=calls, knobs=[],
        unknown=bullets(S.get('unknown', '')), changes_061=bullets(S.get('변화 요약', '')),
        exe={"addr": addr.lower().replace('0x', ''), "evidence": u"capstone 디스어셈(0.6.1) · 서브에이전트 초안(%s) 을 메인이 반영" % os.path.basename(draft)},
        resolved=[], new_knobs=[], still_unknown=[],
        history=[u"%s 신규(0.6.1) — 0.6.1 기계어로 처음 작성(newspec061)" % today])


def main():
    a = sys.argv[1:]
    if len(a) < 2:
        print(__doc__); return 2
    rec = build(a[0], a[1])
    D = json.load(io.open(SPEC, encoding='utf-8'))
    if any((s.get('exe') or {}).get('addr') == rec['exe']['addr'] for s in D['specs']):
        print(u'✗ 이미 원장에 있는 주소 0x%s' % rec['exe']['addr']); return 1
    if any(s['id'] == rec['id'] for s in D['specs']):
        rec['id'] += '_b'
    if '--dry' in a:
        print(json.dumps(rec, ensure_ascii=False, indent=1)[:2000]); return 0
    D['specs'].append(rec)
    from safewrite import save as _save; _save(SPEC, D)
    print(u'추가 #%d %s (0x%s) · reads %d · consts %d · calls %d' % (len(D['specs']) - 1, rec['name'], rec['exe']['addr'], len(rec['reads']), len(rec['constants']), len(rec['calls'])))
    return 0


if __name__ == '__main__':
    sys.exit(main())
