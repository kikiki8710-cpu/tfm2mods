//! training_plan_stable — stable 서버 확장 `handle_command` 안에서 **내 팀 TeamTrainingPlan 의 선수별 훈련 챔피언 목록을 쓰고**
//! `ServerPacket::ResponseTrainingPlan` 을 클라에 유니캐스트한다(게임 `ClientPacket::UpdateTrainingPlan` 핸들러 재현).
//! 근거 RE: `mods_report/daram2_view_plus/RE/2026-09-18_0.6.0-훈련계획-TeamTrainingPlan-저장처-응답경로.md` (0.6.0 전용 RVA/오프셋).
//!   · Database(=ServerCtxV1.state)+0x16f08 = LinkedHashMap<team_id, TeamTrainingPlan(0x1f8)> · 노드 0x210 {+0 value, +0x1f8 next, +0x200 prev, +0x208 key} · 센티널 = *(map+0x30)
//!   · plan+0x198 = HashMap<u64 athlete_id, String "champ:ratio|…"(최대 4)> · +0x1ea delegated(코치 위임이면 AI 가 덮으므로 0 으로)
//!   · 게임 함수: clone 0x1d19d80 · drop_plan 0x3059c0 · drop_map 0x2f5410 · insert 0xb50720 · sanitize 0x227c570 · response 0x295d220 · send 0x220ce30 · drop_res 0x21ce320
//! 가드(team_sync 와 동일 3중 + 노드 key 자가검증): 하나라도 어긋나면 아무것도 안 한다. 게임 할당자 = 프로세스 힙 → 우리가 HeapAlloc 로 만든 String 을 게임이 free 해도 호환.
//! 사용: `#[path = r"C:\tfm2mods\ui_kit\training_plan_stable.rs"] mod training_plan;` → handle_command 안에서 `training_plan::apply(&ctx, team_id, &[(athlete_id, "a:25|b:25|c:25|d:25")…])`.
#![allow(dead_code)]
use mod_api_stable::StableServerCtx;

pub const GAME_VER: &str = "0.6.2";
const RVA_CLONE: usize = 0x2585040;
const RVA_DROP_PLAN: usize = 0x37aea0;
const RVA_DROP_MAP: usize = 0x366b90;
const RVA_INSERT: usize = 0xea8f60;
const RVA_SANITIZE: usize = 0x3199370;
const RVA_RESPONSE: usize = 0x30beea0;
const RVA_SEND: usize = 0x26e5f40;
const RVA_DROP_RES: usize = 0x3022ee0;
const OFF_TRAINING_PLANS: usize = 0x192c8; // ★0.8.0 Database +0x58(SANITIZE 0x3199370 직후 `lea r14,[rdi+0x192c8]` @0x312d46e · 전역 disp 쌍 0x19270→0x192c8 33표 · 센티널 [db+0x192e8]→[+0x290] 0x30ab890) // ★0.8.0b Database 성장(SANITIZE 0x2ccbd90 직후 `lea r14,[rdi+0x19270]` @0x2c523a6 · 전역 disp 쌍 0x17938→0x19270 6표 · 구0.7.4=0x17938) // ★0.7.0(0.6.5=0x16f08) SANITIZE 직후 `lea rbx,[rsi+0x17938]`
const OFF_MAP_SENTINEL: usize = 0x20; // ★0.8.0b 불변(헤드 [db+0x19290] → [sent+0x290]=prev · 0x30296c0) // ★0.7.0(0.6.5=0x30) SipHash 키 16B 제거(ZST 해셔) · 헤드 [db+0x17958]
const NODE_NEXT: usize = 0x288; // ★0.8.0b 노드 0x210→0x2a0 = {value 0x288, next, prev, key}(구0.7.4=0x1f8)
const NODE_PREV: usize = 0x290; // ★0.8.0b `mov rcx,[sent+0x290]` 7곳 @0x30296c0(구0x2258f10 [+0x200])
const NODE_KEY: usize = 0x298; // ★0.8.0b 삽입 0xdce460/0xdce7c0/0x18a7b00 `mov [r12+0x298],key`·`lea rdx,[r12+0x298]`(구 0xd4b640 등 +0x208)
const PLAN_SIZE: usize = 0x288; // ★0.8.0b TeamTrainingPlan 0x1f8→0x288(RESPONSE 0x2be33b0 alloc 0x288 · BH `mov r8d,0x288` 7곳)
const OFF_CHAMP_MAP: usize = 0x198; // ★0.8.0b 불변(SANITIZE `lea r12,[rsi+0x198]` 그대로)
const OFF_DELEGATED: usize = 0x27a; // ★0.8.0b +0x90(BH 위임 처리 `mov byte [rax+0x27a],1` @0x2c523c0 · 구 `[rax+0x1ea]` · 뒤 0x1eb..0x1f0→0x282..0x287)
const OFF_SERVER_IN_LOOP: usize = 0x1ec0;  // ★0.8.0 서버 루프 0x30f4bb0 대핸들러(0x311c4d0) 유일 콜사이트 0x30fc508 `lea rdx,[rbx+0x1ec0]` // ★0.8.0b 서버 루프 0x2c27850 대핸들러(0x2c4df70) 유일 콜사이트 0x2c2f691 `lea rdx,[rbx+0x1eb0]` (구0.7.4=0xce0 · RE 2026-12-02_0.8.0b-재핀판정 ui_kit) // ★0.7.4 서버 루프 재배치: 신 루프 0x27584d0 대핸들러 콜사이트 3곳(0x275eccc·0x275ee27·0x275f047) `lea rdx,[rbx+0xce0]` (구0.7.3=0xc60 · RE 2026-11-25_0.7.4-재핀판정-view_plus_ui_kit) // ★0.7.2 대핸들러 콜사이트 3곳 `lea rdx,[rbx+0xc60]` (구0.7.1=0x1060)  // ★0.7.1 대핸들러 콜사이트 0x205d4de·0x205d559 `lea rdx,[rbx+0x1060]` // ★0.7.0 대핸들러 콜사이트 0x283591e·0x2835999 `lea rdx,[rbx+0x1070]`(owner 0x282ee40 · call 0x284eed0) // ★0.6.5 대핸들러 콜사이트 0x1df64a6 `lea rdx,[rbx+0xa20]`(owner 0x1df14b0 · call 0x289fbd0 · RE 2026-10-21_0.6.5-재핀판정-serpen_ui_kit_view_plus) // ★0.6.4 0x9f0 대핸들러 콜사이트 0x274144f `lea rdx,[rbx+0x9f0]`(owner 0x273c600 · call 0x29baa40) // ★0.6.3 0xa28 대핸들러 콜사이트 0x1db2bbb `lea rdx,[rbx+0xa28]` // 0.6.2 재핀(0.6.1=0x6c0 · 0.6.0=0x9d8) — 콜 루프 직전 lea r13,[rbx+0xa08] → rdx=r13 — 서버 루프 콜사이트 lea rdx,[rbx+..]
const OFF_SENDER_IN_LOOP: usize = 0x430;  // ★0.8.0 같은 콜사이트 `lea r9,[rbx+0x430]` · 초기화 `mov qword [rbx+0x430],1` @0x30f79cc // ★0.8.0b 같은 콜사이트 `lea r9,[rbx+0x470]` · 초기화 `mov qword [rbx+0x470],1` @0x2c2a5cd (구0.7.4=0x490) // ★0.7.4 같은 3곳 `lea r9,[rbx+0x490]` · 초기화 `mov qword [rbx+0x490],1` @0x275ad31 (구0.7.3=0x450) // ★0.7.3 `lea r9,[rbx+0x450]` 신 서버루프 0x2c80a70 콜사이트 3곳(구0.7.2=0x440 · RE 2026-11-18_0.7.3-재핀판정-view_plus_ui_kit) // ★0.7.2 `lea r9,[rbx+0x440]` (구0.7.1=0x530)  // ★0.7.1 `lea r9,[rbx+0x530]` // ★0.7.0 `lea r9,[rbx+0x640]` // ★0.6.5 `lea r9,[rbx+0x430]` 0x1df64b4 // ★0.6.4 0x410 `lea r9,[rbx+0x410]` 0x274145d // ★0.6.3 0x430 `lea r9,[rbx+0x430]` // 0.6.2(0.6.1=0x290 · 0.6.0=0x3f0) lea r9
const OFF_ADDR_IN_LOOP: usize = 0x140;  // ★0.8.0 수신 원소 `movaps [rbx+0x140/0x150]` @0x30fc035 → 콜 직전 [rbx+0x140] 복사 @0x30fc4a2 // ★0.8.0b 수신 원소(0x768) 앞 32B `movaps [rbx+0x190/0x1a0]` @0x2c2f199 → 콜 직전 [rbx+0x190] 을 [rsp+0x28] 인자로 복사(0x2c2f629) (구0.7.4=0x2c0) // ★0.7.4 수신 패킷 `movaps [rbx+0x2c0/0x2d0]` @0x275ebe9~0x275ebf0 (구0.7.3=0x290) // ★0.7.3 수신 패킷 `movaps [rbx+0x290/0x2a0]` @0x2c8717e(구0.7.2=0x280) // ★0.7.2 수신 패킷 `movaps [rbx+0x280/0x290]` (구0.7.1=0x230)  // ★0.7.1 `movdqa [rbx+0x230]` · 경로② [rsp+0x28]=lea [rbx+0x230] // ★0.7.0 `movdqa [rbx+0x430]` · 경로② [rsp+0x28]=lea [rbx+0x430] // ★0.6.5 `lea rax,[rbx+0x1a0]` 0x1df648b // ★0.6.4 0x180 `lea rax,[rbx+0x180]` 0x274143b // ★0.6.3 0x1b0 `[rsp+0x28]=lea [rbx+0x1b0]` // 0.6.2(0.6.1=0x1c0 · 0.6.0=0x1a0) [rsp+0x28]
const OFF_STATE_IN_LOOP: usize = 0x50;  // ★0.8.0 진입부 `mov [rbx+0x50],r9` @0x30f4c6b · 콜 직전 `mov rcx,[rbx+0x50]` // ★0.8.0b 진입부 `mov [rbx+0xa0],r9` @0x2c2790b · 콜 직전 `mov r12,[rbx+0xa0]`→rcx (구0.7.4=0xa8) // ★0.7.4 콜사이트 `mov rcx,[rbx+0xa8]` · 진입부 `mov [rbx+0xa8],r9` @0x2758595 (구0.7.3=0x68) // ★0.7.2 `mov rcx,[rbx+0x68]` (구0.7.1=0x70)  // ★0.7.1 `mov rcx,[rbx+0x70]` 직후 call 대핸들러 // ★0.7.0 `mov rcx,[rbx+0x68]` 직후 call 대핸들러 // ★0.6.5 `mov r12,[rbx+0x90]` 0x1df6411 // ★0.6.4 0x78 `mov r12,[rbx+0x78]` 0x2741478 // ★0.6.3 0xa0 `mov r12,[rbx+0xa0]` // 0.6.2(0.6.1=0x60 · 0.6.0=0x50) mov r12,[rbx+..] 콜 직전
const PKT_SIZE: usize = 0x748; // ★0.8.0b ServerPacket 0x740→0x748(BH BUILD 뒤 memcpy 0x748 · BUILD 끝 memcpy 0x748)
const ADDR_SIZE: usize = 0x20;
const UNICAST: u64 = 0x63; // ★0.8.0b OutMsg 니치 +6(구0.7.4=0x5d · BH BUILD 시퀀스 0x2c50142 `mov qword [rbp+0x3c520],0x63` · DROP 0x2b83d40 `sub rdx,0x62`) ★0.7.3 OutMsg 니치 +1(구0.7.2=0x5c · BUILD 0x2c9fc44 `mov qword [rbp+0x37c50],0x5d` · DROP `sub 0x5b`→`0x5c`) // ★0.7.2 OutMsg 니치 +1(구0.7.1=0x5b · 대핸들러 `mov qword [rbp+0x37c50],0x5c` · DROP `sub 0x5a`→`0x5b`) // ★0.7.1 OutMsg 니치 +1(0.7.0=0x5a) // ★0.7.0 OutMsg 니치 +3(0.6.5=0x57)
const TAG_RESPONSE_TRAINING_PLAN: u64 = 0x11;
const PUSH8: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
const PROL_DROP_PLAN: [u8; 8] = [0x55, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x48];
const PROL_RESPONSE: [u8; 8] = [0x55, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x38];
const PROL_INSERT: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83];
const PROL_DROP_MAP: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
const PROL_SEND: [u8; 12] = [0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x28, 0x0f, 0x00, 0x00, 0x48]; // ★0.8.0b sub rsp,0xf28(구 0xf18 · OutMsg +8) // 0.6.0 실측(09-19)

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn VirtualQuery(addr: *const core::ffi::c_void, buf: *mut MemBasicInfo, len: usize) -> usize;
    fn GetProcessHeap() -> usize;
    fn HeapAlloc(heap: usize, flags: u32, size: usize) -> usize;
    fn HeapFree(heap: usize, flags: u32, p: usize) -> i32;
}
#[repr(C)] #[derive(Default)]
struct MemBasicInfo { base: usize, alloc_base: usize, alloc_protect: u32, _p0: u32, region_size: usize, state: u32, protect: u32, typ: u32, _p1: u32 }
unsafe fn readable(addr: usize, len: usize) -> bool {
    if addr < 0x10000 || addr >= (1usize << 48) || len == 0 { return false; }
    let mut mbi = MemBasicInfo::default();
    if VirtualQuery(addr as *const _, &mut mbi, core::mem::size_of::<MemBasicInfo>()) == 0 { return false; }
    const COMMIT: u32 = 0x1000; const RD: u32 = 0x02 | 0x04 | 0x20 | 0x40; const GUARD: u32 = 0x01 | 0x100;
    if mbi.state != COMMIT || mbi.protect & GUARD != 0 || mbi.protect & RD == 0 { return false; }
    addr.wrapping_add(len) <= mbi.base.wrapping_add(mbi.region_size)
}
unsafe fn rd_u64(addr: usize) -> Option<u64> { if readable(addr, 8) { Some(core::ptr::read_unaligned(addr as *const u64)) } else { None } }

#[repr(C, align(16))]
struct Buf([u8; 0x770]);
#[repr(C, align(16))]
struct Plan([u8; PLAN_SIZE]);
/// hashbrown 빈 테이블 ctrl(16×EMPTY). bucket_mask 0 이라 게임이 free 하지 않는다.
#[repr(C, align(16))]
struct Ctrl([u8; 16]);
static EMPTY_CTRL: Ctrl = Ctrl([0xFF; 16]);

fn raw_ctx(ctx: &StableServerCtx<'_>) -> usize { unsafe { core::ptr::read(ctx as *const StableServerCtx<'_> as *const usize) } }

/// 하위 개수 확인용 — plan+0x198 맵의 items.
pub fn champ_map_items(plan: usize) -> Option<u64> { unsafe { rd_u64(plan + OFF_CHAMP_MAP + 0x18) } }

/// 내 팀 `team_id` 의 훈련 계획에서 선수별 훈련 챔피언 문자열을 `targets` 로 **통째로** 교체(목록에 없는 선수는 항목 삭제 = 팀 기본 규칙)하고 클라에 유니캐스트.
/// `targets` 원소 = (athlete_id, "champ:ratio|champ:ratio|…"). 성공 Ok(설명) / 실패 Err(이유 · 부작용 없음(교체 전 실패) 또는 명시).
/// plan+0x198 의 HashMap<u64, String> 항목 전부 읽기(hashbrown ctrl 바이트 순회 · 버킷 = ctrl − (i+1)·32).
unsafe fn read_map_entries(map: usize) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    let (Some(ctrl), Some(mask)) = (rd_u64(map), rd_u64(map + 8)) else { return out };
    let (ctrl, mask) = (ctrl as usize, mask as usize);
    if mask == 0 || mask > 4096 || !readable(ctrl, mask + 1) { return out; }
    for i in 0..=mask {
        let c = *((ctrl + i) as *const u8);
        if c & 0x80 != 0 { continue; }
        let b = ctrl.wrapping_sub((i + 1) * 32);
        if !readable(b, 32) { continue; }
        let key = core::ptr::read_unaligned(b as *const u64);
        let ptr = core::ptr::read_unaligned((b + 0x10) as *const u64) as usize;
        let len = core::ptr::read_unaligned((b + 0x18) as *const u64) as usize;
        if len > 512 || (len > 0 && !readable(ptr, len)) { continue; }
        let s = if len == 0 { String::new() } else { String::from_utf8_lossy(core::slice::from_raw_parts(ptr as *const u8, len)).into_owned() };
        out.push((key, s));
    }
    out
}

/// 내 팀 `team_id` 훈련 계획의 선수별 훈련 챔피언 문자열을 갱신하고 클라에 유니캐스트.
/// `set` = (athlete_id, "champ:ratio|…") 덮어쓰기 · `clear` = 항목 삭제(팀 기본 규칙) · 그 외 선수 항목은 유지.
pub fn apply(ctx: &StableServerCtx<'_>, team_id: usize, set: &[(u64, String)], clear: &[u64]) -> Result<String, String> {
    unsafe {
        let raw = raw_ctx(ctx);
        if !readable(raw, 0x18) { return Err("ctx raw 읽기 불가".into()); }
        let host_state = rd_u64(raw + 0x10).ok_or("ctx.state 읽기 불가")? as usize;
        if !readable(host_state, 0x28) { return Err("host_state 읽기 불가".into()); }
        let db = rd_u64(host_state + 0x10).ok_or("state 읽기 불가")? as usize;
        let server = rd_u64(host_state + 0x18).ok_or("server 읽기 불가")? as usize;
        if db == 0 || server < OFF_SERVER_IN_LOOP { return Err(format!("state/server 이상 db=0x{:x} server=0x{:x}", db, server)); }
        let lp = server - OFF_SERVER_IN_LOOP;
        match rd_u64(lp + OFF_STATE_IN_LOOP) { Some(v) if v as usize == db => {}, v => return Err(format!("가드① 실패: loop+state_off={:?}", v)) }
        let sender = lp + OFF_SENDER_IN_LOOP;
        match rd_u64(sender) { Some(k) if k <= 2 => {}, k => return Err(format!("가드② 실패: sender.kind={:?}", k)) }
        if !readable(lp + OFF_ADDR_IN_LOOP, ADDR_SIZE) { return Err("송신자 addr 읽기 불가".into()); }
        let base = GetModuleHandleW(core::ptr::null());
        if base == 0 { return Err("module base 0".into()); }
        // 가드 ③: 진입 바이트 스탬프
        let chk = |name: &str, rva: usize, want: &[u8]| -> Result<usize, String> {
            let f = base + rva;
            if !readable(f, 12) { return Err(format!("{} 코드 읽기 불가", name)); }
            let b = core::slice::from_raw_parts(f as *const u8, want.len());
            if b != want { return Err(format!("가드③ 실패: {} 진입 {:02x?} ≠ 기대 (RVA stale?)", name, b)); }
            Ok(f)
        };
        let f_clone = chk("clone", RVA_CLONE, &PUSH8)?;
        let f_drop_plan = chk("drop_plan", RVA_DROP_PLAN, &PROL_DROP_PLAN)?;
        let f_drop_map = chk("drop_map", RVA_DROP_MAP, &PROL_DROP_MAP)?;
        let f_insert = chk("insert", RVA_INSERT, &PROL_INSERT)?;
        let f_sanitize = chk("sanitize", RVA_SANITIZE, &PUSH8)?;
        let f_response = chk("response", RVA_RESPONSE, &PROL_RESPONSE)?;
        let f_send = chk("send", RVA_SEND, &PROL_SEND)?;
        let f_drop_res = base + RVA_DROP_RES;
        if !readable(f_drop_res, 12) || !matches!(*(f_drop_res as *const u8), 0x55 | 0x41 | 0x53 | 0x56 | 0x57 | 0x48 | 0x40) { return Err("가드③ 실패: drop_res".into()); }
        // ── 노드 탐색(센티널 → prev 순회)
        let map = db + OFF_TRAINING_PLANS;
        let sent = rd_u64(map + OFF_MAP_SENTINEL).ok_or("센티널 읽기 불가")? as usize;
        if !readable(sent, NODE_KEY + 8) { return Err("센티널 노드 읽기 불가".into()); }
        let mut n = rd_u64(sent + NODE_PREV).ok_or("센티널 prev 읽기 불가")? as usize;
        let mut plan: usize = 0;
        let mut hops = 0;
        while n != sent && hops < 256 {
            if !readable(n, NODE_KEY + 8) { return Err(format!("노드 0x{:x} 읽기 불가", n)); }
            if rd_u64(n + NODE_KEY) == Some(team_id as u64) { plan = n; break; }
            n = rd_u64(n + NODE_PREV).ok_or("노드 prev 읽기 불가")? as usize;
            hops += 1;
        }
        if plan == 0 { return Err(format!("team {} 의 훈련 계획 노드 없음(순회 {})", team_id, hops)); }
        let items_before = rd_u64(plan + OFF_CHAMP_MAP + 0x18).unwrap_or(u64::MAX);
        let delegated_before = *((plan + OFF_DELEGATED) as *const u8);
        // 기존 항목 + 덮어쓰기 병합(clear 는 제외)
        let mut targets: Vec<(u64, String)> = read_map_entries(plan + OFF_CHAMP_MAP).into_iter().filter(|(k, _)| !clear.contains(k) && !set.iter().any(|(a, _)| a == k)).collect();
        let kept = targets.len();
        for (a, v) in set { if !clear.contains(a) { targets.push((*a, v.clone())); } }

        type CloneFn = unsafe extern "C" fn(*mut u8, usize) -> *mut u8;
        type DropFn = unsafe extern "C" fn(*mut u8);
        type InsertFn = unsafe extern "C" fn(*mut u64, *mut u8, u64, *const u64) -> *mut u64;
        type SanitizeFn = unsafe extern "C" fn(usize, *mut u8);
        type ResponseFn = unsafe extern "C" fn(*mut u8, *const u8) -> *mut u8;
        type SendFn = unsafe extern "C" fn(*mut u8, usize, *const u8) -> *mut u8;
        let clone: CloneFn = core::mem::transmute(f_clone);
        let drop_plan: DropFn = core::mem::transmute(f_drop_plan);
        let drop_map: DropFn = core::mem::transmute(f_drop_map);
        let insert: InsertFn = core::mem::transmute(f_insert);
        let sanitize: SanitizeFn = core::mem::transmute(f_sanitize);
        let response: ResponseFn = core::mem::transmute(f_response);
        let send: SendFn = core::mem::transmute(f_send);
        let drop_res: DropFn = core::mem::transmute(f_drop_res);

        // ── tmp = clone(plan); 챔피언 맵 비우고 재구성
        let mut tmp = Plan([0u8; PLAN_SIZE]);
        clone(tmp.0.as_mut_ptr(), plan);
        let tmap = tmp.0.as_mut_ptr().add(OFF_CHAMP_MAP);
        drop_map(tmap);
        // 빈 hashbrown 테이블 템플릿(ctrl → 정적 EMPTY, mask/growth/items 0, k0/k1 = 기존 값 유지)
        core::ptr::write_unaligned(tmap as *mut u64, EMPTY_CTRL.0.as_ptr() as u64);
        core::ptr::write_unaligned(tmap.add(8) as *mut u64, 0);
        core::ptr::write_unaligned(tmap.add(0x10) as *mut u64, 0);
        core::ptr::write_unaligned(tmap.add(0x18) as *mut u64, 0);
        let heap = GetProcessHeap();
        let mut inserted = 0usize;
        for (aid, s) in &targets {
            if s.is_empty() { continue; }
            let p = HeapAlloc(heap, 0, s.len().max(1));
            if p == 0 { return Err("HeapAlloc 실패".into()); }
            core::ptr::copy_nonoverlapping(s.as_ptr(), p as *mut u8, s.len());
            let gs: [u64; 3] = [s.len() as u64, p as u64, s.len() as u64]; // 게임 String {cap, ptr, len}
            let mut old: [u64; 3] = [0; 3];
            insert(old.as_mut_ptr(), tmap, *aid, gs.as_ptr());
            if old[0] != 0 && old[0] < (1u64 << 63) { HeapFree(heap, 0, old[1] as usize); } // Some(old String) — None 은 니치(cap 최상위 비트)
            inserted += 1;
        }
        sanitize(db, tmp.0.as_mut_ptr());
        *tmp.0.as_mut_ptr().add(OFF_DELEGATED) = 0;
        let items_tmp = core::ptr::read_unaligned(tmap.add(0x18) as *const u64);
        // ── 교체(원본 drop 후 memcpy · tmp 는 move)
        drop_plan(plan as *mut u8);
        core::ptr::copy_nonoverlapping(tmp.0.as_ptr(), plan as *mut u8, PLAN_SIZE);
        // ── 응답 유니캐스트
        let mut resp = Plan([0u8; PLAN_SIZE]);
        clone(resp.0.as_mut_ptr(), plan);
        let mut pkt = Buf([0u8; 0x770]);
        response(pkt.0.as_mut_ptr(), resp.0.as_ptr()); // resp move
        let tag = core::ptr::read_unaligned(pkt.0.as_ptr() as *const u64);
        if tag != TAG_RESPONSE_TRAINING_PLAN { return Err(format!("서버 DB 는 교체됨(items {}→{}) 그러나 응답 tag 0x{:x} 예상 밖 — 클라 반영은 다음 진행 시", items_before, items_tmp, tag)); }
        let mut msg = Buf([0u8; 0x770]);
        core::ptr::write_unaligned(msg.0.as_mut_ptr() as *mut u64, UNICAST);
        core::ptr::copy_nonoverlapping(pkt.0.as_ptr(), msg.0.as_mut_ptr().add(8), PKT_SIZE);
        core::ptr::copy_nonoverlapping((lp + OFF_ADDR_IN_LOOP) as *const u8, msg.0.as_mut_ptr().add(8 + PKT_SIZE), ADDR_SIZE);
        let mut res = Buf([0u8; 0x770]);
        send(res.0.as_mut_ptr(), sender, msg.0.as_ptr());
        let r = core::ptr::read_unaligned(res.0.as_ptr() as *const u64);
        if r != u64::MAX { drop_res(res.0.as_mut_ptr()); return Err(format!("서버 DB 는 교체됨(items {}→{}) 그러나 send 실패(res 0x{:x})", items_before, items_tmp, r)); }
        Ok(format!("team {} 훈련 챔피언 {}명 기록(유지 {} · 삭제 {} · items {}→{} · delegated {}→0 · 유니캐스트 OK)", team_id, inserted, kept, clear.len(), items_before, items_tmp, delegated_before))
    }
}

/// ★0.7.2 i18n(11-11): `apply` 가 돌려준 Ok/Err 문구(한국어 · 로그엔 그대로 쓴다)를 **비-한국어 게임 화면**에 띄울 때의 영어판.
///   소비 모드(training_view_plus)는 실패 시 「오류: {이유}」 를 패널 상태줄에 보인다 → 영어 게임 폰트엔 한글 글리프가 없어 □ 로 보였다.
///   방식 = `apply` 문구의 고정 조각을 순서대로 치환(동적 부분 = 숫자·hex·영문이라 그대로 남는다) → 표에 없는 한글이 남으면 '?' 로(화면 한글 0 보장).
///   ⚠`apply` 의 문구를 바꾸거나 더하면 이 표도 같이 고칠 것(빠뜨려도 크래시는 없고 그 조각만 '?' 로 보인다).
pub fn reason_en(reason: &str) -> String {
    // 긴 조각 먼저(짧은 조각이 긴 조각의 일부를 먼저 먹지 않게).
    const MAP: [(&str, &str); 22] = [
        ("서버 DB 는 교체됨(", "server DB updated ("),
        (") 그러나 응답 tag ", ") but response tag "),
        (" 예상 밖 — 클라 반영은 다음 진행 시", " unexpected — screen updates after next Proceed"),
        (") 그러나 send 실패(", ") but send failed ("),
        (" 의 훈련 계획 노드 없음(순회 ", ": training plan node not found (walked "),
        ("송신자 addr", "sender addr"),
        ("센티널 노드", "sentinel node"),
        ("센티널", "sentinel"),
        ("노드", "node"),
        (" 코드 읽기 불가", " code unreadable"),
        (" 읽기 불가", " unreadable"),
        (" 이상 ", " invalid "),
        ("가드① 실패", "guard 1 failed"),
        ("가드② 실패", "guard 2 failed"),
        ("가드③ 실패", "guard 3 failed"),
        (" 진입 ", " entry "),
        ("≠ 기대", "!= expected"),
        (" 실패", " failed"),
        // Ok 문구(로그용 — 화면에 갈 일은 없지만 같이)
        (" 훈련 챔피언 ", " training champions "),
        ("명 기록(유지 ", " written (kept "),
        (" · 삭제 ", " · cleared "),
        (" · 유니캐스트 OK)", " · unicast OK)"),
    ];
    let mut s = reason.to_string();
    for (k, e) in MAP { if s.contains(k) { s = s.replace(k, e); } }
    // 표에 없는 한글·원문자(①②③ — 영어 폰트에 없을 수 있음)는 연속 구간마다 '?' 하나로.
    let mut out = String::with_capacity(s.len());
    let mut in_bad = false;
    for c in s.chars() {
        let bad = ('\u{ac00}'..='\u{d7a3}').contains(&c) || ('\u{1100}'..='\u{11ff}').contains(&c) || ('\u{3130}'..='\u{318f}').contains(&c) || ('\u{2460}'..='\u{24ff}').contains(&c);
        if bad { if !in_bad { out.push('?'); } in_bad = true; } else { out.push(c); in_bad = false; }
    }
    out
}
