from fp import *
P=pair(0x19b2bf0,0x1b3ab90,[0x142f8,0x14300],show=80)
P=pair(0x1bb7920,0x1b1ba10,[0x148e0,0x148e8],show=120)
for img,I,f in ((O,IO,0x1bb7920),(N,IN,0x1b1ba10)):
    print(hex(f),[ (hex(x.address-B-f),x.mnemonic,x.op_str) for x in insns(img,f,I[f]['size']) if re.search(r'0x14[89][0-9a-f]{2}\]',x.op_str)][:40])
