# G1 comptest 판정 JSON 생성 (0.7.4 -> 0.8.0b) · 근거 = work_G1/ct/c1~c13 출력 · RE 원문 = mods_report/tfm2_comptest_unlock/RE/2026-12-02_0.8.0b-재핀판정.md
import json, os
H = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(H, '..', '..', 'judge_G1_comptest.json')
J = {}
def a(old, new, why): J[old] = [new, why]

# --- 함수 시작 · 엔진 STRONG 채택 (skel/head·콜러·callee·크기·진입 12B 확인) ---
a('0x1fedb0', '0x1f0020', 'HIGH · 엔진(BYTES_UNIQUE 48B·STRONG) · skel 동일 3084B · 콜러 5/5 · callee 10/10 · 진입 12B 구=신')
a('0x229bf0', '0x22c130', 'MED(죽은 상수 — dd_addr_valid 호출처 0) · 엔진 STRONG 2428B 콜러 1/1 callee 14/14 · 소스 기대 프롤로그와 불일치 그대로(무해)')
a('0x3b4100', '0x3bfc60', 'HIGH · 엔진 CLONE 후보 채택. 구 로더가 신에서 두 사본(0x3bfc60 콜러 277 · 0xc96080 콜러 56)으로 갈림. comptest 가 보는 "asset/base/ui/layout/training" LEA 직후 콜 13/13 = 0x3bfc60(구 13/13 = 0x3b4100) · ★serpen UILOADER(ingame/main 기준 0xc96080)와 값이 갈리는 게 정답(dups 경고 정상)')
a('0x1b67d10', '0x19c12a0', 'HIGH · 엔진 STRONG 153B 동일·콜러 1/1·posdiff 변위 이동 0 · HPUSH_PROLOGUE 12B MATCH')
a('0x199bb30', '0x1feba80', 'HIGH(킬스코어 데이터원) · 엔진 STRONG 콜러 16→17·callee 52/52·25157→25271B · 진입 12B 동일 · Game+0x1b40/0x1b48 사용 그대로(G_OFF 불변)')
a('0x20452e0', '0x27526d0', 'HIGH · 엔진 CLONE 후보 확정: 신 ARRIVE 의 +0x3ac·+0x610 두 호출이 이 함수(구 +0x3a7·+0x5c8 → 0x20452e0) · 계보 투표 7:4 · 886B ratio 1.0')
a('0x2064140', '0x27e1370', 'HIGH(진단 — CONC_PROBE_ON=false) · 엔진 FN_UNIQUE 콜러 4/4 · WARN_PROLOGUE 13B MATCH')
a('0x2073be0', '0x27f0dd0', 'HIGH · 엔진 STRONG 8741B ratio 1.0 콜러 27/27 · 진입 12B 동일(러너 0x2138→0x2360 등 변위만)')
a('0x207a8e0', '0x27f7ad0', 'HIGH · 엔진 FN_UNIQUE 2677B ratio 1.0 콜러 1/1 · 러너 꼬리 0x2174/0x217a/0x217f → 0x239c/0x23a2/0x23a8 · 패킷 크기 0x740→0x748 · CMD 태그 0x8000000000000014→…18')
a('0x207e690', '0x27fb880', 'HIGH · 엔진 STRONG 1912B ratio 1.0 콜러 5/5 · 진입 12B 동일')
a('0x208f2a0', '0x280db30', 'HIGH · 엔진 FN_UNIQUE 3726B ratio 1.0 콜러 1/1 · imul 0x1e90 · mov [rax],0x1e 동일 · movabs 0x8000000000000014→0x8000000000000018(★CMD_TAG 소스 수정)')
a('0x2090e10', '0x280f820', 'HIGH · 엔진 STRONG 682B ratio 1.0 변위 이동 0')
a('0x2095050', '0x2813c60', 'HIGH · 엔진값. 콜러 0x20a5e00→0x2820ce0(RPLY2)·0x2d2b920→0x23b4020 2/2 1:1 · 29166→19553B(빌더 본문 일부가 LIVEB 쪽으로) · 진입 12B 동일 · 인자 계약(rcx out·rdx node[+0x230/+0x238]·r8 엔트리) 동일')
a('0x20a5e00', '0x2820ce0', 'HIGH · 엔진 FN_UNIQUE 1345B ratio 1.0 · 엔트리 0xa8/0xd9 사용 그대로')
a('0x20a6670', '0x2821550', 'HIGH · 엔진 STRONG 콜러 1/1 callee 18/18 · ARRIVE_PROLOGUE 15B(mov eax,0x3d40) MATCH · 러너 0x50/0x1e70/0x1f10/0x1ff0 불변 · 꼬리 0x217x→0x23xx')
a('0x22862f0', '0x307a1a0', 'HIGH(진단) · 엔진 STRONG 540B ratio 1.0 · 요청 구조체 0x228~0x264 → +0x90')
a('0x21cd830', '0x24a5ba0', 'HIGH · 엔진 CLONE 후보 확정: 계보 투표 10:1 · 신 LIVEB 0x307bd20 이 `lea rdx,[r8+0x2a88]; call 0x24a5ba0`(구 `[r8+0x2518]; call 0x21cd830`)')
a('0x27741e0', '0x2c4df70', 'HIGH · 엔진 STRONG 서버 대핸들러 189852→198855B · callee 1991/2023 · 문자열 204/227 · 콜러 1/1')
a('0x27d4390', '0x2cb2c10', 'HIGH · 엔진 STRONG 1395B ratio 1.0')
a('0x2fa8c10', '0x349ac30', 'HIGH · 엔진 FN_UNIQUE 4421B ratio 1.0 · 즉값 동일')
a('0x35a5590', '0x3ae5ef0', 'HIGH · 엔진 STRONG 927B')
a('0x366b180', '0x3babbf0', 'HIGH · 엔진 FN_UNIQUE 60B skel 유일')
# --- 함수 중간 · 엔진 AGREE(owner GM + 같은 오프셋 + 바이트) ---
for o, n, w in (
    ('0x4cc8f0', '0x4e8860', 'MED(죽은 상수 — ATH_GET 프롤로그 검증 Err 로 inert) · AGREE owner+0x20'),
    ('0x4cc9ab', '0x4e891b', 'MED(죽은 상수) · AGREE owner+0xdb'),
    ('0xf057b0', '0x1030fa0', 'MED(죽은 상수 — DEDUP_INS_PROLOGUE 불일치 확인 = 미설치) · AGREE owner+0x1a0'),
    ('0x1173832', '0x1235602', 'MED(inert) · AGREE owner+0x312'),
    ('0xef20b0', '0x110c7c0', 'MED(죽은 상수 — ENQ_PROLOGUE 불일치) · AGREE owner+0x2c0'),
    ('0x1175220', '0x12da790', 'MED(죽은 상수 — INSERT_PROLOGUE 불일치) · AGREE owner+0x70'),
    ('0x140cc18', '0x1557aa8', 'LOW(죽은 상수 — push 프로브 비활성) · AGREE CLONE_CHAMP 클론 owner+0x8b8'),
    ('0x198cbf0', '0x1fbc440', 'MED(죽은 상수 — SIM_PROBE_ON=false) · AGREE owner+0x10'),
    ('0x1e08f00', '0x1ef2530', 'LOW(죽은 상수 — ath_get 훅 비활성) · BYTES_UNIQUE 12B'),
    ('0x174bd10', '0x1f6d5b0', 'LOW(죽은 상수 — SNAP_ON=false) · BYTES_UNIQUE owner+0x100'),
    ('0x15c3b00', '0x2166460', 'LOW(죽은 상수) · AGREE owner+0x120'),
    ('0x167f750', '0x1c136f0', 'LOW(죽은 상수 — SIM_PROBE_ON=false) · AGREE'),
    ('0x2073d3e', '0x27f0f2e', 'HIGH · dr_inline_a orig 4c0f44e2 MATCH · REFRESH+0x15e'),
    ('0x207b10c', '0x27f82fc', 'HIGH · PAGE_IMM imm 05 · CSEND+0x82c · ★PAGE_SIG `41 c6 86 7f 21 00 00`→`41 c6 86 a8 23 00 00`(R_STATE 이동) 소스 수정'),
    ('0x207e886', '0x27fba76', 'HIGH · dr_inline_b orig 4120c5 MATCH · CGATE+0x1f6'),
    ('0x207ed31', '0x27fbf21', 'HIGH · allow_dup_players orig 7547 MATCH · CGATE+0x6a1'),
    ('0x207faf3', '0x27fdcb3', 'HIGH · TAKE_SIG c7 85 78 02 00 00 imm 0x14 MATCH'),
    ('0x208f573', '0x280de03', 'HIGH · collect_err_gate orig 745f MATCH · RUN+0x2d3'),
    ('0x208f59d', '0x280de2d', 'HIGH · collected_gate orig 7510 MATCH'),
    ('0x208f5a9', '0x280de39', 'HIGH · roster_count_gate orig 0f8369010000 MATCH(fixed jmp 유효)'),
    ('0x208fce5', '0x280e575', 'HIGH · run_push_gate orig 0f84c1f9ffff MATCH'),
    ('0x20a6684', '0x2821564', 'HIGH · DELAY_ORIG 15B MATCH · ARRIVE+0x14'),
    ('0x20a6693', '0x2821573', 'HIGH · ARRIVE+0x23 mov rbx,rsp 동일'),
    ('0x20a6e94', '0x2821dc8', 'HIGH · ARRIVE 에필로그 xor eax,eax; lea rsp,[rbp+0x3cc0] 동일(+0x824→+0x878) · shim 0x3cc0 유효'),
    ('0x27d4757', '0x2cb2fd7', 'HIGH · server_roster_min orig 4801db MATCH · SREG+0x3c7'),
    ('0x27d47f5', '0x2cb3075', 'HIGH · server_dedup_real orig 0f85d4000000 MATCH · SREG+0x465'),
    ('0x281f050', '0x2ceba30', 'LOW(죽은 상수 — CONC_PROBE_ON=false) · AGREE owner+0xe0'),
    ('0x2e17150', '0x34f3c20', 'LOW(죽은 상수 — CONC_PROBE_ON=false) · AGREE owner+0x7d0'),
    ('0x423d244', '0x4835b9b', 'LOW(진단 라벨·.rdata · 원래부터 엉뚱한 문자열 조각) · 같은 32B 추적'),
    ('0x423d27c', '0x4835bd3', 'LOW(진단 라벨·.rdata) · 같은 32B 추적'),
):
    a(o, n, w)
# --- 엔진 FAIL_OWNER 이지만 바이트 유일 ---
a('0x218ace7', '0x290fd55', 'HIGH · btn5v5_warn_text orig 4883ff0ab8380000 MATCH · 12B 구·신 전역 1히트 · 패널 0x21895e0→0x290e500(콜리 투표 37·2위 21 · 38377→57907B)')
a('0x218b081', '0x2910065', 'HIGH · panel_btn_daily_gate orig 20c1 MATCH · 15B 문맥 구·신 1히트')
a('0x218b083', '0x2910067', 'HIGH · btn5v5_roster_min_a orig 4883fb0a0fb6f9b8 MATCH')
# --- 정정 · 확정 ---
a('0x218aca7', '0x290fd15', 'HIGH · 엔진 FAIL → 확정: dr_inline_d 문맥 14B `cmovb rax,r13; xor r15d,r15d; cmp r14d,r12d; cmove r15,rax` 구·신 전역 1히트 · orig 4c0f44f8 MATCH')
a('0x2786405', '0x2c6217d', 'HIGH · ★엔진 0x2c60195 오답 · 정렬값 정답: `48 83 b8 60 02 00 00 04 0f 86`(구 +0x1d0 → 신 +0x260) 전역 1히트 0x2c62176 +7 · 뒤 jbe; mov byte [rsp+0x20],1 동형 · orig 04 MATCH')
a('0x278a1a3', '0x2c659cf', 'HIGH · ★엔진 0x2c63f33 오답 · 정렬값 정답: `mov rax,[rbx+0x260]; cmp rax,4` 전역 1히트 · 핸들러 cmp rax,4 12개 중 서수 2(구 2/12) · 뒤 jbe; mov byte [rbp+..],1; mov ecx,1; mov edx,1 동형 · orig 04 MATCH')
a('0x278e488', '0x2c6aee7', 'HIGH · ★엔진 0x2c68218 오답(DISAGREE) · 정렬값 정답: `48 8b 82 68 07 00 00 48 83 e8 05` 전역 1히트 0x2c6aedd +10 · orig 05 MATCH')
a('0x9f2eda', '0xeab7ea', 'HIGH · 엔진 FAIL → 정렬값: owner 0x9f2e70→0xeab780(콜리 투표 84·2위 25 · callee 449/452 · 문자열 218/248) +0x6a 동일 · ★프레임 0x17ff8→0x181d8 · 19B = 48c785c86d0100ffffffff 48c74518ffffffff → DRIVE_ORIG·shim 수정')
a('0x9f2eed', '0xeab7fd', 'HIGH · DRIVE+0x13 규칙 유지(신 mov qword [rbp+0x458],-1)')
a('0x2287ae0', '0x307bd20', 'HIGH · 엔진 FAIL → 확정: 콜러 0x9cfd80→0xe88c20(콜리 21/21·문자열 9/9·콜러=씬빌더 0xe3d6e0) 의 유일 콜리 · callee 34/34 · 진입 12B 동일 · 4312→20736B(재시뮬 본문이 인라인) · 앞부분 `mov rdi,r8; …; lea rdx,[r8+0x2a88]; call CLONE_CHAMP; mov r14,[rdi+0x2e8]` = 구와 같은 꼴 → ★LIVE_SEED_OFF 0x258→0x2e8')
a('0x27a277c', '0x2c7e837', 'HIGH(inert 범위 상한) · 신 핸들러 .pdata (0x2c4df70, 0x2c7e837) 끝 · 다음 함수 0x2c7e840')
a('0x42895f0', '0x4893568', 'HIGH(runner_of 타입 판정) · 엔진 FAIL → .rdata 확정: [drop, size, 0x10, f, f, self-0x48] 패턴 전역 유일(구 1=신 1) · size 0x2180→0x23b0 · drop 0x24e4370(구 0x220e290 cand 1위) · 참조 ctor 0x24fa8d3 유일')
a('0xe7269', '0xe7329', 'MED(미사용 — RPLY_ON=false) · 정렬값(FAIL_ALIGNED_EXACT) · owner 0xe7200→0xe72c0 +0x69 · 12B 동일')
a('0xe7274', '0xe7334', 'MED(미사용) · 같은 owner +0x74 · 12B 동일')
a('0x2703b84', '0x253eb82', 'MED(죽은 상수·inert — insert_detour 미설치) · 정렬값(FAIL_ALIGNED_EXACT)')
a('0x18f1a0e', '0x1a58fed', 'LOW(기록용 no-op · orig==fixed 7510 · 0.7.4 부터 이미 명령 중간이라 apply_one Err) · owner 0x18edfb0→0x1a568f0(콜리 투표 5) difflib 정렬 같은 movaps 명령 대응')
# --- 미판정 ---
a('0x27e35c0', None, '★미판정(ABI 변경 — 재설계 필요) · 구 ITEMCONV(슬롯 배열 일괄 카테고리→id 변환, rcx=슬롯 stride 0x30·rdx=개수·r8=out Vec 배열 stride 0x18) 가 0.8.0b 에서 호출자 0x2caed00 안으로 인라인, 선수 1명 단위 헬퍼 0x18b5230(a1 아이템표·a2 개수·a3=out Vec 1개·a4 카테고리 바이트·a5 길이)를 루프에서 4곳 호출 · 같은 ABI 의 대체 함수 없음. 구 주소의 신 바이트 = 함수 중간(프롤로그 불일치) → 훅 미설치(안전). 영향 기능 = comptest_items.cfg 슬롯별 아이템 지정 주입(comp_test 아이템 오버라이드)')
a('0x854cc0', None, '미판정(죽은 상수 — 소스 정의만, 사용처 0) · 구 owner 0x854cb0(39B EH 펑클릿, 같은 skel 969개)')
a('0x1dba2c5', None, '미판정(죽은 상수 — srv 훅 비활성 `let _ =`) · 구 값부터 명령 중간 · owner kind-a 핸들러 0x1db9940→0x1fe8160 정렬 replace 구간')
a('0x21957e0', None, '미판정(죽은 상수·inert 범위 상한 — insert_detour 미설치) · 구 owner 0x21957d0(224B) 신 skel/head 짝 없음')
json.dump({'tfm2_comptest_unlock': J}, open(OUT, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=1)
print(len(J), '->', OUT)
