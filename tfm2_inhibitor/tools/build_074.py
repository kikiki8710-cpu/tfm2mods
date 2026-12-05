#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""build_074.py — tfm2_inhibitor 를 **게임 0.7.4(Steam 정식판)** 용으로 빌드한다 (2026-12-05 신설 · v0.2.3 대포 미니언 이식).

왜 따로 있나
  저장소 HEAD 는 게임 0.8.0 베타로 재핀돼 있다(tfm2mods `9391b48`). 그 재핀은 **상수 값만** 바꿨다
  (RVA·구조체 오프셋·프롤로그 꼬리 — 코드 줄 변화 0, 2026-12-05 diff 로 확인). 그래서
      HEAD 의 모드 소스  +  상수 값만 0.7.4 것
  으로 스테이징 폴더(`_tmp/inhib074b/stage`)를 만들어 그곳에서 빌드한다. 저장소에 0.7.4 판 사본은 두지 않는다.
  ~~`build_074.ps1`(커밋 9ef4ff8 트리 그대로 빌드)~~ = v0.2.0 0.7.4 판 전용(대포 미니언 이전). v0.2.3 부터는 이 스크립트.

0.7.4 값의 출처
  ① 9391b48 diff 의 `-` 줄 = 재핀 전 0.7.4 값(자동으로 읽는다 — 이름별 (0.8.0b, 0.7.4) 쌍)
  ② NEW = 9391b48 뒤에 생긴 상수(v0.2.2 모르가드 대포)의 0.7.4 값 — RE 근거 = mods_report\\tfm2_inhibitor\\RE\\2026-12-05_0.7.4-대포·모르가드-대응값.md
  각 상수는 HEAD 값이 기대한 0.8.0b 값과 같을 때만 바꾼다(다르면 멈춤 — 누가 HEAD 상수를 바꿨다는 뜻이니 표를 고칠 것).
  HEAD 에 있는데 표에 없는 상수 이름 중 RVA_/E_/W_/GV_/VE_/PRO_/B_/GATE 로 시작하는 것도 멈춤(0.7.4 값 누락 방지).

사용
  python -I tools\\build_074.py                # HEAD 커밋 기준 빌드(릴리스용)
  python -I tools\\build_074.py --allow-dirty  # 작업 트리 그대로(시험용 · 릴리스 금지)
산출: F:\\claude\\tfm2mods\\_tmp\\inhib074b\\out\\tfm2_inhibitor.dll · mod.mod_info · README_*.md
배포는 하지 않는다(메인 PC 게임 = 0.8.0 베타). zip 만들기·1호기 시험은 사람이/다른 스크립트가.
"""
import argparse, hashlib, io, json, os, re, shutil, subprocess, sys, tarfile
sys.stdout.reconfigure(encoding='utf-8', errors='replace')

BS = chr(92)
MODDIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.path.dirname(MODDIR)
MOD = 'tfm2_inhibitor'
REPIN = '9391b48'  # mig 0.8.0b 재핀 커밋 — 이 diff 의 - 줄 = 0.7.4 값
WORK = os.path.join(REPO, '_tmp', 'inhib074b')
STAGE = os.path.join(WORK, 'stage', MOD)
TARGET = os.path.join(WORK, 'target')
OUT = os.path.join(WORK, 'out')
FILES = ['Cargo.toml', 'Cargo.lock', 'src', 'mod.mod_info', 'README_en.md', 'README_ko.md']

# ② 9391b48 뒤에 생긴 상수: 이름 → (0.8.0b 값 원문, 0.7.4 값 원문). 값 원문 = `=` 뒤 `;` 앞 그대로(공백 정규화해 비교).
NEW = {
    'RVA_MINION_RANGE_GATE': ('0x1b62517', '0x19e121a'),
    # 0.7.4 는 rax/r12 + short jae(73 3a). imm64 자리(+2·8B)는 같다.
    'GATE_ORIG': ('[0x48, 0xb9, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xca, 0x0f, 0x83]',
                  '[0x48, 0xb8, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xc4, 0x73, 0x3a]'),
    'E_BUF_PTR': ('0x350', '0x2D8'),
    'E_BUF_LEN': ('0x358', '0x2E0'),
    'E_RANGE_BONUS': ('0x4A8', '0x430'),
    'E_ATK_CAST_TAG': ('0x530', '0x4B8'),
    'E_RADIUS': ('0x708', '0x678'),
    'B_RANGE': ('0xC8', '0xC8'),  # BuffState 배치는 두 버전 같음
    # v0.2.4 대포 처치 골드 — 미니언 gold 칸 u64 (RE 2026-12-05_대포미니언-골드칸.md)
    'E_MN_GOLD': ('0x110', '0xB0'),
}
VERSIONED_PREFIX = ('RVA_', 'E_', 'W_', 'GV_', 'VE_', 'PRO_', 'B_', 'GATE_')
NOT_VERSIONED = {'GATE_VANILLA'}  # 값이 버전과 무관(80000 = 게임 규칙 값)한 이름
CONST_RE = re.compile(r'^(\s*(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*[^=]+=\s*)(.+?)(;.*)$')


def git(*a):
    return subprocess.run(['git', '-C', REPO] + list(a), capture_output=True, check=True).stdout


def norm(v):
    return re.sub(r'\s+', '', v).lower()


def repin_pairs():
    """9391b48 diff 에서 파일별·이름별 (0.8.0b, 0.7.4) 값 쌍."""
    d = git('show', REPIN, '--', MOD + '/src').decode('utf-8')
    pairs, cur, old, new = {}, None, {}, {}
    def flush():
        if cur:
            for k in set(old) | set(new):
                if k in old and k in new and norm(old[k]) != norm(new[k]):
                    pairs[(cur, k)] = (new[k], old[k])
                elif (k in old) != (k in new):
                    raise SystemExit('재핀 diff 에서 한쪽만 있는 상수: %s %s' % (cur, k))
    for line in d.split('\n'):
        if line.startswith('+++ b/'):
            flush(); cur, old, new = line[6:].split(MOD + '/', 1)[1], {}, {}
        elif line.startswith('--- '):
            continue
        elif line[:1] in '-+':
            m = CONST_RE.match(line[1:])
            if m:
                (old if line[0] == '-' else new)[m.group(2)] = m.group(3)
    flush()
    return pairs


def stage(allow_dirty):
    if os.path.isdir(os.path.join(WORK, 'stage')):
        shutil.rmtree(os.path.join(WORK, 'stage'))  # 이 스크립트가 만든 일반 파일만(정션 없음)
    os.makedirs(STAGE)
    if allow_dirty:
        for f in FILES:
            s = os.path.join(MODDIR, f)
            (shutil.copytree if os.path.isdir(s) else shutil.copy2)(s, os.path.join(STAGE, f))
        return 'WORKTREE'
    if git('status', '--porcelain', '--', MOD + '/src', MOD + '/Cargo.toml', MOD + '/mod.mod_info').strip():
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


def names_at_repin():
    out = set()
    for f in git('ls-tree', '-r', '--name-only', REPIN, '--', MOD + '/src').decode().split():
        if f.endswith('.rs'):
            for line in git('show', REPIN + ':' + f).decode('utf-8').split('\n'):
                m = CONST_RE.match(line)
                if m:
                    out.add(m.group(2))
    return out


AT_REPIN = set()


def rewrite_consts(pairs):
    AT_REPIN.update(names_at_repin())
    want = dict(pairs)
    for k, v in NEW.items():
        want[('*', k)] = v
    used = set()
    srcdir = os.path.join(STAGE, 'src')
    for fn in sorted(os.listdir(srcdir)):
        if not fn.endswith('.rs'):
            continue
        p = os.path.join(srcdir, fn)
        rel = 'src/' + fn
        lines = io.open(p, encoding='utf-8', newline='').read().split('\n')
        for i, line in enumerate(lines):
            m = CONST_RE.match(line)
            if not m:
                continue
            name, val = m.group(2), m.group(3)
            key = (rel, name) if (rel, name) in want else ('*', name) if ('*', name) in want else None
            if key is None:
                # 재핀 때 이미 있었고 값이 안 바뀐 상수 = 두 버전 공통(손대지 않음). 재핀 뒤에 생긴 것만 NEW 가 필요.
                if name.startswith(VERSIONED_PREFIX) and name not in NOT_VERSIONED and name not in AT_REPIN:
                    raise SystemExit('0.7.4 값이 없는 버전 상수: %s %s = %s — NEW 표에 넣을 것' % (rel, name, val))
                continue
            v080, v074 = want[key]
            if norm(val) == norm(v074) and norm(v080) != norm(v074):
                used.add(key); continue  # 이미 0.7.4 값(두 버전이 같은 이름을 공유하지 않는 경우 대비)
            if norm(val) != norm(v080):
                raise SystemExit('HEAD 값이 기대한 0.8.0b 값과 다름: %s %s HEAD=%s 기대=%s' % (rel, name, val, v080))
            lines[i] = m.group(1) + v074 + m.group(4) + '  // [build_074] 0.8.0b=' + v080.strip()
            used.add(key)
        io.open(p, 'w', encoding='utf-8', newline='').write('\n'.join(lines))
    miss = [k for k in want if k not in used]
    if miss:
        raise SystemExit('적용 안 된 0.7.4 값(HEAD 에서 이름이 사라짐?): %s' % miss)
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
    if not NEW:
        print('⚠NEW 표가 비어 있다 — v0.2.2 모르가드 상수의 0.7.4 값이 없으면 버전 상수 검사에서 멈춘다')
    pairs = repin_pairs()
    print('재핀 diff 쌍', len(pairs))
    src = stage(a.allow_dirty)
    n = rewrite_consts(pairs)
    fix_paths_and_text()
    print('기준', src, '· 0.7.4 값으로 바꾼 상수', n)
    cargo = os.path.join(os.environ['USERPROFILE'], '.cargo', 'bin', 'cargo.exe')
    for args in (['build', '--release'], ['test', '--release', '--lib']):
        r = subprocess.run([cargo] + args + ['--target-dir', TARGET], cwd=STAGE)
        if r.returncode:
            raise SystemExit('cargo %s 실패 rc=%d' % (args[0], r.returncode))
    dll = os.path.join(TARGET, 'release', MOD + '.dll')
    data = open(dll, 'rb').read()
    for s in (b'inhibitor_diag.log', b'WAVE w='):
        if s in data:
            raise SystemExit('진단 문자열이 dll 에 있다(DIAG=true?): %r' % s)
    # RVA 상수 바이트 검사: 0.7.4 값은 있고 0.8.0b 값은 없어야(rustc 가 add 즉시값으로 접으니 4바이트 리틀엔디언)
    rvas = [(k[1], v) for k, v in list(pairs.items()) + [(('*', k), v) for k, v in NEW.items()] if k[1].startswith('RVA_')]
    bad = []
    for name, (v080, v074) in rvas:
        o, n_ = int(v080, 16), int(v074, 16)
        if o.to_bytes(4, "little") in data:
            bad.append('0.8.0b 값 남음 %s %s' % (name, v080))
        if n_.to_bytes(4, "little") not in data:
            bad.append('0.7.4 값 없음 %s %s' % (name, v074))
    if bad:
        raise SystemExit('RVA 바이트 검사 실패: ' + '; '.join(bad))
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    os.makedirs(OUT)
    for f in (MOD + '.dll',):
        shutil.copy2(dll, os.path.join(OUT, f))
    for f in ('mod.mod_info', 'README_en.md', 'README_ko.md'):
        shutil.copy2(os.path.join(STAGE, f), os.path.join(OUT, f))
    mi = open(os.path.join(OUT, 'mod.mod_info'), 'rb').read()
    assert mi[:1] == b'{', 'mod_info BOM?'
    print('RVA 바이트 검사 %d개 OK' % len(rvas))
    print('OK: %s %dB sha256 %s' % (os.path.join(OUT, MOD + '.dll'), len(data), hashlib.sha256(data).hexdigest().upper()))
    print('mod_info', json.loads(mi)['version'], json.loads(mi)['dependencies'])


if __name__ == '__main__':
    main()
