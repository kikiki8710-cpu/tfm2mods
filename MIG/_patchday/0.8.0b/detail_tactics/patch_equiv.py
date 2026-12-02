# verify_default_equiv.py 의 콜백 PORT 표·RELATION·MUTATE 를 0.8.0b 콜백 수정에 맞춘다(Rust 쪽 수정과 1:1 · 창판정 G1~G5 calc_fix).
import os
BS = chr(92)
P = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'tfm2_detail_tactics', 'tools', 'verify_default_equiv.py')
raw = open(P, 'rb').read()
crlf = b'\r\n' in raw
s = raw.decode('utf-8').replace('\r\n', '\n')
R = [
    ("    'trade_hp_divisor': lambda f, v: f.reg(1) // n(v, 1, 32),\n",
     "    'trade_hp_divisor': lambda f, v: f.reg(1) // n(v, 1, 32),\n"
     "    'trade_hp_divisor_rdx': lambda f, v: f.reg(2) // n(v, 1, 32),   # 0.8.0b 117c5af\n"
     "    'trade_hp_divisor_rax': lambda f, v: f.reg(0) // n(v, 1, 32),   # 0.8.0b 117be0e\n"),
    ("    'relocate_mid_result': lambda f, v: f.reg(2) + f.reg(1) + rel(v, 30000),\n",
     "    'relocate_mid_result': lambda f, v: f.reg(7) + f.reg(2) + rel(v, 30000),   # 0.8.0b rdi+rdx\n"),
    ("    'relocate_outer_result': lambda f, v: f.reg(2) + f.reg(1) + rel(v, 70000),\n",
     "    'relocate_outer_result': lambda f, v: f.reg(7) + f.reg(2) + rel(v, 70000),   # 0.8.0b rdi+rdx\n"),
    ("    'move_penalty_result': lambda f, v: f.reg(12) - n(v, 0, 1000),\n    'gank_deadline'",
     "    'move_penalty_result': lambda f, v: f.reg(12) - n(v, 0, 1000),\n"
     "    'move_penalty_result_rsi': lambda f, v: f.reg(6) - n(v, 0, 1000),   # 0.8.0b fa2d67\n    'gank_deadline'"),
    ("    'gank_deadline': lambda f, v: tpsm(f.mem(5, 0x138), v) if rng(v) else None,\n",
     "    'gank_deadline': lambda f, v: tpsm(f.reg(7), v) if rng(v) else None,   # 0.8.0b TPS=rdi\n"),
    ("    'lane_range_b': lambda f, v: f.reg(3) * (v + 2) if rng(v) else None,\n",
     "    'lane_range_b': lambda f, v: f.reg(7) * (v + 2) if rng(v) else None,   # 0.8.0b rdi\n"),
    ("    'lane_call_cap': lambda f, v: tpsm(f.mem2(7, 8, 0x12f8), v) if rng(v) else None,\n",
     "    'lane_call_cap': lambda f, v: tpsm(f.mem2(6, 8, 0x12f8), v) if rng(v) else None,   # 0.8.0b rsi\n"),
    ("    'finish_seconds3': lambda f, v: f.reg(15) * n(v, 1, 30),\n    'finish_increment2': lambda f, v: f.reg(15) * (n(v, 1, 30) - 2),\n"
     "    'camp_survival_margin': lambda f, v: scale(f.mem(5, -0x10), n(v, 0, 300)),\n",
     "    'finish_seconds3': lambda f, v: f.reg(9) * n(v, 1, 30),   # 0.8.0b r9\n    'finish_increment2': lambda f, v: f.reg(9) * (n(v, 1, 30) - 2),\n"
     "    'camp_survival_margin': lambda f, v: scale(f.mem(5, -0x8), n(v, 0, 300)),   # 0.8.0b [rbp-8]\n"),
    ("def _gank_rel(regs, rd):\n    regs[0] = rd(RBP + 0x138) * 4",
     "def _gank_rel(regs, rd):\n    regs[7] = regs[7] % 1000 + 1   # 0.8.0b: TPS=rdi(@1077c0d) → lea rax,[rdi*4](@1077c14) → 창\n    regs[0] = regs[7] * 4\n    return\n    regs[0] = rd(RBP + 0x138) * 4"),
    ("    'lane_call_cap': _tps_rel(7, 1, 2),", "    'lane_call_cap': _tps_rel(6, 1, 2),   # 0.8.0b rsi(구 rdi)"),
    # 음성 대조 = 0.7.4 입력(이번에 바뀐 것)
    ("    'move_penalty_result': lambda f, v: f.reg(13) - n(v, 0, 1000),\n",
     "    'move_penalty_result_rsi': lambda f, v: f.reg(12) - n(v, 0, 1000),   # 0.7.4 값\n"),
    ("    'lane_range_b': lambda f, v: f.reg(12) * (v + 2),\n", "    'lane_range_b': lambda f, v: f.reg(3) * (v + 2),   # 0.7.4 값\n"),
    ("    'finish_seconds3': lambda f, v: f.reg(14) * n(v, 1, 30),\n    'finish_increment2': lambda f, v: f.reg(14) * (n(v, 1, 30) - 2),\n"
     "    'camp_survival_margin': lambda f, v: scale(f.mem(5, -0x20), n(v, 0, 300)),\n"
     "    'gank_deadline': lambda f, v: tpsm(f.mem(5, 0x130), v),   # 0.7.2 값\n",
     "    'finish_seconds3': lambda f, v: f.reg(15) * n(v, 1, 30),   # 0.7.4 값\n    'finish_increment2': lambda f, v: f.reg(15) * (n(v, 1, 30) - 2),\n"
     "    'camp_survival_margin': lambda f, v: scale(f.mem(5, -0x10), n(v, 0, 300)),\n"
     "    'gank_deadline': lambda f, v: tpsm(f.mem(5, 0x138), v),   # 0.7.4 값\n"
     "    'relocate_mid_result': lambda f, v: f.reg(2) + f.reg(1) + rel(v, 30000),   # 0.7.4 값\n"
     "    'lane_call_cap': lambda f, v: tpsm(f.mem2(7, 8, 0x12f8), v),   # 0.7.4 값\n"
     "    'trade_hp_divisor_rdx': lambda f, v: f.reg(1) // n(v, 1, 32),   # 0.7.4 값\n"),
]
for a, b in R:
    assert s.count(a) == 1, a[:70]
    s = s.replace(a, b)
if crlf:
    s = s.replace('\n', '\r\n')
open(P, 'wb').write(s.encode('utf-8'))
print('ok', 'crlf' if crlf else 'lf')
