"""Battle Lab 캡처 묶음(app cache\\blob_dc_*.json, {"cap":[dataURL...]}) -> 움직이는 WebP (+위 설명 띠).
사용: python mkwebp.py <out.webp> <ms/frame> "<설명 1줄>" "<설명 2줄>" blob1.json blob2.json ...
"""
import base64, io, json, os, sys
from PIL import Image, ImageDraw, ImageFont

CACHE = os.path.join('F:' + os.sep, 'claude', 'tfm2mods', 'tfm2_battle_lab', 'cache')
FONT = os.path.join('C:' + os.sep, 'Windows', 'Fonts', 'malgunbd.ttf')

def main():
    out, ms, cap1, cap2, *blobs = sys.argv[1:]
    frames = []
    for b in blobs:
        p = b if os.path.isabs(b) else os.path.join(CACHE, b)
        for u in json.load(open(p, encoding='utf-8'))['cap']:
            frames.append(Image.open(io.BytesIO(base64.b64decode(u.split(',', 1)[1]))).convert('RGB'))
    w, h = frames[0].size
    band = 58
    f1 = ImageFont.truetype(FONT, 20); f2 = ImageFont.truetype(FONT, 15)
    res = []
    for im in frames:
        c = Image.new('RGB', (w, h + band), (14, 17, 22))
        c.paste(im, (0, band))
        d = ImageDraw.Draw(c)
        d.text((12, 6), cap1, font=f1, fill=(255, 225, 120))
        d.text((12, 33), cap2, font=f2, fill=(220, 228, 240))
        res.append(c)
    res[0].save(out, save_all=True, append_images=res[1:], duration=int(ms), loop=0, quality=int(os.environ.get('Q', '65')), method=4)
    print(out, len(res), 'frames', os.path.getsize(out), 'B')

if __name__ == '__main__':
    main()
