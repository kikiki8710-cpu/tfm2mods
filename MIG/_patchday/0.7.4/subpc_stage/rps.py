# -*- coding: utf-8 -*-
"""1호기에서 로컬 ps1 파일을 돌린다(UTF-16 base64 인코딩). python rps.py <file.ps1> [인자...]  — 인자는 $args 로 받는다."""
import base64, os, subprocess, sys
ps = open(sys.argv[1], encoding='utf-8-sig').read()
if len(sys.argv) > 2:
    ps = '$args = @(' + ','.join("'" + a.replace("'", "''") + "'" for a in sys.argv[2:]) + ')' + chr(10) + ps
ps = "$ProgressPreference='SilentlyContinue'" + chr(10) + ps
e = base64.b64encode(ps.encode('utf-16le')).decode()
r = subprocess.run(['ssh', '-i', os.path.expanduser('~/.ssh/subpc_ed25519'), '-o', 'BatchMode=yes', '-o', 'ConnectTimeout=8',
                    'owner@192.168.11.59', 'powershell -NoProfile -EncodedCommand ' + e], capture_output=True)
sys.stdout.reconfigure(encoding='utf-8')
print(r.stdout.decode('utf-8', 'replace'))
err = r.stderr.decode('utf-8', 'replace')
if '<Objs' in err:
    err = err[:err.find('#< CLIXML')] if '#< CLIXML' in err else ''
if err.strip():
    print('STDERR', err[-1500:])
sys.exit(r.returncode)
