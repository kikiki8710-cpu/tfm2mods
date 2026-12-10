# -*- coding: utf-8 -*-
"""공개 레포 tfm2-sub-mods 만들기/갱신 (2026-11-27 · 유저 지시 「모드별 폴더로 깔끔한 레포」).
원천 = tfm2mods 의 git 추적 파일(HEAD). 모드별로 빌드에 필요한 파일만 고르고, 경로를 레포 안 상대 경로로 바꾼다.
  - 레포 루트 = <mod_id>\ 폴더들 + common\ + ui_kit\ (공용 모듈) + mod-api-stable\(git 제외 · 게임 폴더에서 복사)
  - Cargo.toml 의 ../sdk_0xx_stable/mod-api-stable → 레포 루트 mod-api-stable
  - .rs 의 #[path] 가 tfm2mods\common·ui_kit 를 가리키면 레포 안 상대 경로로
  - daram2_view_plus 는 부품 크레이트 6개를 daram2_view_plus\parts\ 아래로
사용: python -X utf8 mkrepo.py <레포 폴더>   (레포 폴더 안의 모드 폴더는 지우고 다시 만든다 · .git 은 안 건드림)
      python -X utf8 mkrepo.py <레포 폴더> <mod_id>...   (12-10 · 고른 모드만 다시 만든다 · common·ui_kit 은 지우지 않고 쓰인 파일만 더한다)"""
import os, re, shutil, subprocess, sys

SRC = os.path.join('F:' + os.sep, 'claude', 'tfm2mods')
DST = sys.argv[1]
MODS = ['tfm2_level_cap', 'tfm2_champion_exclude', 'tfm2_comptest_unlock', 'tfm2_elemental_serpen', 'tfm2_champ_pos_lock',
        'tfm2_transfer_fix', 'tfm2_mod_order', 'tfm2_detail_tactics', 'tfm2_inhibitor', 'banpick_view_plus', 'daram2_view_plus',
        'tfm2_summoner_spells', 'tfm2_custom_playoffs', 'tfm2_mod_manager', 'tfm2_wards']  # tfm2_mod_manager = 12-10 첫 공개 · tfm2_wards = 12-10 첫 공개
ONLY = sys.argv[2:]
if ONLY:
    bad = [m for m in ONLY if m not in MODS]
    if bad:
        raise SystemExit('MODS 에 없는 모드: %s' % bad)
    MODS = ONLY
PARTS = {'daram2_view_plus': ['training_view_plus', 'facility_view_plus', 'custom_tier_assignment', 'roster_view_plus',
                              'coaching_staff_view_plus', 'recruitment_view_plus']}
SKIP_DIRS = {'sim', 'tools', 'art', 'art_minion', 'art_cannon', 'g074', 'aseprite_resources', 'target'}  # g074 = 0.7.4 백포트 도구 · art_cannon = 대포 그림 작업물(작업 메모에 로컬 경로 · 12-10)
SKIP_NAMES = {'CODEX_HANDOFF.md', '.gitignore', 'pack.py'}
SKIP_EXT = {'.py', '.ps1', '.bak', '.flag'}


def tracked(d):
    out = subprocess.run(['git', '-C', SRC, 'ls-files', '-z', d], capture_output=True, check=True).stdout
    return [x.decode('utf-8') for x in out.split(b'\0') if x]


def keep(rel):
    parts = rel.split('/')
    if any(p.startswith('_') for p in parts) or parts[0] in SKIP_DIRS:
        return False
    n = parts[-1]
    if n in SKIP_NAMES or os.path.splitext(n)[1] in SKIP_EXT or '.bak' in n or 'backup' in n.lower():
        return False
    return True


PATH_RE = re.compile(r'#\[path\s*=\s*(r?)"([^"]+)"\]')
used_shared = set()


def map_shared(target):
    """tfm2mods 안 절대 경로 → 레포 안 경로(공용 모듈이면) 또는 None"""
    t = os.path.normcase(os.path.normpath(target))
    for sub in ('common', 'ui_kit'):
        base = os.path.normcase(os.path.join(SRC, sub))
        if t.startswith(base + os.sep):
            rel = os.path.relpath(t, base)
            used_shared.add((sub, rel))
            return os.path.join(DST, sub, rel)
    return None


def fix_rs(text, orig_file, new_file):
    def rep(m):
        p = m.group(2)
        if re.match(r'^[A-Za-z]:[\\/]', p):
            ap = re.sub(r'^[Cc]:[\\/]tfm2mods', SRC.replace('\\', '/'), p)
        else:
            ap = os.path.join(os.path.dirname(orig_file), p)
        new_t = map_shared(ap)
        if new_t is None:
            if re.match(r'^[A-Za-z]:', p):
                raise SystemExit('모르는 절대 경로: %s in %s' % (p, orig_file))
            return m.group(0)
        r = os.path.relpath(new_t, os.path.dirname(new_file)).replace('\\', '/')
        return '#[path = "%s"]' % r
    return PATH_RE.sub(rep, text)


def fix_toml(text, depth):
    up = '../' * depth
    text = re.sub(r'path\s*=\s*"\.\./sdk_0\d+_stable/mod-api-stable"', 'path = "%smod-api-stable"' % up, text)
    # tfm2_custom_playoffs: build.ps1 이 게임 SDK 를 .sdk\ 로 복사해 쓴다 → 레포 루트 mod-api-stable (2026-12-02)
    text = re.sub(r'path\s*=\s*"\.sdk/mod-api-stable"', 'path = "%smod-api-stable"' % up, text)
    return text


def copy_crate(name, dst_dir, depth):
    n = 0
    for f in tracked(name):
        rel = f[len(name) + 1:]
        if not keep(rel):
            continue
        o = os.path.join(SRC, f)
        d = os.path.join(dst_dir, *rel.split('/'))
        os.makedirs(os.path.dirname(d), exist_ok=True)
        b = open(o, 'rb').read()
        if rel.endswith('.rs'):
            b = fix_rs(b.decode('utf-8'), o, d).encode('utf-8')
        elif rel == 'Cargo.toml':
            t = fix_toml(b.decode('utf-8'), depth)
            if depth > 1:  # parts\ 아래 부품 = 상위 크레이트 workspace 의 멤버가 되도록 [workspace] 제거
                t = re.sub(r'(?m)^\[workspace\]\s*$', '', t)
            for part in PARTS.get(name, []):
                t = t.replace('path = "../%s"' % part, 'path = "parts/%s"' % part)
            b = t.encode('utf-8')
        open(d, 'wb').write(b)
        n += 1
    return n


for m in MODS:
    dd = os.path.join(DST, m)
    if os.path.isdir(dd):
        shutil.rmtree(dd)  # 레포 안 모드 폴더만(정션 없음 · 우리가 만든 사본)
    print(m, copy_crate(m, dd, 1))
    for part in PARTS.get(m, []):
        print('  part', part, copy_crate(part, os.path.join(dd, 'parts', part), 3))

# 공용 모듈: 실제로 쓰인 파일만
for sub in ('common', 'ui_kit'):
    sd = os.path.join(DST, sub)
    if os.path.isdir(sd) and not ONLY:
        shutil.rmtree(sd)
for sub, rel in sorted(used_shared):
    d = os.path.join(DST, sub, rel)
    os.makedirs(os.path.dirname(d), exist_ok=True)
    shutil.copyfile(os.path.join(SRC, sub, rel), d)
    print('shared', sub, rel)
