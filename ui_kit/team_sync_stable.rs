//! team_sync_stable — stable 서버 확장의 `handle_command` 안에서 **내 팀 Team 레코드를 클라에 유니캐스트**(ServerPacket::ResponseTeam)한다.
//! 왜: stable `team_set_json`/`record_set_json`/`news_push` 는 서버 DB 만 바꾸고 클라 복제본은 다음 게임 패킷/일일 틱까지 안 바뀐다
//!     (0.6.0 실측 + RE `mods_report/daram2_view_plus/RE/2026-09-16_0.6.0-서버→클라-Team동기화-트리거.md`).
//! 어떻게(훅 없음, RE `…ResponseTeam-유니캐스트-재현레시피.md`): ServerCtxV1.state(호스트 스택 구조체)+0x18 = `Server` 포인터가
//!     서버 루프 구조체의 인라인 필드(loop+0x9d8) → 같은 구조체에서 &Sender(loop+0x3f0)·송신자 SocketAddr(loop+0x1a0)에 고정 오프셋으로 도달.
//!     `0x2262850(out, state, &[team], 1, my_team)` → OutMsg{0x57, packet, addr} → `0x220ce30(out, &Sender, &msg)` → 실패 시 `0x21ce320(&out)`.
//! ⚠0.6.0 전용 RVA/오프셋. 패치 시 `MIG/repin.py` 로 재핀 + 콜 사이트(0x299bc9b 근처 lea rbx+0x9d8/0x3f0/0x1a0) 재확인. 런타임 가드 3중:
//!     ①`*(Server−0x988) == state` ②Sender.kind ≤ 2 ③각 함수 진입 바이트 = 12B push 프롤로그(재핀 스탬프) — 하나라도 어긋나면 아무것도 안 한다.
//! 사용: `#[path = r"C:\tfm2mods\ui_kit\team_sync_stable.rs"] mod team_sync;` → `team_sync::unicast_team(&ctx, team_id)` (handle_command 안, 서버 스레드).
#![allow(dead_code)]
use mod_api_stable::StableServerCtx;

/// 0.6.0 (exe sha AECB984A2C7AE187)
pub const GAME_VER: &str = "0.6.2";
const RVA_BUILD: usize = 0x3178140; // FUN_142262850(out*, state, ids_ptr, ids_len, my_team_id) -> out*  (ServerPacket ResponseTeam 0x740)
const RVA_SEND: usize = 0x26e5f40;  // FUN_14220ce30(out*, &Sender, &OutMsg) -> out*  ([out]==u64::MAX 면 Ok)
const RVA_DROP: usize = 0x3022ee0;  // FUN_1421ce320(&out)
/// 세 함수 공통 프롤로그(push rbp,r15,r14,r13,r12,rsi,rdi,rbx) — RE 확인은 0x2259320/0x220f040 기준. build/send/drop 은 첫 바이트만 느슨히 검사.
const PROLOGUE_PUSH: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
const OFF_SERVER_IN_LOOP: usize = 0x1ec0;  // ★0.8.0 서버 루프 0x30f4bb0 대핸들러(0x311c4d0) 유일 콜사이트 0x30fc508 `lea rdx,[rbx+0x1ec0]` // ★0.8.0b 서버 루프 0x2c27850 대핸들러(0x2c4df70) 유일 콜사이트 0x2c2f691 `lea rdx,[rbx+0x1eb0]` (구0.7.4=0xce0 · RE 2026-12-02_0.8.0b-재핀판정 ui_kit) // ★0.7.4 서버 루프 재배치: 신 루프 0x27584d0 대핸들러 콜사이트 3곳(0x275eccc·0x275ee27·0x275f047) `lea rdx,[rbx+0xce0]` (구0.7.3=0xc60 · RE 2026-11-25_0.7.4-재핀판정-view_plus_ui_kit) // ★0.7.2 대핸들러 콜사이트 3곳 `lea rdx,[rbx+0xc60]` (구0.7.1=0x1060)  // ★0.7.1 대핸들러 콜사이트 0x205d4de·0x205d559 `lea rdx,[rbx+0x1060]` // ★0.7.0 대핸들러 콜사이트 0x283591e·0x2835999 `lea rdx,[rbx+0x1070]`(owner 0x282ee40 · call 0x284eed0) // ★0.6.5 대핸들러 콜사이트 0x1df64a6 `lea rdx,[rbx+0xa20]`(owner 0x1df14b0 · call 0x289fbd0 · RE 2026-10-21_0.6.5-재핀판정-serpen_ui_kit_view_plus) // ★0.6.4 0x9f0 대핸들러 콜사이트 0x274144f `lea rdx,[rbx+0x9f0]`(owner 0x273c600 · call 0x29baa40) // ★0.6.3 0xa28 대핸들러 콜사이트 0x1db2bbb `lea rdx,[rbx+0xa28]` // 0.6.2 재핀(0.6.1=0x6c0 · 0.6.0=0x9d8) — 콜 루프 직전 lea r13,[rbx+0xa08] → rdx=r13 — 서버 루프 콜사이트 lea rdx,[rbx+..]
const OFF_SENDER_IN_LOOP: usize = 0x430;  // ★0.8.0 같은 콜사이트 `lea r9,[rbx+0x430]` · 초기화 `mov qword [rbx+0x430],1` @0x30f79cc // ★0.8.0b 같은 콜사이트 `lea r9,[rbx+0x470]` · 초기화 `mov qword [rbx+0x470],1` @0x2c2a5cd (구0.7.4=0x490) // ★0.7.4 같은 3곳 `lea r9,[rbx+0x490]` · 초기화 `mov qword [rbx+0x490],1` @0x275ad31 (구0.7.3=0x450) // ★0.7.3 `lea r9,[rbx+0x450]` 신 서버루프 0x2c80a70 콜사이트 3곳(구0.7.2=0x440 · RE 2026-11-18_0.7.3-재핀판정-view_plus_ui_kit) // ★0.7.2 `lea r9,[rbx+0x440]` (구0.7.1=0x530)  // ★0.7.1 `lea r9,[rbx+0x530]` // ★0.7.0 `lea r9,[rbx+0x640]` // ★0.6.5 `lea r9,[rbx+0x430]` 0x1df64b4 // ★0.6.4 0x410 `lea r9,[rbx+0x410]` 0x274145d // ★0.6.3 0x430 `lea r9,[rbx+0x430]` // 0.6.2(0.6.1=0x290 · 0.6.0=0x3f0) lea r9
const OFF_ADDR_IN_LOOP: usize = 0x140;  // ★0.8.0 수신 원소 `movaps [rbx+0x140/0x150]` @0x30fc035 → 콜 직전 [rbx+0x140] 복사 @0x30fc4a2 // ★0.8.0b 수신 원소(0x768) 앞 32B `movaps [rbx+0x190/0x1a0]` @0x2c2f199 → 콜 직전 [rbx+0x190] 을 [rsp+0x28] 인자로 복사(0x2c2f629) (구0.7.4=0x2c0) // ★0.7.4 수신 패킷 `movaps [rbx+0x2c0/0x2d0]` @0x275ebe9~0x275ebf0 (구0.7.3=0x290) // ★0.7.3 수신 패킷 `movaps [rbx+0x290/0x2a0]` @0x2c8717e(구0.7.2=0x280) // ★0.7.2 수신 패킷 `movaps [rbx+0x280/0x290]` (구0.7.1=0x230)  // ★0.7.1 `movdqa [rbx+0x230]` · 경로② [rsp+0x28]=lea [rbx+0x230] // ★0.7.0 `movdqa [rbx+0x430]` · 경로② [rsp+0x28]=lea [rbx+0x430] // ★0.6.5 `lea rax,[rbx+0x1a0]` 0x1df648b // ★0.6.4 0x180 `lea rax,[rbx+0x180]` 0x274143b // ★0.6.3 0x1b0 `[rsp+0x28]=lea [rbx+0x1b0]` // 0.6.2(0.6.1=0x1c0 · 0.6.0=0x1a0) [rsp+0x28]
const OFF_STATE_IN_LOOP: usize = 0x50;  // ★0.8.0 진입부 `mov [rbx+0x50],r9` @0x30f4c6b · 콜 직전 `mov rcx,[rbx+0x50]` // ★0.8.0b 진입부 `mov [rbx+0xa0],r9` @0x2c2790b · 콜 직전 `mov r12,[rbx+0xa0]`→rcx (구0.7.4=0xa8) // ★0.7.4 콜사이트 `mov rcx,[rbx+0xa8]` · 진입부 `mov [rbx+0xa8],r9` @0x2758595 (구0.7.3=0x68) // ★0.7.2 `mov rcx,[rbx+0x68]` (구0.7.1=0x70)  // ★0.7.1 `mov rcx,[rbx+0x70]` 직후 call 대핸들러 // ★0.7.0 `mov rcx,[rbx+0x68]` 직후 call 대핸들러 // ★0.6.5 `mov r12,[rbx+0x90]` 0x1df6411 // ★0.6.4 0x78 `mov r12,[rbx+0x78]` 0x2741478 // ★0.6.3 0xa0 `mov r12,[rbx+0xa0]` // 0.6.2(0.6.1=0x60 · 0.6.0=0x50) mov r12,[rbx+..] 콜 직전
const PKT_SIZE: usize = 0x748; // ★0.8.0b ServerPacket 0x740→0x748(BH BUILD 뒤 memcpy 0x748 · BUILD 끝 memcpy 0x748)
const MSG_SIZE: usize = 0x770; // ★0.8.0b OutMsg 0x768→0x770(SEND 0x3057200 `mov r8d,0x770` · tag8+pkt0x748+addr0x20 — Buf 0x770 에 꼭 맞음)
const ADDR_SIZE: usize = 0x20;
const UNICAST: u64 = 0x63; // ★0.8.0b OutMsg 니치 +6(구0.7.4=0x5d · BH BUILD 시퀀스 0x2c50142 `mov qword [rbp+0x3c520],0x63` · DROP 0x2b83d40 `sub rdx,0x62`) ★0.7.3 OutMsg 니치 +1(구0.7.2=0x5c · BUILD 0x2c9fc44 `mov qword [rbp+0x37c50],0x5d` · DROP `sub 0x5b`→`0x5c`) // ★0.7.2 OutMsg 니치 +1(구0.7.1=0x5b · 대핸들러 `mov qword [rbp+0x37c50],0x5c` · DROP `sub 0x5a`→`0x5b`) // ★0.7.1 OutMsg 니치 +1(0.7.0=0x5a · DROP `sub 0x59`→`0x5a` · 대핸들러 0x20773e7) // ★0.7.0 OutMsg 니치 +3(0.6.5=0x57 · DROP `sub 0x56`→`0x59`)

type BOOL = i32;
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn VirtualQuery(addr: *const core::ffi::c_void, buf: *mut MemBasicInfo, len: usize) -> usize;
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

/// `StableServerCtx` 의 raw `*mut ServerCtxV1` — 구조체 첫 필드(비-ZST 는 이것 하나)라 포인터 read 로 꺼낸다.
fn raw_ctx(ctx: &StableServerCtx<'_>) -> usize {
    unsafe { core::ptr::read(ctx as *const StableServerCtx<'_> as *const usize) }
}

/// 내 팀 `team_id` 의 Team(+KnowledgeBase) 을 현재 커맨드 송신자 세션에 유니캐스트. 성공 Ok(설명), 실패 Err(이유 — 아무 부작용 없음).
/// 반드시 `handle_command` 안(서버 스레드, 현재 패킷 처리 중)에서 호출할 것.
pub fn unicast_team(ctx: &StableServerCtx<'_>, team_id: usize) -> Result<String, String> {
    unsafe {
        let raw = raw_ctx(ctx);
        if !readable(raw, 0x18) { return Err("ctx raw 읽기 불가".into()); }
        let host_state = rd_u64(raw + 0x10).ok_or("ctx.state 읽기 불가")? as usize; // ServerCtxV1{size, vtable, state}
        if !readable(host_state, 0x28) { return Err("host_state 읽기 불가".into()); }
        let state = rd_u64(host_state + 0x10).ok_or("state 읽기 불가")? as usize;
        let server = rd_u64(host_state + 0x18).ok_or("server 읽기 불가")? as usize;
        if state == 0 || server < OFF_SERVER_IN_LOOP { return Err(format!("state/server 이상 state=0x{:x} server=0x{:x}", state, server)); }
        let lp = server - OFF_SERVER_IN_LOOP;
        // 가드 ①: 루프 구조체 +0x50 == state
        match rd_u64(lp + OFF_STATE_IN_LOOP) { Some(v) if v as usize == state => {}, v => return Err(format!("가드① 실패: loop+state_off={:?} state=0x{:x}", v.map(|x| format!("0x{:x}", x)), state)) }
        // 가드 ②: Sender.kind ≤ 2
        let sender = lp + OFF_SENDER_IN_LOOP;
        match rd_u64(sender) { Some(k) if k <= 2 => {}, k => return Err(format!("가드② 실패: sender.kind={:?}", k)) }
        if !readable(lp + OFF_ADDR_IN_LOOP, ADDR_SIZE) { return Err("송신자 addr 읽기 불가".into()); }
        // 가드 ③: 함수 진입 바이트
        let base = GetModuleHandleW(core::ptr::null());
        if base == 0 { return Err("module base 0".into()); }
        let (f_build, f_send, f_drop) = (base + RVA_BUILD, base + RVA_SEND, base + RVA_DROP);
        for (name, f) in [("build", f_build), ("send", f_send), ("drop", f_drop)] {
            if !readable(f, 12) { return Err(format!("{} 코드 읽기 불가", name)); }
            let b = core::slice::from_raw_parts(f as *const u8, 12);
            // build/send 는 8-push 프롤로그(RE), drop 은 짧은 함수일 수 있어 첫 바이트가 push/sub 계열인지만
            let ok = if name == "drop" { matches!(b[0], 0x55 | 0x41 | 0x53 | 0x56 | 0x57 | 0x48 | 0x40) } else { b == PROLOGUE_PUSH || matches!(b[0], 0x55 | 0x41 | 0x53 | 0x56 | 0x57) };
            if !ok { return Err(format!("가드③ 실패: {} 진입 바이트 {:02x?} (RVA stale?)", name, &b[..8])); }
        }
        type BuildFn = unsafe extern "C" fn(*mut u8, usize, *const u64, usize, u64) -> *mut u8;
        type SendFn = unsafe extern "C" fn(*mut u8, usize, *const u8) -> *mut u8;
        type DropFn = unsafe extern "C" fn(*mut u8);
        let build: BuildFn = core::mem::transmute(f_build);
        let send: SendFn = core::mem::transmute(f_send);
        let drop_res: DropFn = core::mem::transmute(f_drop);

        let ids = [team_id as u64];
        let mut pkt = Buf([0u8; 0x770]);
        build(pkt.0.as_mut_ptr(), state, ids.as_ptr(), 1, team_id as u64);
        if core::ptr::read_unaligned(pkt.0.as_ptr() as *const u32) == u32::MAX { return Err("build: None".into()); }
        let tag = core::ptr::read_unaligned(pkt.0.as_ptr() as *const u64);
        if tag != 0x10 { return Err(format!("build: 예상 밖 tag 0x{:x}", tag)); }
        let mut msg = Buf([0u8; 0x770]);
        core::ptr::write_unaligned(msg.0.as_mut_ptr() as *mut u64, UNICAST);
        core::ptr::copy_nonoverlapping(pkt.0.as_ptr(), msg.0.as_mut_ptr().add(8), PKT_SIZE); // 소유권 이동 — pkt 는 이후 건드리지 않음
        core::ptr::copy_nonoverlapping((lp + OFF_ADDR_IN_LOOP) as *const u8, msg.0.as_mut_ptr().add(8 + PKT_SIZE), ADDR_SIZE);
        let mut res = Buf([0u8; 0x770]);
        send(res.0.as_mut_ptr(), sender, msg.0.as_ptr()); // msg 소비됨
        let r = core::ptr::read_unaligned(res.0.as_ptr() as *const u64);
        if r != u64::MAX { drop_res(res.0.as_mut_ptr()); return Err(format!("send 실패(res tag 0x{:x})", r)); }
        Ok(format!("ResponseTeam team={} 유니캐스트 OK (state=0x{:x} loop=0x{:x})", team_id, state, lp))
    }
}
