# 0.7.4 소스 손수정(바이트 치환 · 줄바꿈 보존)
from pathlib import Path
M = Path(r'F:/claude/tfm2mods/tfm2_detail_tactics')
R = [('mod.mod_info', [('>=0.7.3, <0.7.4', '>=0.7.4, <0.7.5'), ('Built for game 0.7.3.', 'Built for game 0.7.4.')]),
     ('src/micro.rs', [('(0.7.3 0xe4fcff ·', '(0.7.4 0xe4b92f · 0.7.3 0xe4fcff ·'), ('je 0xe4f362`', 'je 0xe4af92`'), ('(3,Some(4),0xe4f362)', '(3,Some(4),0xe4af92)')])]
for f, rs in R:
    b = (M / f).read_bytes()
    for a, c in rs:
        assert b.count(a.encode()) == 1, (f, a, b.count(a.encode()))
        b = b.replace(a.encode(), c.encode())
    (M / f).write_bytes(b)
