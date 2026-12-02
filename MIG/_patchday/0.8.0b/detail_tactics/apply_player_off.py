# 0.8.0b: Player(GamePlayer) 판단 필드 Δ+0x60 — athlete 0x810→0x870 · team 0x820→0x880 · position 0x8b0→0x910
# 근거 = re/G1.md 맨 위(GamePlayer Debug 0x1a1bab0↔0x194a810 대조) · G2·G3·G4 독립 일치. 대상 = micro.rs · verified_candidates.rs(손 코드).
# sites.rs 는 생성물이라 여기서 고치지 않는다(targets 의 Src 에 든 0x820 등은 승격·생성 뒤 따로 검사).
import os, re
BS = chr(92)
SRC = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'tfm2_detail_tactics', 'src')
MAP = {'0x810': '0x870', '0x820': '0x880', '0x8b0': '0x910'}
pat = re.compile(r'0x(810|820|8b0)(?![0-9a-fA-F])')
for fn in ('micro.rs', 'verified_candidates.rs'):
    p = os.path.join(SRC, fn)
    s = open(p, encoding='utf-8').read()
    n = len(pat.findall(s))
    s2 = pat.sub(lambda m: MAP[m.group(0)], s)
    if fn == 'micro.rs':
        old = '// 0.7.2 에서 둘 다 -0x28 이동(0.7.1 이하 0x238·0x288). 엔티티 쪽 +0x5b8 은 그대로.'
        new = (old + '\n// 0.8.0b: 캐시 칸 0x210/0x260 그대로(헬퍼 0xe83c00→0xf482d0) · 엔티티 id 칸만 +0x5b8→+0x640(이 모드는 안 읽음).\n'
               '// 0.8.0b: Player 판단 필드 Δ+0x60 — athlete 0x810→0x870 · team 0x820→0x880 · position 0x8b0→0x910(GamePlayer Debug 대조 · 0.8.0b 창판정 G1).')
        assert old in s2
        s2 = s2.replace(old, new)
    open(p, 'w', encoding='utf-8', newline='').write(s2)
    print(fn, '바꾼 곳', n, '남은 구 변위', len(pat.findall(s2)))
