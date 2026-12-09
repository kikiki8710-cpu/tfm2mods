"""ingame_lab 0.8.0 가드·호출부 바이트 채록(신 exe 실측)"""
from h import *
BS = chr(92)


def hx(b):
    return ''.join(BS + 'x%02x' % c for c in b)


for nm, a, n in (('BUILD_DEMO', 0x2de6f0, 17), ('DROP_DRAW', 0x953f70, 12), ('DROP_SIM', 0x9578e0, 14),
                 ('EXP', 0x1bcdf30, 19), ('MODDED', 0x1991460, 17)):
    print(nm, hex(a), hx(N.read(a, n)))
for nm, a, n in (('TITLE_CALL', 0x9f8fe0, 5), ('LAUNCH', 0x2deda6, 5), ('ROSTER', 0x2defa7, 5),
                 ('PICKB', 0x2df65e, 5), ('PICKR', 0x2dfade, 5), ('REMB', 0x2df747, 5), ('REMR', 0x2dfb9d, 5),
                 ('BLOOP', 0x2dfa42, 10), ('RLOOP', 0x2dfea3, 10), ('SKIP', 0x2dfa96, 7), ('SIMSTEP', 0x979297, 5),
                 ('DRAW', 0x979506, 5), ('KEEP', 0x979517, 8), ('PREP', 0x32eb1f4, 12), ('GROW', 0x4626de0, 12)):
    b = N.read(a, n)
    ins = dis('N', a, 16)[0]
    print(nm, hex(a), hx(b), '|', ins.mnemonic, ins.op_str)
pr('O', 0x1eb91f0, 0x14)
pr('N', 0x1991460, 0x14)
