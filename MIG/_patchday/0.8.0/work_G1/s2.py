import sys,json; sys.path.insert(0,'.'); from h import *
pairs=[('CSEND',0x27f7ad0,0x23d20d0),('RUN',0x280db30,0x23e8420),('LIVEB',0x307bd20,0x36a9260),('RPLY3',0x2813c60,0x23ee550),('CLONE_CHAMP',0x24a5ba0,0x256ba50),('CT_REGION_LO',0x2c4df70,0x311c4d0),('LAUNCHER',0x1ff3220,0x15b71b0),('RUNNER_CTOR',0x1ff4a60,0x15b8a00),('RENDER_STEP',0x98bcb0,0xd2f130),('PUSH owner',0x15571f0,0x1546be0)]
for n,o,nn in pairs:
  print(n, rd(O,o,24).hex(), '\n   ', rd(N,nn,24).hex())
  print(dis(O,o,6)); print('  --'); print(dis(N,nn,6))
