from fp import *
def scan(img,S,I):
    s=sec(img,b'.text'); blob=img[0][s[3]:s[3]+s[2]]; out=[]
    for m in re.finditer(rb'\x0a[\x40-\x7f]\xdf',blob):
        i=m.start(); w=blob[i:i+60]
        if re.search(rb'\x0f\x7e[\x40-\x7f]\xe3|\x0f\xd6[\x40-\x7f]\xe3',w):
            a=s[1]+i; out.append((hex(a),hex(owner(S,a))))
    return out
print('old',scan(O,SO,IO)); print('new',scan(N,SN,IN))
