#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""build_074.py — banpick_view_plus 를 **게임 0.7.4(Steam 정식판)** 용으로 빌드한다 (2026-12-04 신설 · v0.6.5).

왜 따로 있나
  저장소 HEAD 는 게임 0.8.0 베타로 재핀돼 있다(tfm2mods `9391b48`). 이 모드에서 버전을 타는 것은 아래 PIN 4개뿐이고
  (RVA·구조체 오프셋·UI 레이아웃), 기능 코드 `src/lib.rs` 는 버전을 타지 않는다. 그래서
      HEAD 의 모드 소스  +  PIN 4개만 0.7.4 마지막 커밋(BASE)의 것
  으로 스테이징 폴더(`_tmp/bvp074/stage`)를 만들어 그곳에서 `cargo build --release` 한다.
  ⟹ 저장소에 0.7.4 판 사본(RVA 표 중복)을 두지 않는다 — MIG 스캐너가 사본을 0.8.0 값으로 오판·재핀할 일이 없다.

PIN (0.7.4 값이 있는 파일)
  banpick_view_plus/src/showcase.rs            — RVA 상수 28곳 (0.8.0b 재핀 = 9391b48)
  banpick_view_plus/ui/layout/banpick/layout.ui — 0.8.0 전용 #broadcast_skip 노드가 없는 판
  ui_kit/draft_scene_stable.rs                  — RVA_UPDATE
  ui_kit/client_db_stable.rs                    — OFF_GAME_VIEW·OFF_PLAYER_TEAM·OFF_AVAIL_CHAMPS·씬 태그 6
  ⚠HEAD 에서 이 4개 밖의 파일이 0.8.0 전용으로 바뀌면 PIN 에 더해야 한다(실행 때 BASE↔HEAD 가 다른 파일 목록을 찍는다).

사용
  python banpick_view_plus/build_074.py            # 빌드 → _tmp/bvp074/out/banpick_view_plus.dll
  python banpick_view_plus/build_074.py --allow-dirty   # 작업 트리 변경분으로 빌드(시험용 · 릴리스 금지)
배포는 하지 않는다(메인 PC 게임은 0.8.0 베타일 수 있다). 산출물을 0.7.4 게임에 넣는 일은 사람이 한다.
"""
import argparse, hashlib, os, shutil, struct, subprocess, sys
sys.stdout.reconfigure(encoding='utf-8', errors='replace')

BS = chr(92)
REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MOD = 'banpick_view_plus'
BASE = 'adecf88'   # release: banpick_view_plus v0.6.4 — 0.7.4 판 마지막 커밋(바로 다음 9391b48 이 0.8.0b 재핀)
PIN = [
    MOD + '/src/showcase.rs',
    MOD + '/ui/layout/banpick/layout.ui',
    'ui_kit/draft_scene_stable.rs',
    'ui_kit/client_db_stable.rs',
]
WORK = os.path.join(REPO, '_tmp', 'bvp074')
STAGE = os.path.join(WORK, 'stage')
TARGET = os.path.join(WORK, 'target')
OUT = os.path.join(WORK, 'out')
UI_KIT_ABS = 'C:' + BS + 'tfm2mods' + BS + 'ui_kit' + BS          # lib.rs 의 #[path = r"C:\tfm2mods\ui_kit\..."]
SDK_REL = 'path = "../sdk_073_stable/mod-api-stable"'


def git(*a, text=False):
    r = subprocess.run(['git', '-C', REPO] + list(a), capture_output=True, check=True)
    return r.stdout.decode('utf-8') if text else r.stdout


def write(rel, data):
    p = os.path.join(STAGE, *rel.split('/'))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'wb') as f:
        f.write(data)
    return p


def exports(d):
    pe = struct.unpack_from('<I', d, 0x3c)[0]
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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--allow-dirty', action='store_true')
    a = ap.parse_args()

    dirty = git('status', '--porcelain', '--', MOD + '/src', MOD + '/Cargo.toml', 'common/log_dir.rs', text=True).strip()
    if dirty and not a.allow_dirty:
        sys.exit('작업 트리에 커밋 안 된 변경이 있다(릴리스 dll 은 커밋과 맞아야 한다):\n' + dirty)
    head = git('rev-parse', '--short', 'HEAD', text=True).strip()

    # BASE↔HEAD 가 다른 모드 파일 — PIN 밖이면 기능 변경으로 보고 HEAD 를 쓴다(눈으로 확인할 것)
    changed = git('diff', '--name-only', BASE, 'HEAD', '--', MOD, 'ui_kit/draft_scene_stable.rs', 'ui_kit/client_db_stable.rs', 'common/log_dir.rs', text=True).split()
    print('BASE', BASE, '→ HEAD', head, '다른 파일:')
    for c in changed:
        print('   ', 'PIN(BASE 사용)' if c in PIN else 'HEAD 사용     ', c)

    if os.path.isdir(STAGE):
        for root, dirs, files in os.walk(STAGE):      # 이 스크립트가 만든 일반 파일만 지운다(정션 없음 — 그래도 따라가지 않게 파일 단위)
            for f in files:
                os.remove(os.path.join(root, f))
    srcs = [p for p in git('ls-tree', '-r', '--name-only', 'HEAD', '--', MOD + '/src', MOD + '/Cargo.toml', text=True).split()
            if not os.path.basename(p).startswith(('lib.rs.bak', 'showcase.rs.bak'))]
    for rel in srcs + ['common/log_dir.rs']:
        rev = BASE if rel in PIN else 'HEAD'
        write(rel, git('show', rev + ':' + rel) if not a.allow_dirty or rel in PIN else open(os.path.join(REPO, *rel.split('/')), 'rb').read())
    for rel in PIN:
        write(rel, git('show', BASE + ':' + rel))
    lock = os.path.join(REPO, MOD, 'Cargo.lock')
    if os.path.isfile(lock):
        shutil.copyfile(lock, os.path.join(STAGE, MOD, 'Cargo.lock'))

    # 경로 고정 두 곳을 스테이징 쪽으로
    lib = os.path.join(STAGE, MOD, 'src', 'lib.rs')
    t = open(lib, 'rb').read().decode('utf-8')
    n_kit = t.count(UI_KIT_ABS)
    assert n_kit == 2, 'lib.rs 의 ui_kit 절대 경로가 2곳이 아님: ' + str(n_kit)
    t = t.replace(UI_KIT_ABS, os.path.join(STAGE, 'ui_kit') + BS)
    open(lib, 'wb').write(t.encode('utf-8'))
    cargo = os.path.join(STAGE, MOD, 'Cargo.toml')
    t = open(cargo, 'rb').read().decode('utf-8')
    assert t.count(SDK_REL) == 1, 'Cargo.toml SDK 경로가 예상과 다름'
    t = t.replace(SDK_REL, 'path = "' + os.path.join(REPO, 'sdk_073_stable', 'mod-api-stable').replace(BS, '/') + '"')
    open(cargo, 'wb').write(t.encode('utf-8'))
    for rel in PIN:
        p = os.path.join(STAGE, *rel.split('/'))
        assert open(p, 'rb').read() == git('show', BASE + ':' + rel), rel + ' 가 BASE 와 다름'

    env = dict(os.environ, CARGO_TARGET_DIR=TARGET)
    cargo_exe = shutil.which('cargo') or os.path.join(os.path.expanduser('~'), '.cargo', 'bin', 'cargo.exe')
    r = subprocess.run([cargo_exe, 'build', '--release'], cwd=os.path.join(STAGE, MOD), env=env)
    if r.returncode != 0:
        sys.exit('cargo 실패 rc=' + str(r.returncode))
    dll = os.path.join(TARGET, 'release', MOD + '.dll')
    d = open(dll, 'rb').read()
    ex = exports(d)
    assert 'tfm2_mod_entry_stable' in ex, 'stable 진입점 export 없음: ' + str(ex)
    bad = [w for w in (b'jungs', b'kikiki', b'C:' + BS.encode() + b'Users', b'F:' + BS.encode() + b'claude') if w in d]
    assert not bad, '개인 문자열: ' + str(bad)
    os.makedirs(OUT, exist_ok=True)
    out = os.path.join(OUT, MOD + '.dll')
    shutil.copyfile(dll, out)
    o = open(out, 'rb').read()
    print('OK:', out, len(o), 'B · sha256', hashlib.sha256(o).hexdigest().upper(), '· exports', ex, '· HEAD', head, '· BASE', BASE)


if __name__ == '__main__':
    main()
