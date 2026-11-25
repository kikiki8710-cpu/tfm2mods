# -*- coding: utf-8 -*-
r"""spec_table.csv(기계 판정) + 사람 판정 → spec_final.csv · spec_final.md (2026-11-25)

기계 판정 「내용 바뀜」 28개를 diffs\<rva>.txt 로 읽고 원인을 적었다. 판정 칸 = 명령 열이 다르지만 조건·상수·칸·호출 순서가 같으면 「코드 생성만」.
"""
import csv, collections, os
HERE = os.path.dirname(os.path.abspath(__file__))
V = '벡터 push 코드 생성(길이를 메모리에서 바로 +1 · 길이 재적재 · 이동을 16B 통째로 · 빈 포인터 8 재적재 없음)'
T = 'TLS 칸 자리만 이동'
H = {
 'f2abd0': V, 'f2d140': V + ' + 스택 칸·분기 놓임', 'ec7e20': V + ' + 프레임 0x3b8→0x3c8', 'eb6540': V + ' + 프레임 0x878→0x868',
 'ea72b0': V + ' (함수 자체가 push)', 'eaaf20': V + ' + 부르는 push 사본이 하나로 합쳐짐',
 'ebc0e0': V + ' + 목록 모으기 반복 2곳이 새 함수 0xf97ba0 으로 빠짐(거르기 함수 fe41c0→fdfb70 168/168 같음) + 프레임 0x688→0x678',
 'ea6d20': V, 'ed2280': V, '1098be0': V + ' + 스택 칸·레지스터 · 프레임 0x528→0x538', 'fd9950': V, 'fdc920': V,
 'fd41a0': V + ' + sret 포인터를 [rbp+0x78] 로 옮겨 재적재(창 안에 mov 1개 낌) + 패닉 갈래 사본',
 'edb080': V, '100a350': V, '100bd00': V, '100adf0': V, '101af60': V + ' + 레지스터 대신 스택 칸 재적재', 'fc91f0': V, '10b6330': V, 'f8f580': V,
 'f34c90': V, 'f1bdb0': V, '1979210': '패닉 인자 3칸을 갈래 앞/뒤 어디서 쓰나(디버그 계수기)',
 '1003cf0': T + ' +0x21970→+0x21978(난수 키)', '1e905b0': T + ' +0x21440→+0x21410', '1e92fe0': T + ' +0x21440→+0x21410',
 'ecd8a0': '@ECD8A0@',
}
rows = list(csv.DictReader(open(os.path.join(HERE, 'spec_table.csv'), encoding='utf-8-sig')))
ecd = open(os.path.join(HERE, 'ecd8a0_verdict.txt'), encoding='utf-8').read().strip() if os.path.exists(os.path.join(HERE, 'ecd8a0_verdict.txt')) else ''
c = collections.Counter(); out = []
for r in rows:
    k = r['rva_0.7.3']
    if r['판정'] == '내용 바뀜':
        why = H[k]
        if why == '@ECD8A0@':
            why = ecd or '조사 중'
        fin = '코드 생성만' if not why.startswith(('뜻 바뀜', '조사 중')) else why.split(':')[0]
    else:
        why, fin = '', r['판정']
    c[fin] += 1
    out.append(dict(r, 최종=fin, 원인=why))
with open(os.path.join(HERE, 'spec_final.csv'), 'w', encoding='utf-8-sig', newline='') as f:
    w = csv.DictWriter(f, fieldnames=list(out[0])); w.writeheader(); w.writerows(out)
area = collections.defaultdict(collections.Counter)
for r in out:
    area[r['구역']][r['최종']] += 1
L = ['# 명세_073 2,015함수 × 0.7.4 대조 (기계 + 사람)', '', '| 최종 | 함수 |', '|---|---:|'] + ['| %s | %d |' % kv for kv in c.most_common()]
L += ['', '| 구역 | 같음 | 코드 생성만 | 그 밖 |', '|---|---:|---:|---:|']
for a in sorted(area):
    x = area[a]
    L.append('| %s | %d | %d | %d |' % (a, x['같음'], x['코드 생성만'], sum(x.values()) - x['같음'] - x['코드 생성만']))
L += ['', '## 명령이 달라진 %d개' % sum(1 for r in out if r['원인']), '', '| 0.7.3 | 0.7.4 | 명령 수 | 이름 | 원인 |', '|---|---|---|---|---|']
for r in out:
    if r['원인']:
        L.append('| %s | %s | %s→%s | %s | %s |' % (r['rva_0.7.3'], r['rva_0.7.4'], r['구 명령'], r['신 명령'], r['이름'].replace('|', '/')[:70], r['원인']))
open(os.path.join(HERE, 'spec_final.md'), 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
print(c)
