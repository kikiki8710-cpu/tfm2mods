import sys; sys.path.insert(0,'.'); from h import *
print(prof(0x9f2e70,0xeab780), cand(0x9f2e70,4))
print('OLD'); print('\n'.join(fdis(O,0x9f2e70,0xa0)[:30]))
print('NEW'); print('\n'.join(fdis(N,0xeab780,0xa0)[:30]))
