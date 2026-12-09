# 1호기 mig080 에 깔 모드 묶음(overlay080.tar)을 만든다. 메인 PC 게임 mods 는 읽기만 한다.
# 각 모드 = 설치본 폴더(자산) - 로그/백업 + 소스의 mod.mod_info·mod.override_info + 이번 빌드 dll
#          + 소스 트리에서 설치본과 같은 상대경로를 가진 자산(예: ui/layout/banpick/layout.ui) 은 소스판으로 교체
# 사용: python -X utf8 pkg080.py            (모드별 dll 경로·SHA256 목록 출력 + tar 생성)
import os, sys, re, json, hashlib, tarfile, shutil

INST = os.path.join('C:' + os.sep, 'Program Files (x86)', 'Steam', 'steamapps', 'common', 'Teamfight Manager2', 'mods')
MODS = os.path.join('F:' + os.sep, 'claude', 'tfm2mods')
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'pkg')
TAR = os.path.join(HERE, 'overlay080.tar')

# 마이그 대상(이번 빌드 dll) — 값 = dll 경로(None 이면 <MOD>\target\release\<MOD>.dll)
MIG = {
    'tfm2_level_cap': None, 'tfm2_champion_exclude': None, 'tfm2_champ_pos_lock': None,
    'banpick_view_plus': None, 'training_view_plus': None, 'facility_view_plus': None,
    'custom_tier_assignment': None, 'tfm2_comptest_unlock': None, 'tfm2_elemental_serpen': None,
    'tfm2_custom_playoffs': None, 'tfm2_transfer_fix': None, 'tfm2_salary_rework': None,
    'tfm2_inhibitor': None, 'tfm2_cannon_minion': None,
}
EXTRA = {'tfm2_detail_tactics': None}  # 상세 전술 세션 빌드(0.3.2 · SHA256 33944321…)
PURE = ['roster_view_plus', 'coaching_staff_view_plus', 'recruitment_view_plus', 'tfm2_mod_order', 'Spectator_Chat']
SKIP_RX = re.compile(r'(\.log(\.|$)|\.bak|\.prev|\.lnk$|_MOVED_TO_E\.txt$|\.orig$)', re.I)
DROP = {'tfm2_detail_tactics': {'detail_tactics_values.cfg'}}  # 0.8.0b cfg 엔 [적용 범위] 절이 없다 — 없으면 dll 이 새로 만든다
SRC_SKIP_DIRS = {'target', 'src', '.git', '_tmp', 'tools', 'docs', 'node_modules'}


def sha(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest().upper()


def copy_inst(m, dst):
    src = os.path.join(INST, m)
    if not os.path.isdir(src):
        print('  !! 설치본 폴더 없음', m)
        os.makedirs(dst, exist_ok=True)
        return set()
    rels = set()
    for root, dirs, files in os.walk(src):
        dirs[:] = [d for d in dirs if not os.path.islink(os.path.join(root, d))]
        for fn in files:
            if SKIP_RX.search(fn) or fn.lower() in DROP.get(m, ()):
                continue
            s = os.path.join(root, fn)
            if os.path.islink(s):
                continue
            rel = os.path.relpath(s, src)
            d = os.path.join(dst, rel)
            os.makedirs(os.path.dirname(d), exist_ok=True)
            shutil.copy2(s, d)
            rels.add(rel.lower())
    return rels


def override_targets(sroot, m):
    # mod.override_info 의 remapping(asset/<mod>/<경로>) 이 가리키는 소스 파일 — 설치본에 없어도 넣는다(12-09 serpen_object.i18n 누락)
    p = os.path.join(sroot, 'mod.override_info')
    out = set()
    if not os.path.isfile(p):
        return out
    j = json.loads(open(p, 'rb').read().decode('utf-8'))
    for v in j.values():
        r = v.get('remapping', '') if isinstance(v, dict) else ''
        pre = 'asset/' + m + '/'
        if not r.startswith(pre):
            continue
        base = os.path.join(sroot, *r[len(pre):].split('/'))
        d, stem = os.path.dirname(base), os.path.basename(base)
        if os.path.isdir(d):
            for fn in os.listdir(d):
                if fn.split('.')[0] == stem and not SKIP_RX.search(fn):
                    out.add(os.path.relpath(os.path.join(d, fn), sroot).lower())
    return out


def overlay_src(m, dst, rels):
    sroot = os.path.join(MODS, m)
    rels = set(rels) | override_targets(sroot, m)
    n = 0
    for root, dirs, files in os.walk(sroot):
        dirs[:] = [d for d in dirs if d not in SRC_SKIP_DIRS and not os.path.islink(os.path.join(root, d))]
        for fn in files:
            s = os.path.join(root, fn)
            rel = os.path.relpath(s, sroot)
            if rel.lower() in ('mod.mod_info', 'mod.override_info') or rel.lower() in rels:
                if rel.lower().endswith('.dll'):
                    continue
                d = os.path.join(dst, rel)
                os.makedirs(os.path.dirname(d), exist_ok=True)
                shutil.copy2(s, d)
                n += 1
    return n


def main():
    if os.path.isdir(OUT):
        sys.exit('pkg 폴더가 이미 있다 — remove_tree_safe.ps1 로 지운 뒤 다시: ' + OUT)
    os.makedirs(OUT)
    rows = []
    for m, dll in list(MIG.items()) + list(EXTRA.items()):
        dll = dll or os.path.join(MODS, m, 'target', 'release', m + '.dll')
        dst = os.path.join(OUT, m)
        rels = copy_inst(m, dst)
        n = overlay_src(m, dst, rels)
        if not os.path.isfile(dll):
            print('  !! dll 없음', m, dll)
            continue
        shutil.copy2(dll, os.path.join(dst, m + '.dll'))
        info = os.path.join(dst, 'mod.mod_info')
        raw = open(info, 'rb').read()
        j = json.loads(raw.decode('utf-8'))
        dep = [d['version'] for d in j.get('dependencies', []) if d.get('mod_id') == 'base']
        rows.append((m, j['version'], dep[0] if dep else '-', raw[:1].hex(), os.path.getsize(dll), sha(dll)[:16], n))
    for m in PURE:
        copy_inst(m, os.path.join(OUT, m))
        rows.append((m, '(설치본)', '', '', 0, '', 0))
    for r in rows:
        print('{:<26} v{:<10} {:<16} first={} {:>9} {} src+{}'.format(*r))
    with tarfile.open(TAR, 'w') as t:
        for m in os.listdir(OUT):
            t.add(os.path.join(OUT, m), arcname=m)
    print('tar', TAR, os.path.getsize(TAR))


if __name__ == '__main__':
    main()
