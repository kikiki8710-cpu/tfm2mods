# 0.8.0 정식 수동 판정 반영(묶음 G4: tfm2_transfer_fix · tfm2_salary_rework · tfm2_inhibitor) -> repin_map_080_G4.final.json
# 근거 원문 = F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\<MOD>\RE\2026-12-09_0.8.0-재핀판정.md
# 꼴 = _mkfinal080b_G4.py (판정 표가 모드 엔트리 전부를 담아 모든 엔트리의 new 를 판정값으로 덮는다). 이 묶음 세 모드 엔트리만 담는다.
# tfm2_cannon_minion 은 MIG 매니페스트가 없어 손 재핀(소스 직접) — 값은 inhibitor 판정과 같다.
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0', 'repin_map.aligned.json')
DST = os.path.join(HERE, 'repin_map_080_G4.final.json')
MODS = ('tfm2_transfer_fix', 'tfm2_salary_rework', 'tfm2_inhibitor')

# 호가 밴드 함수 구 0x1e31d00 -> 신 0x1903140(엔진 owner 오프셋 가정 0x2c 어긋남 -> 명령열 정렬로 교정)
SITES = {
    '0x1e321ba': ('0x19035de', '정렬 채택(엔진 0x190360a 오답) — movsd xmm0,[0.95](f2 0f 10 05 · 대상 0x48e7080) · 기본값1'),
    '0x1e321e9': ('0x1903606', '정렬 채택(엔진 0x1903639 오답) — movsd xmm0,[0.95](f2 0f 10 05) · 기본값2'),
    '0x1e3224f': ('0x190366d', '정렬 채택 — c 로드 movsd xmm6,[0.95](f2 0f 10 35 · 0.8.0b xmm7 -> 0.8.0 xmm6 되돌아감 · 접두 소스 수정)'),
    '0x1e32257': ('0x1903675', '정렬 채택 — maxsd xmm0,xmm6(f2 0f 5f c6 · ORIG_S_MAX c7->c6 소스 수정)'),
    '0x1e3225b': ('0x1903679', '정렬 채택 — addsd xmm0,[-0.95](f2 0f 58 05 · 대상 0x4909938)'),
    '0x1e323ab': ('0x19037cc', '수동(엔진 NO_ALIGN) — movapd xmm0,[{0.95,0}](66 0f 28 05 · 대상 0x4910b50)'),
    '0x1a247f0': ('0x16840f0', '엔진 채택(STRONG) — 진입 16B 동일 · 신 콜러 추가(0x1dd3050·0x1dd39f0·0x16ca000·0x16dedd0)'),
    '0x474eff0': ('0x48e7080', '.rdata — 기본값1·2·c 의 신 rip 대상 · 값 0.95'),
    '0x4761b88': ('0x4909938', '.rdata — s.-c 신 rip 대상 · 값 -0.95'),
    '0x47f3d70': ('0x4910b50', '.rdata — s.def3 신 rip 대상 · 16B {0.95, 0}'),
}

JUDGE = {
    'tfm2_transfer_fix': dict(SITES),
    'tfm2_salary_rework': dict(SITES, **{
        '0x1a5f460': ('0x16bf1f0', '엔진 채택(STRONG) — CURVE 진입 16B 동일'),
        '0x1a68da0': ('0x16ca8a0', '엔진 채택(STRONG) — MARKET 진입 16B 동일'),
        '0x1a7f9e0': ('0x1dd3f60', '엔진 채택(STRONG) — CONTRACT_DAYS 진입 동일'),
        '0x20d9830': ('0x1dcda10', '엔진 채택(STRONG) — DEMAND 진입 12B 동일 · 계약 (out,db,market,athlete,team,status,years) out+0x38'),
        '0x20de220': ('0x1915b80', '엔진 채택(STRONG) — BASE_VALUE 진입 15B 동일'),
    }),
    'tfm2_inhibitor': {
        '0x1b35690': ('0x1ba4d20', '엔진 채택 — 진입 꼬리 b8 18 12 00 그대로'),
        '0x1b3d450': ('0x1bb15a0', '수동(엔진 FAIL) — 유일 콜러 0x1c3920d 인자 7개 꼴 동일 · TowerType(+0x188) 스위치 표 대응 · od 배치 이동(TWIN 0x140->0x1D0 · SLOT2 0x1C0/1E0/200->0x288/2A8/2C8 소스 수정) · 꼬리 48 81 ec e8 그대로(sub rsp,0xbe8)'),
        '0x1c9b7b0': ('0x1f3f810', '엔진 채택'),
        '0x1ca6eb0': ('0x1f42e70', '엔진 채택'),
        '0x20130d0': ('0x15eafb0', '수동(엔진 FAIL) — 신 디스패처 0x1f42f70 kind 별 함수 포인터 표(lea 0x1f47819) · 인자 (w,vt,rng,ctx,id,ev) 꼴 동일(vt+0x208/0x210 get·ctx+0x38) · Tower +0xD0/+0xE8 그대로 · 꼬리 48 81 ec 68(구 78 소스 수정)'),
        '0x1b97630': ('0x1c02750', '엔진 채택 — World vtable A +0x1A8'),
        '0x1ba2ab0': ('0x1c0da30', '수동(엔진 FAIL) — World vtable A +0x1C0 · 꼬리 b8 48 1e 00(구 78 소스 수정)'),
        '0x1be8880': ('0x1c52a30', '엔진 채택'),
        '0x2f1d7a0': ('0x26bb670', '엔진 채택 — 진입 16B 동일 · 오퍼랜드 diff 0/236(VE 버프 0x158/0x160 그대로)'),
        '0x479dc50': ('0x49557a8', '수동(엔진 FAIL) — .rdata World vtable A: +0x1A8=0x1c02750 · +0x1C0=0x1c0da30'),
        '0x2f33650': ('0x3541b30', '엔진 채택 — 꼬리 48 81 ec 48(구 58 소스 수정) · GV 필드 일괄 +0x18 · VE 0x298 버킷·필드 그대로'),
        '0x1b62517': ('0x1bc7aba', '정렬 채택 — mov rcx,imm64(80000²+1) 그대로 · cmp r10,rcx -> cmp r8,rcx(49 39 ca -> 49 39 c8 소스 수정)'),
    },
}

m = json.load(open(SRC, encoding='utf-8'))
out = {}
n = changed = 0
missing = []
for mod in MODS:
    ents = m.get(mod, {})
    jm = JUDGE[mod]
    for old, e in ents.items():
        if old not in jm:
            missing.append((mod, old, e.get('name')))
            continue
        new, why = jm[old]
        new = hex(int(new, 16))
        if e.get('new') != new:
            e['new_repin'] = e.get('new')
            changed += 1
        e['manual'] = why
        e['new'] = new
        n += 1
    out[mod] = ents
    for o in jm:
        if o not in ents:
            new, why = jm[o]
            out[mod][o] = {'name': '(판정 추가 — check PASS 였으나 판정이 확정)', 'manual': why, 'new': hex(int(new, 16)), 'added_by_judge': True}
json.dump(out, open(DST, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(f'판정 반영 {n} · 엔진값과 달라진 것 {changed} · 판정 누락 {len(missing)} -> {DST}')
for x in missing: print('  누락', x)
