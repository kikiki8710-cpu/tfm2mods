"""와드 그림 시안(12-10) — 유료 OpenAI Images edits API(gpt-image-2). 키는 메모리로만 읽고 출력·저장하지 않는다.
참고 그림 = 게임 미니언 8배 시트(tfm2_inhibitor\\art_minion\\refs\\ref_minions_x8.png) · 호출 상한 3회(raw\\api_calls.json 장부).
실행: & F:\\claude\\tfm2mods\\tfm2_inhibitor\\art\\py310\\python.exe -X utf8 generate_ward_art.py candidates"""
import base64, datetime, json, sys, threading, urllib.error, urllib.request, uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent
KEY_PATH = Path(r'F:\claude\tfm2mods\sylas\.openai_key')
REF = Path(r'F:\claude\tfm2mods\tfm2_inhibitor\art_minion\refs\ref_minions_x8.png')
BUDGET = 5  # 12-10: 3 → 5 (유저가 롤 와드 그림을 보여 주며 그 모양 쪽으로 다시 요청)
LOCK = threading.Lock()

STYLE = '''Use case: stylized-concept. Asset: production game sprite for a top-down MOBA manager game, not an illustration.
Image 1 is the game's original minion sprite sheet enlarged 8x. Match its EXACT extremely crude low-resolution pixel language: black ONE native pixel outline, flat blocks, only 2 team-color shades plus light grey and black, chunky cute chibi proportions. Light from upper left. No anti-aliasing, smooth contours, gradients, painted shading, textures, text, ground shadow or glow effects.
Design each sprite on a tiny native pixel grid about 14 wide by 18 tall, then enlarge with NEAREST NEIGHBOR so every native pixel becomes a large square block on ONE consistent square grid. Maximum 8 flat colors per sprite including black.
The object is a VISION WARD: a small stationary totem a player plants on the ground to reveal the area around it. It is an object, not a character: no arms, no legs, no weapon. It must be clearly smaller than the minions in image 1 and read instantly at tiny size. Team color = the same blue / the same red as the minions.
Background: PERFECTLY FLAT pure magenta #FF00FF everywhere outside the sprites; the downstream tool removes magenta for transparency. Absolutely NO checkerboard, white background, scenery, shadows, labels, numbers or borders.
'''
DESIGNS = [
    'A: short wooden stake planted in the ground with a round team-color crystal orb on top; the orb has ONE simple light-grey eye shape with a black pupil (2x2 native pixels).',
    'B: small stone pillar / mini obelisk in light grey with a team-color gem set in its upper face shaped like a simple eye; a tiny flat base touching the ground.',
    'C: little lantern on a thin black pole: a team-color glass box on top with a light-grey eye inside, the pole stuck in a small grey mound at the bottom.',
]

def stamp(): return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
def note(s):
    with LOCK:
        with (ROOT / 'raw/gen_log.txt').open('a', encoding='utf-8') as f: f.write(stamp() + ' ' + s + '\n')
    print(s, flush=True)
def reserve(name, model):
    with LOCK:
        p = ROOT / 'raw/api_calls.json'; data = json.loads(p.read_text('utf-8')) if p.exists() else []
        if len(data) >= BUDGET: raise RuntimeError(f'{BUDGET} API call budget exhausted')
        data.append({'call': len(data) + 1, 'name': name, 'model': model, 'started': stamp(), 'status': 'started'})
        p.write_text(json.dumps(data, indent=2), encoding='utf-8'); return len(data)
def finish(call, status):
    with LOCK:
        p = ROOT / 'raw/api_calls.json'; data = json.loads(p.read_text('utf-8'))
        data[call - 1].update(status=status, finished=stamp()); p.write_text(json.dumps(data, indent=2), encoding='utf-8')

def generate(name, prompt, refs, model='gpt-image-2', size='1536x1024'):
    (ROOT / 'prompts' / f'{name}.txt').write_text(prompt, encoding='utf-8')
    call = reserve(name, model); note(f'CALL {call}/{BUDGET} START {name} model={model} size={size}')
    b = '----WardBoundary' + uuid.uuid4().hex; chunks = []
    for k, v in [('model', model), ('prompt', prompt), ('size', size), ('n', '1'), ('quality', 'high')]:
        chunks.append(f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode())
    for i, path in enumerate(refs):
        chunks.append(f'--{b}\r\nContent-Disposition: form-data; name="image[]"; filename="ref{i + 1}.png"\r\nContent-Type: image/png\r\n\r\n'.encode())
        chunks.extend([Path(path).read_bytes(), b'\r\n'])
    chunks.append(f'--{b}--\r\n'.encode())
    key = KEY_PATH.read_text(encoding='utf-8-sig').strip()
    req = urllib.request.Request('https://api.openai.com/v1/images/edits', data=b''.join(chunks), headers={'Authorization': 'Bearer ' + key, 'Content-Type': 'multipart/form-data; boundary=' + b})
    try:
        with urllib.request.urlopen(req, timeout=600) as r: item = json.load(r)['data'][0]
        raw = base64.b64decode(item['b64_json']) if item.get('b64_json') else urllib.request.urlopen(item['url'], timeout=120).read()
        v = 1
        while (ROOT / 'raw' / f'{name}_v{v}.png').exists(): v += 1
        dst = ROOT / 'raw' / f'{name}_v{v}.png'; dst.write_bytes(raw); finish(call, 'ok'); note(f'CALL {call} OK {dst.name} bytes={len(raw)}'); return True
    except urllib.error.HTTPError as e:
        msg = e.read(2000).decode('utf-8', 'replace').replace(key, '[REDACTED]'); finish(call, f'HTTP {e.code}'); note(f'CALL {call} ERROR HTTP {e.code} {msg[:700]}')
    except Exception as e:
        finish(call, type(e).__name__); note(f'CALL {call} ERROR {type(e).__name__}: ' + str(e).replace(key, '[REDACTED]')[:500])
    return False

if __name__ == '__main__':
    for d in ('raw', 'prompts', 'out'): (ROOT / d).mkdir(exist_ok=True)
    if sys.argv[1:] == ['candidates']:
        prompt = STYLE + '\nTHREE DESIGNS:\n' + '\n'.join(DESIGNS) + '''
COMPOSITION: a 3-column by 2-row grid of SIX sprites. Columns left to right = design A, B, C. TOP row = BLUE team version, BOTTOM row = RED team version; within a column blue and red are pixel-identical except the team color. Each sprite is about 250 pixels tall (18 native pixels enlarged about 14 times), centered in its cell with generous empty magenta space between cells. All sprites stand on a common baseline per row. Six sprites only, no extra poses, no text.
'''
        generate('ward_cand', prompt, [REF])
    elif sys.argv[1:] == ['small']:
        # 2번째 호출(12-10): 1차 시안이 미니언보다 커서(키 18~22 vs 미니언 13) A·C 를 작게 다시
        prompt = STYLE.replace('about 14 wide by 18 tall', 'about 9 wide by 12 tall') + '''
Image 2 shows earlier approved concepts (columns A, B, C; top blue, bottom red). Keep the look of design A (wooden stake with a round team-color orb that has one light-grey eye with a black pupil) and design C (small lantern: team-color glass box with a light-grey eye, on a thin black pole in a grey mound), but SIMPLIFY and SHRINK them: each ward must be only about 12 native pixels tall, i.e. SHORTER than the minions of image 1 (the minion helmet is about 11 native pixels tall). Fewer pixels, bolder shapes, the eye still clearly readable: a 3x3 light-grey eye with a 1x2 black pupil.
COMPOSITION: a 2-column by 2-row grid of FOUR sprites. Left column = design A, right column = design C. TOP row BLUE, BOTTOM row RED, pixel-identical except team color. Each sprite about 200 pixels tall (12 native pixels enlarged about 16 times) centered in its cell, generous magenta space around. Four sprites only, no text.
'''
        generate('ward_small', prompt, [REF, ROOT / 'raw' / 'ward_cand_v1.png'])
    elif sys.argv[1:] == ['moba']:
        # 2번째 호출(12-10 유저: 「롤 와드처럼」) — 다른 게임 그림을 참고 이미지로 넣지 않고, 고전 MOBA 시야 와드의 일반적 특징을 글로만 묘사
        prompt = STYLE.replace('about 14 wide by 18 tall', 'about 9 wide by 13 tall') + '''
DESIGN: the classic MOBA "vision ward" archetype — a SLENDER upright totem stake, about 3 native pixels wide, planted in the ground on three tiny splayed feet/prongs. Its top widens into a small pointed crown that cradles a GLOWING EYE CRYSTAL in team color (bright team-color pixels with one light-grey highlight and a black slit pupil). A thin team-color band wraps the middle of the stake. Mystical, slightly arcane, reads as "an eye that watches". It is an object, not a creature.
Make it SHORTER than the minions of image 1 (the minion helmet is about 11 native pixels tall): about 13 native pixels tall in total.
TWO VARIANTS: V1 = dark charcoal-grey stake with team-color eye crystal; V2 = pale bone/ivory stake with team-color eye crystal and a tiny team-color flame-like wisp above the eye (2-3 pixels).
COMPOSITION: a 2-column by 2-row grid of FOUR sprites. Left column = V1, right column = V2. TOP row BLUE team, BOTTOM row RED team, pixel-identical except team color. Each sprite about 210 pixels tall (13 native pixels enlarged about 16 times), centered in its cell with generous magenta space. Four sprites only, no text.
'''
        generate('ward_moba', prompt, [REF])
    elif sys.argv[1:] == ['moba13']:
        # 3번째(마지막) 호출(12-10 유저: 「크기는 미니언 정도」) — 2번째 도안 그대로, 키만 미니언(실제 도형 13칸)에 맞춤
        prompt = STYLE.replace('about 14 wide by 18 tall', 'EXACTLY 11 wide by 13 tall') + '''
Image 2 is the APPROVED ward design (left column V1 charcoal stake, right column V2 ivory stake with a small flame wisp; top blue, bottom red). Reproduce the SAME design, palette and style, but it is currently far too tall (about 21 native pixels). Redraw it at EXACTLY 13 native pixels total height so it is the SAME HEIGHT as the minions in image 1 (their whole body is 13 native pixels tall):
- rows 1-6: the head = the eye crystal (4 pixels wide, team color, light-grey highlight, black slit pupil) cradled by the two curved prongs; for V2 the flame wisp is at most 2 pixels ABOVE the crystal and counts inside the 13 rows;
- rows 7-10: the short stake, 2 pixels wide, with the 1-pixel team-color band;
- rows 11-13: the three splayed little feet touching the ground.
Same thick black 1-pixel outline. Do NOT make it taller than 13 native pixels.
COMPOSITION: 2-column by 2-row grid of FOUR sprites: left V1, right V2; top BLUE, bottom RED, pixel-identical except team color. Use a LARGE pixel enlargement: each native pixel = 18x18 image pixels, so each sprite is about 234 pixels tall. Centered in its cell with generous magenta space. Four sprites only, no text.
'''
        generate('ward_moba13', prompt, [REF, ROOT / 'raw' / 'ward_moba_v1.png'])
    elif sys.argv[1:] == ['winged']:
        # 4번째 호출(12-10 유저가 롤 투명 와드 그림을 보여 줌) — 그 그림은 넣지 않고 요소(기둥 위 보석·양옆 날개·꼬인 기둥)만 글로, 팀색 보석
        prompt = STYLE.replace('about 14 wide by 18 tall', 'about 15 wide by 15 tall') + '''
DESIGN: a fantasy watch-totem: a short dark olive-brown wooden STAKE with a lighter spiral groove wrapping it, slightly wider at the bottom where it is planted in the ground. On top sits a faceted TEAM-COLOR CRYSTAL GEM (rounded diamond shape, 3 shades of team color: dark, mid, one bright highlight pixel). Just below the gem, TWO golden-yellow WING-like blades sweep outward and upward, one to the left and one to the right, each a simple curved blade about 4-5 native pixels long with a darker gold underside. The silhouette reads as "gem with two wings on a stick". No eye, no face.
SIZE: the whole sprite about 15 native pixels tall including the stake, the same height as the minions of image 1 (13 native pixels) or very slightly taller. Wings make it about 15 native pixels wide.
COMPOSITION: ONE row of TWO sprites only: LEFT = BLUE team gem, RIGHT = RED team gem; stake and wings identical and pixel-identical otherwise. Large enlargement: each native pixel = 20x20 image pixels, so each sprite is about 300 pixels tall, centered vertically in the image, generous magenta space. Two sprites only, no text.
'''
        generate('ward_winged', prompt, [REF])
    else:
        print('사용: generate_ward_art.py candidates|small|moba|moba13|winged')
