# tfm2_champ_pos_lock — 게임 0.7.4(정식) 판 빌드 (2026-12-04)
#
# 왜: 이 폴더의 live 소스는 게임 0.8.0 베타 기준이다(0.8.0b 재핀 커밋 9391b48). 0.7.4 판은 그 재핀만
#   되돌린 것이다 — 기능 코드(밴·픽 게이트 v0.7.9~0.7.11 등)는 live 소스를 그대로 쓴다.
#   되돌리는 것 = g074_src.patch(= `git diff 9391b48 9391b48^ -- tfm2_champ_pos_lock/src`):
#     RVA 4(POS_MASK 0x18f3e20 · SELECT_SWAP 0x20b8740 · PICK_CLICK 0x2d35d80 · SWAP_CONFIRM 0x2d36640)
#     · POS_MASK 프롤로그 12B(push8) · cdb 오프셋 4(ban_count 0x720 · two_phase 0x733 · banpick_style 0x739 · avail 0xe8d8/0xe8e8)
#   + 공용 모듈 ui_kit(client_db_stable·draft_scene_stable 은 9391b48 에서 재핀됨) · common 을 9391b48^ 시점으로.
#   SDK = sdk_073_stable(live Cargo.toml 과 같음 · 0.7.4 v0.7.8 도 이것으로 빌드).
#
# 사용: python F:/claude/tfm2mods/tfm2_champ_pos_lock/g074/build_g074.py [--rev HEAD]
#   산출물 = <저장소>/_tmp/poslock074/target/release/tfm2_champ_pos_lock.dll (배포 안 함 — 메인 PC 게임은 0.8.0 베타)
#   패치가 안 맞으면(live 소스의 그 줄이 바뀌었으면) 멈춘다 — 그땐 0.7.4 값을 MIG 매니페스트 이력·이 패치에서 다시 옮길 것.
import argparse, hashlib, io, os, re, subprocess, sys, tarfile, time

BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
MOD_DIR = os.path.dirname(HERE)
REPO = os.path.dirname(MOD_DIR)
M = 'tfm2_champ_pos_lock'
OUT = os.path.join(REPO, '_tmp', 'poslock074')
PRE_MIG = '9391b48^'  # 0.8.0b 재핀 직전 = 0.7.4 기준 공용 모듈

# 0.7.4 판이면 반드시 있어야 하는 줄(패치가 실제로 먹었는지 확인)
EXPECT = {
    'auto_swap.rs': ['RVA_SELECT_SWAP: usize = 0x20b8740;'],
    'legacy_assign.rs': ['RVA_POS_MASK: usize = 0x18f3e20;', 'PROL_POS_MASK: [u8; 12] = [0x41, 0x57, 0x41, 0x56'],
    'pick_click_hook.rs': ['RVA_PICK_CLICK: usize = 0x2d35d80;'],
    'swap_confirm_hook.rs': ['RVA_SWAP_CONFIRM: usize = 0x2d36640;'],
    'lib.rs': ['OFF_AVAIL_CAP: usize = 0xe8d8;', 'OFF_BAN_COUNT: usize = 0x720;', 'OFF_TWO_PHASE: usize = 0x733;',
               'OFF_BANPICK_STYLE: usize = 0x739;', 'OFF_AVAIL_LEN: usize = 0xe8e8;'],
}
# 0.8.0b 값이 남아 있으면 안 된다
FORBID = ['0x1a5aff0', '0x2833b50', '0x23be330', '0x23bebf0', '0xefd8', '0xefe8', '0x74a;']


def git_extract(rev, paths):
    data = subprocess.run(['git', '-C', REPO, 'archive', rev] + paths, check=True, capture_output=True).stdout
    with tarfile.open(fileobj=io.BytesIO(data)) as t:
        for mem in t.getmembers():
            if not mem.isfile():
                continue
            dst = os.path.join(OUT, *mem.name.split('/'))
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            b = t.extractfile(mem).read()
            if mem.name.endswith(('.rs', '.toml')):
                b = b.replace(b'\r\n', b'\n')
            with open(dst, 'wb') as f:
                f.write(b)


def apply_patch(patch_path):
    """unified diff 를 문맥 일치로 적용(각 hunk 의 옛 블록이 파일에 정확히 1번 있어야 함)."""
    txt = io.open(patch_path, encoding='utf-8').read().replace('\r\n', '\n')
    files = re.split(r'(?m)^diff --git ', txt)[1:]
    for chunk in files:
        m = re.search(r'(?m)^\+\+\+ b/(.+)$', chunk)
        rel = m.group(1).strip()
        path = os.path.join(OUT, *rel.split('/'))
        src = io.open(path, encoding='utf-8', newline='').read()
        for h in re.split(r'(?m)^@@[^\n]*@@[^\n]*\n', chunk)[1:]:
            old, new = [], []
            for line in h.split('\n'):
                if line.startswith('\\'):
                    continue
                if line.startswith('-'):
                    old.append(line[1:])
                elif line.startswith('+'):
                    new.append(line[1:])
                elif line.startswith(' ') or line == '':
                    old.append(line[1:] if line else '')
                    new.append(line[1:] if line else '')
            while old and new and old[-1] == '' and new[-1] == '':
                old.pop(); new.pop()
            o, n = '\n'.join(old), '\n'.join(new)
            c = src.count(o)
            if c != 1:
                sys.exit('FAIL: 패치 hunk 가 %s 에 %d번 맞음(1번이어야) — live 소스가 바뀌었다' % (rel, c))
            src = src.replace(o, n)
        io.open(path, 'w', encoding='utf-8', newline='').write(src)
        print('  patched', rel)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--rev', default='HEAD', help='기능 소스 리비전(기본 HEAD)')
    a = ap.parse_args()
    os.makedirs(OUT, exist_ok=True)
    print('[1] 기능 소스', a.rev, '→', OUT)
    git_extract(a.rev, [M + '/src', M + '/assets', M + '/Cargo.toml'])
    print('[2] 공용 모듈(0.7.4 기준)', PRE_MIG)
    git_extract(PRE_MIG, ['ui_kit/ui_kit_stable.rs', 'ui_kit/client_db_stable.rs', 'ui_kit/draft_scene_stable.rs',
                          'ui_kit/dropdown_stable.rs', 'common/log_dir.rs'])
    print('[3] 0.7.4 상수 되돌리기')
    apply_patch(os.path.join(HERE, 'g074_src.patch'))
    src_dir = os.path.join(OUT, M, 'src')
    # ui_kit 절대 경로(C:\tfm2mods\ui_kit\X.rs = live = 0.8.0b) → 스테이징 사본
    lib = os.path.join(src_dir, 'lib.rs')
    s = io.open(lib, encoding='utf-8', newline='').read()
    live = 'r"C:' + BS + 'tfm2mods' + BS + 'ui_kit' + BS
    n = s.count(live)
    s = re.sub(re.escape('#[path = ' + live) + r'([a-z_]+\.rs)"\]', lambda mm: '#[path = "../../ui_kit/' + mm.group(1) + '"]', s)
    if live in s or n != 4:
        sys.exit('FAIL: ui_kit #[path] 치환 %d건(4건이어야)' % n)
    io.open(lib, 'w', encoding='utf-8', newline='').write(s)
    ct = os.path.join(OUT, M, 'Cargo.toml')
    c = io.open(ct, encoding='utf-8').read()
    sdk = os.path.join(REPO, 'sdk_073_stable', 'mod-api-stable').replace(BS, '/')
    if '"../sdk_073_stable/mod-api-stable"' not in c:
        sys.exit('FAIL: Cargo.toml SDK 경로가 예상(../sdk_073_stable)과 다름 — 0.7.4 SDK 를 다시 확인')
    io.open(ct, 'w', encoding='utf-8').write(c.replace('"../sdk_073_stable/mod-api-stable"', '"' + sdk + '"'))
    print('[4] 0.7.4 값 확인')
    for fn, needles in EXPECT.items():
        body = io.open(os.path.join(src_dir, fn), encoding='utf-8').read()
        for nd in needles:
            if nd not in body:
                sys.exit('FAIL: %s 에 %s 없음' % (fn, nd))
    for fn in os.listdir(src_dir):
        body = io.open(os.path.join(src_dir, fn), encoding='utf-8').read()
        code = '\n'.join(l.split('//')[0] for l in body.split('\n'))
        for bad in FORBID:
            if bad in code:
                sys.exit('FAIL: %s 코드에 0.8.0b 값 %s 남음' % (fn, bad))
    print('  OK (RVA 4 · 프롤로그 12B · cdb 오프셋 5 · 0.8.0b 값 0)')
    print('[5] cargo build --release')
    env = dict(os.environ)
    env['CARGO_TARGET_DIR'] = os.path.join(OUT, 'target')
    env['PATH'] = os.path.join(os.path.expanduser('~'), '.cargo', 'bin') + os.pathsep + env.get('PATH', '')
    t0 = time.time()
    import shutil
    cargo = shutil.which('cargo', path=env['PATH'])  # Windows CreateProcess 는 env 의 PATH 로 찾지 않는다
    if not cargo:
        sys.exit('FAIL: cargo 를 못 찾음(~/.cargo/bin)')
    r = subprocess.run([cargo, 'build', '--release'], cwd=os.path.join(OUT, M), env=env)
    if r.returncode != 0:
        sys.exit('FAIL: cargo exit %d' % r.returncode)
    dll = os.path.join(OUT, 'target', 'release', M + '.dll')
    st = os.stat(dll)
    if st.st_mtime < t0 - 2:
        sys.exit('FAIL: stale dll (mtime < build start)')
    b = open(dll, 'rb').read()
    leak = [w for w in (b'jungs', b'kikiki', b'C:' + BS.encode() + b'Users', b'F:' + BS.encode() + b'claude') if w in b]
    if leak:
        sys.exit('FAIL: dll 에 로컬 경로 %r' % leak)
    print('OK: built', dll, len(b), 'B @', time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(st.st_mtime)),
          'sha256', hashlib.sha256(b).hexdigest().upper())


if __name__ == '__main__':
    main()
