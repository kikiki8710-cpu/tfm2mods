# -*- coding: utf-8 -*-
"""banpick_view_plus 픽 카드 .ui: 부모(:empty)에 걸린 label 스타일을 글자 라벨 자신에게 옮긴다(바닐라와 같은 자리).
0.7.4 부터 부모 스타일의 글꼴이 자식 라벨로 안 내려와 한글이 네모·굵기 얇음."""
import re, sys
sys.stdout.reconfigure(encoding='utf-8')
W = '--write' in sys.argv
for side in ('blue', 'red'):
    p = r'F:\claude\tfm2mods\banpick_view_plus\ui\layout\banpick\%s_pick_slot.ui' % side
    raw = open(p, 'rb').read()
    nl = b'\r\n' if b'\r\n' in raw else b'\n'
    L = raw.decode('utf-8').replace('\r\n', '\n').split('\n')
    st, rm, add = [], set(), {}
    for i, l in enumerate(L):
        s = l.strip()
        if s.endswith('{'):
            m = re.match(r'#?([\w\-]+)\s*:\s*(\w+)?', s)
            st.append(dict(i=i, kind=m.group(2) if m else None, style=None, si=None, font=False))
        elif st and re.match(r'@"asset/base/style/main#\w*label";', s):
            st[-1]['style'], st[-1]['si'] = s, i
        elif st and s.startswith('font:'):
            st[-1]['font'] = True
        if s == '}':
            n = st.pop()
            if n['kind'] == 'label' and not n['style'] and not n['font']:
                par = [x for x in st if x['style']]
                assert par and par[-1]['kind'] == 'empty', (side, i)
                add[n['i']] = par[-1]['style']; rm.add(par[-1]['si'])
    out = []
    for i, l in enumerate(L):
        if i in rm:
            continue
        out.append(l)
        if i in add:
            ind = re.match(r'\s*', l).group(0) + '  '
            out.append(ind + add[i])
    print(side, 'labels', len(add), 'parents', len(rm), 'lines', len(L), '->', len(out))
    if W:
        open(p, 'wb').write('\n'.join(out).encode('utf-8').replace(b'\n', nl))
