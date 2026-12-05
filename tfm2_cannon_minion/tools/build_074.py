#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""build_074.py — tfm2_cannon_minion 을 **게임 0.7.4(Steam 정식판)** 용으로 빌드한다 (2026-12-05 신설).

왜 따로 있나
  저장소 소스는 게임 0.8.0 베타 값이다. 0.7.4 판은 「같은 소스 + 버전 상수 값만 0.7.4 것」으로
  스테이징 폴더(`_tmp/cannon074/stage`)를 만들어 그곳에서 빌드한다. 저장소에 0.7.4 판 사본은 두지 않는다.
  (같은 방식 = tfm2_inhibitor\\tools\\build_074.py. 그쪽은 재핀 커밋 diff 에서 값을 읽지만 이 모드는 재핀 이력이 없어 표를 직접 둔다.)

0.7.4 값의 출처 (전부 tfm2_inhibitor 에서 검증된 값 — 이 모드는 그 대포 코드를 옮긴 것)
  · 억제기 재핀 커밋 9391b48 diff 의 - 줄(= 재핀 전 0.7.4 값): RVA_MOBATICK·RVA_SPAWN_MINION·RVA_ENTITY_CLONE·RVA_ADD_ENTITY·
    RVA_ADD_BUFF·PRO_*_TAIL·W_*·ENT_STRIDE·E_KIND·E_MN_*·E_ID·E_MAX_HP·E_HP·E_SPAWN_TICK·RVA_KEYRES·VE_BUFF_*
  · mods_report\\tfm2_inhibitor\\RE\\2026-12-05_0.7.4-대포·모르가드-대응값.md: RVA_MINION_RANGE_GATE·GATE_ORIG·E_BUF_*·
    E_RANGE_BONUS·E_ATK_CAST_TAG·E_RADIUS·B_RANGE(같음)
  · mods_report\\tfm2_inhibitor\\RE\\2026-12-05_대포미니언-골드칸.md: E_MN_GOLD
  각 상수는 소스 값이 표의 0.8.0b 값과 같을 때만 바꾼다(다르면 멈춤 — 누가 소스 상수를 바꿨다는 뜻이니 표를 고칠 것).
  버전 접두(RVA_/E_/W_/C_/VE_/PRO_/B_/GATE_/ENT_)로 시작하는데 TABLE·SAME 어디에도 없는 상수가 있으면 멈춤(0.7.4 값 누락 방지).

사용
  python -I tools\\build_074.py                # HEAD 커밋 기준 빌드(릴리스용)
  python -I tools\\build_074.py --allow-dirty  # 작업 트리 그대로(시험용 · 릴리스 금지)
산출: F:\\claude\\tfm2mods\\_tmp\\cannon074\\out\\tfm2_cannon_minion.dll · mod.mod_info · README_*.md
배포는 하지 않는다(메인 PC 게임 = 0.8.0 베타). zip = tools\\zip_074.py.
"""
import argparse, hashlib, io, json, os, re, shutil, subprocess, sys, tarfile
sys.stdout.reconfigure(encoding='utf-8', errors='replace')

BS = chr(92)
MODDIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.path.dirname(MODDIR)
MOD = 'tfm2_cannon_minion'
WORK = os.path.join(REPO, '_tmp', 'cannon074')
STAGE = os.path.join(WORK, 'stage', MOD)
TARGET = os.path.join(WORK, 'target')
OUT = os.path.join(WORK, 'out')
FILES = ['Cargo.toml', 'Cargo.lock', 'src', 'mod.mod_info', 'README_en.md', 'README_ko.md']

# 이름 → (0.8.0b 값 원문, 0.7.4 값 원문). 값 원문 = `=` 뒤 `;` 앞 그대로(공백 정규화해 비교).
TABLE = {
    # game.rs — RVA
    'RVA_MOBATICK': ('0x1ba2ab0', '0x1c1ca30'),
    'RVA_SPAWN_MINION': ('0x1b35690', '0x19ae550'),
    'RVA_ENTITY_CLONE': ('0x1be8880', '0x1c75a10'),
    'RVA_ADD_ENTITY': ('0x1b97630', '0x1c12a20'),
    'RVA_ADD_BUFF': ('0x1ca6eb0', '0x1be25a0'),
    'RVA_MINION_RANGE_GATE': ('0x1b62517', '0x19e121a'),
    # 0.7.4 는 rax/r12 + short jae(73 3a). imm64 자리(+2·8B)는 같다.
    'GATE_ORIG': ('[0x48, 0xb9, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xca, 0x0f, 0x83]',
                  '[0x48, 0xb8, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xc4, 0x73, 0x3a]'),
    'PRO_MOBATICK_TAIL': ('[0xb8, 0x78, 0x1e, 0x00]', '[0xb8, 0xd8, 0x1b, 0x00]'),
    'PRO_SPAWN_TAIL': ('[0xb8, 0x18, 0x12, 0x00]', '[0xb8, 0x78, 0x10, 0x00]'),
    # World
    'W_DENSE_PTR': ('0x800', '0x730'),
    'W_DENSE_LEN': ('0x808', '0x738'),
    'W_TICK': ('0x143D0', '0x14300'),
    'W_INIT_DONE': ('0x1477C', '0x146AC'),
    'ENT_STRIDE': ('0x788', '0x6B8'),
    # Entity
    'E_KIND': ('0xC8', '0x68'),
    'E_MN_IS_RANGE': ('0x178', '0x118'),
    'E_MN_LINE': ('0x17A', '0x11A'),
    'E_MN_GOLD': ('0x110', '0xB0'),
    'E_ID': ('0x640', '0x5B8'),
    'E_MAX_HP': ('0x6A8', '0x620'),
    'E_HP': ('0x6F0', '0x668'),
    'E_SPAWN_TICK': ('0x700', '0x670'),
    'E_BUF_PTR': ('0x350', '0x2D8'),
    'E_BUF_LEN': ('0x358', '0x2E0'),
    'E_RANGE_BONUS': ('0x4A8', '0x430'),
    'E_ATK_CAST_TAG': ('0x530', '0x4B8'),
    'E_RADIUS': ('0x708', '0x678'),
    # view.rs
    'RVA_KEYRES': ('0x2f1d7a0', '0x238b840'),
    'VE_BUFF_PTR': ('0x158', '0xB8'),
    'VE_BUFF_LEN': ('0x160', '0xC0'),
}
# 두 버전 값이 같은 버전 상수(억제기 재핀 diff 에 없음 = 안 바뀜 · BuffState 배치 같음 · 원소 크기 같음)
SAME = {'PRO_PUSH8', 'E_TEAM', 'C_MODE', 'C_NO_MINION', 'PRO_KEYRES', 'VE_BUFF_STRIDE',
        'B_NAME_LEN', 'B_NAME', 'B_DURATION', 'B_ATTACK_MULT', 'B_DEFENCE', 'B_MR', 'B_HP_MULT', 'B_RANGE', 'B_RADIUS_MULT',
        'BUFF_SIZE'}
VERSIONED_PREFIX = ('RVA_', 'E_', 'W_', 'C_', 'VE_', 'PRO_', 'B_', 'GATE_', 'ENT_', 'BUFF_')
NOT_VERSIONED = {'GATE_VANILLA'}  # 값이 버전과 무관(80000 = 게임 규칙 값)
CONST_RE = re.compile(r'^(\s*(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*[^=]+=\s*)(.+?)(;.*)$')


def git(*a):
    return subprocess.run(['git', '-C', REPO] + list(a), capture_output=True, check=True).stdout


def norm(v):
    return re.sub(r'\s+', '', v).lower()


def stage(allow_dirty):
    if os.path.isdir(os.path.join(WORK, 'stage')):
        shutil.rmtree(os.path.join(WORK, 'stage'))  # 이 스크립트가 만든 일반 파일만(정션 없음)
    os.makedirs(STAGE)
    if allow_dirty:
        for f in FILES:
            s = os.path.join(MODDIR, f)
            (shutil.copytree if os.path.isdir(s) else shutil.copy2)(s, os.path.join(STAGE, f))
        return 'WORKTREE'
    if git('status', '--porcelain', '--', *[MOD + '/' + f for f in FILES]).strip():
        raise SystemExit('작업 트리에 커밋 안 된 변경이 있다 — 커밋하거나 --allow-dirty(시험용)')
    head = git('rev-parse', '--short', 'HEAD').decode().strip()
    tar = git('archive', '--format=tar', 'HEAD', *[MOD + '/' + f for f in FILES])
    with tarfile.open(fileobj=io.BytesIO(tar)) as t:
        for m in t.getmembers():
            if m.isfile():
                p = os.path.join(WORK, 'stage', *m.name.split('/'))
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, 'wb') as fo:
                    fo.write(t.extractfile(m).read())
    return head


def rewrite_consts():
    used = set()
    srcdir = os.path.join(STAGE, 'src')
    for fn in sorted(os.listdir(srcdir)):
        if not fn.endswith('.rs'):
            continue
        p = os.path.join(srcdir, fn)
        lines = io.open(p, encoding='utf-8', newline='').read().split('\n')
        for i, line in enumerate(lines):
            m = CONST_RE.match(line)
            if not m:
                continue
            name, val = m.group(2), m.group(3)
            if name not in TABLE:
                if name.startswith(VERSIONED_PREFIX) and name not in NOT_VERSIONED and name not in SAME:
                    raise SystemExit('0.7.4 값이 없는 버전 상수: %s %s = %s — TABLE 이나 SAME 에 넣을 것' % (fn, name, val))
                continue
            v080, v074 = TABLE[name]
            if norm(val) != norm(v080):
                raise SystemExit('소스 값이 기대한 0.8.0b 값과 다름: %s %s 소스=%s 기대=%s' % (fn, name, val, v080))
            lines[i] = m.group(1) + v074 + m.group(4) + '  // [build_074] 0.8.0b=' + v080.strip()
            used.add(name)
        io.open(p, 'w', encoding='utf-8', newline='').write('\n'.join(lines))
    miss = sorted(set(TABLE) - used)
    if miss:
        raise SystemExit('적용 안 된 0.7.4 값(소스에서 이름이 사라짐?): %s' % miss)
    return len(used)


def sub_once(path, a, b):
    t = io.open(path, encoding='utf-8', newline='').read()
    if t.count(a) != 1:
        raise SystemExit('치환 대상이 정확히 1번이 아님(%d): %s :: %s' % (t.count(a), path, a))
    io.open(path, 'w', encoding='utf-8', newline='').write(t.replace(a, b))


def fix_paths_and_text():
    sub_once(os.path.join(STAGE, 'Cargo.toml'), 'path = "../sdk_073_stable/mod-api-stable"',
             'path = "' + REPO.replace(BS, '/') + '/sdk_073_stable/mod-api-stable"')
    sub_once(os.path.join(STAGE, 'src', 'lib.rs'), '#[path = "../../common/log_dir.rs"]',
             '#[path = r"' + os.path.join(REPO, 'common', 'log_dir.rs') + '"]')
    mi = os.path.join(STAGE, 'mod.mod_info')
    d = json.loads(io.open(mi, encoding='utf-8').read())
    assert d['dependencies'] == [{'mod_id': 'base', 'version': '>=0.8.0, <0.8.1'}], d['dependencies']
    d['dependencies'] = [{'mod_id': 'base', 'version': '>=0.7.4, <0.7.5'}]
    assert d['description'].count('Built for game 0.8.0') == 1
    d['description'] = d['description'].replace('Built for game 0.8.0', 'Built for game 0.7.4')
    io.open(mi, 'w', encoding='utf-8', newline='').write(json.dumps(d, ensure_ascii=False))
    sub_once(os.path.join(STAGE, 'README_en.md'), 'Built for game 0.8.0.', 'Built for game 0.7.4.')
    sub_once(os.path.join(STAGE, 'README_ko.md'), '게임 0.8.0 전용.', '게임 0.7.4 전용.')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--allow-dirty', action='store_true')
    a = ap.parse_args()
    src = stage(a.allow_dirty)
    if 'pub const LOG_ENABLED: bool = false;' not in io.open(os.path.join(STAGE, 'src', 'lib.rs'), encoding='utf-8').read():
        raise SystemExit('LOG_ENABLED 가 false 가 아니다(릴리스 금지)')
    n = rewrite_consts()
    fix_paths_and_text()
    print('기준', src, '· 0.7.4 값으로 바꾼 상수', n)
    cargo = os.path.join(os.environ['USERPROFILE'], '.cargo', 'bin', 'cargo.exe')
    for args in (['build', '--release'], ['test', '--release', '--lib']):
        r = subprocess.run([cargo] + args + ['--target-dir', TARGET], cwd=STAGE)
        if r.returncode:
            raise SystemExit('cargo %s 실패 rc=%d' % (args[0], r.returncode))
    dll = os.path.join(TARGET, 'release', MOD + '.dll')
    data = open(dll, 'rb').read()
    # RVA 상수 바이트 검사: 0.7.4 값은 있고 0.8.0b 값은 없어야(rustc 가 add 즉시값으로 접으니 4바이트 리틀엔디언)
    rvas = [(k, v) for k, v in TABLE.items() if k.startswith('RVA_')]
    bad = []
    for name, (v080, v074) in rvas:
        o, n_ = int(v080, 16), int(v074, 16)
        if o.to_bytes(4, 'little') in data:
            bad.append('0.8.0b 값 남음 %s %s' % (name, v080))
        if n_.to_bytes(4, 'little') not in data:
            bad.append('0.7.4 값 없음 %s %s' % (name, v074))
    if bad:
        raise SystemExit('RVA 바이트 검사 실패: ' + '; '.join(bad))
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    os.makedirs(OUT)
    shutil.copy2(dll, os.path.join(OUT, MOD + '.dll'))
    for f in ('mod.mod_info', 'README_en.md', 'README_ko.md'):
        shutil.copy2(os.path.join(STAGE, f), os.path.join(OUT, f))
    mi = open(os.path.join(OUT, 'mod.mod_info'), 'rb').read()
    assert mi[:1] == b'{', 'mod_info BOM?'
    print('RVA 바이트 검사 %d개 OK' % len(rvas))
    print('OK: %s %dB sha256 %s' % (os.path.join(OUT, MOD + '.dll'), len(data), hashlib.sha256(data).hexdigest().upper()))
    print('mod_info', json.loads(mi)['version'], json.loads(mi)['dependencies'])


if __name__ == '__main__':
    main()
