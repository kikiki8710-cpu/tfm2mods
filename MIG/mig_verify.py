#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""MIG 매니페스트 도구 — 마이그 = "매니페스트의 각 엔트리를 새 버전에서 찾는 것"

사용법:
  python mig_verify.py gen [MOD ...]        매니페스트 스켈레톤 생성(소스 스캔 + 현행 exe 바이트 채록)
  python mig_verify.py check [MOD ...] [--exe PATH]
                                            전 엔트리를 exe 와 대조 -> PASS/STALE/INVALID
                                            (패치 직후 새 exe 로 실행 = 깨진 곳 전수 목록)
  python mig_verify.py coverage [MOD ...]   소스의 RVA 대역 리터럴 중 매니페스트 미등록 검출
  python mig_verify.py dups                 같은 값이 여러 모드에 -> 연동 그룹 보고(로컬 복사본 방어)
  python mig_verify.py rebase MOD [--exe PATH]
                                            재핀 후 검증 바이트를 exe 에서 다시 채록

종료코드: 0=클린 / 1=문제 있음(STALE·미등록·INVALID)
"""
import sys, os, re, json, glob
sys.stdout.reconfigure(encoding='utf-8', errors='replace')

ROOT = r'C:\tfm2mods'
MIGD = os.path.join(ROOT, 'MIG')
MAND = os.environ.get('MIG_MANIFEST_DIR') or os.path.join(MIGD, 'manifest')  # 2026-12-09: patchday 정식 갈래가 기준 시점 사본을 넘긴다
GAME_EXE = r'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe'
RVA_LO, RVA_HI = 0x80000, 0x4800000   # .text + RVA vtable(.rdata ~0x34e6a20) 포함
RVA_LO_MOD = {'tfm2_custom_playoffs': 0x50000}  # chrono ADD_DAYS starts at 0x54f20 in 0.7.4
# 모드별 상한 확장 — 전투 실험실은 .data 전역(AI 팩토리 슬롯·오라클 표식·관전 플래그 0x57xxxxx~0x58xxxxx)을 직접 읽고 쓴다(0.7.4 .data = 0x5716000~0x5809b98).
#   전역 상한을 올리면 다른 모드의 비주소 상수가 잡히므로 모드 한정. 0x5900000 미만 = SizeOfImage 상수(GAME_IMAGE_SIZE)는 안 잡는다.
RVA_HI_MOD = {'tfm2_battle_lab': 0x5900000}
GAME_VER = '0.8.0'   # gen 이 새 엔트리에 박는 버전 라벨(패치마다 갱신) — 2026-12-09 0.8.0 정식

NBYTES = 12                            # 엔트리당 채록 바이트

# 마이그 대상 모드 (설치 여부 아님 — ui_kit 같은 공유모듈 포함이 이 목록의 존재 이유)
MODS = [
  # ★2026-09-22 유저 확정(0.6.1): 마이그 대상 = 아래 6 + 공유 ui_kit + ui_kit 헬퍼 소비 3종.
  #   제외(추후 마이그 대상 아님): ai_adjust·item_tactics·banpick_order·banpick_illust(→view_plus 통합)·draft_overlay·flow_capture(09-24 순수 stable 재작성 = 재핀 불요)·stat_exp·bancard_keep·sylas·html_overlay
  #   순수 stable(패치 대응 불필요, deps >=0.6.0 상한 없음): mod_order·roster/coaching_staff/recruitment_view_plus·Spectator_Chat·crm·meta_item_delegate·legacy_save_patcher
  'tfm2_level_cap', 'tfm2_champion_exclude', 'banpick_view_plus',
  'tfm2_comptest_unlock', 'tfm2_elemental_serpen', 'tfm2_champ_pos_lock',
  'training_view_plus', 'facility_view_plus', 'custom_tier_assignment',  # 자체 RVA 0 이지만 ui_kit RE 헬퍼(#[path]) 소비 = 재빌드 대상(0.6.1 발견)
  # ~~'tfm2_tactics_verify'~~ → 2026-10-29 유저 지시로 일시 보류(EXCLUDED_MODS). 0.7.0 주소 108곳 STALE — 되살릴 때 tools/migrate_targets.py 재핀부터
  'tfm2_detail_tactics',  # 2026-10-27 편입 — 상세전술(sites.rs 는 tools/gen_sites.py 생성물, 정본 = tools/targets/*_<버전>.json · 패치 시 tools/track_update.py)
  # ~~'tfm2_lane_tactics'~~ → 2026-10-29 유저 지시로 영구 제외(0.7.0 상수만 고친 것이 마지막)
  'tfm2_transfer_fix',  # 2026-11-01 편입(유저 지시) — 0.7.0 이적·연봉 산식 오류 수정 · RVA 8곳(바이트 패치·rip disp 재지향·입구 훅) · 문서 REPORT\tfm2_transfer_fix\02
  'ui_kit',   # 공유모듈(dll 없음) — 0.5.7 사고 1·2 의 근원
  'tfm2_battle_lab',  # 2026-11-26 편입(유저 지시) — 전투 실험실(독립 실행 앱, 게임 mods 에 dll 없음). 계산기 lab_worker.exe 가 게임 exe 를 라이브러리로 올려 RVA 직접 호출
                      #   소스 = app/src·lab/src 만(SRC_SUBDIRS) · 값 정본 = tfm2_battle_lab/re/syms_<버전>.json · 재핀 절차 = re/tools/mig_map.py(REPORT\tfm2_battle_lab\02 §9)
                      #   게임 크기 게이트 2곳(app/src/setup.rs EXE_SIZE·lab/src/main.rs EXPECT_SIZE)은 env.py 버전 게이트가 잡는다
  'tfm2_ingame_lab',  # 2026-12-01 편입 — 인게임 전투 실험실/리플레이. 공통 RVA, 기본판·사일러스판 두 빌드. 상세 절차 = manifest/tfm2_ingame_lab.json.
  'tfm2_inhibitor',   # 2026-11-27 편입 — 롤식 억제기(stable 껍데기 + exe RE 진입 훅 5·헬퍼 직접 호출 4·.rdata vtable 1) · 구조체 오프셋 다수 = 매니페스트 offsets
                      #   ⚠헬퍼 4개(CLONE·ADD_ENTITY·ADD_BUFF·RECALC)는 모드가 프롤로그 검증 없이 호출 → 핫픽스면 끄고 시작 · 문서 REPORT\tfm2_inhibitor\02
  'tfm2_custom_playoffs',  # 2026-12-01 편입. 경기 등록, 국제대회 대진 생성, 게임 드롭다운.
  'tfm2_summoner_spells',  # 2026-12-02 편입(유저 지시) — 소환사 주문(stable 껍데기 + AI 판단 반환 훅 4 · 시전 개시 훅 3 · 효과 vt+0x278 모양 getter 호출)
                          #   src/engine.rs·spcfg.rs = 계산기(tfm2_battle_lab/lab/src/spells.rs·spcfg.rs) 자동 사본(tools/port_engine.py) → 값은 계산기와 같이 고친다 · 문서 REPORT\tfm2_summoner_spells\02
  'tfm2_salary_rework',  # 2026-12-09 편입(유저 지시) — Transfer & Salary Rework v0.4.0(0.8.0b). 연봉 요구액·이적 기준가 입구 훅 + 호출 전용 3 + market_fix.rs(구 transfer_fix 호가 배수 NOP·재지향 5·P 훅)
                          #   ⚠market_fix.rs RVA 는 tfm2_transfer_fix 와 같은 값(dups 로 묶임) — 재핀은 두 매니페스트를 같이 · 문서 REPORT\tfm2_salary_rework\02
]
# 제외 모드 매니페스트는 manifest\ 에 보존(값 = 마지막 마이그 버전). 재개 시 여기 다시 넣고 check.
EXCLUDED_MODS = ['tfm2_ai_adjust', 'tfm2_item_tactics', 'tfm2_banpick_order', 'tfm2_banpick_illust', 'tfm2_draft_overlay',
                 'tfm2_flow_capture', 'tfm2_stat_exp', 'tfm2_bancard_keep', 'sylas', 'tfm2_html_overlay',
                 'tfm2_mod_order', 'Spectator_Chat', 'community_reaction_mod', 'tfm2_meta_item_delegate',
                 'tfm2_lane_tactics', 'tfm2_tactics_verify']  # 2026-10-29: lane = 영구 제외, tactics_verify = 일시 보류
SKIP_DIRS = {'target', '_archive', 'backup_0.2.26', 'release', '_classic_058', '_bak', '_art_src'}  # _classic_058 = 0.6.0 stable 전환 때 남긴 클래식 소스(죽은 RVA) — 매니페스트 오염 방지(2026-09-22)


# 빌드에 들어가는 하위 폴더만 보는 모드. 그 밖(_tmp 의 옛 버전 사본·host 시제품·실험 크레이트)은 구버전 RVA 라 매니페스트 오염원.
SRC_SUBDIRS = {'tfm2_battle_lab': ['app/src', 'lab/src'], 'tfm2_ingame_lab': ['src', 'workbench/app/src'], 'tfm2_custom_playoffs': ['src'], 'tfm2_summoner_spells': ['src'], 'tfm2_salary_rework': ['src']}


def sources(mod):
    base = os.path.join(ROOT, mod)
    out = []
    for sub in SRC_SUBDIRS.get(mod, ['']):
        for r, ds, fs in os.walk(os.path.join(base, sub)):
            ds[:] = [d for d in ds if d not in SKIP_DIRS]
            out += [os.path.join(r, f) for f in fs if f.endswith('.rs')]
    return sorted(out)


_BLK = re.compile(r'/\*.*?\*/', re.S)


def strip_code(text):
    """주석 제거하되 줄 구조 유지(라인번호 보존)."""
    def keep_nl(m):
        return '\n' * m.group(0).count('\n')
    text = _BLK.sub(keep_nl, text)
    return '\n'.join(l.split('//')[0] for l in text.split('\n'))


def mask_code(text):
    """주석(//, /* */)과 문자열 리터럴을 공백으로 덮되 **길이를 보존**한다.

    ★왜 strip_code 와 따로 두는가 (2026-09-02 실사고):
      strip_code 는 주석을 지워 **길이가 줄어든다**. 그 오프셋으로 소스를 치환하면
      위치가 어긋나 코드가 깨진다(0.5.8 마이그 1차 apply 가 12개 모드 소스를 훼손).
      문자열까지 덮는 이유 = 진단 로그·설명 문자열에 적힌 **과거 버전 RVA** 를
      재핀값으로 덮어쓰지 않기 위함(= 그것들은 애초에 매니페스트 대상도 아니다).
    ⚠문자 리터럴 '"' 이 스캐너를 문자열 모드에 빠뜨리면 이후 전 라인이 마스킹돼
      치환이 통째로 누락된다(serpen 5건 실사고) — 아래 "'" 분기가 그 방어다.
    """
    out = list(text)
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == '/' and i + 1 < n and text[i + 1] == '/':
            while i < n and text[i] != '\n':
                out[i] = ' '
                i += 1
        elif c == '/' and i + 1 < n and text[i + 1] == '*':
            while i < n and not (text[i] == '*' and i + 1 < n and text[i + 1] == '/'):
                if text[i] != '\n':
                    out[i] = ' '
                i += 1
            for k in range(i, min(i + 2, n)):
                out[k] = ' '
            i += 2
        elif c == "'":
            j = i + 1
            if j < n and text[j] == '\\':
                j += 1
                while j < n and text[j] != "'" and text[j] != '\n' and j - i < 12:
                    j += 1
            elif j + 1 < n and text[j + 1] == "'":
                j += 1
            if j < n and text[j] == "'":
                for k in range(i, j + 1):
                    out[k] = ' '
                i = j + 1
            else:
                i += 1
        elif c == '"':
            out[i] = ' '
            i += 1
            while i < n and text[i] != '"':
                if text[i] == '\\' and i + 1 < n:
                    out[i] = ' '
                    i += 1
                if i < n:
                    if text[i] != '\n':
                        out[i] = ' '
                    i += 1
            if i < n:
                out[i] = ' '
                i += 1
        else:
            i += 1
    return ''.join(out)


HEXP = re.compile(r'0x([0-9a-fA-F]{5,8})\b')
CONST = re.compile(r'const\s+([A-Z_][A-Z0-9_]*)\s*:')


def extract(mod, exclude=None):
    """소스에서 RVA 대역 리터럴 전수 추출 -> {value: {'locs': [...], 'name': 최선 이름}}
    exclude: 컴파일 안 되는 파일(구버전 rva 파일·백업 등) 경로 접두 목록 — 매니페스트 'exclude' 필드."""
    if exclude is None:
        man = load_man(mod)
        exclude = man.get('exclude', []) if man else []
    found = {}
    for path in sources(mod):
        rel = os.path.relpath(path, os.path.join(ROOT, mod)).replace('\\', '/')
        if any(rel.startswith(x) for x in exclude):
            continue
        raw = open(path, 'rb').read().decode('utf-8', 'replace')
        lines = mask_code(raw).split('\n')   # ★apply 와 같은 규칙(주석+문자열 마스킹)
        cur_const, const_line = None, -10
        for i, line in enumerate(lines):
            m = CONST.search(line)
            if m:
                cur_const, const_line = m.group(1), i
            for h in HEXP.finditer(line):
                v = int(h.group(1), 16)
                if not (RVA_LO_MOD.get(mod, RVA_LO) <= v < RVA_HI_MOD.get(mod, RVA_HI)):
                    continue
                e = found.setdefault(v, {'locs': [], 'name': None})
                e['locs'].append(rel + ':' + str(i + 1))
                # const 선언 8줄 이내면 그 이름 귀속(여러 줄 배열 커버), 아니면 INLINE
                if e['name'] is None:
                    if i - const_line <= 8 and cur_const:
                        e['name'] = cur_const
                    else:
                        e['name'] = 'INLINE@' + rel + ':' + str(i + 1)
    return found


def read_exe(exe):
    import pefile
    pe = pefile.PE(exe, fast_load=True)
    sects = [(s.VirtualAddress, s.VirtualAddress + s.Misc_VirtualSize,
              s.Name.rstrip(b'\x00').decode()) for s in pe.sections]

    def at(rva, n=NBYTES):
        try:
            return pe.get_data(rva, n)
        except Exception:
            return None

    def sect(rva):
        for lo, hi, nm in sects:
            if lo <= rva < hi:
                return nm
        return '?'
    return at, sect


def man_path(mod):
    return os.path.join(MAND, mod + '.json')


def load_man(mod):
    p = man_path(mod)
    return json.load(open(p, encoding='utf-8')) if os.path.isfile(p) else None


def save_man(mod, man):
    json.dump(man, open(man_path(mod), 'w', encoding='utf-8'),
              ensure_ascii=False, indent=1)


def cmd_gen(mods, exe):
    at, sect = read_exe(exe)
    for mod in mods:
        old = load_man(mod)
        keep = {e['value']: e for e in old['entries']} if old else {}
        found = extract(mod)
        entries = []
        for v in sorted(found):
            hexv = hex(v)
            if hexv in keep and keep[hexv].get('curated'):
                entries.append(keep[hexv])
                continue
            b = at(v)
            e = {'name': found[v]['name'], 'value': hexv, 'ver': GAME_VER,
                 'kind': 'UNCLASSIFIED', 'locs': found[v]['locs'][:6],
                 'sect': sect(v), 'bytes': b.hex() if b else None,
                 'method': 'bytes 12B find_unique -> 실패시 match_fn/match_mid(_mig 엔진)'}
            if hexv in keep:   # 비큐레이션 기존 엔트리의 수동 필드 승계
                for k in ('kind', 'method', 'note', 'ignore', 'ver'):
                    if k in keep[hexv]:
                        e[k] = keep[hexv][k]
            if b is None:
                e['note'] = (e.get('note', '') + ' *exe 범위 밖=INVALID').strip()
            entries.append(e)
        man = old or {'mod': mod, 'game_ver': GAME_VER, 'build': '',
                      'notes': [], 'offsets': []}
        man['entries'] = entries
        save_man(mod, man)
        print('%-26s 엔트리 %d개 -> manifest/%s.json' % (mod, len(entries), mod))


def cmd_check(mods, exe):
    at, _ = read_exe(exe)
    bad = 0
    for mod in mods:
        man = load_man(mod)
        if not man:
            print('%-26s !매니페스트 없음' % mod)
            bad += 1
            continue
        rows = []
        for e in man['entries']:
            if e.get('ignore'):
                continue
            cur = at(int(e['value'], 16))
            if e.get('bytes') is None or cur is None:
                rows.append(('INVALID', e))
                continue
            rows.append(('PASS' if cur.hex() == e['bytes'] else 'STALE', e))
        st = [r for r in rows if r[0] != 'PASS']
        suffix = '' if rows else ' (엔트리 0 = SDK 전용, 재빌드만)'
        print('%-26s PASS %3d / STALE·INVALID %3d%s'
              % (mod, len(rows) - len(st), len(st), suffix))
        for tag, e in st:
            print('    %-7s %-32s %10s [%s] %s'
                  % (tag, e['name'], e['value'], e.get('ver', '?'), e['locs'][0]))
        bad += len(st)
    return bad


def cmd_coverage(mods):
    bad = 0
    for mod in mods:
        man = load_man(mod)
        known = {int(e['value'], 16) for e in man['entries']} if man else set()
        missing = {v: d for v, d in extract(mod).items() if v not in known}
        if missing:
            print('%-26s *미등록 %d건' % (mod, len(missing)))
            for v in sorted(missing):
                d = missing[v]
                print('    %-32s %10s %s' % (d['name'] or '?', hex(v), d['locs'][0]))
            bad += len(missing)
        else:
            print('%-26s 커버리지 클린' % mod)
    return bad


def cmd_dups():
    byval = {}
    for f in glob.glob(os.path.join(MAND, '*.json')):
        man = json.load(open(f, encoding='utf-8'))
        for e in man['entries']:
            if not e.get('ignore'):
                byval.setdefault(e['value'], []).append((man['mod'], e['name']))
    n = 0
    for v, users in sorted(byval.items()):
        if len(users) > 1:
            n += 1
            print('%10s  %s' % (v, ' | '.join(m + ':' + nm for m, nm in users)))
    print('-- 연동 그룹 %d개 (한쪽만 고치면 사고 — 0x1788 참조)' % n)
    return 0


def cmd_rebase(mod, exe):
    at, sect = read_exe(exe)
    man = load_man(mod)
    assert man, '매니페스트 없음'
    for e in man['entries']:
        b = at(int(e['value'], 16))
        e['bytes'] = b.hex() if b else None
        e['sect'] = sect(int(e['value'], 16))
    save_man(mod, man)
    print('%s: %d개 엔트리 바이트 재채록 완료' % (mod, len(man['entries'])))


if __name__ == '__main__':
    args = sys.argv[1:]
    cmd = args[0] if args else 'check'
    exe = GAME_EXE
    if '--exe' in args:
        i = args.index('--exe')
        exe = args[i + 1]
        del args[i:i + 2]
    sel = [a for a in args[1:] if not a.startswith('-')] or list(MODS)
    if cmd == 'gen':
        cmd_gen(sel, exe)
        sys.exit(0)
    elif cmd == 'check':
        sys.exit(1 if cmd_check(sel, exe) else 0)
    elif cmd == 'coverage':
        sys.exit(1 if cmd_coverage(sel) else 0)
    elif cmd == 'dups':
        sys.exit(cmd_dups())
    elif cmd == 'rebase':
        cmd_rebase(sel[0], exe)
        sys.exit(0)
    else:
        print(__doc__)
        sys.exit(2)
