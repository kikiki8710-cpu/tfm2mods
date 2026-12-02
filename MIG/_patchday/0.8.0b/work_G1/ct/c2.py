import sys; sys.path.insert(0,'.'); from h import *
for nm,o,c in (('pregate',0x2786405,0x2c6217d),('inc_gate',0x278a1a3,0x2c659cf),('stamina',0x278e488,0x2c6aee7)):
    print('==',nm); print('OLD'); print(dis(O,o-14,9)); print('NEW aligned'); print(dis(N,c-14,9)); print('byte@',rd(N,c,1).hex())
print(prof(0x27741e0,0x2c4df70))
# global sig search with arbitrary disp
s=sec(N,b'.text'); blob=N[0][s[3]:s[3]+s[2]]
for nm,rx in (('pregate',rb'\x48\x83\xb8(....)\x04\x0f\x86'),('incgate',rb'\x48\x8b\x83(....)\x48\x83\xf8\x04'),('stam',rb'\x48\x8b\x82(....)\x48\x83\xe8\x05')):
    hits=[(hex(s[1]+mm.start()),hex(struct.unpack('<I',mm.group(1))[0])) for mm in re.finditer(rx,blob,re.S)]
    print(nm,len(hits),hits[:12])
