# -*- coding: utf-8 -*-
"""창작마당 업로드 폴더 만들기 (2026-11-27 · 게임 0.7.4).
workshop\<ID>\package\<ID>\ = 업로더에서 고를 폴더(이름 = mod_id).
  - 원천 = release\0.7.4\<zip> 안의 <ID>\ 파일(검증된 배포본) · mod.mod_info 는 소스판(영어 이름·설명)에 author 만 바꿔 넣는다
    (유저 11-27: 내 모드 = "SUB", View Plus 계열 = "다람이 / SUB").
  - preview.png = workshop\<ID>\preview.png
  - 세르펜 = mod.override_info + text\serpen_object.i18n 추가(영어 툴팁 「(x3)」 · 소스에서)
  - daram2_view_plus = 이미 있는 package 의 mod_info author 만 바꾸고 preview 를 넣는다.
  - mod.workshop_id 가 이미 있으면 건드리지 않는다(첫 업로드 뒤 업로더가 만든다).
사용: python -X utf8 _tools\mkpkg.py [ID ...]"""
import hashlib, json, os, sys, zipfile

MODS = r'F:\claude\tfm2mods'
W = os.path.join(MODS, 'workshop')
REL = os.path.join(MODS, 'release', '0.7.4')
SUB, DARAM = 'SUB', '다람이 / SUB'
ITEMS = {  # id: (zip 이름, author)
    'tfm2_level_cap': ('tfm2_level_cap', SUB),
    'tfm2_champion_exclude': ('tfm2_champion_exclude', SUB),
    'tfm2_comptest_unlock': ('tfm2_comptest_unlock', SUB),
    'tfm2_elemental_serpen': ('tfm2_elemental_serpen', SUB),
    'tfm2_champ_pos_lock': ('tfm2_champ_pos_lock', SUB),
    'tfm2_transfer_fix': ('tfm2_transfer_fix', SUB),
    'tfm2_mod_order': ('tfm2_mod_order', SUB),
    'tfm2_detail_tactics': ('tfm2_detail_tactics', SUB),
    'tfm2_inhibitor': ('tfm2_inhibitor', SUB),
    'banpick_view_plus': ('banpick_view_plus', DARAM),
    'daram2_view_plus': (None, DARAM),
}
BANPICK = {
    'name': 'Ban/Pick View Plus',
    'description': (
        "A wider, cleaner Ban/Pick screen with more information at a glance.\n\n"
        "* Larger champion grid: every card shows the champion's tier, position icons and a patch buff (green) / nerf (red) name color.\n"
        "* Hover a champion to see an 8-axis stat radar and its main positions.\n"
        "* Bottom stat panel: every stat at Lv.1, per level and Lv.12, with the skill cards side by side.\n"
        "* Pick slots become large splash cards. In the swap phase the opponent's cards stay hidden until you confirm your order.\n"
        "* Settings panel (gear icon, top right) turns each display option on or off.\n\n"
        "Splash art is not bundled: use art pack mods with a BanPickIllust folder, or your own PNG files in ModData\\illust\\blue in the game folder.\n\n"
        "Original View Plus by daram2, ported and maintained by SUB. The other View Plus screens are in the separate View Plus (Integrated) item.\n\n"
        "Built for game 0.7.4. Code mod (native DLL, Windows only); on any other game version the game disables it."),
}
PII = [b'C:\\Users', b'jungs', b'kikiki8710', 'C:\\Users'.encode('utf-16le'), 'jungs'.encode('utf-16le'), 'kikiki8710'.encode('utf-16le')]


def h(b):
    return hashlib.sha256(b).hexdigest()[:12]


def write(p, b):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'wb') as f:
        f.write(b)


def mod_info(src_path, author, extra=None):
    d = json.loads(open(src_path, 'rb').read().decode('utf-8'))
    d['author'] = author
    if extra:
        d.update(extra)
    b = json.dumps(d, ensure_ascii=False, indent=2).encode('utf-8')
    assert b[:1] == b'{'
    return b


bad = 0
for iid in (sys.argv[1:] or list(ITEMS)):
    zname, author = ITEMS[iid]
    dst = os.path.join(W, iid, 'package', iid)
    if zname:
        z = zipfile.ZipFile(os.path.join(REL, zname + '.zip'))
        for zi in z.infolist():
            if zi.is_dir() or not zi.filename.startswith(iid + '/'):
                continue
            rel = zi.filename[len(iid) + 1:]
            if rel == 'mod.mod_info':
                continue
            write(os.path.join(dst, *rel.split('/')), z.read(zi))
        write(os.path.join(dst, 'mod.mod_info'), mod_info(os.path.join(MODS, iid, 'mod.mod_info'), author, BANPICK if iid == 'banpick_view_plus' else None))
    else:
        write(os.path.join(dst, 'mod.mod_info'), mod_info(os.path.join(dst, 'mod.mod_info'), author))
    if iid == 'tfm2_elemental_serpen':
        write(os.path.join(dst, 'mod.override_info'), open(os.path.join(MODS, iid, 'mod.override_info'), 'rb').read())
        write(os.path.join(dst, 'text', 'serpen_object.i18n'), open(os.path.join(MODS, iid, 'text', 'serpen_object.i18n'), 'rb').read())
    write(os.path.join(dst, 'preview.png'), open(os.path.join(W, iid, 'preview.png'), 'rb').read())
    files = []
    for r, _, fs in os.walk(dst):
        for f in fs:
            p = os.path.join(r, f)
            b = open(p, 'rb').read()
            for x in PII:
                if x in b:
                    print('!! PII', iid, p, x)
                    bad += 1
            files.append((os.path.relpath(p, dst), len(b)))
    mi = json.loads(open(os.path.join(dst, 'mod.mod_info'), 'rb').read().decode('utf-8'))
    dep = [x['version'] for x in mi['dependencies'] if x['mod_id'] == 'base']
    has_dll = any(f.endswith('.dll') for f, _ in files)
    if mi['mod_id'] != iid or not has_dll:
        print('!! mod_id/dll', iid, mi['mod_id'], has_dll)
        bad += 1
    title = open(os.path.join(W, iid, 'title.txt'), encoding='utf-8').read().strip()
    if mi['name'] != title:
        print('!! name != title', iid, mi['name'], title)
        bad += 1
    print('%-22s %-28s v%-6s author=%-10s deps=%s files=%d %dKB wid=%s' % (iid, mi['name'], mi['version'], mi['author'], dep, len(files), sum(s for _, s in files) // 1024, os.path.exists(os.path.join(dst, 'mod.workshop_id'))))
print('검사 이상', bad, '건')
sys.exit(bool(bad))
