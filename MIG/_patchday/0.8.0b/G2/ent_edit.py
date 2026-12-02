"""0.8.0b 개체(Entity) 오프셋 치환 — battle_lab spells.rs/probe.rs + summoner_spells hooks.rs/matchhook.rs.
근거: 시전 개시 구 0x1be33f0/0x1bd3560/0x1be1e80 ↔ 신 0x1ca75f0/0x1c979a0/0x1ca68e0 · SLOT_RANGE_OK 0x1b68e60 ↔ 0x17f1750 ·
aiwide 공통원인 §2-3 (0x620→0x6a8 · 0x638→0x6c0 · 0x668→0x6f0 · 0x678→0x708 · 0x468→0x4e0) · 효과 vt 모양 getter +0x278→+0x318 (vtslot.log 216/230 + 모양 꼴 전수 212/232 → 229/251).
바이트 단위(newline 보존)."""
import re, sys
ENT = {0x68: 0xc8, 0x70: 0xd0, 0x78: 0xd8, 0x80: 0xe0, 0x88: 0xe8, 0x90: 0xf0, 0x98: 0xf8, 0x2a8: 0x308, 0x2b0: 0x310,
       0x430: 0x4a8, 0x468: 0x4e0, 0x488: 0x500, 0x5c0: 0x648, 0x620: 0x6a8, 0x638: 0x6c0, 0x668: 0x6f0, 0x678: 0x708}
B = 'F:/claude/tfm2mods/'
# (파일, 변수 이름 정규식) — 개체 포인터로 쓰는 이름만
FILES = [(B + 'tfm2_battle_lab/lab/src/spells.rs', r'(?:a\.ep|b\.ep|ep)'),
         (B + 'tfm2_battle_lab/lab/src/probe.rs', r'(?:e|c)'),
         (B + 'tfm2_summoner_spells/src/hooks.rs', r'(?:e|c)'),
         (B + 'tfm2_summoner_spells/src/matchhook.rs', r'(?:ents\[i\])')]
write = '--write' in sys.argv
for path, var in FILES:
    s = open(path, 'rb').read().decode('utf-8')
    n = 0
    def rep(m):
        global n
        v = int(m.group(2), 16)
        if v not in ENT: return m.group(0)
        n += 1
        return '%s + 0x%x' % (m.group(1), ENT[v])
    s2 = re.sub(r'(?<![\w.])(' + var + r') \+ 0x([0-9a-f]+)\b', rep, s)
    # 칸 역산(probe.rs:274 rax - e - 0x488)
    k = s2.count('rax - e - 0x488'); s2 = s2.replace('rax - e - 0x488', 'rax - e - 0x500'); n += k
    # 효과 vt 모양 getter
    k = s2.count('vt + 0x278'); s2 = s2.replace('vt + 0x278', 'vt + 0x318'); n += k
    print(path.split('/')[-1], '치환', n)
    if write and s2 != s:
        open(path, 'wb').write(s2.encode('utf-8'))
