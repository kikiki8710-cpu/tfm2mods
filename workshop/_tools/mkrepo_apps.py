# -*- coding: utf-8 -*-
"""공개 레포 tfm2-sub-mods 에 VR·전투 재생기 소스 넣기 (2026-11-27).
VR = tfm2_vr\bridge(모드 dll) + tfm2_vr\native(뷰어 exe) 만. 공개 제외 = tfm2_vr\docs\native_공개제외.md (ref·host·_cache·_tmp·target).
전투 재생기 = app\ + lab\src + assets\*.json(앱이 include_bytes 로 박음) + dist\README 두 개. re\(조사 도구·심볼표) 제외.
사용: python -X utf8 mkrepo_apps.py <레포 폴더>"""
import os, re, shutil, subprocess, sys

SRC = os.path.join('F:' + os.sep, 'claude', 'tfm2mods')
DST = sys.argv[1]


def tracked(d):
    out = subprocess.run(['git', '-C', SRC, 'ls-files', '-z', d], capture_output=True, check=True).stdout
    return [x.decode('utf-8') for x in out.split(b'\0') if x]


def cp(src_rel, dst_rel, fix=None):
    s = os.path.join(SRC, *src_rel.split('/'))
    d = os.path.join(DST, *dst_rel.split('/'))
    os.makedirs(os.path.dirname(d), exist_ok=True)
    b = open(s, 'rb').read()
    if fix:
        b = fix(b.decode('utf-8')).encode('utf-8')
    open(d, 'wb').write(b)


def walk(src_rel, dst_rel, skip_dirs=('target',)):
    base = os.path.join(SRC, *src_rel.split('/'))
    n = 0
    for r, ds, fs in os.walk(base):
        ds[:] = [x for x in ds if not x.startswith('target') and x not in skip_dirs]
        for f in fs:
            rel = os.path.relpath(os.path.join(r, f), base).replace(os.sep, '/')
            cp(src_rel + '/' + rel, dst_rel + '/' + rel)
            n += 1
    return n


for d in ('tfm2_vr', 'tfm2_battle_lab'):  # 레포에서 손으로 쓴 README.md 는 남기고 나머지만 지운다
    p = os.path.join(DST, d)
    if os.path.isdir(p):
        for x in os.listdir(p):
            q = os.path.join(p, x)
            if os.path.isdir(q):
                shutil.rmtree(q)
            elif x != 'README.md':
                os.remove(q)

# VR (git 밖 폴더 · 손으로 고른 목록)
sdkfix = lambda t: re.sub(r'path\s*=\s*"\.\./\.\./sdk_0\d+_stable/mod-api-stable"', 'path = "../../mod-api-stable"', t)
cp('tfm2_vr/bridge/Cargo.toml', 'tfm2_vr/bridge/Cargo.toml', sdkfix)
cp('tfm2_vr/bridge/mod.mod_info', 'tfm2_vr/bridge/mod.mod_info')
print('vr bridge src', walk('tfm2_vr/bridge/src', 'tfm2_vr/bridge/src'))
for f in ('Cargo.toml', 'Cargo.lock', 'run_viewer.bat', 'run_desktop.bat', 'run_cube.bat'):  # README 두 개 = 내부 작업 메모라 안 넣음(레포 README 를 따로 씀)
    cp('tfm2_vr/native/' + f, 'tfm2_vr/viewer/' + f)
print('vr viewer src', walk('tfm2_vr/native/src', 'tfm2_vr/viewer/src'))
cp('tfm2_vr/viewer.toml', 'tfm2_vr/viewer.toml')
for f in ('README.txt', 'README_ko.txt', 'TFM2_VR.bat', 'Make_Desktop_Shortcut.bat'):  # 창작마당에 올린 묶음의 안내·실행 파일
    cp('workshop/tfm2_vr/package/' + f, 'tfm2_vr/package/' + f)

# 전투 재생기 (git 추적 파일 중에서)
# 12-10: lab main.rs 의 DEFAULT_EXE 는 개발용 고정 실행 폴더(F:\claude\...) → 공개본은 스팀 기본 경로(mklab.py 와 같은 치환)
STEAM_EXE = 'C:' + chr(92) + chr(92).join(['Program Files (x86)', 'Steam', 'steamapps', 'common', 'Teamfight Manager2', 'TeamfightManager2.exe'])


def exefix(t):
    pat = re.compile(r'^(pub\(crate\) const DEFAULT_EXE: &str = )r"[^"]*";.*$', re.M)
    assert len(pat.findall(t)) == 1, 'DEFAULT_EXE 줄이 하나가 아님'
    return pat.sub(lambda m: m.group(1) + 'r"' + STEAM_EXE + '";', t)


n = 0
for f in tracked('tfm2_battle_lab'):
    rel = f[len('tfm2_battle_lab/'):]
    if rel.startswith(('lab/src/', 'assets/')) or rel in ('lab/Cargo.toml', 'dist/README.txt', 'dist/README_EN.txt'):
        cp(f, 'tfm2_battle_lab/' + rel, exefix if rel == 'lab/src/main.rs' else None)
        n += 1
print('battle_lab', n)
# 앱 = 릴리스 빌드에 쓴 정리본(mkdist.py 가 개발 전용 화면을 떼어 낸 사본 · 버전 번호 반영)
DIST = os.path.join('F:' + os.sep, 'cache', 'bl_dist_src', 'app')
for r, ds, fs in os.walk(DIST):
    ds[:] = [x for x in ds if x != 'target']
    for f in fs:
        rel = os.path.relpath(os.path.join(r, f), DIST).replace(os.sep, '/')
        d = os.path.join(DST, 'tfm2_battle_lab', 'app', *rel.split('/'))
        os.makedirs(os.path.dirname(d), exist_ok=True)
        shutil.copyfile(os.path.join(r, f), d)
        n += 1
print('battle_lab total', n)
