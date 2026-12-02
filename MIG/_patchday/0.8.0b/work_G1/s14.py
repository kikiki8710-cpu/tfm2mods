import sys; sys.path.insert(0,'.'); from h import *
for t in (0x1b61ab0,0x1b0b160,0x1fe9210,0x1b02990,0x20130d0,0x1b08810,0x1b5f190,0x1b63c70,0x1b04ca0,0x1fe8160,0x1ca6150):
    ks=[x.op_str for x in insns(N,t,0x300) if x.mnemonic=='cmp' and 'dword ptr' in x.op_str][:3]
    print(hex(t), IN[t]['size'], ks, 'GMR', [hex(y) for y in GMR.get(t,[])])
print('old serpen first cmp'); print([ (hex(x.address-B-0x1be5aa0),x.op_str) for x in insns(O,0x1be5aa0,0x300) if x.mnemonic=='cmp'][:4])
