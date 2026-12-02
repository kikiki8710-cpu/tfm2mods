# 0.8.0b 수동 판정 반영(묶음 G4: tfm2_transfer_fix · tfm2_inhibitor) → repin_map_080b_G4.final.json
# 근거 원문 = F:\claude\tfm2\.claude\worktrees\counterparty-swap-mechanics-341dd8\mods_report\<MOD>\RE\2026-12-02_0.8.0b-재핀판정.md
# 꼴 = _mkfinal074.py (판정 표가 모드 엔트리 전부를 담아 모든 엔트리의 new 를 판정값으로 덮는다). 이 묶음 두 모드 엔트리만 담는다.
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '_patchday', '0.8.0b', 'repin_map.aligned.json')
DST = os.path.join(HERE, 'repin_map_080b_G4.final.json')
MODS = ('tfm2_transfer_fix', 'tfm2_inhibitor')

JUDGE = {
    'tfm2_transfer_fix': {
        # 호가 밴드 함수 구 0x1d4ea90(2096B) -> 신 0x1e31d00(2119B) · 호출자 0x1dd9a90(497B=구 0x1cfe8f0 497B) 2곳 · 명령열 정렬
        '0x1d4ef1e': ('0x1e321ba', 'sitealign 채택 — movsd xmm0,[0.95](f2 0f 10 05) · 표본없음 기본값1 · 뒤 movupd [rax]/byte+0x18=0 꼴 동일'),
        '0x1d4ef46': ('0x1e321e9', 'sitealign 채택 — movsd xmm0,[0.95] · 기본값2 · 뒤 movupd [rsi] 꼴 동일'),
        '0x1d4efad': ('0x1e3224f', 'sitealign 채택 — c 로드가 movsd xmm7,[0.95](f2 0f 10 3d)로 레지스터 바뀜(구 xmm6 · 접두 4B 소스 수정 §2a)'),
        '0x1d4efb5': ('0x1e32257', 'sitealign 채택 — maxsd xmm0,xmm7(f2 0f 5f c7 · 구 c6 · ORIG_S_MAX 소스 수정 §2a)'),
        '0x1d4efb9': ('0x1e3225b', 'sitealign 채택 — addsd xmm0,[-0.95](f2 0f 58 05) · 뒤 divsd/tanh(0x449217f)/mulsd/addsd xmm7'),
        '0x1d4f10c': ('0x1e323ab', '수동(엔진 NO_ALIGN) — movapd xmm0,[{0.95,0}](66 0f 28 05) · 뒤 movhpd/movupd [rsi]/byte+0x18 꼴 동일'),
        '0x18ca7c0': ('0x1a247f0', '엔진 채택 — 진입 16B 동일 · 콜러 대응(구 0x1b2c670 1180B↔신 0x17b7040 1180B 2콜 · 0x18ff1c0↔0x1a68da0 1316B · 0x19161c0↔0x1a7f830 428B)'),
        '0x41845f0': ('0x474eff0', '.rdata — 위 3지점의 신 rip 대상 · 값 0.95(666666666666ee3f)'),
        '0x41b7f60': ('0x4761b88', '.rdata — s.-c 신 rip 대상 · 값 -0.95'),
        '0x422af00': ('0x47f3d70', '.rdata — s.def3 신 rip 대상 · 16B {0.95, 0} 동일'),
    },
    'tfm2_inhibitor': {
        '0x19ae550': ('0x1b35690', '엔진 채택 — 콜러 0x1b36be0(2001B)=구 0x19af9c0(2001B) 12콜 · 호출부 인자 꼴 동일 · 스폰점 상수 6개 동일 · 진입 꼬리 b8 18 12 00(구 78 10)'),
        '0x19b5420': ('0x1b3d450', '수동(엔진 FAIL) — 분석 §4 값 · 유일 콜러 0x1bcda60 · od 최종 쓰기 오프셋 집합 동일(0x100~0x3df) · dmap 0.896 · 꼬리 48 81 ec e8(구 c8)'),
        '0x1bd6e00': ('0x1c9b7b0', '엔진 채택 — 명령 270=270 · dmap 1.000(엔티티 오프셋 일괄 이동만) · ADD_BUFF 신이 호출'),
        '0x1be25a0': ('0x1ca6eb0', '엔진 채택 — 명령 66=66 · 디컴 계약 동일(dirty 0x780·버프 Vec 0x348·BuffState 0x120)'),
        '0x1be3ea0': ('0x20130d0', '수동(엔진 FAIL) — 디스패처 신 0x1c9c9f0(29149B)=구 0x1bd7630(29146B) 의 6번째 kind 별 호출 · 인자 세팅 동일 · 진입 push×8+sub rsp,0x178 동일 · kind==4 첫 분기'),
        '0x1c12a20': ('0x1b97630', '엔진 채택 — World vtable +0x1A8 · 명령 59=59 · 디컴 계약 동일(memcpy 0x788 · +0x700=틱)'),
        '0x1c1ca30': ('0x1ba2ab0', '수동(엔진 FAIL) — World vtable +0x1C0 · 분석 §4(serpen MOBATICK_RVA) 값 · dmap 0.800 · 꼬리 b8 78 1e 00(구 d8 1b)'),
        '0x1c75a10': ('0x1be8880', '정정(엔진 0xdfaaf0 WEAK 오답 — 콜러 2·0xd6xxxx 대함수) — MOBATICK 호출 순서 정렬 · 콜러 35(구 33 같은 꼴) · 변형 블록 memcpy +0xC8 0x1D8B'),
        '0x238b840': ('0x2f1d7a0', '엔진 채택 — 진입 16B 동일 · tower/nexus/minion 키 분기 동일 · 콜러에 dead-retain 0x2f33260(구 0x23a14e0) 포함'),
        '0x42213f0': ('0x479dc50', '수동(엔진 FAIL) — .rdata World vtable A: +0x1A8=ADD_ENTITY·+0x1C0=MOBATICK·+0x208=get_entity · MOBATICK 안 lea 30여 곳(B 0x483ed80 은 LAUNCHER 0x1ff3220 만)'),
        '0x23a18c0': ('0x2f33650', '엔진 채택 — 진입 16B(push×8+sub rsp,0xC58) 동일 · dmap 0.891 · GV/VE 필드 대조'),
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
