#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""pack.py — daram2_view_plus(뷰 플러스 7종 통합판) 업로드용 폴더 한 벌을 만든다(2026-11-11).
  python pack.py [--out <폴더>]
    기본 출력 = <tfm2mods>\\workshop\\daram2_view_plus\\package\\daram2_view_plus  (게임 mods\\daram2_view_plus\\ 에 그대로 놓는 구성)
재료(정본 = 원본 크레이트 · 여기엔 사본을 두지 않는다):
  dll            = 이 크레이트 target\\release\\daram2_view_plus.dll (먼저 cargo build --release)
  mod_info/override_info = 이 크레이트
  ui\\layout\\banpick\\*.ui, asset\\*.png = banpick_view_plus (ui 의 `asset/banpick_view_plus/` → `asset/daram2_view_plus/`)
  text\\view_plus.i18n = banpick_view_plus\\text\\bvp.i18n + training_view_plus\\text\\tvp.i18n 병합
    (asset/base/text/ui merge 는 override_info 키가 하나뿐이라 파일 하나로 · 네임스페이스 banpick_view_plus.* / training_view_plus.* 는 그대로)
하는 일: ①출력 폴더 비우기(일반 파일만 · 링크/정션이 있으면 중단) ②dll 복사+export 검사 ③mod_info·override_info 검사·복사
        ④i18n 병합 ⑤ui 치환 복사 ⑥png 복사 ⑦검사(허용 목록 밖 파일·개인 파일·PII 문자열·remapping 대상 존재) ⑧목록·크기·SHA256 출력
종료 코드: 0 = 완료 · 1 = 검사 실패(출력 폴더는 남는다 — 메시지 확인)
"""
import argparse, hashlib, json, os, stat, struct, sys

sys.stdout.reconfigure(encoding='utf-8', errors='replace')
HERE = os.path.dirname(os.path.abspath(__file__))
MODS = os.path.dirname(HERE)
MOD_ID = 'daram2_view_plus'
BVP = os.path.join(MODS, 'banpick_view_plus')
TVP = os.path.join(MODS, 'training_view_plus')
I18N_NAME = 'view_plus.i18n'
UI_FILES = ['layout.ui', 'blue_pick_slot.ui', 'red_pick_slot.ui']
PNG_FILES = ['hover_ph.png', 'question_blue.png', 'question_red.png']
UI_FROM = b'asset/banpick_view_plus/'
UI_TO = b'asset/daram2_view_plus/'
UI_EXPECT_REPL = 5  # 2026-11-11 기준(layout 1 · blue 2 · red 2) — 바뀌면 원본 .ui 가 바뀐 것: 확인 후 갱신
LANGS17 = ['ko', 'en', 'ja', 'de', 'vi', 'pt-BR', 'tr', 'nl', 'ru', 'es-ES', 'fr', 'it', 'zh-hans', 'zh-hant', 'pl', 'th', 'haw']
NAMESPACES = ['banpick_view_plus', 'training_view_plus']
# 개인 경로·계정(dll 포함 전 파일 바이트 스캔 · ASCII 와 UTF-16LE 둘 다) — 소문자 비교
PII = ['c:\\users', 'jungs', 'kikiki8710', 'f:\\claude', 'c:\\tfm2mods']
ALLOWED = sorted([MOD_ID + '.dll', 'mod.mod_info', 'mod.override_info', 'text/' + I18N_NAME]
                 + ['ui/layout/banpick/' + f for f in UI_FILES] + ['asset/' + f for f in PNG_FILES])

errors = []


def fail(msg):
    errors.append(msg)
    print('  ✗', msg)


def is_link(p):
    st = os.lstat(p)
    return stat.S_ISLNK(st.st_mode) or bool(getattr(st, 'st_file_attributes', 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def clean_out(out):
    """출력 폴더 안을 비운다 — 일반 파일·폴더만(링크/정션을 만나면 아무것도 지우지 않고 중단)."""
    if not os.path.isdir(out):
        return
    for dp, dns, fns in os.walk(out):
        for n in dns + fns:
            if is_link(os.path.join(dp, n)):
                sys.exit('★출력 폴더 안에 링크/정션이 있어 중단: %s' % os.path.join(dp, n))
    for dp, dns, fns in os.walk(out, topdown=False):
        for n in fns:
            os.remove(os.path.join(dp, n))
        for n in dns:
            os.rmdir(os.path.join(dp, n))


def write_bytes(out, rel, data):
    p = os.path.join(out, *rel.split('/'))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'wb') as f:
        f.write(data)


def read_json_nobom(p):
    raw = open(p, 'rb').read()
    if raw[:3] == b'\xef\xbb\xbf':
        fail('BOM 있음(게임 파서 실패 → 모드 강제비활성): %s' % p)
        raw = raw[3:]
    if raw[:1] != b'{':
        fail('첫 바이트가 { 가 아님: %s' % p)
    return raw, json.loads(raw.decode('utf-8'))


def exports(p):
    d = open(p, 'rb').read(); pe = struct.unpack_from('<I', d, 0x3c)[0]
    n = struct.unpack_from('<H', d, pe + 6)[0]; opt = struct.unpack_from('<H', d, pe + 20)[0]
    secs = []
    for i in range(n):
        o = pe + 24 + opt + 40 * i; vs, va, rs, rp = struct.unpack_from('<IIII', d, o + 8); secs.append((va, vs, rp, rs))

    def r2o(rva):
        for va, vs, rp, rs in secs:
            if va <= rva < va + max(vs, rs):
                return rp + rva - va
    erva = struct.unpack_from('<I', d, pe + 24 + 112)[0]
    if not erva:
        return []
    eo = r2o(erva); nn = struct.unpack_from('<I', d, eo + 24)[0]; names = struct.unpack_from('<I', d, eo + 32)[0]
    return [d[r2o(struct.unpack_from('<I', d, r2o(names) + 4 * i)[0]):].split(b'\0')[0].decode() for i in range(nn)]


def merge_i18n():
    """bvp + tvp → 언어 블록 합집합(언어 순서 = bvp 먼저, tvp 에만 있는 언어는 뒤에). 같은 언어·같은 네임스페이스가 양쪽에 있으면 중단."""
    srcs = [os.path.join(BVP, 'text', 'bvp.i18n'), os.path.join(TVP, 'text', 'tvp.i18n')]
    merged = {}
    for p in srcs:
        _, d = read_json_nobom(p)
        for lang, block in d.items():
            dst = merged.setdefault(lang, {})
            for ns, kv in block.items():
                if ns in dst:
                    fail('i18n 네임스페이스 충돌 %s.%s (%s)' % (lang, ns, p))
                dst[ns] = kv
    for lang in LANGS17:
        for ns in NAMESPACES:
            if ns not in merged.get(lang, {}):
                fail('i18n 언어 블록 누락 %s.%s' % (lang, ns))
    data = (json.dumps(merged, ensure_ascii=False, indent=2) + '\n').encode('utf-8')
    # 병합 전후 값 대조(키 하나도 잃지 않았나)
    back = json.loads(data.decode('utf-8'))
    for p in srcs:
        _, d = read_json_nobom(p)
        for lang, block in d.items():
            for ns, kv in block.items():
                if back[lang][ns] != kv:
                    fail('i18n 병합 후 값 불일치 %s.%s' % (lang, ns))
    return data, merged


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default=os.path.join(MODS, 'workshop', MOD_ID, 'package', MOD_ID))
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    if os.path.basename(out) != MOD_ID:
        sys.exit('★출력 폴더 이름은 %s 여야 한다(게임은 폴더 이름 = mod_id): %s' % (MOD_ID, out))
    print('출력:', out)
    clean_out(out)
    os.makedirs(out, exist_ok=True)

    # ② dll
    dll = os.path.join(HERE, 'target', 'release', MOD_ID + '.dll')
    if not os.path.isfile(dll):
        sys.exit('★dll 없음 — 먼저 cargo build --release: %s' % dll)
    ex = exports(dll)
    if 'tfm2_mod_entry_stable' not in ex or 'tfm2_mod_entry' in ex:
        fail('dll export 이상(stable 진입점만 있어야 함): %s' % ex)
    write_bytes(out, MOD_ID + '.dll', open(dll, 'rb').read())
    print('  dll exports =', ex)

    # ③ mod_info · override_info
    raw, mi = read_json_nobom(os.path.join(HERE, 'mod.mod_info'))
    if mi.get('mod_id') != MOD_ID:
        fail('mod_info mod_id 불일치: %s' % mi.get('mod_id'))
    if not any(d.get('mod_id') == 'base' for d in mi.get('dependencies', [])):
        fail('mod_info 에 base 의존성 없음')
    write_bytes(out, 'mod.mod_info', raw)
    raw, oi = read_json_nobom(os.path.join(HERE, 'mod.override_info'))
    write_bytes(out, 'mod.override_info', raw)

    # ④ i18n
    data, merged = merge_i18n()
    write_bytes(out, 'text/' + I18N_NAME, data)
    print('  i18n 언어 블록 %d개 (17개 기본 + 별칭) · 네임스페이스 %s' % (len(merged), NAMESPACES))

    # ⑤ ui
    total = 0
    for f in UI_FILES:
        b = open(os.path.join(BVP, 'ui', 'layout', 'banpick', f), 'rb').read()
        n = b.count(UI_FROM)
        b2 = b.replace(UI_FROM, UI_TO)
        if UI_FROM in b2:
            fail('ui 치환 잔존: %s' % f)
        total += n
        write_bytes(out, 'ui/layout/banpick/' + f, b2)
        print('  ui %-20s 치환 %d건' % (f, n))
    if total != UI_EXPECT_REPL:
        fail('ui 치환 건수 %d ≠ 예상 %d (원본 .ui 가 바뀌었나 확인)' % (total, UI_EXPECT_REPL))

    # ⑥ png
    for f in PNG_FILES:
        write_bytes(out, 'asset/' + f, open(os.path.join(BVP, 'asset', f), 'rb').read())

    # ⑦ 검사
    files = []
    for dp, dns, fns in os.walk(out):
        for n in fns:
            files.append(os.path.relpath(os.path.join(dp, n), out).replace('\\', '/'))
    files.sort()
    extra = [f for f in files if f not in ALLOWED]
    missing = [f for f in ALLOWED if f not in files]
    if extra:
        fail('허용 목록 밖 파일(개인 파일·로그·cfg·bak·preview 등): %s' % extra)
    if missing:
        fail('빠진 파일: %s' % missing)
    for f in files:
        low = open(os.path.join(out, *f.split('/')), 'rb').read().lower()
        for t in PII:
            c = low.count(t.encode('ascii')) + low.count(t.encode('utf-16-le'))
            if c:
                fail('PII/개인 경로 문자열 %r ×%d: %s' % (t, c, f))
    for k, v in oi.items():
        rm = v.get('remapping', '')
        pre = 'asset/%s/' % MOD_ID
        if not rm.startswith(pre):
            fail('override remapping 이 통합판 경로가 아님: %s → %s' % (k, rm))
            continue
        rel = rm[len(pre):]
        if not any(f.rsplit('.', 1)[0] == rel for f in files):
            fail('override remapping 대상 파일 없음: %s' % rm)

    # ⑧ 목록
    print('\n파일 %d개:' % len(files))
    tot = 0
    for f in files:
        b = open(os.path.join(out, *f.split('/')), 'rb').read()
        tot += len(b)
        print('  %9d  %s  %s' % (len(b), hashlib.sha256(b).hexdigest(), f))
    print('  %9d  (합계)' % tot)
    if errors:
        print('\n★검사 실패 %d건' % len(errors))
        sys.exit(1)
    print('\nOK — 개인 파일·PII 없음 · remapping 대상 존재 · 허용 목록 일치')


if __name__ == '__main__':
    main()
