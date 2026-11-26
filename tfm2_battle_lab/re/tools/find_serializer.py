"""필드명 조각들을 RIP 상대로 가장 많이 참조하는 함수 = 그 구조체의 serde 직렬화(또는 방문자) 함수 후보.
사용: python find_serializer.py <exe> <필드1> <필드2> ... (필드 순서 = 직렬화 순서 · 연속 문자열 표에서 찾는다)
출력: 후보 함수별 참조 필드 수. 그다음 serlayout.py 로 (필드, 오프셋) 표를 뽑는다."""
import sys, struct, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE
p = PE(sys.argv[1]); d = p.d
fields = sys.argv[2:]
blob = ''.join(fields).encode()
hits = []
i = d.find(blob)
while i != -1:
    hits.append(i); i = d.find(blob, i + 1)
print('연속 필드표', len(hits), [hex(p.rva_of_off(h)) for h in hits])
targets = {}
for h in hits:
    o = p.rva_of_off(h)
    for f in fields:
        targets[o] = f; o += len(f)
_, tva, tvs, trp, trs = p.sec('.text')
t = d[trp:trp + trs]
by = {}
for k in range(3, len(t) - 4):
    if (t[k - 1] & 0xc7) != 0x05:
        continue
    tg = tva + k + 4 + struct.unpack_from('<i', t, k)[0]
    if tg in targets:
        f = p.func_of(tva + k)
        by.setdefault(f[0] if f else -1, set()).add(targets[tg])
for fn, fs in sorted(by.items(), key=lambda x: -len(x[1]))[:8]:
    sz = p.func_of(fn)
    print('func 0x%x size %s 필드 %d/%d' % (fn, hex(sz[1] - sz[0]) if sz else '?', len(fs), len(fields)))
