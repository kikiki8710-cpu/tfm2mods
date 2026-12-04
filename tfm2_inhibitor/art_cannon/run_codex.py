"""대포 미니언 그림 — codex exec 1회(유료 OpenAI Images API 는 codex 가 ..\\art\\py310 으로 직접). 로그 = raw/codex_run.jsonl · 마지막 글 = out/codex_last.md
art_minion\\run_codex.py(슈퍼미니언 · 11-26)와 같은 방식. 실행: python -I run_codex.py"""
#   python -I run_codex.py morgard  → prompts\codex_brief_morgard.txt · out\codex_last_morgard.md · raw\codex_run_morgard.jsonl (12-04 모르가드판)
import glob, os, subprocess, sys
D = os.path.dirname(os.path.abspath(__file__))
TAG = ('_' + sys.argv[1]) if len(sys.argv) > 1 else ''
CX = sorted(glob.glob(os.environ['LOCALAPPDATA'] + '/OpenAI/Codex/bin/*/codex.exe'), key=os.path.getmtime)[-1]
msg = open(os.path.join(D, 'prompts', 'codex_brief' + TAG + '.txt'), encoding='utf-8').read()
cmd = [CX, 'exec', '--skip-git-repo-check', '-s', 'workspace-write', '-c', 'sandbox_workspace_write.network_access=true',
       '--json', '-C', D, '-i', os.path.join(D, 'refs', 'ref_minions_x8.png'),
       '-o', os.path.join(D, 'out', 'codex_last' + TAG + '.md'), '-']
with open(os.path.join(D, 'raw', 'codex_run' + TAG + '.jsonl'), 'wb') as fo:
    r = subprocess.run(cmd, input=msg.encode('utf-8'), stdout=fo, stderr=subprocess.STDOUT, timeout=3 * 3600)
print('codex rc', r.returncode)
