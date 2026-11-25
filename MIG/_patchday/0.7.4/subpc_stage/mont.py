import sys
from PIL import Image
out=sys.argv[1]; fs=sys.argv[2:]
W,H=960,540; n=len(fs)
im=Image.new('RGB',(W*2,H*((n+1)//2)))
for i,f in enumerate(fs): im.paste(Image.open('shots/%s.png'%f).convert('RGB').resize((W,H)),((i%2)*W,(i//2)*H))
im.save('shots/%s.png'%out)
