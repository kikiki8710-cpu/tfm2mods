# 0.7.4 릴리스 절 덧붙이기(heredoc) 때 `release\0.7.4` 의 \0 이 NUL 로 들어간 것을 되돌린다.
import glob, os, sys
sys.stdout.reconfigure(encoding='utf-8')
BS = bytes([92])
R = 'F:/claude/tfm2/.claude/worktrees/salary-transfer-fee-analysis-1bf168/mods_report/'
for p in sorted(glob.glob(R + '*/02_구현정보.md') + glob.glob(R + '_0.7.4*.md') + glob.glob(R + '_검증_체크리스트_0.7.4.md') + glob.glob(R + 'banpick_view_plus/*.md')):
    b = open(p, 'rb').read()
    ctl = [(i, c) for i, c in enumerate(b) if c < 32 and c not in (10, 13, 9)]
    if not ctl:
        continue
    n = b.replace(b'release\x00.7.4', b'release' + BS + b'0.7.4')
    rest = [c for c in n if c < 32 and c not in (10, 13, 9)]
    print(os.path.basename(os.path.dirname(p)), 'ctl', len(ctl), '-> rest', len(rest), n[n.find(b'release' + BS + b'0.7.4'):][:40])
    open(p, 'wb').write(n)
