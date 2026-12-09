"""G2 격리 사본(F:/cache/g2_080_src)에서 repin apply / mig_verify rebase·check·coverage 를 돌린다.
battle_lab 원본(lab/src·app/src)은 다른 세션이 0.8.0b 베타로 쓰는 중이라 건드리지 않는다(2026-12-09 G2).
사용: python -X utf8 iso.py apply <mod> [--write]  |  rebase <mod>  |  check <mod>  |  coverage <mod>"""
import os, sys, argparse
ISO = 'F:/cache/g2_080_src'
os.environ['MIG_MANIFEST_DIR'] = os.path.join(ISO, 'MIG', 'manifest')
sys.path.insert(0, 'F:/claude/tfm2mods/MIG')
import mig_verify as MV  # noqa: E402
import repin  # noqa: E402
MV.ROOT = ISO
repin.ROOT = ISO
assert MV.MAND == os.environ['MIG_MANIFEST_DIR'], MV.MAND
EXE = 'F:/claude/tfm2/tfm2_0.8.0/TeamfightManager2.exe'
MAP = 'F:/claude/tfm2mods/MIG/repin_map_080_G2.final.json'
cmd, mod = sys.argv[1], sys.argv[2]
if cmd == 'apply':
    repin.cmd_apply([mod], argparse.Namespace(map=MAP, write='--write' in sys.argv, ver='0.8.0'))
elif cmd == 'rebase':
    MV.cmd_rebase(mod, EXE)
elif cmd == 'check':
    sys.exit(MV.cmd_check([mod], EXE))
elif cmd == 'coverage':
    MV.cmd_coverage([mod])
