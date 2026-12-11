# -*- coding: utf-8 -*-
r"""bulk061 — 코드가 0.5.8 과 같은(IDENTICAL/SHIFTED) 명세를 0.6.1 표기로 일괄 정리한다.

    python MIG\bulk061.py --preview 5 [--only 12,13]     # 바뀔 내용 미리보기(원장 불변)
    python MIG\bulk061.py --apply                         # 원장에 적용(백업 후)

하는 일(내용 판정은 건드리지 않는다):
  1. 0.5.8 IR 근거 표기 제거 — 표(reads/writes/constants/knobs/signature)의 note 류는 절 단위로, logic·unknown 은 괄호/주석 단위로.
     줄바꿈은 절대 건드리지 않는다(2026-09-24 logic 줄 병합 사고 재발 방지).
  2. 확정된 0.6.x 오프셋 대응표 적용(표의 base 가 맞을 때만).
  3. SHIFTED 함수는 logic 의 옛 줄번호 `Lnnn` 을 aidiff 가 잰 모듈 시프트만큼 옮긴다(IDENTICAL 은 그대로).
대상: exe.addr_058 이 있고, 0.5.8→0.6.1 이 EDITED 가 아닌 명세 중 아직 0.6.1 재작성/재라벨 이력이 없는 것.
"""
import argparse, datetime, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
SPEC = os.path.join(HERE, "_spec", "specs20.json")
ARCH = r"C:\Users\jungs\Desktop\claude\tfm2"

LABEL = re.compile(r'm\d\d\.ll|aux m\d|aux\b|%\d{2,}|배치 ?[A-Z]\b|오라클|\bIR\b|_verify\d+|g\d\d\.ll|\bL\d{5}\b|\bdbg\b|tcxdict|DeadArgElim|readnone|noalias|dereferenceable|!\d{4,}|\bdefine\b|\bdeclare\b|\bgep \d+|qcspec|divtable|\bphi\b|\bicmp\b|\bselect\b')
PAREN = re.compile(r'[ \t]*\((?:[^()\n]*(?:m\d\d\.ll|aux|%\d{2,}|\bIR\b|오라클|\bdbg\b|\bL\d{4,5}\b|_verify|g\d\d\.ll|\bphi\b|\bicmp\b|tcxdict|\bgep\b)[^()\n]*)\)')
BRACK = re.compile(r'[ \t]*\[(?:[^\[\]\n]*(?:m\d\d\.ll|aux|%\d{2,}|\bIR\b|오라클|tcxdict)[^\[\]\n]*)\]')
NUMBR = re.compile(r'[ 	]*\[\s*\d{4,6}(?:\s*[~,·]\s*\d{3,6})*(?:\s*[~,·]\s*[%L]?\w+)*\s*\]')
# 0.6.x 오프셋 대응(검증 완료분만): (base 접두, 옛 off) → 새 off
OFFMAP = {("PlayerState", "0x930"): "0xa00", ("PlayerState", "0x9c0"): "0xa90",
          ("ChampionCache", "0x230"): "0x260", ("ChampionCache", "0x258"): "0x288",
          ("Blackboard", "0x78"): "0x1d0"}   # ⚠addr_058 없는 0.6.x 원본 명세에는 적용 금지(Blackboard+0x78 = 0.6.x 공유 경합 상태)


def clean_note(t):
    if not isinstance(t, str) or not LABEL.search(t):
        return t
    prev = None
    while prev != t:
        prev = t
        t = PAREN.sub('', t)
        t = BRACK.sub('', t)
    parts = re.split(r'\s·\s|;\s|\s\|\s', t)
    return ' · '.join(p.strip() for p in parts if p.strip() and not LABEL.search(p))


def clean_logic(L, shifts):
    out = []
    for line in L.split('\n'):
        orig = line
        prev = None
        while prev != line:
            prev = line
            line = PAREN.sub('', line)
            line = BRACK.sub('', line)
            line = NUMBR.sub('', line)
        # 줄 끝 주석 안의 IR 근거 토막만 제거(주석 본문은 유지)
        m = re.search(r'//(.*)$', line)
        if m and LABEL.search(m.group(1)):
            body = m.group(1)
            parts = re.split(r'\s·\s|;\s', body)
            keep = [p for p in parts if not LABEL.search(p)]
            line = line[:m.start()].rstrip() + (('   //' + ' · '.join(keep)) if keep and ''.join(keep).strip() else '')
        line = re.sub(r'(PlayerState\s*\+\s*)0x930', r'\g<1>0xa00', line)
        line = re.sub(r'(PlayerState\s*\+\s*)0x9c0', r'\g<1>0xa90', line)
        line = re.sub(r'(info\.team\s*\(\s*[@+]?)0x930', r'\g<1>0xa00', line)
        line = re.sub(r'(info\.position[^()\n]{0,12}\(\s*[@+]?)0x9c0', r'\g<1>0xa90', line)
        if re.search(r'\bteam\b', line):
            line = re.sub(r'(?<![0-9a-fx])0x930\b', '0xa00', line)
        if re.search(r'\bposition\b|\bpos\b', line):
            line = re.sub(r'(?<![0-9a-fx])0x9c0\b', '0xa90', line)
        if shifts is not None:
            sh = lambda n: str(int(n) + shifts)
            line = re.sub(r'(//\s*)(\d{3,4})(?:(~)(\d{3,4}))?(?=[:\s—]|$)',
                          lambda mm: mm.group(1) + sh(mm.group(2)) + ((mm.group(3) + sh(mm.group(4))) if mm.group(3) else ''), line)
            line = re.sub(r'\bL(\d{2,4})(?:(~|-)(\d{2,4}))?\b',
                          lambda mm: 'L' + sh(mm.group(1)) + ((mm.group(2) + sh(mm.group(3))) if mm.group(2) else ''), line)
            # 본 모듈 행 참조 ':NNN' / ':NNN~MMM' (단, 'file.rs:NNN' 은 다른 모듈일 수 있어 건드리지 않는다)
            line = re.sub(r'(?<=[\s(])\:(\d{2,4})(?:(~)(\d{2,4}))?\b',
                          lambda mm: ':' + sh(mm.group(1)) + ((mm.group(2) + sh(mm.group(3))) if mm.group(2) else ''), line)
        if orig.strip() and not line.strip():
            continue                                    # IR 근거만 있던 줄은 지운다
        out.append(line)
    return '\n'.join(out)


def remap_rows(rows):
    for r in rows or []:
        if not isinstance(r, dict):
            continue
        base = str(r.get('base', ''))
        k = 'offset' if 'offset' in r else 'off'
        for (b, o), n in OFFMAP.items():
            if base.startswith(b) and r.get(k) == o:
                r[k] = n
        for f in ('note', 'name', 'field', 'value', 'meaning', 'role', 'effect', 'where', 'what', 'base'):
            if isinstance(r.get(f), str):
                c = clean_note(r[f])
                if f == 'base':
                    c = re.sub(r',?\s*지역\s*%\d+|\s*%\d+', '', r[f]).replace('()', '')
                r[f] = c


def targets(D):
    done_mark = ('0.6.1 재작성', '0.6.1 재라벨', '0.6.1 재핀', '신규(0.6.1)')
    out = []
    for i, s in enumerate(D['specs']):
        e = s.get('exe') or {}
        rp = e.get('repin') or ''
        if 'EDITED' in rp or 'MERGED' in rp or e.get('stale'):
            continue
        if any(any(m in h for m in done_mark) for h in (s.get('history') or [])):
            continue
        blob = json.dumps({k: v for k, v in s.items() if k not in ('history', 'exe')}, ensure_ascii=False)
        if LABEL.search(blob) or '0x930' in blob or '0x9c0' in blob:
            out.append(i)
    return out


def shift_of(s, cache):
    """0.5.8→0.6.1 본 모듈 행 시프트(IDENTICAL 이면 0, 모르면 None)."""
    e = s.get('exe') or {}
    rp = e.get('repin') or ''
    if '0.6.0(IDENTICAL)→0.6.1(IDENTICAL)' in rp:
        return 0
    if not e.get('addr_058'):
        return None
    import aidiff as A
    if 'imgs' not in cache:
        cache['imgs'] = (A.load(os.path.join(ARCH, 'tfm2_0.5.8', 'TeamfightManager2.exe'), 'game-ai'),
                         A.load(os.path.join(ARCH, 'tfm2_0.6.1', 'TeamfightManager2.exe'), 'game-ai'))
    (io_, fo), (in_, fn) = cache['imgs']
    ko, kn = io_.owner(int(e['addr_058'], 16)), in_.owner(int(e['addr'], 16))
    if ko not in fo or kn not in fn:
        return None
    ms = A.mod_shifts(fo[ko], fn[kn])
    own = os.path.basename(str(s.get('src') or '')).lower()
    for mod, (d, n, lost, born) in ms.items():
        if mod.lower().endswith(own) and not lost and not born:
            return d
    return None


def process(s, cache):
    s = json.loads(json.dumps(s, ensure_ascii=False))
    sh = shift_of(s, cache)
    if isinstance(s.get('logic'), str):
        s['logic'] = clean_logic(s['logic'], sh if sh else None)
    for f in ('reads', 'writes', 'constants', 'knobs', 'calls'):
        remap_rows(s.get(f))
    if isinstance(s.get('signature'), dict):
        for p in s['signature'].get('params', []):
            for f in ('note', 'type'):
                if isinstance(p.get(f), str):
                    p[f] = clean_note(p[f])
            for k in [k for k in p if k not in ('i', 'name', 'type', 'note', 'role')]:
                p.pop(k)
        for k in [k for k in s['signature'] if k not in ('params', 'returns')]:
            s['signature'].pop(k)
        if isinstance(s['signature'].get('returns'), str):
            s['signature']['returns'] = clean_note(s['signature']['returns'])
    if isinstance(s.get('one_line'), str):
        s['one_line'] = clean_note(s['one_line'])
    u = []
    for x in s.get('unknown') or []:
        c = clean_note(x) if isinstance(x, str) else x
        if c:
            u.append(c)
    s['unknown'] = u
    for k in ('resolved', 'new_knobs', 'still_unknown', 'rounds'):
        if k in s:
            s[k] = []
    s['ir'] = None
    if sh is not None and s.get('src_line'):
        s['src_line'] = int(s['src_line']) + sh
    return s, sh


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--preview', type=int, default=0)
    ap.add_argument('--only')
    ap.add_argument('--apply', action='store_true')
    a = ap.parse_args()
    D = json.load(io.open(SPEC, encoding='utf-8'))
    T = [int(x) for x in a.only.split(',')] if a.only else targets(D)
    print('대상 %d개' % len(T))
    cache = {}
    if a.preview:
        for i in T[:a.preview]:
            s0 = D['specs'][i]
            s1, sh = process(s0, cache)
            print('=' * 90); print('#%d %s  시프트 %s' % (i, s0['name'], sh))
            print('--- logic 앞 1500자'); print(s1.get('logic', '')[:1500])
            left = LABEL.findall(json.dumps({k: v for k, v in s1.items() if k not in ('history', 'exe')}, ensure_ascii=False))
            print('--- 남은 라벨', len(left), left[:10])
        return
    if a.apply:
        bak = SPEC.replace('.json', '.bak-%s-bulk061.json' % datetime.date.today())
        io.open(bak, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        today = str(datetime.date.today())
        for i in T:
            s1, sh = process(D['specs'][i], cache)
            s1.setdefault('history', []).append("%s 0.6.1 일괄 정리(bulk061) — 코드 동일(aidiff) · 0.5.8 IR 근거 표기 제거 · 오프셋 대응표 · 줄 시프트 %s" % (today, sh))
            D['specs'][i] = s1
        io.open(SPEC, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        print('적용 %d개 · 백업 %s' % (len(T), bak))


if __name__ == '__main__':
    main()
