import subprocess, base64, os
ps = open(os.path.join(os.path.dirname(os.path.abspath(__file__)),''+__import__('sys').argv[1]+''),encoding='utf-8').read()
e = base64.b64encode(ps.encode('utf-16le')).decode()
r = subprocess.run(['ssh','-i',os.path.expanduser('~/.ssh/subpc_ed25519'),'-o','BatchMode=yes','-o','ConnectTimeout=8','owner@192.168.11.59','powershell -NoProfile -EncodedCommand '+e],capture_output=True)
print(r.returncode); print(r.stdout.decode('utf-8','replace'))
