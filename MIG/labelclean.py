# -*- coding: utf-8 -*-
r"""labelclean — 원장 전 명세에서 0.5.8 IR 근거 표기(mNN.ll · %NN · 오라클 · 배치 · noalias 등)만 걷어낸다.
오프셋·판정 내용은 건드리지 않는다(bulk061 의 clean_note/clean_logic 재사용, OFFMAP 미적용).
    python MIG\labelclean.py [--apply]
"""
import datetime, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import bulk061 as B
SPEC = os.path.join(HERE, '_spec', 'specs20.json')


def walk(x):
    if isinstance(x, str):
        return B.clean_note(x)
    if isinstance(x, list):
        return [y for y in (walk(v) for v in x) if y not in ('', None)]
    if isinstance(x, dict):
        return {k: (v if k in ('base', 'off', 'offset', 'hex', 'target', 'i', 'name', 'field') else walk(v)) for k, v in x.items()}
    return x


def main():
    D = json.load(io.open(SPEC, encoding='utf-8'))
    n = 0
    for s in D['specs']:
        before = json.dumps({k: v for k, v in s.items() if k not in ('history', 'exe')}, ensure_ascii=False)
        if not B.LABEL.search(before) and s.get('ir') is None:
            continue
        if isinstance(s.get('logic'), str):
            L = B.clean_logic(s['logic'], None)
            out = []
            for line in L.split(chr(10)):
                st = line.strip()
                if B.LABEL.search(line):
                    line = re.sub(r'/\*[^*]*?(?:' + B.LABEL.pattern + r')[^*]*?\*/', '', line)   # 인라인 /* IR … */ 주석
                    st = line.strip()
                if B.LABEL.search(line) and re.match(r'(분기 순서|극성|IR 구조|IR:|순수 함수|튜플 비교|순회|find_map 순회|근거|★선언|주의 \d)', st):
                    continue                                      # IR 독해 근거만 적은 산문 줄
                if B.LABEL.search(line) and (st.startswith('※') or st.startswith('- ') or st.startswith('//')):
                    c = B.clean_note(line)
                    if not c.strip() or c.strip() in ('※', '-', '//'):
                        continue                                  # 근거 표기만 있던 각주 줄
                    line = c
                out.append(line)
            s['logic'] = chr(10).join(out)
        for f in ('reads', 'writes', 'constants', 'knobs', 'calls', 'signature', 'unknown', 'one_line', 'notes'):
            if f in s:
                s[f] = walk(s[f])
        s['ir'] = None
        for k in ('resolved', 'new_knobs', 'still_unknown', 'rounds'):
            if k in s: s[k] = []
        after = json.dumps({k: v for k, v in s.items() if k not in ('history', 'exe')}, ensure_ascii=False)
        if after != before:
            n += 1
            s.setdefault('history', []).append('%s 0.5.8 IR 근거 표기 정리(labelclean) — 내용 불변' % datetime.date.today())
    left = sum(1 for s in D['specs'] if B.LABEL.search(json.dumps({k: v for k, v in s.items() if k not in ('history', 'exe')}, ensure_ascii=False)))
    print('정리 %d개 · 라벨 남은 명세 %d' % (n, left))
    if '--apply' in sys.argv:
        bak = SPEC.replace('.json', '.bak-%s-labelclean.json' % datetime.datetime.now().strftime('%Y-%m-%d-%H%M%S'))
        io.open(bak, 'w', encoding='utf-8', newline='').write(io.open(SPEC, encoding='utf-8').read())
        io.open(SPEC, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        print('적용 · 백업 ' + bak)


if __name__ == '__main__':
    main()
